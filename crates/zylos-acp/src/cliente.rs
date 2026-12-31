//! O zylos como cliente ACP (27.16, 27.25): abre um agente externo como processo filho,
//! conversa com ele e atende o que ele pede.
//!
//! O [`Anfitriao`] responde aos pedidos do agente: permissão (`session/request_permission`),
//! arquivos (`fs/*`) e terminal (`terminal/*`), e recebe cada `session/update`.
//! [`AnfitriaoPasta`] é o anfitrião pronto: arquivos presos a uma pasta, terminal só quando
//! ligado, e a permissão decidida por um [`Decisor`] (no zylos, as permissões aprovadas da
//! delegação ou a aprovação do F15).

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, watch, Mutex as MutexTokio};

use zylos_processos::arvore::{self, Arvore};

use crate::fichas::FichaAgente;
use crate::rpc::{Conexao, ErroRpc, Tratador};
use crate::{MotivoFim, VERSAO_PROTOCOLO};

/// Quem atende os pedidos do agente externo.
#[async_trait]
pub trait Anfitriao: Send + Sync + 'static {
    /// `clientCapabilities` do `initialize`.
    fn capacidades(&self) -> Value;
    /// Cada `session/update` que chega.
    fn atualizacao(&self, sessao: &str, update: &Value);
    /// Escolhe uma das `options` (`optionId`), ou `None` para "cancelado".
    async fn permissao(&self, sessao: &str, tool_call: &Value, opcoes: &[Value]) -> Option<String>;
    async fn ler_arquivo(&self, _p: &Value) -> Result<Value, ErroRpc> {
        Err(ErroRpc::metodo_desconhecido("fs/read_text_file"))
    }
    async fn escrever_arquivo(&self, _p: &Value) -> Result<Value, ErroRpc> {
        Err(ErroRpc::metodo_desconhecido("fs/write_text_file"))
    }
    /// `terminal/create|output|wait_for_exit|kill|release`.
    async fn terminal(&self, metodo: &str, _p: &Value) -> Result<Value, ErroRpc> {
        Err(ErroRpc::metodo_desconhecido(metodo))
    }
}

struct Ponte {
    anfitriao: Arc<dyn Anfitriao>,
    /// Serializa só as permissões: um pedido por vez, em ordem de chegada.
    /// Os outros métodos não passam por ela.
    trava_permissao: MutexTokio<()>,
}

#[async_trait]
impl Tratador for Ponte {
    async fn pedido(&self, _c: &Conexao, metodo: &str, p: Value) -> Result<Value, ErroRpc> {
        match metodo {
            "session/request_permission" => {
                let opcoes = p["options"].as_array().cloned().unwrap_or_default();
                let sessao = p["sessionId"].as_str().unwrap_or("");
                // A trava é justa: quem chegou primeiro decide primeiro. Se a sessão
                // for cancelada, a espera é abandonada e o pedido cai no "cancelled".
                let _trava = self.trava_permissao.lock().await;
                let escolha = self
                    .anfitriao
                    .permissao(sessao, &p["toolCall"], &opcoes)
                    .await;
                Ok(match escolha {
                    Some(id) if opcoes.iter().any(|o| o["optionId"] == id.as_str()) => {
                        json!({"outcome": {"outcome": "selected", "optionId": id}})
                    }
                    _ => json!({"outcome": {"outcome": "cancelled"}}),
                })
            }
            "fs/read_text_file" => self.anfitriao.ler_arquivo(&p).await,
            "fs/write_text_file" => self.anfitriao.escrever_arquivo(&p).await,
            m if m.starts_with("terminal/") => self.anfitriao.terminal(m, &p).await,
            _ => Err(ErroRpc::metodo_desconhecido(metodo)),
        }
    }

    async fn notificacao(&self, _c: &Conexao, metodo: &str, p: Value) {
        if metodo == "session/update" {
            self.anfitriao
                .atualizacao(p["sessionId"].as_str().unwrap_or(""), &p["update"]);
        }
    }
}

/// Uma conexão com um agente ACP já inicializada.
pub struct ClienteAcp {
    conexao: Conexao,
    /// O resultado do `initialize` (capacidades, `authMethods`, `agentInfo`).
    pub info: Value,
    filho: Option<Processo>,
}

/// Um processo e tudo o que ele abriu: soltar ou matar leva os netos junto (defeito 97: o `npx`
/// morria e o agente que ele abriu continuava vivo).
struct Processo {
    filho: Child,
    arvore: Option<Arvore>,
}

impl Processo {
    fn abrir(c: &mut Command) -> std::io::Result<Processo> {
        arvore::preparar(c);
        let filho = c.kill_on_drop(true).spawn()?;
        let arvore = Arvore::prender(&filho)
            .inspect_err(|e| tracing::warn!("não deu para prender os filhos do processo: {e}"))
            .ok();
        Ok(Processo { filho, arvore })
    }

    async fn matar(&mut self) {
        if let Some(a) = &self.arvore {
            a.matar();
        }
        let _ = self.filho.kill().await;
    }
}

impl ClienteAcp {
    /// Conecta num par leitor/escritor e faz o `initialize`.
    pub async fn conectar<L, E>(
        leitor: L,
        escritor: E,
        anfitriao: Arc<dyn Anfitriao>,
    ) -> Result<Self, ErroRpc>
    where
        L: AsyncRead + Unpin + Send + 'static,
        E: AsyncWrite + Unpin + Send + 'static,
    {
        let capacidades = anfitriao.capacidades();
        let (conexao, _leitura) = Conexao::iniciar(
            leitor,
            escritor,
            Arc::new(Ponte {
                anfitriao,
                trava_permissao: MutexTokio::new(()),
            }),
        );
        let info = conexao
            .pedir(
                "initialize",
                json!({
                    "protocolVersion": VERSAO_PROTOCOLO,
                    "clientCapabilities": capacidades,
                    "clientInfo": {"name": "zylos", "title": "zylos", "version": env!("CARGO_PKG_VERSION")},
                }),
            )
            .await?;
        if info["protocolVersion"].as_u64() != Some(VERSAO_PROTOCOLO) {
            return Err(ErroRpc::interno(format!(
                "o agente fala o ACP versão {}, o zylos fala a {VERSAO_PROTOCOLO}",
                info["protocolVersion"]
            )));
        }
        Ok(ClienteAcp {
            conexao,
            info,
            filho: None,
        })
    }

    /// Abre o agente da ficha como processo filho (stdin/stdout são o protocolo; o stderr
    /// vai para o log).
    pub async fn abrir(
        ficha: &FichaAgente,
        pasta: &Path,
        anfitriao: Arc<dyn Anfitriao>,
    ) -> Result<Self, ErroRpc> {
        let mut c = Command::new(&ficha.comando);
        crate::limpar_ambiente(&mut c, &ficha.herdar_env);
        zylos_processos::ninhada::marcar(&mut c);
        c.args(&ficha.args)
            .envs(&ficha.env)
            .current_dir(ficha.pasta.as_deref().unwrap_or(pasta))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut processo = Processo::abrir(&mut c).map_err(|e| {
            ErroRpc::interno(format!("não deu para abrir o agente {}: {e}", ficha.nome))
        })?;
        let filho = &mut processo.filho;
        let entrada = filho
            .stdin
            .take()
            .ok_or_else(|| ErroRpc::interno("sem stdin"))?;
        let saida = filho
            .stdout
            .take()
            .ok_or_else(|| ErroRpc::interno("sem stdout"))?;
        if let Some(mut erro) = filho.stderr.take() {
            let nome = ficha.nome.clone();
            tokio::spawn(async move {
                let mut b = vec![0u8; 4096];
                while let Ok(n) = erro.read(&mut b).await {
                    if n == 0 {
                        break;
                    }
                    tracing::debug!(agente = %nome, "{}", String::from_utf8_lossy(&b[..n]).trim_end());
                }
            });
        }
        let mut c = Self::conectar(saida, entrada, anfitriao).await?;
        c.filho = Some(processo);
        Ok(c)
    }

    pub fn conexao(&self) -> &Conexao {
        &self.conexao
    }

    pub fn carrega_sessoes(&self) -> bool {
        self.info["agentCapabilities"]["loadSession"]
            .as_bool()
            .unwrap_or(false)
    }

    pub async fn autenticar(&self, metodo: &str) -> Result<(), ErroRpc> {
        self.conexao
            .pedir("authenticate", json!({"methodId": metodo}))
            .await
            .map(|_| ())
    }

    /// `session/new`. Devolve o id e o resultado inteiro (modos, se houver).
    pub async fn nova_sessao(
        &self,
        cwd: &Path,
        mcp: Vec<Value>,
    ) -> Result<(String, Value), ErroRpc> {
        let v = self
            .conexao
            .pedir(
                "session/new",
                json!({"cwd": cwd.to_string_lossy(), "mcpServers": mcp}),
            )
            .await?;
        let id = v["sessionId"]
            .as_str()
            .ok_or_else(|| ErroRpc::interno("session/new sem sessionId"))?
            .to_string();
        Ok((id, v))
    }

    pub async fn carregar_sessao(
        &self,
        id: &str,
        cwd: &Path,
        mcp: Vec<Value>,
    ) -> Result<Value, ErroRpc> {
        self.conexao
            .pedir(
                "session/load",
                json!({"sessionId": id, "cwd": cwd.to_string_lossy(), "mcpServers": mcp}),
            )
            .await
    }

    /// Um turno. As atualizações chegam pelo anfitrião enquanto ele roda.
    pub async fn prompt(&self, sessao: &str, blocos: Vec<Value>) -> Result<MotivoFim, ErroRpc> {
        let v = self
            .conexao
            .pedir(
                "session/prompt",
                json!({"sessionId": sessao, "prompt": blocos}),
            )
            .await?;
        let m = v["stopReason"].as_str().unwrap_or("");
        MotivoFim::de_texto(m)
            .ok_or_else(|| ErroRpc::interno(format!("stopReason {m:?} desconhecido")))
    }

    pub fn cancelar(&self, sessao: &str) {
        let _ = self
            .conexao
            .notificar("session/cancel", json!({"sessionId": sessao}));
    }

    pub async fn trocar_modo(&self, sessao: &str, modo: &str) -> Result<(), ErroRpc> {
        self.conexao
            .pedir(
                "session/set_mode",
                json!({"sessionId": sessao, "modeId": modo}),
            )
            .await
            .map(|_| ())
    }

    /// Fecha o agente (mata o processo e o que ele abriu, se for filho).
    pub async fn fechar(mut self) {
        if let Some(mut p) = self.filho.take() {
            p.matar().await;
        }
    }
}

/// Escolhe uma opção pelo tipo (`allow_once`, `allow_always`, `reject_once`,
/// `reject_always`), na ordem de preferência dada.
pub fn opcao_por_tipo(opcoes: &[Value], tipos: &[&str]) -> Option<String> {
    tipos.iter().find_map(|t| {
        opcoes
            .iter()
            .find(|o| o["kind"] == *t)
            .and_then(|o| o["optionId"].as_str().map(str::to_string))
    })
}

/// Decide os pedidos de permissão do agente externo.
#[async_trait]
pub trait Decisor: Send + Sync + 'static {
    /// `true` = permitir. `None` = cancelar o pedido.
    async fn decidir(&self, sessao: &str, tool_call: &Value) -> Option<bool>;
}

/// Uma atualização recebida, para quem acompanha (o rastro do zylos).
#[derive(Debug, Clone, PartialEq)]
pub enum Recebido {
    Atualizacao {
        sessao: String,
        update: Value,
    },
    Permissao {
        tool_call: Value,
        permitida: Option<bool>,
    },
    Arquivo {
        caminho: String,
        escrita: bool,
    },
    Comando {
        comando: String,
    },
}

struct Terminal {
    saida: Arc<Mutex<(String, bool)>>,
    fim: watch::Receiver<Option<(Option<i64>, Option<String>)>>,
    matar: Option<tokio::sync::oneshot::Sender<()>>,
}

/// Anfitrião preso a uma pasta.
pub struct AnfitriaoPasta {
    raiz: PathBuf,
    terminal_ligado: bool,
    escrita: bool,
    decisor: Arc<dyn Decisor>,
    eventos: mpsc::UnboundedSender<Recebido>,
    terminais: Mutex<HashMap<String, Terminal>>,
    contador: AtomicU64,
}

impl AnfitriaoPasta {
    /// `raiz` precisa existir. `escrita` libera `fs/write_text_file`; `terminal` libera
    /// `terminal/*`.
    pub fn novo(
        raiz: &Path,
        escrita: bool,
        terminal: bool,
        decisor: Arc<dyn Decisor>,
        eventos: mpsc::UnboundedSender<Recebido>,
    ) -> Result<Self, String> {
        let raiz = raiz
            .canonicalize()
            .map_err(|e| format!("pasta {}: {e}", raiz.display()))?;
        Ok(AnfitriaoPasta {
            raiz,
            terminal_ligado: terminal,
            escrita,
            decisor,
            eventos,
            terminais: Mutex::new(HashMap::new()),
            contador: AtomicU64::new(0),
        })
    }

    /// O caminho pedido, se estiver dentro da pasta (sem `..`, sem fuga por link).
    pub fn dentro(&self, caminho: &str) -> Result<PathBuf, ErroRpc> {
        dentro_de(&self.raiz, caminho)
    }

    fn terminal_id(&self, p: &Value) -> Result<String, ErroRpc> {
        p["terminalId"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ErroRpc::parametros("terminalId faltando"))
    }
}

/// `caminho` resolvido, se estiver dentro de `raiz` (já canônica): sem `..`, sem fuga por
/// link, nem por link quebrado.
pub fn dentro_de(raiz: &Path, caminho: &str) -> Result<PathBuf, ErroRpc> {
    let p = Path::new(caminho);
    let fora = || ErroRpc::parametros(format!("{caminho} está fora da pasta permitida"));
    if !p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(fora());
    }
    let mut existente = p;
    loop {
        match std::fs::symlink_metadata(existente) {
            // Link quebrado: escrever nele criaria o alvo, que pode estar fora.
            Ok(_) if !existente.exists() => return Err(fora()),
            Ok(_) => break,
            Err(_) => existente = existente.parent().ok_or_else(fora)?,
        }
    }
    let canon = existente.canonicalize().map_err(|_| fora())?;
    if !canon.starts_with(raiz) {
        return Err(fora());
    }
    // `join("")` poria uma barra no fim ("arquivo/"), que o sistema lê como pasta.
    match p.strip_prefix(existente) {
        Ok(resto) if !resto.as_os_str().is_empty() => Ok(canon.join(resto)),
        _ => Ok(canon),
    }
}

fn cortar_inicio(s: &mut String, limite: usize) -> bool {
    if s.len() <= limite {
        return false;
    }
    let mut corte = s.len() - limite;
    while !s.is_char_boundary(corte) {
        corte += 1;
    }
    s.drain(..corte);
    true
}

#[async_trait]
impl Anfitriao for AnfitriaoPasta {
    fn capacidades(&self) -> Value {
        json!({
            "fs": {"readTextFile": true, "writeTextFile": self.escrita},
            "terminal": self.terminal_ligado,
        })
    }

    fn atualizacao(&self, sessao: &str, update: &Value) {
        let _ = self.eventos.send(Recebido::Atualizacao {
            sessao: sessao.into(),
            update: update.clone(),
        });
    }

    async fn permissao(&self, sessao: &str, tool_call: &Value, opcoes: &[Value]) -> Option<String> {
        let d = self.decisor.decidir(sessao, tool_call).await;
        let _ = self.eventos.send(Recebido::Permissao {
            tool_call: tool_call.clone(),
            permitida: d,
        });
        match d? {
            true => opcao_por_tipo(opcoes, &["allow_once", "allow_always"]),
            false => opcao_por_tipo(opcoes, &["reject_once", "reject_always"]),
        }
    }

    async fn ler_arquivo(&self, p: &Value) -> Result<Value, ErroRpc> {
        let caminho = p["path"]
            .as_str()
            .ok_or_else(|| ErroRpc::parametros("path faltando"))?;
        let real = self.dentro(caminho)?;
        let texto = tokio::fs::read_to_string(&real)
            .await
            .map_err(|e| ErroRpc::interno(format!("{caminho}: {e}")))?;
        let _ = self.eventos.send(Recebido::Arquivo {
            caminho: caminho.into(),
            escrita: false,
        });
        // `line` começa em 1; `limit` é em linhas.
        let inicio = p["line"].as_u64().unwrap_or(1).max(1) as usize - 1;
        let conteudo = match p["limit"].as_u64() {
            None if inicio == 0 => texto,
            lim => texto
                .split_inclusive('\n')
                .skip(inicio)
                .take(lim.map(|l| l as usize).unwrap_or(usize::MAX))
                .collect(),
        };
        Ok(json!({"content": conteudo}))
    }

    async fn escrever_arquivo(&self, p: &Value) -> Result<Value, ErroRpc> {
        if !self.escrita {
            return Err(ErroRpc::novo(-32000, "esta sessão é só leitura"));
        }
        let caminho = p["path"]
            .as_str()
            .ok_or_else(|| ErroRpc::parametros("path faltando"))?;
        let conteudo = p["content"]
            .as_str()
            .ok_or_else(|| ErroRpc::parametros("content faltando"))?;
        let real = self.dentro(caminho)?;
        if let Some(pai) = real.parent() {
            tokio::fs::create_dir_all(pai)
                .await
                .map_err(|e| ErroRpc::interno(e.to_string()))?;
        }
        tokio::fs::write(&real, conteudo)
            .await
            .map_err(|e| ErroRpc::interno(format!("{caminho}: {e}")))?;
        let _ = self.eventos.send(Recebido::Arquivo {
            caminho: caminho.into(),
            escrita: true,
        });
        Ok(Value::Null)
    }

    async fn terminal(&self, metodo: &str, p: &Value) -> Result<Value, ErroRpc> {
        if !self.terminal_ligado {
            return Err(ErroRpc::novo(
                -32000,
                "comandos não permitidos nesta sessão",
            ));
        }
        match metodo {
            "terminal/create" => {
                let comando = p["command"]
                    .as_str()
                    .ok_or_else(|| ErroRpc::parametros("command faltando"))?;
                let args: Vec<String> = p["args"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                let cwd = match p["cwd"].as_str() {
                    Some(c) => self.dentro(c)?,
                    None => self.raiz.clone(),
                };
                let limite = p["outputByteLimit"].as_u64().unwrap_or(1 << 20) as usize;
                let mut c = Command::new(comando);
                crate::limpar_ambiente(&mut c, &[]);
                c.args(&args)
                    .current_dir(&cwd)
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped());
                for e in p["env"].as_array().into_iter().flatten() {
                    if let (Some(n), Some(v)) = (e["name"].as_str(), e["value"].as_str()) {
                        c.env(n, v);
                    }
                }
                let mut processo = Processo::abrir(&mut c)
                    .map_err(|e| ErroRpc::interno(format!("{comando}: {e}")))?;
                let _ = self.eventos.send(Recebido::Comando {
                    comando: std::iter::once(comando.to_string())
                        .chain(args)
                        .collect::<Vec<_>>()
                        .join(" "),
                });
                let saida = Arc::new(Mutex::new((String::new(), false)));
                let (tx_fim, rx_fim) = watch::channel(None);
                let (tx_matar, rx_matar) = tokio::sync::oneshot::channel::<()>();
                let mut leitores = Vec::new();
                for fluxo in [
                    processo
                        .filho
                        .stdout
                        .take()
                        .map(|s| Box::new(s) as Box<dyn AsyncRead + Unpin + Send>),
                    processo
                        .filho
                        .stderr
                        .take()
                        .map(|s| Box::new(s) as Box<dyn AsyncRead + Unpin + Send>),
                ]
                .into_iter()
                .flatten()
                {
                    let s = saida.clone();
                    leitores.push(tokio::spawn(async move {
                        let mut fluxo = fluxo;
                        let mut b = vec![0u8; 8192];
                        // Um "ç" cortado entre duas leituras não vira "�" (F59.5).
                        let mut utf8 = crate::terminal::DecodificadorUtf8::default();
                        while let Ok(n) = fluxo.read(&mut b).await {
                            if n == 0 {
                                break;
                            }
                            if let Ok(mut g) = s.lock() {
                                g.0.push_str(&utf8.decodificar(&b[..n]));
                                if cortar_inicio(&mut g.0, limite) {
                                    g.1 = true;
                                }
                            }
                        }
                        // Caractere cortado no fim do fluxo: vira "�" em vez de sumir.
                        if let Ok(mut g) = s.lock() {
                            g.0.push_str(&utf8.terminar());
                        }
                    }));
                }
                tokio::spawn(async move {
                    let status = tokio::select! {
                        s = processo.filho.wait() => s.ok(),
                        _ = rx_matar => {
                            processo.matar().await;
                            processo.filho.wait().await.ok()
                        }
                    };
                    // Um neto que ficou segura a saída aberta e o fim nunca chegaria.
                    tokio::time::sleep(arvore::FECHO_ORFAOS).await;
                    drop(processo);
                    for l in leitores {
                        let _ = l.await;
                    }
                    let codigo = status.and_then(|s| s.code()).map(i64::from);
                    let sinal = match (status, codigo) {
                        (Some(_), None) => Some("SIGKILL".to_string()),
                        _ => None,
                    };
                    let _ = tx_fim.send(Some((codigo, sinal)));
                });
                let id = format!("t{}", self.contador.fetch_add(1, Ordering::Relaxed));
                if let Ok(mut t) = self.terminais.lock() {
                    t.insert(
                        id.clone(),
                        Terminal {
                            saida,
                            fim: rx_fim,
                            matar: Some(tx_matar),
                        },
                    );
                }
                Ok(json!({"terminalId": id}))
            }
            "terminal/output" => {
                let id = self.terminal_id(p)?;
                let t = self
                    .terminais
                    .lock()
                    .map_err(|_| ErroRpc::interno("trava"))?;
                let t = t
                    .get(&id)
                    .ok_or_else(|| ErroRpc::parametros("terminal não existe"))?;
                let (texto, truncada) = t.saida.lock().map(|g| g.clone()).unwrap_or_default();
                let mut v = json!({"output": texto, "truncated": truncada});
                if let Some((c, s)) = t.fim.borrow().clone() {
                    v["exitStatus"] = json!({"exitCode": c, "signal": s});
                }
                Ok(v)
            }
            "terminal/wait_for_exit" => {
                let id = self.terminal_id(p)?;
                let mut rx = {
                    let t = self
                        .terminais
                        .lock()
                        .map_err(|_| ErroRpc::interno("trava"))?;
                    t.get(&id)
                        .ok_or_else(|| ErroRpc::parametros("terminal não existe"))?
                        .fim
                        .clone()
                };
                let fim = rx
                    .wait_for(Option::is_some)
                    .await
                    .map_err(|_| ErroRpc::interno("terminal sumiu"))?
                    .clone()
                    .unwrap_or_default();
                Ok(json!({"exitCode": fim.0, "signal": fim.1}))
            }
            "terminal/kill" => {
                let id = self.terminal_id(p)?;
                if let Ok(mut t) = self.terminais.lock() {
                    if let Some(m) = t.get_mut(&id).and_then(|t| t.matar.take()) {
                        let _ = m.send(());
                    }
                }
                Ok(Value::Null)
            }
            "terminal/release" => {
                let id = self.terminal_id(p)?;
                if let Ok(mut t) = self.terminais.lock() {
                    if let Some(mut t) = t.remove(&id) {
                        if let Some(m) = t.matar.take() {
                            let _ = m.send(());
                        }
                    }
                }
                Ok(Value::Null)
            }
            _ => Err(ErroRpc::metodo_desconhecido(metodo)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// Defeito 97: fechar mata também o que o agente abriu.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn matar_leva_os_netos() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("pid");
        let mut c = Command::new("sh");
        c.args(["-c", "sleep 300 & echo $! > \"$0\"; wait"])
            .arg(&arq);
        let mut p = Processo::abrir(&mut c).unwrap();
        let ler = || {
            std::fs::read_to_string(&arq)
                .ok()
                .filter(|t| t.ends_with('\n'))
        };
        let mut neto = ler();
        while neto.is_none() {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            neto = ler();
        }
        let status = format!("/proc/{}/stat", neto.unwrap().trim());
        // Morto e ainda não recolhido fica como zumbi ("Z").
        let vivo = || std::fs::read_to_string(&status).is_ok_and(|t| !t.contains(") Z "));
        assert!(vivo());
        p.matar().await;
        for _ in 0..100 {
            if !vivo() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        panic!("o neto continuou vivo");
    }

    #[test]
    fn opcoes_por_tipo() {
        let o = vec![
            json!({"optionId": "a", "kind": "allow_always"}),
            json!({"optionId": "r", "kind": "reject_once"}),
        ];
        assert_eq!(
            opcao_por_tipo(&o, &["allow_once", "allow_always"]).as_deref(),
            Some("a")
        );
        assert_eq!(opcao_por_tipo(&o, &["reject_always"]), None);
    }

    #[test]
    fn corta_pelo_comeco_em_fronteira_de_caractere() {
        let mut s = "ááááb".to_string();
        assert!(cortar_inicio(&mut s, 4));
        assert!(s.ends_with('b'));
        assert!(s.len() <= 5);
    }

    /// Segura cada permissão até ganhar uma vaga e anota quantas ficaram abertas juntas.
    struct AnfitriaoContador {
        abertas: AtomicUsize,
        maximo: AtomicUsize,
        vagas: tokio::sync::Semaphore,
    }

    #[async_trait]
    impl Anfitriao for AnfitriaoContador {
        fn capacidades(&self) -> Value {
            json!({})
        }

        fn atualizacao(&self, _sessao: &str, _update: &Value) {}

        async fn permissao(&self, _: &str, _: &Value, _: &[Value]) -> Option<String> {
            let juntas = self.abertas.fetch_add(1, Ordering::SeqCst) + 1;
            self.maximo.fetch_max(juntas, Ordering::SeqCst);
            self.vagas.acquire().await.ok()?.forget();
            self.abertas.fetch_sub(1, Ordering::SeqCst);
            Some("a".into())
        }

        async fn ler_arquivo(&self, _p: &Value) -> Result<Value, ErroRpc> {
            Ok(json!({"content": "ok"}))
        }
    }

    #[tokio::test]
    async fn uma_permissao_por_vez_e_o_arquivo_responde() {
        let anfitriao = Arc::new(AnfitriaoContador {
            abertas: AtomicUsize::new(0),
            maximo: AtomicUsize::new(0),
            vagas: tokio::sync::Semaphore::new(0),
        });
        let ponte = Arc::new(Ponte {
            anfitriao: anfitriao.clone(),
            trava_permissao: MutexTokio::new(()),
        });
        // Outro lado sem uso: a ponte só precisa de uma conexão para o contrato.
        let (perto, _longe) = tokio::io::duplex(64);
        let (leitor, escritor) = tokio::io::split(perto);
        let (conexao, _leitura) = Conexao::iniciar(leitor, escritor, ponte.clone());
        let pedido = json!({"sessionId": "s", "toolCall": {}, "options": [{"optionId": "a"}]});
        let permissoes = async {
            let um = || ponte.pedido(&conexao, "session/request_permission", pedido.clone());
            <[_; 3]>::from(tokio::join!(um(), um(), um()))
        };
        let resto = async {
            while anfitriao.abertas.load(Ordering::SeqCst) == 0 {
                tokio::task::yield_now().await;
            }
            let lido = ponte
                .pedido(&conexao, "fs/read_text_file", json!({}))
                .await
                .unwrap();
            assert_eq!(lido["content"], "ok");
            anfitriao.vagas.add_permits(3);
        };
        let (respostas, ()) = tokio::join!(permissoes, resto);
        for r in respostas {
            assert_eq!(r.unwrap()["outcome"]["optionId"], "a");
        }
        assert_eq!(anfitriao.maximo.load(Ordering::SeqCst), 1);
    }
}
