//! Navegador real pelo Chrome DevTools Protocol (CDP).
//!
//! Abre o Chrome, o Chromium ou o Edge já instalados (sem baixar nada), conversa por
//! WebSocket e controla abas: navegar, ler o HTML, avaliar JavaScript, clicar, digitar e
//! tirar captura. Cliente próprio e pequeno, para não arrastar o protocolo inteiro gerado.
//!
//! Executável: `ZYLOS_CHROME`, ou o primeiro que existir entre os caminhos de costume.
//! Perfil: pasta temporária apagada ao fechar, ou a pasta pedida (perfil persistente).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;

use crate::conferir_digitado::{self, Conferencia};

#[derive(Debug, thiserror::Error)]
pub enum ErroCdp {
    #[error("não achei Chrome, Chromium nem Edge; defina ZYLOS_CHROME")]
    SemNavegador,
    #[error("o navegador não abriu: {0}")]
    NaoAbriu(String),
    #[error("conexão com o navegador caiu")]
    Caiu,
    #[error("o navegador demorou demais ({0})")]
    TempoEsgotado(String),
    #[error("{0}")]
    Protocolo(String),
}

pub type Resultado<T> = std::result::Result<T, ErroCdp>;

/// Como abrir o navegador.
#[derive(Debug, Clone)]
pub struct OpcoesNavegador {
    pub executavel: Option<PathBuf>,
    /// Pasta de perfil para manter login e cookies. `None` = perfil temporário.
    pub perfil: Option<PathBuf>,
    pub sem_janela: bool,
    pub largura: u32,
    pub altura: u32,
    pub tempo_limite: Duration,
    /// Opções a mais na linha de comando do navegador.
    pub argumentos: Vec<String>,
}

impl Default for OpcoesNavegador {
    fn default() -> Self {
        OpcoesNavegador {
            executavel: None,
            perfil: None,
            sem_janela: true,
            largura: 1280,
            altura: 900,
            tempo_limite: Duration::from_secs(30),
            argumentos: Vec::new(),
        }
    }
}

/// Caminhos de costume, na ordem em que são tentados.
pub fn candidatos() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("ZYLOS_CHROME") {
        v.push(p.into());
    }
    if cfg!(windows) {
        for base in ["ProgramFiles", "ProgramFiles(x86)", "LocalAppData"] {
            if let Some(b) = std::env::var_os(base) {
                let b = PathBuf::from(b);
                v.push(b.join(r"Google\Chrome\Application\chrome.exe"));
                v.push(b.join(r"Microsoft\Edge\Application\msedge.exe"));
                v.push(b.join(r"Chromium\Application\chrome.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        v.push("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into());
        v.push("/Applications/Chromium.app/Contents/MacOS/Chromium".into());
        v.push("/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge".into());
    } else {
        let path = std::env::var_os("PATH").unwrap_or_default();
        for nome in [
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
            "microsoft-edge",
        ] {
            for d in std::env::split_paths(&path) {
                v.push(d.join(nome));
            }
        }
    }
    v
}

pub fn achar_executavel() -> Option<PathBuf> {
    candidatos().into_iter().find(|p| p.is_file())
}

type Pendentes = Arc<Mutex<HashMap<u64, oneshot::Sender<std::result::Result<Value, String>>>>>;

/// Sem janela, o Edge registra cada aba no Alt+Tab do Windows e não a retira ao fechar: a
/// miniatura fica lá até o Explorer reiniciar (defeito 346). Com isto ele não registra. O
/// navegador só obedece ao último `--disable-features`: quem precisar de outro junta os dois.
pub const SEM_ABAS_NO_ALT_TAB: &str = "--disable-features=msWindowTabManagerPublic";

/// Evento do navegador: (sessão, método, parâmetros).
pub type Evento = (Option<String>, String, Value);

struct Conexao {
    envio: mpsc::UnboundedSender<String>,
    pendentes: Pendentes,
    proximo: AtomicU64,
    eventos: broadcast::Sender<Evento>,
    tempo_limite: Duration,
}

impl Conexao {
    async fn comando(&self, sessao: Option<&str>, metodo: &str, params: Value) -> Resultado<Value> {
        let id = self.proximo.fetch_add(1, Ordering::Relaxed);
        let mut msg = json!({"id": id, "method": metodo, "params": params});
        if let Some(s) = sessao {
            msg["sessionId"] = json!(s);
        }
        let (tx, rx) = oneshot::channel();
        self.pendentes
            .lock()
            .map_err(|_| ErroCdp::Caiu)?
            .insert(id, tx);
        self.envio
            .send(msg.to_string())
            .map_err(|_| ErroCdp::Caiu)?;
        match tokio::time::timeout(self.tempo_limite, rx).await {
            Ok(Ok(Ok(v))) => Ok(v),
            Ok(Ok(Err(e))) => Err(ErroCdp::Protocolo(format!("{metodo}: {e}"))),
            Ok(Err(_)) => Err(ErroCdp::Caiu),
            Err(_) => {
                if let Ok(mut p) = self.pendentes.lock() {
                    p.remove(&id);
                }
                Err(ErroCdp::TempoEsgotado(metodo.to_string()))
            }
        }
    }
}

/// Um navegador aberto (ou conectado). Fecha o processo ao sair.
pub struct Navegador {
    conexao: Arc<Conexao>,
    processo: Option<tokio::process::Child>,
    /// Pastas descartáveis (perfil e lixo temporário do próprio Chrome), apagadas ao sair.
    perfil_temporario: Vec<PathBuf>,
}

impl Drop for Navegador {
    fn drop(&mut self) {
        if let Some(p) = self.processo.as_mut() {
            let _ = p.start_kill();
            // Espera um pouco o processo morrer, para a pasta sair já aqui: a thread de baixo
            // morre junto se o programa acabar logo depois (o teste deixava o perfil em /tmp).
            let fim = std::time::Instant::now() + Duration::from_millis(500);
            while matches!(p.try_wait(), Ok(None)) && std::time::Instant::now() < fim {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        for d in std::mem::take(&mut self.perfil_temporario) {
            if std::fs::remove_dir_all(&d).is_ok() || !d.exists() {
                continue;
            }
            // O Chrome pode demorar a soltar os arquivos; tenta e segue.
            std::thread::spawn(move || {
                for _ in 0..20 {
                    if std::fs::remove_dir_all(&d).is_ok() || !d.exists() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
            });
        }
    }
}

/// Perfil descartável no Linux: o lixo temporário do próprio Chrome (pastas `.org.chromium.*`)
/// vai para uma pasta curta apagada junto com o perfil, em vez de ficar em `/tmp`. Curta porque o
/// Chrome cria um socket lá dentro e o caminho de socket tem limite de 108 bytes; com a pasta
/// temporária longa, fica como estava.
fn pasta_curta_para_o_chrome() -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let uuid = uuid::Uuid::new_v4().simple().to_string();
    let pasta = std::env::temp_dir().join(format!("zc{}", &uuid[..8]));
    (pasta.as_os_str().len() <= 40 && std::fs::create_dir_all(&pasta).is_ok()).then_some(pasta)
}

fn roda_como_root() -> bool {
    #[cfg(unix)]
    {
        std::env::var("USER").map(|u| u == "root").unwrap_or(false)
            || std::fs::metadata("/proc/self")
                .map(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0)
                .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Como root o Chrome exige `--no-sandbox`; em CI (contêiner, AppArmor) costuma ser preciso
/// também.
pub(crate) fn sem_sandbox() -> bool {
    let pedido = |n: &str| std::env::var(n).is_ok_and(|v| v == "1" || v == "true");
    roda_como_root() || pedido("ZYLOS_CHROME_SEM_SANDBOX") || pedido("CI")
}

/// Espera o navegador anterior soltar a pasta. No Windows, o Edge ainda a segura por um instante
/// depois de fechar, e o próximo sairia na hora com o código 21 (perfil em uso).
///
/// O navegador vivo mantém ali um `lockfile` que ninguém mais abre para escrita; se abrir, era
/// resto de uma queda. Fora do Windows o arquivo não existe. Passado o limite, segue: quem abre
/// recebe o erro do navegador.
pub(crate) async fn esperar_perfil_livre(perfil: &Path, limite: Duration) {
    let trava = perfil.join("lockfile");
    let inicio = std::time::Instant::now();
    while inicio.elapsed() < limite {
        match std::fs::OpenOptions::new().write(true).open(&trava) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            _ => return,
        }
    }
}

pub(crate) const ESPERA_DO_PERFIL: Duration = Duration::from_secs(10);

/// Espera o navegador publicar a porta. A primeira abertura numa máquina fria (Windows no
/// CI, antivírus) pode passar de 20 s; se o processo sair antes, falha na hora.
async fn ler_porta(
    perfil: &Path,
    limite: Duration,
    processo: &mut tokio::process::Child,
) -> Resultado<String> {
    let arq = perfil.join("DevToolsActivePort");
    let inicio = std::time::Instant::now();
    loop {
        if let Ok(t) = tokio::fs::read_to_string(&arq).await {
            let mut l = t.lines();
            if let (Some(porta), Some(caminho)) = (l.next(), l.next()) {
                return Ok(format!("ws://127.0.0.1:{}{}", porta.trim(), caminho.trim()));
            }
        }
        if let Ok(Some(st)) = processo.try_wait() {
            return Err(ErroCdp::NaoAbriu(format!(
                "o navegador saiu antes de publicar a porta de depuração ({st})"
            )));
        }
        if inicio.elapsed() > limite {
            return Err(ErroCdp::NaoAbriu(
                "não publicou a porta de depuração".into(),
            ));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

impl Navegador {
    /// Abre um navegador novo.
    pub async fn abrir(op: &OpcoesNavegador) -> Resultado<Navegador> {
        let exe = op
            .executavel
            .clone()
            .or_else(achar_executavel)
            .ok_or(ErroCdp::SemNavegador)?;
        let (perfil, temporario) = match &op.perfil {
            Some(p) => (p.clone(), None),
            None => {
                let p = std::env::temp_dir().join(format!("zylos-chrome-{}", uuid::Uuid::new_v4()));
                (p.clone(), Some(p))
            }
        };
        std::fs::create_dir_all(&perfil).map_err(|e| ErroCdp::NaoAbriu(e.to_string()))?;
        esperar_perfil_livre(&perfil, ESPERA_DO_PERFIL).await;
        // Um arquivo velho de outra sessão confundiria a leitura da porta.
        let _ = std::fs::remove_file(perfil.join("DevToolsActivePort"));
        let mut cmd = tokio::process::Command::new(&exe);
        cmd.arg("--remote-debugging-port=0")
            .arg(format!("--user-data-dir={}", perfil.display()))
            .arg(format!("--window-size={},{}", op.largura, op.altura))
            .args([
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-sync",
                "--disable-extensions",
                "--disable-popup-blocking",
                "--password-store=basic",
                "--use-mock-keychain",
                "about:blank",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true);
        cmd.args(&op.argumentos);
        let lixo_do_chrome = temporario
            .as_ref()
            .and_then(|_| pasta_curta_para_o_chrome());
        if let Some(tmp) = &lixo_do_chrome {
            cmd.env("TMPDIR", tmp);
        }
        if op.sem_janela {
            cmd.args([
                "--headless=new",
                SEM_ABAS_NO_ALT_TAB,
                "--disable-gpu",
                "--hide-scrollbars",
                "--mute-audio",
            ]);
        }
        if sem_sandbox() {
            cmd.arg("--no-sandbox");
        }
        let processo = cmd.spawn().map_err(|e| {
            // Sem processo não há `Navegador` para apagar as pastas ao sair.
            for d in temporario.iter().chain(&lixo_do_chrome) {
                let _ = std::fs::remove_dir_all(d);
            }
            ErroCdp::NaoAbriu(format!("{}: {e}", exe.display()))
        })?;
        let mut nav_parcial = Navegador {
            conexao: Arc::new(Conexao {
                envio: mpsc::unbounded_channel().0,
                pendentes: Default::default(),
                proximo: AtomicU64::new(1),
                eventos: broadcast::channel(16).0,
                tempo_limite: op.tempo_limite,
            }),
            processo: Some(processo),
            perfil_temporario: temporario.into_iter().chain(lixo_do_chrome).collect(),
        };
        let ws = match nav_parcial.processo.as_mut() {
            Some(p) => ler_porta(&perfil, Duration::from_secs(60), p).await?,
            None => unreachable!("o processo acabou de nascer"),
        };
        nav_parcial.conexao = Self::ligar(&ws, op.tempo_limite).await?;
        Ok(nav_parcial)
    }

    /// Abre o motor leve (F34.24), com toda a rede dele passando por `proxy` (`http://IP:PORTA`).
    pub async fn abrir_leve(
        exe: &Path,
        proxy: &str,
        tempo_limite: Duration,
    ) -> Resultado<Navegador> {
        let pasta = std::env::temp_dir().join(format!("zylos-leve-{}", uuid::Uuid::new_v4()));
        let aberto = async {
            let p = crate::leve::abrir(exe, proxy, &pasta, tempo_limite).await?;
            let mut pedido =
                p.ws.as_str()
                    .into_client_request()
                    .map_err(|e| ErroCdp::NaoAbriu(e.to_string()))?;
            let senha = HeaderValue::from_str(&format!("Bearer {}", p.senha))
                .map_err(|e| ErroCdp::NaoAbriu(e.to_string()))?;
            pedido.headers_mut().insert("Authorization", senha);
            Ok((Self::ligar(pedido, tempo_limite).await?, p.filho))
        }
        .await;
        match aberto {
            Ok((conexao, filho)) => Ok(Navegador {
                conexao,
                processo: Some(filho),
                perfil_temporario: vec![pasta],
            }),
            Err(e) => {
                let _ = std::fs::remove_dir_all(&pasta);
                Err(e)
            }
        }
    }

    /// Pede para o navegador fechar e espera um pouco. Só derrubar o processo, como faz o
    /// `drop`, pode deixar filhos dele vivos no Windows.
    pub async fn encerrar(mut self) {
        let limite = Duration::from_secs(3);
        let pedido = self.conexao.comando(None, "Browser.close", json!({}));
        let _ = tokio::time::timeout(limite, pedido).await;
        if let Some(p) = self.processo.as_mut() {
            let _ = tokio::time::timeout(limite, p.wait()).await;
        }
    }

    /// Conecta num navegador já aberto com `--remote-debugging-port` (URL `ws://...`).
    pub async fn conectar(ws: &str, tempo_limite: Duration) -> Resultado<Navegador> {
        Ok(Navegador {
            conexao: Self::ligar(ws, tempo_limite).await?,
            processo: None,
            perfil_temporario: Vec::new(),
        })
    }

    async fn ligar(
        ws: impl IntoClientRequest + Unpin,
        tempo_limite: Duration,
    ) -> Resultado<Arc<Conexao>> {
        let (sock, _) = tokio_tungstenite::connect_async(ws)
            .await
            .map_err(|e| ErroCdp::NaoAbriu(format!("websocket: {e}")))?;
        let (mut escrita, mut leitura) = sock.split();
        let (envio, mut fila) = mpsc::unbounded_channel::<String>();
        let pendentes: Pendentes = Default::default();
        let (eventos, _) = broadcast::channel(512);
        tokio::spawn(async move {
            while let Some(m) = fila.recv().await {
                if escrita.send(Message::Text(m)).await.is_err() {
                    break;
                }
            }
        });
        let p = pendentes.clone();
        let ev = eventos.clone();
        tokio::spawn(async move {
            while let Some(Ok(m)) = leitura.next().await {
                let Message::Text(t) = m else { continue };
                let Ok(v) = serde_json::from_str::<Value>(&t) else {
                    continue;
                };
                if let Some(id) = v.get("id").and_then(Value::as_u64) {
                    let r = match v.get("error") {
                        Some(e) => Err(e["message"].as_str().unwrap_or("erro").to_string()),
                        None => Ok(v.get("result").cloned().unwrap_or(Value::Null)),
                    };
                    if let Some(tx) = p.lock().ok().and_then(|mut p| p.remove(&id)) {
                        let _ = tx.send(r);
                    }
                } else if let Some(metodo) = v.get("method").and_then(Value::as_str) {
                    let sessao = v
                        .get("sessionId")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    let _ = ev.send((sessao, metodo.to_string(), v["params"].clone()));
                }
            }
            // Caiu: acorda quem espera.
            if let Ok(mut p) = p.lock() {
                p.clear();
            }
        });
        Ok(Arc::new(Conexao {
            envio,
            pendentes,
            proximo: AtomicU64::new(1),
            eventos,
            tempo_limite,
        }))
    }

    /// Versão do navegador (`Browser.getVersion`).
    pub async fn versao(&self) -> Resultado<String> {
        let v = self
            .conexao
            .comando(None, "Browser.getVersion", json!({}))
            .await?;
        Ok(v["product"].as_str().unwrap_or_default().to_string())
    }

    /// Abre uma aba nova e se conecta a ela.
    pub async fn nova_aba(&self) -> Resultado<Aba> {
        self.aba_em(None).await
    }

    /// Abre uma aba nova e fecha todas as outras, para um perfil que reabre abas antigas.
    pub async fn nova_aba_unica(&self) -> Resultado<Aba> {
        let aba = self.nova_aba().await?;
        let r = self
            .conexao
            .comando(None, "Target.getTargets", json!({}))
            .await?;
        for alvo in r["targetInfos"].as_array().into_iter().flatten() {
            if alvo["type"] == "page" && alvo["targetId"] != aba.alvo.as_str() {
                let fechar = json!({"targetId": alvo["targetId"]});
                let _ = self
                    .conexao
                    .comando(None, "Target.closeTarget", fechar)
                    .await;
            }
        }
        Ok(aba)
    }

    /// Abre uma aba num contexto só dela (como uma janela anônima): cookies e armazenamento
    /// não se misturam com as outras abas e somem quando ela fecha.
    pub async fn nova_aba_isolada(&self) -> Resultado<Aba> {
        let ctx = self
            .conexao
            .comando(
                None,
                "Target.createBrowserContext",
                json!({"disposeOnDetach": true}),
            )
            .await?["browserContextId"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        self.aba_em(Some(ctx)).await
    }

    /// Os cookies do navegador (contexto padrão, que é o do perfil).
    pub async fn cookies(&self) -> Resultado<Vec<Value>> {
        let v = self
            .conexao
            .comando(None, "Storage.getCookies", json!({}))
            .await?;
        Ok(v["cookies"].as_array().cloned().unwrap_or_default())
    }

    /// Troca todos os cookies do perfil por estes, no formato do CDP.
    pub async fn trocar_cookies(&self, cookies: Vec<Value>) -> Resultado<()> {
        let c = &self.conexao;
        c.comando(None, "Storage.clearCookies", json!({})).await?;
        c.comando(None, "Storage.setCookies", json!({"cookies": cookies}))
            .await?;
        Ok(())
    }

    async fn aba_em(&self, contexto: Option<String>) -> Resultado<Aba> {
        let c = &self.conexao;
        let mut pedido = json!({"url": "about:blank"});
        if let Some(ctx) = &contexto {
            pedido["browserContextId"] = json!(ctx);
        }
        let alvo = c.comando(None, "Target.createTarget", pedido).await?["targetId"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let sessao = c
            .comando(
                None,
                "Target.attachToTarget",
                json!({"targetId": alvo, "flatten": true}),
            )
            .await?["sessionId"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let aba = Aba {
            conexao: c.clone(),
            alvo,
            sessao,
            contexto,
        };
        aba.cmd("Page.enable", json!({})).await?;
        aba.cmd("Runtime.enable", json!({})).await?;
        Ok(aba)
    }
}

/// Uma aba controlada.
pub struct Aba {
    conexao: Arc<Conexao>,
    alvo: String,
    sessao: String,
    /// Contexto próprio (aba isolada), descartado ao fechar.
    contexto: Option<String>,
}

/// O que sabemos de um elemento antes de clicar ou digitar.
#[derive(Debug, Clone, PartialEq)]
pub struct Elemento {
    pub x: f64,
    pub y: f64,
    pub descricao: String,
}

fn js_texto(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

impl Aba {
    async fn cmd(&self, metodo: &str, params: Value) -> Resultado<Value> {
        self.conexao
            .comando(Some(&self.sessao), metodo, params)
            .await
    }

    /// Vai para a URL e espera o `load` (ou o tempo-limite). Devolve a URL final.
    /// Comando CDP qualquer nesta aba (por exemplo `Fetch.enable`).
    pub async fn comando(&self, metodo: &str, params: Value) -> Resultado<Value> {
        self.cmd(metodo, params).await
    }

    /// Eventos do navegador; os desta aba vêm com o id de [`Aba::sessao`].
    pub fn eventos(&self) -> broadcast::Receiver<Evento> {
        self.conexao.eventos.subscribe()
    }

    /// Id da sessão CDP desta aba.
    pub fn sessao(&self) -> &str {
        &self.sessao
    }

    pub async fn navegar(&self, url: &str) -> Resultado<String> {
        let mut ev = self.conexao.eventos.subscribe();
        let r = self.cmd("Page.navigate", json!({"url": url})).await?;
        if let Some(e) = r.get("errorText").and_then(Value::as_str) {
            return Err(ErroCdp::Protocolo(format!("não abriu {url}: {e}")));
        }
        let sessao = self.sessao.clone();
        let esperar = async {
            loop {
                match ev.recv().await {
                    Ok((Some(s), m, _)) if s == sessao && m == "Page.loadEventFired" => break,
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => break,
                }
            }
        };
        // Página que nunca termina de carregar ainda pode ser lida.
        let _ = tokio::time::timeout(self.conexao.tempo_limite, esperar).await;
        self.url().await
    }

    /// Avalia uma expressão JavaScript e devolve o valor (promessas são aguardadas).
    pub async fn avaliar(&self, expressao: &str) -> Resultado<Value> {
        let r = self
            .cmd(
                "Runtime.evaluate",
                json!({"expression": expressao, "returnByValue": true, "awaitPromise": true}),
            )
            .await?;
        if let Some(e) = r.get("exceptionDetails") {
            let msg = e["exception"]["description"]
                .as_str()
                .or_else(|| e["text"].as_str())
                .unwrap_or("erro no JavaScript");
            return Err(ErroCdp::Protocolo(msg.to_string()));
        }
        Ok(r["result"]["value"].clone())
    }

    pub async fn url(&self) -> Resultado<String> {
        Ok(self
            .avaliar("location.href")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    pub async fn titulo(&self) -> Resultado<String> {
        Ok(self
            .avaliar("document.title")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    pub async fn html(&self) -> Resultado<String> {
        Ok(self
            .avaliar("document.documentElement ? document.documentElement.outerHTML : ''")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    /// Acha um elemento por seletor CSS ou, sem seletor, pelo texto visível (botão, link,
    /// rótulo). Rola até ele e devolve o centro.
    pub async fn localizar(
        &self,
        seletor: Option<&str>,
        texto: Option<&str>,
    ) -> Resultado<Elemento> {
        let js = format!(
            r#"(() => {{
  const sel = {sel}, txt = {txt};
  let el = null;
  if (sel) el = document.querySelector(sel);
  else if (txt) {{
    const alvo = txt.trim().toLowerCase();
    const cands = [...document.querySelectorAll('a,button,input,textarea,select,label,[role=button],[role=link],summary,[onclick]')];
    el = cands.find(e => (e.innerText || e.value || e.getAttribute('aria-label') || e.placeholder || '').trim().toLowerCase() === alvo)
      || cands.find(e => (e.innerText || e.value || e.getAttribute('aria-label') || e.placeholder || '').trim().toLowerCase().includes(alvo));
    if (el && el.tagName === 'LABEL' && el.control) el = el.control;
  }}
  if (!el) return null;
  el.scrollIntoView({{block: 'center', inline: 'center'}});
  const r = el.getBoundingClientRect();
  const d = el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + ' ' + (el.innerText || (el.type === 'password' ? '' : el.value) || el.getAttribute('aria-label') || '').trim().slice(0, 80);
  return {{x: r.left + r.width / 2, y: r.top + r.height / 2, d, w: r.width, h: r.height}};
}})()"#,
            sel = seletor.map(js_texto).unwrap_or_else(|| "null".into()),
            txt = texto.map(js_texto).unwrap_or_else(|| "null".into()),
        );
        let v = self.avaliar(&js).await?;
        if v.is_null() {
            return Err(ErroCdp::Protocolo(format!(
                "não achei o elemento ({})",
                seletor.or(texto).unwrap_or("?")
            )));
        }
        if v["w"].as_f64() == Some(0.0) && v["h"].as_f64() == Some(0.0) {
            return Err(ErroCdp::Protocolo("o elemento está invisível".into()));
        }
        Ok(Elemento {
            x: v["x"].as_f64().unwrap_or(0.0),
            y: v["y"].as_f64().unwrap_or(0.0),
            descricao: v["d"].as_str().unwrap_or_default().trim().to_string(),
        })
    }

    /// A árvore de acessibilidade inteira (`Accessibility.getFullAXTree`), para o retrato
    /// com refs de [`crate::snapshot::montar`] (F34.24).
    pub async fn arvore_acessibilidade(&self) -> Resultado<Value> {
        self.cmd("Accessibility.enable", json!({})).await?;
        self.cmd("Accessibility.getFullAXTree", json!({})).await
    }

    /// O elemento de um nó do DOM (`backendDOMNodeId` de uma ref `@eN`): rola até ele e
    /// devolve o centro da caixa.
    pub async fn localizar_no(&self, backend: i64) -> Resultado<Elemento> {
        let alvo = json!({"backendNodeId": backend});
        // Nó que já saiu da página dá erro aqui, com a mensagem do Chrome.
        let _ = self.cmd("DOM.scrollIntoViewIfNeeded", alvo.clone()).await;
        let caixa = self.cmd("DOM.getBoxModel", alvo).await.map_err(|e| {
            ErroCdp::Protocolo(format!(
                "o elemento da ref sumiu da página ({e}); peça um retrato novo"
            ))
        })?;
        let q: Vec<f64> = caixa["model"]["content"]
            .as_array()
            .map(|v| v.iter().filter_map(Value::as_f64).collect())
            .unwrap_or_default();
        if q.len() < 8 {
            return Err(ErroCdp::Protocolo(
                "o elemento não tem caixa visível".into(),
            ));
        }
        Ok(Elemento {
            x: (q[0] + q[2] + q[4] + q[6]) / 4.0,
            y: (q[1] + q[3] + q[5] + q[7]) / 4.0,
            descricao: format!("o elemento {backend}"),
        })
    }

    /// Espera a navegação que o clique ou a tecla pode ter disparado. Dorme 300 ms e, se o
    /// quadro principal começou a carregar, espera o fim do carregamento (no máximo 10 s).
    async fn esperar_navegacao(&self, mut ev: broadcast::Receiver<Evento>) {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let mut carregando = false;
        while let Ok((sessao, metodo, params)) = ev.try_recv() {
            if sessao.as_deref() != Some(self.sessao.as_str()) {
                continue;
            }
            if params.get("frameId").and_then(Value::as_str) != Some(self.alvo.as_str()) {
                continue;
            }
            match metodo.as_str() {
                "Page.frameStartedLoading" | "Page.frameStartedNavigating" => carregando = true,
                "Page.frameStoppedLoading" => carregando = false,
                _ => {}
            }
        }
        if !carregando {
            return;
        }
        let esperar = async {
            loop {
                match ev.recv().await {
                    Ok((sessao, metodo, params))
                        if sessao.as_deref() == Some(self.sessao.as_str())
                            && params.get("frameId").and_then(Value::as_str)
                                == Some(self.alvo.as_str())
                            && metodo == "Page.frameStoppedLoading" =>
                    {
                        break;
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => break,
                }
            }
        };
        let _ = tokio::time::timeout(Duration::from_secs(10), esperar).await;
    }

    /// Clique de mouse de verdade no centro do elemento.
    pub async fn clicar(&self, el: &Elemento) -> Resultado<()> {
        let ev = self.conexao.eventos.subscribe();
        for tipo in ["mouseMoved", "mousePressed", "mouseReleased"] {
            self.cmd(
                "Input.dispatchMouseEvent",
                json!({"type": tipo, "x": el.x, "y": el.y, "button": "left", "clickCount": 1}),
            )
            .await?;
        }
        self.esperar_navegacao(ev).await;
        Ok(())
    }

    /// Se o elemento é uma lista de opções (`<select>`), escolhe a que tem este texto ou este
    /// valor. `false` = não é lista. Sem clicar: o clique abre uma janela que a página não controla.
    async fn escolher_na_lista(&self, el: &Elemento, texto: &str) -> Resultado<bool> {
        let feito = self
            .avaliar(&format!(
                r#"((x, y, texto) => {{
  let e = document.elementFromPoint(x, y);
  while (e && e.shadowRoot && e.shadowRoot.elementFromPoint(x, y) && e.shadowRoot.elementFromPoint(x, y) !== e) e = e.shadowRoot.elementFromPoint(x, y);
  if (e && e.closest('label') && e.closest('label').control) e = e.closest('label').control;
  if (!e || e.tagName !== 'SELECT') return 'outro';
  if (e.disabled) return 'desligada';
  const liso = (t) => t.trim().replace(/\s+/g, ' ').toLowerCase();
  const vale = (o) => !o.disabled && !(o.parentElement.tagName === 'OPTGROUP' && o.parentElement.disabled);
  const ops = [...e.options].filter(vale);
  const o = ops.find(o => o.text === texto) || ops.find(o => o.value === texto) || ops.find(o => liso(o.text) === liso(texto));
  if (!o) return 'sem';
  e.focus();
  if (e.multiple) for (const outra of e.options) outra.selected = false;
  o.selected = true;
  e.dispatchEvent(new Event('input', {{bubbles: true}}));
  e.dispatchEvent(new Event('change', {{bubbles: true}}));
  return 'feito';
}})({x}, {y}, {texto})"#,
                x = el.x,
                y = el.y,
                texto = js_texto(texto),
            ))
            .await?;
        match feito.as_str() {
            Some("feito") => {
                // Dá tempo para a página reagir à escolha.
                tokio::time::sleep(Duration::from_millis(300)).await;
                Ok(true)
            }
            Some("sem") => Err(ErroCdp::Protocolo(
                "a lista não tem essa opção; use o texto de uma das opções dela".into(),
            )),
            Some("desligada") => Err(ErroCdp::Protocolo(
                "a lista de opções está desligada na página".into(),
            )),
            _ => Ok(false),
        }
    }

    /// Clica no elemento e digita o texto (como teclado). `limpar` apaga o que havia. Numa lista de
    /// opções, escolhe a opção com esse texto.
    pub async fn digitar(&self, el: &Elemento, texto: &str, limpar: bool) -> Resultado<()> {
        if self.escolher_na_lista(el, texto).await? {
            return Ok(());
        }
        self.clicar(el).await?;
        self.exigir_campo_em_foco().await?;
        if limpar {
            self.avaliar(
                "(() => { const e = document.activeElement; if (e && 'value' in e) { e.value = ''; e.dispatchEvent(new Event('input', {bubbles: true})); } })()",
            )
            .await?;
        }
        self.cmd("Input.insertText", json!({"text": texto})).await?;
        Ok(())
    }

    /// Erro quando o foco não aceita texto: num link, as teclas sumiriam sem ninguém saber.
    /// Confere o foco, não o alvo, porque há página que leva o foco do clique para outro campo.
    async fn exigir_campo_em_foco(&self) -> Resultado<()> {
        // Quadro (`iframe`) e shadow root fechado não deixam ver o campo de dentro: aceita.
        let aceita = self
            .avaliar(
                "(() => {
                    let e = document.activeElement;
                    while (e && e.shadowRoot && e.shadowRoot.activeElement) e = e.shadowRoot.activeElement;
                    if (document.designMode === 'on') return true;
                    if (!e || (e === document.body && !e.isContentEditable)) return false;
                    if (e.tagName === 'INPUT') {
                        const semTexto = ['checkbox', 'radio', 'button', 'submit', 'reset', 'file', 'image', 'range', 'color'];
                        return !e.readOnly && !semTexto.includes(e.type);
                    }
                    if (e.tagName === 'TEXTAREA') return !e.readOnly;
                    return e.isContentEditable || e.tagName === 'IFRAME' || e.tagName.includes('-');
                })()",
            )
            .await?;
        if aceita == Value::Bool(true) {
            return Ok(());
        }
        Err(ErroCdp::Protocolo(
            "o alvo não é um campo de texto, e nada foi digitado; escolha um campo da página"
                .into(),
        ))
    }

    /// Limpa o campo, digita e relê (F78.7): se as letras saíram embaralhadas, digita mais uma
    /// vez. Devolve o aviso para o agente, que nunca traz o valor do campo (pode ser senha).
    pub async fn digitar_conferindo(
        &self,
        el: &Elemento,
        texto: &str,
    ) -> Resultado<Option<&'static str>> {
        if self.escolher_na_lista(el, texto).await? {
            // A página pode desfazer a escolha quando reage a ela.
            let ficou = self
                .avaliar(&format!(
                    r"(texto => {{
  const e = document.activeElement;
  if (!e || e.tagName !== 'SELECT') return true;
  const liso = (t) => t.trim().replace(/\s+/g, ' ').toLowerCase();
  return [...e.selectedOptions].some(o => o.value === texto || liso(o.text) === liso(texto));
}})({})",
                    js_texto(texto)
                ))
                .await?;
            return Ok((ficou == Value::Bool(false)).then_some(
                "a página desfez a escolha na lista de opções; veja o que ela mostra agora",
            ));
        }
        self.digitar(el, texto, true).await?;
        let Some(antes) = self.conferir_campo(texto).await? else {
            return Ok(None);
        };
        if antes != Conferencia::Embaralhado {
            return Ok(conferir_digitado::aviso(antes, false));
        }
        self.digitar(el, texto, true).await?;
        let depois = self.conferir_campo(texto).await?.unwrap_or(antes);
        Ok(conferir_digitado::aviso(depois, true))
    }

    /// Digita um segredo só se, depois do clique, a página ainda é a de `host` e o foco está num
    /// campo de texto dela mesma em que `texto` cabe. Um quadro (`iframe`) de outro site por cima
    /// do campo receberia o foco: aí não digita. `false` = não digitou.
    pub async fn digitar_segredo(&self, el: &Elemento, texto: &str, host: &str) -> Resultado<bool> {
        self.clicar(el).await?;
        let pronto = self
            .avaliar(&format!(
                r#"((host, tamanho) => {{
  const e = document.activeElement;
  if (location.hostname !== host || !(e instanceof HTMLInputElement)) return false;
  if (!['text', 'tel', 'number', 'password', 'search'].includes(e.type)) return false;
  if (e.disabled || e.readOnly || (e.maxLength >= 0 && e.maxLength < tamanho)) return false;
  e.value = '';
  e.dispatchEvent(new Event('input', {{bubbles: true}}));
  return document.activeElement === e;
}})({host}, {tamanho})"#,
                host = Value::from(host),
                tamanho = texto.chars().count(),
            ))
            .await?;
        if pronto != Value::Bool(true) {
            return Ok(false);
        }
        self.cmd("Input.insertText", json!({"text": texto})).await?;
        Ok(true)
    }

    /// Compara o campo em foco com o texto pedido. `None` = o foco não está num campo com valor.
    async fn conferir_campo(&self, texto: &str) -> Resultado<Option<Conferencia>> {
        // Dá tempo para a página formatar o que recebeu.
        tokio::time::sleep(Duration::from_millis(150)).await;
        let campo = self
            .avaliar(
                "(() => { const e = document.activeElement; return e && typeof e.value === 'string' ? {valor: e.value, maximo: e.maxLength} : null; })()",
            )
            .await?;
        // `maxLength` é -1 quando o campo não tem limite.
        let maximo = campo["maximo"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok());
        Ok(campo["valor"]
            .as_str()
            .map(|lido| conferir_digitado::conferir(texto, lido, maximo)))
    }

    /// Aperta uma tecla especial (`Enter`, `Tab`, `Escape`).
    pub async fn tecla(&self, tecla: &str) -> Resultado<()> {
        let (codigo, texto) = match tecla {
            "Enter" => (13, "\r"),
            "Tab" => (9, "\t"),
            "Escape" => (27, ""),
            "Backspace" => (8, ""),
            outra => return Err(ErroCdp::Protocolo(format!("tecla não suportada: {outra}"))),
        };
        let ev = self.conexao.eventos.subscribe();
        let mut baixo = json!({"type": "keyDown", "key": tecla, "code": tecla, "windowsVirtualKeyCode": codigo});
        if !texto.is_empty() {
            baixo["text"] = json!(texto);
        }
        self.cmd("Input.dispatchKeyEvent", baixo).await?;
        self.cmd(
            "Input.dispatchKeyEvent",
            json!({"type": "keyUp", "key": tecla, "code": tecla, "windowsVirtualKeyCode": codigo}),
        )
        .await?;
        self.esperar_navegacao(ev).await;
        Ok(())
    }

    /// Captura da parte visível, em PNG (base64).
    pub async fn captura(&self) -> Resultado<String> {
        let r = self
            .cmd("Page.captureScreenshot", json!({"format": "png"}))
            .await?;
        r["data"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ErroCdp::Protocolo("captura vazia".into()))
    }

    /// Põe cookies nesta aba (no contexto dela). Cada um no formato do CDP
    /// (`name`, `value`, `domain` ou `url`, `path`...).
    pub async fn definir_cookies(&self, cookies: Vec<Value>) -> Resultado<()> {
        if cookies.is_empty() {
            return Ok(());
        }
        self.cmd("Network.setCookies", json!({"cookies": cookies}))
            .await?;
        Ok(())
    }

    /// Rola até o fim da página; devolve a altura antes e depois.
    pub async fn rolar_ate_o_fim(&self) -> Resultado<(f64, f64)> {
        let v = self
            .avaliar(
                "(() => { const a = document.documentElement.scrollHeight; window.scrollTo(0, a); return [a, document.documentElement.scrollHeight]; })()",
            )
            .await?;
        Ok((v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0)))
    }

    /// Altura atual da página.
    pub async fn altura(&self) -> Resultado<f64> {
        Ok(self
            .avaliar("document.documentElement.scrollHeight")
            .await?
            .as_f64()
            .unwrap_or(0.0))
    }

    /// Existe um elemento com o seletor?
    pub async fn existe(&self, seletor: &str) -> Resultado<bool> {
        Ok(self
            .avaliar(&format!("!!document.querySelector({})", js_texto(seletor)))
            .await?
            .as_bool()
            .unwrap_or(false))
    }

    pub async fn fechar(&self) -> Resultado<()> {
        self.conexao
            .comando(None, "Target.closeTarget", json!({"targetId": self.alvo}))
            .await?;
        if let Some(ctx) = &self.contexto {
            let _ = self
                .conexao
                .comando(
                    None,
                    "Target.disposeBrowserContext",
                    json!({"browserContextId": ctx}),
                )
                .await;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_para_js_escapa() {
        assert_eq!(js_texto("a\"b"), r#""a\"b""#);
        assert_eq!(js_texto("</script>"), r#""</script>""#);
    }

    #[test]
    fn candidatos_respeitam_variavel() {
        // Só confere que a lista não está vazia nesta plataforma.
        assert!(!candidatos().is_empty());
    }
}
