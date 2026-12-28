//! O zylos como agente ACP (27.15, 27.20 a 27.23): o editor abre `zylos-cli acp` como
//! processo filho e conversa por stdio.
//!
//! Este módulo cuida do protocolo; quem pensa é o [`Motor`] (no `zylos-cli`, um cliente
//! fino do gateway: execução, aprovação, rastro e evidência continuam lá). O motor recebe
//! uma [`Sessao`] para falar com o editor durante o turno: mandar texto, raciocínio,
//! ferramentas com diff, plano; pedir permissão (`session/request_permission`); e, quando o
//! editor declarou as capacidades, ler e escrever arquivos pelo editor (`fs/*`, que enxerga o
//! que ainda não foi salvo) e rodar comandos no terminal do editor (`terminal/*`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::sync::CancellationToken;

use crate::rpc::{Conexao, ErroRpc, Tratador};
use crate::{MotivoFim, VERSAO_PROTOCOLO};

/// O que o editor disse que sabe fazer no `initialize`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CapacidadesEditor {
    pub ler_arquivo: bool,
    pub escrever_arquivo: bool,
    pub terminal: bool,
    /// `clientInfo.name`, para o canal de origem das aprovações (`acp:<nome>`).
    pub nome: Option<String>,
}

impl CapacidadesEditor {
    pub fn de_initialize(p: &Value) -> Self {
        let c = &p["clientCapabilities"];
        CapacidadesEditor {
            ler_arquivo: c["fs"]["readTextFile"].as_bool().unwrap_or(false),
            escrever_arquivo: c["fs"]["writeTextFile"].as_bool().unwrap_or(false),
            terminal: c["terminal"].as_bool().unwrap_or(false),
            nome: p["clientInfo"]["name"].as_str().map(str::to_string),
        }
    }

    /// `acp:<editor>` (ou `acp:editor` quando ele não se apresentou).
    pub fn canal_origem(&self) -> String {
        format!(
            "acp:{}",
            self.nome
                .as_deref()
                .map(|n| n.to_lowercase().replace(' ', "-"))
                .unwrap_or_else(|| "editor".into())
        )
    }
}

/// Os modos da sessão (27.20), na ordem em que o editor mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct Modo {
    pub id: String,
    pub nome: String,
    pub descricao: String,
}

/// Perguntar (só leitura), editar com aprovação e autônomo.
pub fn modos_padrao() -> Vec<Modo> {
    vec![
        Modo {
            id: "perguntar".into(),
            nome: "Perguntar".into(),
            descricao: "Só lê e responde; nada muda".into(),
        },
        Modo {
            id: "editar".into(),
            nome: "Editar com aprovação".into(),
            descricao: "Edita e roda comandos, pedindo permissão a cada ação".into(),
        },
        Modo {
            id: "autonomo".into(),
            nome: "Autônomo".into(),
            descricao: "Segue as regras de aprovação do bot sem perguntar a cada passo".into(),
        },
    ]
}

/// A resposta da pessoa a um pedido de permissão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permissao {
    UmaVez,
    Sempre,
    Recusada,
    /// O turno foi cancelado ou o editor não respondeu.
    Cancelada,
}

impl Permissao {
    pub fn aprovada(self) -> bool {
        matches!(self, Permissao::UmaVez | Permissao::Sempre)
    }
}

/// O que um comando deixou no terminal do editor.
#[derive(Debug, Clone, PartialEq)]
pub struct SaidaTerminal {
    pub saida: String,
    pub truncada: bool,
    pub codigo: Option<i64>,
    pub sinal: Option<String>,
}

/// Uma conversa aberta pelo editor. Barata de clonar.
#[derive(Clone)]
pub struct Sessao {
    pub id: String,
    pub cwd: PathBuf,
    pub editor: Arc<CapacidadesEditor>,
    conexao: Conexao,
    modo: Arc<Mutex<String>>,
}

impl Sessao {
    pub fn modo(&self) -> String {
        self.modo.lock().map(|m| m.clone()).unwrap_or_default()
    }

    /// Manda um `session/update` cru (o objeto com `sessionUpdate`).
    pub fn atualizar(&self, update: Value) {
        let _ = self.conexao.notificar(
            "session/update",
            json!({"sessionId": self.id, "update": update}),
        );
    }

    pub fn texto(&self, t: &str) {
        self.atualizar(json!({"sessionUpdate": "agent_message_chunk",
                              "content": {"type": "text", "text": t}}));
    }

    pub fn pensamento(&self, t: &str) {
        self.atualizar(json!({"sessionUpdate": "agent_thought_chunk",
                              "content": {"type": "text", "text": t}}));
    }

    /// Repete a fala da pessoa (no `session/load`).
    pub fn fala_do_usuario(&self, t: &str) {
        self.atualizar(json!({"sessionUpdate": "user_message_chunk",
                              "content": {"type": "text", "text": t}}));
    }

    /// Anuncia uma ferramenta (`tool_call`). `tipo` é o `ToolKind` do ACP (`read`, `edit`,
    /// `execute`, `search`, `fetch`, `think`, `other`...).
    pub fn ferramenta(
        &self,
        id: &str,
        titulo: &str,
        tipo: &str,
        entrada: &Value,
        locais: &[String],
    ) {
        self.atualizar(json!({
            "sessionUpdate": "tool_call",
            "toolCallId": id,
            "title": titulo,
            "kind": tipo,
            "status": "pending",
            "rawInput": entrada,
            "locations": locais.iter().map(|p| json!({"path": p})).collect::<Vec<_>>(),
        }));
    }

    /// Atualiza uma ferramenta: estado (`in_progress`, `completed`, `failed`) e conteúdo.
    pub fn ferramenta_atualizada(&self, id: &str, estado: &str, conteudo: Vec<Value>) {
        let mut u =
            json!({"sessionUpdate": "tool_call_update", "toolCallId": id, "status": estado});
        if !conteudo.is_empty() {
            u["content"] = Value::Array(conteudo);
        }
        self.atualizar(u);
    }

    /// Plano (27.21): entradas `(texto, estado)` com estado `pending`, `in_progress` ou
    /// `completed`.
    pub fn plano(&self, entradas: &[(String, String)]) {
        self.atualizar(json!({
            "sessionUpdate": "plan",
            "entries": entradas.iter().map(|(t, e)| json!({
                "content": t, "priority": "medium", "status": e
            })).collect::<Vec<_>>(),
        }));
    }

    /// Pede permissão ao editor (27.22) com "permitir uma vez", "sempre permitir" e "recusar".
    pub async fn pedir_permissao(&self, tool_call: Value) -> Permissao {
        let r = self
            .conexao
            .pedir(
                "session/request_permission",
                json!({
                    "sessionId": self.id,
                    "toolCall": tool_call,
                    "options": [
                        {"optionId": "uma_vez", "name": "Permitir uma vez", "kind": "allow_once"},
                        {"optionId": "sempre", "name": "Sempre permitir", "kind": "allow_always"},
                        {"optionId": "recusar", "name": "Recusar", "kind": "reject_once"},
                    ],
                }),
            )
            .await;
        match r {
            Ok(v) => match (
                v["outcome"]["outcome"].as_str(),
                v["outcome"]["optionId"].as_str(),
            ) {
                (Some("selected"), Some("uma_vez")) => Permissao::UmaVez,
                (Some("selected"), Some("sempre")) => Permissao::Sempre,
                (Some("selected"), _) => Permissao::Recusada,
                _ => Permissao::Cancelada,
            },
            Err(_) => Permissao::Cancelada,
        }
    }

    /// Lê um arquivo pelo editor (vê o buffer ainda não salvo). Só com a capacidade.
    pub async fn ler_arquivo(
        &self,
        caminho: &str,
        linha: Option<u64>,
        limite: Option<u64>,
    ) -> Result<String, ErroRpc> {
        if !self.editor.ler_arquivo {
            return Err(ErroRpc::novo(-32601, "o editor não lê arquivos pelo ACP"));
        }
        let mut p = json!({"sessionId": self.id, "path": caminho});
        if let Some(l) = linha {
            p["line"] = json!(l);
        }
        if let Some(l) = limite {
            p["limit"] = json!(l);
        }
        let v = self.conexao.pedir("fs/read_text_file", p).await?;
        Ok(v["content"].as_str().unwrap_or("").to_string())
    }

    /// Escreve um arquivo pelo editor (a mudança aparece no editor). Só com a capacidade.
    pub async fn escrever_arquivo(&self, caminho: &str, conteudo: &str) -> Result<(), ErroRpc> {
        if !self.editor.escrever_arquivo {
            return Err(ErroRpc::novo(
                -32601,
                "o editor não escreve arquivos pelo ACP",
            ));
        }
        self.conexao
            .pedir(
                "fs/write_text_file",
                json!({"sessionId": self.id, "path": caminho, "content": conteudo}),
            )
            .await
            .map(|_| ())
    }

    /// Roda um comando no terminal do editor e espera terminar (create → wait_for_exit →
    /// output → release). Cancelado, mata o comando. `ao_abrir` recebe o id do terminal assim que
    /// ele abre, para mostrá-lo numa ferramenta antes do `release`.
    pub async fn rodar_no_terminal(
        &self,
        comando: &str,
        args: &[String],
        cwd: Option<&str>,
        limite_bytes: u64,
        cancelar: &CancellationToken,
        ao_abrir: &(dyn Fn(&str) + Send + Sync),
    ) -> Result<SaidaTerminal, ErroRpc> {
        if !self.editor.terminal {
            return Err(ErroRpc::novo(-32601, "o editor não tem terminal pelo ACP"));
        }
        let mut p = json!({
            "sessionId": self.id, "command": comando, "args": args,
            "env": [], "outputByteLimit": limite_bytes,
        });
        if let Some(c) = cwd {
            p["cwd"] = json!(c);
        }
        let v = self.conexao.pedir("terminal/create", p).await?;
        let tid = v["terminalId"]
            .as_str()
            .ok_or_else(|| ErroRpc::interno("terminal/create sem terminalId"))?
            .to_string();
        ao_abrir(&tid);
        let ids = json!({"sessionId": self.id, "terminalId": tid});
        let espera = self.conexao.pedir("terminal/wait_for_exit", ids.clone());
        let fim = tokio::select! {
            r = espera => Some(r?),
            _ = cancelar.cancelled() => {
                let _ = self.conexao.pedir("terminal/kill", ids.clone()).await;
                None
            }
        };
        let saida = self.conexao.pedir("terminal/output", ids.clone()).await;
        let _ = self.conexao.pedir("terminal/release", ids).await;
        let saida = saida?;
        let estado = fim.as_ref().unwrap_or(&saida["exitStatus"]);
        Ok(SaidaTerminal {
            saida: saida["output"].as_str().unwrap_or("").to_string(),
            truncada: saida["truncated"].as_bool().unwrap_or(false),
            codigo: estado["exitCode"].as_i64(),
            sinal: estado["signal"].as_str().map(str::to_string),
        })
    }
}

/// Quem responde às sessões.
#[async_trait]
pub trait Motor: Send + Sync + 'static {
    /// `agentInfo` do `initialize`.
    fn info(&self) -> Value {
        json!({"name": "zylos", "title": "zylos", "version": env!("CARGO_PKG_VERSION")})
    }
    /// `authMethods`. Vazio = não precisa autenticar.
    fn metodos_autenticacao(&self) -> Vec<Value> {
        Vec::new()
    }
    /// Já autenticado (sem precisar do `authenticate`)?
    fn autenticado(&self) -> bool {
        true
    }
    async fn autenticar(&self, _metodo: &str) -> Result<(), String> {
        Ok(())
    }
    /// Sabe reabrir conversas (`session/load`)?
    fn carrega_sessoes(&self) -> bool {
        false
    }
    /// Usa os servidores MCP por HTTP que o editor passa? (os stdio valem para todo agente)
    fn mcp_http(&self) -> bool {
        false
    }
    fn modos(&self) -> Vec<Modo> {
        modos_padrao()
    }
    fn modo_inicial(&self) -> String {
        "editar".into()
    }
    /// Uma sessão nova; `mcp` são os servidores MCP que o editor passou (27.24).
    async fn nova_sessao(&self, sessao: &Sessao, mcp: Vec<Value>) -> Result<(), String>;
    /// Reabre uma conversa e reenvia o histórico por `session/update`.
    async fn carregar_sessao(&self, _sessao: &Sessao, _mcp: Vec<Value>) -> Result<(), String> {
        Err("este agente não reabre conversas".into())
    }
    /// Um turno. `blocos` são os `ContentBlock` do ACP (texto, imagem, recurso).
    async fn prompt(
        &self,
        sessao: &Sessao,
        blocos: Vec<Value>,
        cancelar: CancellationToken,
    ) -> Result<MotivoFim, String>;
    async fn trocar_modo(&self, _sessao: &Sessao, _modo: &str) -> Result<(), String> {
        Ok(())
    }
}

struct Estado {
    editor: Arc<CapacidadesEditor>,
    autenticado: bool,
    sessoes: HashMap<String, (Sessao, Option<CancellationToken>)>,
}

struct Agente {
    motor: Arc<dyn Motor>,
    estado: Mutex<Estado>,
    contador: std::sync::atomic::AtomicU64,
}

impl Agente {
    fn sessao(&self, params: &Value) -> Result<Sessao, ErroRpc> {
        let id = params["sessionId"]
            .as_str()
            .ok_or_else(|| ErroRpc::parametros("sessionId faltando"))?;
        self.estado
            .lock()
            .ok()
            .and_then(|e| e.sessoes.get(id).map(|(s, _)| s.clone()))
            .ok_or_else(|| ErroRpc::parametros(format!("sessão {id} não existe")))
    }

    fn exigir_autenticacao(&self) -> Result<(), ErroRpc> {
        let ok =
            self.motor.autenticado() || self.estado.lock().map(|e| e.autenticado).unwrap_or(false);
        if ok {
            Ok(())
        } else {
            Err(ErroRpc::autenticacao())
        }
    }

    fn modos_json(&self, atual: &str) -> Value {
        json!({
            "currentModeId": atual,
            "availableModes": self.motor.modos().iter().map(|m| json!({
                "id": m.id, "name": m.nome, "description": m.descricao
            })).collect::<Vec<_>>(),
        })
    }

    fn abrir_sessao(&self, conexao: &Conexao, id: String, cwd: PathBuf) -> Sessao {
        let mut e = self.estado.lock().expect("estado");
        let s = Sessao {
            id: id.clone(),
            cwd,
            editor: e.editor.clone(),
            conexao: conexao.clone(),
            modo: Arc::new(Mutex::new(self.motor.modo_inicial())),
        };
        e.sessoes.insert(id, (s.clone(), None));
        s
    }
}

fn cwd_de(params: &Value) -> Result<PathBuf, ErroRpc> {
    let cwd = params["cwd"]
        .as_str()
        .ok_or_else(|| ErroRpc::parametros("cwd faltando"))?;
    let p = PathBuf::from(cwd);
    if !p.is_absolute() {
        return Err(ErroRpc::parametros("cwd precisa ser um caminho absoluto"));
    }
    Ok(p)
}

fn mcp_de(params: &Value) -> Vec<Value> {
    params["mcpServers"].as_array().cloned().unwrap_or_default()
}

#[async_trait]
impl Tratador for Agente {
    async fn pedido(&self, c: &Conexao, metodo: &str, p: Value) -> Result<Value, ErroRpc> {
        match metodo {
            "initialize" => {
                let editor = CapacidadesEditor::de_initialize(&p);
                if let Ok(mut e) = self.estado.lock() {
                    e.editor = Arc::new(editor);
                }
                // Negociação: respondemos com a versão que falamos (a 1); se o editor pediu
                // outra, ele decide se continua.
                Ok(json!({
                    "protocolVersion": VERSAO_PROTOCOLO,
                    "agentCapabilities": {
                        "loadSession": self.motor.carrega_sessoes(),
                        // Imagem vira só "[imagem]": não anunciamos o que não fazemos.
                        "promptCapabilities": {"image": false, "audio": false, "embeddedContext": true},
                        "mcpCapabilities": {"http": self.motor.mcp_http(), "sse": false},
                    },
                    "authMethods": self.motor.metodos_autenticacao(),
                    "agentInfo": self.motor.info(),
                }))
            }
            "authenticate" => {
                let m = p["methodId"]
                    .as_str()
                    .ok_or_else(|| ErroRpc::parametros("methodId faltando"))?;
                self.motor
                    .autenticar(m)
                    .await
                    .map_err(|e| ErroRpc::novo(-32000, e))?;
                if let Ok(mut e) = self.estado.lock() {
                    e.autenticado = true;
                }
                Ok(json!({}))
            }
            "session/new" => {
                self.exigir_autenticacao()?;
                let cwd = cwd_de(&p)?;
                let n = self
                    .contador
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let id = format!("zylos-{}-{n}", std::process::id());
                let s = self.abrir_sessao(c, id.clone(), cwd);
                if let Err(e) = self.motor.nova_sessao(&s, mcp_de(&p)).await {
                    if let Ok(mut st) = self.estado.lock() {
                        st.sessoes.remove(&id);
                    }
                    return Err(ErroRpc::interno(e));
                }
                Ok(json!({"sessionId": id, "modes": self.modos_json(&s.modo())}))
            }
            "session/load" => {
                self.exigir_autenticacao()?;
                if !self.motor.carrega_sessoes() {
                    return Err(ErroRpc::metodo_desconhecido(metodo));
                }
                let cwd = cwd_de(&p)?;
                let id = p["sessionId"]
                    .as_str()
                    .ok_or_else(|| ErroRpc::parametros("sessionId faltando"))?
                    .to_string();
                let s = self.abrir_sessao(c, id, cwd);
                self.motor
                    .carregar_sessao(&s, mcp_de(&p))
                    .await
                    .map_err(ErroRpc::interno)?;
                Ok(json!({"modes": self.modos_json(&s.modo())}))
            }
            "session/set_mode" => {
                let s = self.sessao(&p)?;
                let modo = p["modeId"]
                    .as_str()
                    .ok_or_else(|| ErroRpc::parametros("modeId faltando"))?;
                if !self.motor.modos().iter().any(|m| m.id == modo) {
                    return Err(ErroRpc::parametros(format!("modo {modo} não existe")));
                }
                self.motor
                    .trocar_modo(&s, modo)
                    .await
                    .map_err(ErroRpc::interno)?;
                if let Ok(mut m) = s.modo.lock() {
                    *m = modo.to_string();
                }
                s.atualizar(json!({"sessionUpdate": "current_mode_update", "currentModeId": modo}));
                Ok(json!({}))
            }
            "session/prompt" => {
                let s = self.sessao(&p)?;
                let blocos = p["prompt"]
                    .as_array()
                    .cloned()
                    .ok_or_else(|| ErroRpc::parametros("prompt faltando"))?;
                let cancelar = CancellationToken::new();
                {
                    let mut e = self.estado.lock().expect("estado");
                    let entrada = e
                        .sessoes
                        .get_mut(&s.id)
                        .ok_or_else(|| ErroRpc::parametros("sessão sumiu"))?;
                    if entrada.1.as_ref().is_some_and(|t| !t.is_cancelled()) {
                        return Err(ErroRpc::novo(-32002, "já há um turno em andamento"));
                    }
                    entrada.1 = Some(cancelar.clone());
                }
                let r = self.motor.prompt(&s, blocos, cancelar.clone()).await;
                if let Ok(mut e) = self.estado.lock() {
                    if let Some(en) = e.sessoes.get_mut(&s.id) {
                        en.1 = None;
                    }
                }
                let motivo = match r {
                    _ if cancelar.is_cancelled() => MotivoFim::Cancelado,
                    Ok(m) => m,
                    Err(e) => return Err(ErroRpc::interno(e)),
                };
                Ok(json!({"stopReason": motivo.como_texto()}))
            }
            _ => Err(ErroRpc::metodo_desconhecido(metodo)),
        }
    }

    async fn notificacao(&self, _c: &Conexao, metodo: &str, p: Value) {
        if metodo == "session/cancel" {
            if let Some(id) = p["sessionId"].as_str() {
                if let Ok(e) = self.estado.lock() {
                    if let Some((_, Some(t))) = e.sessoes.get(id) {
                        t.cancel();
                    }
                }
            }
        }
    }
}

/// Atende um editor neste par leitor/escritor até ele fechar.
pub async fn servir<L, E>(motor: Arc<dyn Motor>, leitor: L, escritor: E)
where
    L: AsyncRead + Unpin + Send + 'static,
    E: AsyncWrite + Unpin + Send + 'static,
{
    let agente = Arc::new(Agente {
        motor,
        estado: Mutex::new(Estado {
            editor: Arc::new(CapacidadesEditor::default()),
            autenticado: false,
            sessoes: HashMap::new(),
        }),
        contador: Default::default(),
    });
    let (_c, leitura) = Conexao::iniciar(leitor, escritor, agente.clone());
    let _ = leitura.await;
    // O editor fechou: cancela o que estiver rodando.
    let abertos: Vec<CancellationToken> = agente
        .estado
        .lock()
        .map(|e| e.sessoes.values().filter_map(|(_, t)| t.clone()).collect())
        .unwrap_or_default();
    for t in abertos {
        t.cancel();
    }
}
