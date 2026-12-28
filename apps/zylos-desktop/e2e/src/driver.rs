//! WebDriver pelo `tauri-driver`: abre o app de verdade e mexe na página do cockpit.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};

pub const PORTA: u16 = 4444;

/// Porta de depuração da WebView2 no modo de anexar (Windows).
pub const PORTA_DEPURACAO: u16 = 9333;

/// O driver rodando (e, no Windows, o próprio app); tudo cai junto com este valor.
pub struct Driver {
    filhos: Vec<Child>,
    /// No Windows o E2E abre o app e o `msedgedriver` só se anexa à WebView dele.
    anexado: bool,
}

impl Drop for Driver {
    fn drop(&mut self) {
        for f in &mut self.filhos {
            let _ = f.kill();
            let _ = f.wait();
        }
    }
}

fn esperar_porta(porta: u16, tempo: Duration) -> bool {
    let fim = Instant::now() + tempo;
    while Instant::now() < fim {
        if std::net::TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

impl Driver {
    /// Sobe o `tauri-driver` com o ambiente que o app vai herdar.
    pub fn subir(nativo: Option<&Path>, ambiente: &[(String, String)]) -> Result<Self> {
        let mut cmd = Command::new("tauri-driver");
        cmd.arg("--port").arg(PORTA.to_string());
        if let Some(n) = nativo {
            cmd.arg("--native-driver").arg(n);
        }
        cmd.envs(ambiente.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null());
        let filho = cmd
            .spawn()
            .context("não deu para rodar o tauri-driver (cargo install tauri-driver --locked)")?;
        let d = Self {
            filhos: vec![filho],
            anexado: false,
        };
        if !esperar_porta(PORTA, Duration::from_secs(20)) {
            bail!("o tauri-driver não abriu a porta {PORTA}");
        }
        Ok(d)
    }

    /// Windows: abre o app com a porta de depuração da WebView2 e sobe o `msedgedriver`
    /// para se anexar a ela. O modo em que o `msedgedriver` abre o app esperava o arquivo
    /// `DevToolsActivePort` e não o achava no runner; anexar é o caminho que a Microsoft
    /// indica para apps que não abrem a WebView logo de cara.
    pub fn anexar(nativo: &Path, ambiente: &[(String, String)], app: &Path) -> Result<Self> {
        let app_filho = Command::new(app)
            .envs(ambiente.iter().map(|(k, v)| (k, v)))
            .env("ZYLOS_DESKTOP_PORTA_DEPURACAO", PORTA_DEPURACAO.to_string())
            .env("RUST_BACKTRACE", "1")
            .stdin(Stdio::null())
            .spawn()
            .with_context(|| format!("abrir {}", app.display()))?;
        let mut d = Self {
            filhos: vec![app_filho],
            anexado: true,
        };
        let driver = Command::new(nativo)
            .arg(format!("--port={PORTA}"))
            .stdin(Stdio::null())
            .spawn()
            .with_context(|| format!("rodar {}", nativo.display()))?;
        d.filhos.push(driver);
        if !esperar_porta(PORTA, Duration::from_secs(20)) {
            bail!("o msedgedriver não abriu a porta {PORTA}");
        }
        let fim = Instant::now() + Duration::from_secs(60);
        loop {
            if std::net::TcpStream::connect(("127.0.0.1", PORTA_DEPURACAO)).is_ok() {
                return Ok(d);
            }
            // O app é o primeiro filho: se ele saiu, não adianta esperar a porta.
            if let Ok(Some(st)) = d.filhos[0].try_wait() {
                bail!(
                    "o app saiu ({st}, código {:?}) antes de a WebView2 abrir a porta {PORTA_DEPURACAO}",
                    st.code().map(|c| format!("{:#x}", c as u32))
                );
            }
            if Instant::now() >= fim {
                bail!("a WebView2 do app não abriu a porta de depuração {PORTA_DEPURACAO} em 60 s");
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// Abre a sessão do jeito que este driver pede.
    pub async fn sessao(&self, app: &Path) -> Result<Client> {
        if self.anexado {
            sessao_com(json!({"capabilities": {"alwaysMatch": {
                "browserName": "webview2",
                "ms:edgeOptions": { "debuggerAddress": format!("localhost:{PORTA_DEPURACAO}") },
            }}}))
            .await
        } else {
            sessao(app).await
        }
    }
}

/// Chave do elemento nas respostas do protocolo W3C.
const CHAVE_ELEMENTO: &str = "element-6066-11e4-a52e-4f735466cecf";

/// Uma sessão WebDriver (o protocolo W3C é JSON por HTTP; só o que o E2E usa).
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    sessao: String,
}

/// Um elemento da página.
pub struct Element {
    c: Client,
    id: String,
}

/// Erro do WebDriver no corpo (`{"value": {"error": ..., "message": ...}}`).
fn erro_do_corpo(v: &Value) -> Option<String> {
    let e = v["value"]["error"].as_str()?;
    Some(format!(
        "{e}: {}",
        v["value"]["message"].as_str().unwrap_or("")
    ))
}

async fn pedir(
    http: &reqwest::Client,
    metodo: reqwest::Method,
    url: &str,
    corpo: Option<Value>,
) -> Result<Value> {
    let mut r = http.request(metodo, url);
    if let Some(c) = corpo {
        r = r.json(&c);
    }
    let v: Value = r
        .send()
        .await
        .with_context(|| format!("WebDriver {url}"))?
        .json()
        .await
        .with_context(|| format!("resposta do WebDriver {url}"))?;
    if let Some(e) = erro_do_corpo(&v) {
        bail!("{e}");
    }
    Ok(v["value"].clone())
}

impl Client {
    fn url(&self, caminho: &str) -> String {
        format!("http://127.0.0.1:{PORTA}/session/{}{caminho}", self.sessao)
    }

    async fn post(&self, caminho: &str, corpo: Value) -> Result<Value> {
        pedir(
            &self.http,
            reqwest::Method::POST,
            &self.url(caminho),
            Some(corpo),
        )
        .await
    }

    async fn get(&self, caminho: &str) -> Result<Value> {
        pedir(&self.http, reqwest::Method::GET, &self.url(caminho), None).await
    }

    async fn achar(&self, using: &str, valor: &str) -> Result<Element> {
        let v = self
            .post("/element", json!({"using": using, "value": valor}))
            .await?;
        let id = v[CHAVE_ELEMENTO]
            .as_str()
            .context("resposta sem o elemento")?
            .to_string();
        Ok(Element {
            c: self.clone(),
            id,
        })
    }

    /// Primeiro elemento com o seletor CSS.
    pub async fn find(&self, css: &str) -> Result<Element> {
        self.achar("css selector", css).await
    }

    /// Roda JavaScript na página (`arguments[i]` são os `args`).
    pub async fn execute(&self, script: &str, args: Vec<Value>) -> Result<Value> {
        self.post("/execute/sync", json!({"script": script, "args": args}))
            .await
    }

    pub async fn screenshot(&self) -> Result<Vec<u8>> {
        use base64::Engine;
        let v = self.get("/screenshot").await?;
        Ok(base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap_or(""))?)
    }

    pub async fn source(&self) -> Result<String> {
        Ok(self
            .get("/source")
            .await?
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    pub async fn close(&self) -> Result<()> {
        let url = format!("http://127.0.0.1:{PORTA}/session/{}", self.sessao);
        pedir(&self.http, reqwest::Method::DELETE, &url, None)
            .await
            .map(|_| ())
    }
}

impl Element {
    pub async fn click(&self) -> Result<()> {
        self.c
            .post(&format!("/element/{}/click", self.id), json!({}))
            .await
            .map(|_| ())
    }

    pub async fn text(&self) -> Result<String> {
        Ok(self
            .c
            .get(&format!("/element/{}/text", self.id))
            .await?
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    pub async fn send_keys(&self, texto: &str) -> Result<()> {
        self.c
            .post(
                &format!("/element/{}/value", self.id),
                json!({"text": texto}),
            )
            .await
            .map(|_| ())
    }
}

/// Abre o app numa sessão nova (pelo `tauri-driver`).
pub async fn sessao(app: &Path) -> Result<Client> {
    sessao_com(json!({"capabilities": {"alwaysMatch": {
        "browserName": "wry",
        "tauri:options": { "application": app.to_string_lossy() },
    }}}))
    .await
}

async fn sessao_com(caps: Value) -> Result<Client> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()?;
    let url = format!("http://127.0.0.1:{PORTA}/session");
    let v = pedir(&http, reqwest::Method::POST, &url, Some(caps))
        .await
        .context("sessão WebDriver com o app")?;
    let sessao = v["sessionId"]
        .as_str()
        .context("o WebDriver não devolveu a sessão")?
        .to_string();
    Ok(Client { http, sessao })
}

/// Repete até achar ou acabar o tempo.
async fn esperar_por(c: &Client, using: &str, valor: &str, tempo: Duration) -> Result<Element> {
    let fim = Instant::now() + tempo;
    loop {
        match c.achar(using, valor).await {
            Ok(e) => return Ok(e),
            Err(e) if Instant::now() >= fim => return Err(e),
            Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
}

/// Espera um elemento aparecer.
pub async fn esperar(c: &Client, css: &str, tempo: Duration) -> Result<Element> {
    esperar_por(c, "css selector", css, tempo)
        .await
        .map_err(|e| anyhow!("não apareceu `{css}` em {tempo:?}: {e}"))
}

/// Algum elemento com o seletor existe agora?
pub async fn existe(c: &Client, css: &str) -> bool {
    c.find(css).await.is_ok()
}

/// Botão pelo texto.
pub async fn botao(c: &Client, texto: &str, tempo: Duration) -> Result<Element> {
    let xpath = format!("//button[normalize-space()='{texto}']");
    esperar_por(c, "xpath", &xpath, tempo)
        .await
        .map_err(|e| anyhow!("não apareceu o botão \"{texto}\" em {tempo:?}: {e}"))
}

/// Espera o texto aparecer dentro do elemento.
pub async fn esperar_texto(c: &Client, css: &str, contem: &str, tempo: Duration) -> Result<String> {
    let fim = Instant::now() + tempo;
    let mut ultimo = String::new();
    while Instant::now() < fim {
        if let Ok(e) = c.find(css).await {
            if let Ok(t) = e.text().await {
                if t.contains(contem) {
                    return Ok(t);
                }
                ultimo = t;
            }
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    bail!("`{css}` não mostrou \"{contem}\" em {tempo:?}; último texto: {ultimo:?}")
}

/// Roda JavaScript na página.
pub async fn js(c: &Client, script: &str) -> Result<Value> {
    c.execute(script, vec![])
        .await
        .map_err(|e| anyhow!("script falhou: {e}"))
}

/// Chama um comando do app pelo `invoke` do Tauri, sem esperar a resposta.
pub async fn invocar(c: &Client, comando: &str) -> Result<()> {
    js(
        c,
        &format!("window.__TAURI__.core.invoke('{comando}').catch(() => {{}}); return true;"),
    )
    .await
    .map(|_| ())
}

/// Escreve a mensagem no chat e manda. O campo é trocado por script com o evento `input`
/// (o `clear` do WebDriver não avisa o Leptos e o texto antigo ficava).
pub async fn perguntar(c: &Client, texto: &str) -> Result<()> {
    esperar(c, ".chat-textarea", Duration::from_secs(30)).await?;
    c.execute(
        "const t = document.querySelector('.chat-textarea'); t.focus(); t.value = arguments[0]; \
         t.dispatchEvent(new Event('input', {bubbles: true})); return true;",
        vec![json!(texto)],
    )
    .await
    .map_err(|e| anyhow!("escrever no chat: {e}"))?;
    // Desligado enquanto os bots e a conversa guardada carregam: clicar antes não manda nada.
    let enviar = esperar(c, ".chat-send-btn:not([disabled])", Duration::from_secs(30)).await?;
    if let Err(e) = enviar.click().await {
        // Um aviso (toast) amarelo pode estar por cima do botão — no CI o Sentinela
        // acusa latência alta. Diz qual era e clica pela página, como uma pessoa
        // clicaria depois de fechar o aviso.
        let avisos = c
            .execute(
                "return [...document.querySelectorAll('.toast-item')].map(t => t.innerText.trim()).join(' | ');",
                vec![],
            )
            .await
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        eprintln!("[aviso] botão de enviar coberto ({e}); avisos na tela: {avisos:?}; clicando pela página");
        c.execute(
            "document.querySelector('.chat-send-btn').click(); return true;",
            vec![],
        )
        .await
        .map_err(|e2| {
            anyhow!("botão de enviar: {e} / pela página: {e2} (avisos na tela: {avisos:?})")
        })?;
    }
    Ok(())
}

/// Encerra a sessão sem reclamar se o app já fechou.
pub async fn largar(c: Client) {
    let _ = tokio::time::timeout(Duration::from_secs(15), c.close()).await;
}

/// O `msedgedriver` do Windows: o do argumento, o do `EDGEWEBDRIVER` do runner ou o do PATH.
pub fn driver_nativo(arg: Option<PathBuf>) -> Option<PathBuf> {
    arg.or_else(|| {
        let d = PathBuf::from(std::env::var_os("EDGEWEBDRIVER")?);
        let exe = d.join("msedgedriver.exe");
        Some(if exe.exists() { exe } else { d })
    })
}
