//! Núcleo do servidor MCP do zylos (F27.1).
//!
//! O protocolo (JSON-RPC 2.0) sem transporte: negociação de versão, `initialize`, `ping`,
//! `tools/*`, `resources/*`, `prompts/*`, cancelamento, progresso e pedidos do servidor ao
//! cliente (`elicitation/create`). Quem usa implementa o trait [`Backend`]; o gateway liga
//! ferramentas, bots, aprovação e evidência, e o transporte é o [`stdio`] daqui ou o HTTP do
//! gateway (`POST /api/v1/mcp`). Especificação em `docs/mcp.md`.
//!
//! Implementação própria e enxuta, como o cliente em `zylos-ferramentas::mcp`: o SDK oficial
//! (`rmcp`) pede Rust mais novo que o MSRV do workspace.

#![forbid(unsafe_code)]

pub mod indisponivel;
pub mod stdio;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::{json, Map, Value};
use tokio::sync::{mpsc, oneshot};
pub use tokio_util::sync::CancellationToken;

/// Versões aceitas, da mais nova para a mais velha.
pub const VERSOES: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// A versão oferecida a quem pede uma desconhecida.
pub const VERSAO_ATUAL: &str = VERSOES[0];

/// Códigos de erro JSON-RPC usados aqui.
pub mod codigo {
    pub const PARSE: i64 = -32700;
    pub const PEDIDO_INVALIDO: i64 = -32600;
    pub const METODO_INEXISTENTE: i64 = -32601;
    pub const PARAMS_INVALIDOS: i64 = -32602;
    pub const INTERNO: i64 = -32603;
    /// Recurso inexistente (especificação MCP).
    pub const RECURSO_INEXISTENTE: i64 = -32002;
}

/// A versão que vale para a sessão: a pedida, se o zylos a conhece; senão, a mais nova.
pub fn negociar(pedida: Option<&str>) -> &'static str {
    pedida
        .and_then(|p| VERSOES.iter().find(|v| **v == p).copied())
        .unwrap_or(VERSAO_ATUAL)
}

/// `a` é igual ou mais nova que `b` (as versões são datas `AAAA-MM-DD`).
pub fn desde(a: &str, b: &str) -> bool {
    a >= b
}

/// Erro de protocolo (vira `error` na resposta).
#[derive(Debug, Clone, PartialEq)]
pub struct ErroMcp {
    pub codigo: i64,
    pub mensagem: String,
}

impl ErroMcp {
    pub fn novo(codigo: i64, mensagem: impl Into<String>) -> Self {
        ErroMcp {
            codigo,
            mensagem: mensagem.into(),
        }
    }
    pub fn params(m: impl Into<String>) -> Self {
        Self::novo(codigo::PARAMS_INVALIDOS, m)
    }
    pub fn interno(m: impl Into<String>) -> Self {
        Self::novo(codigo::INTERNO, m)
    }
    pub fn recurso_inexistente(uri: &str) -> Self {
        Self::novo(
            codigo::RECURSO_INEXISTENTE,
            format!("recurso inexistente: {uri}"),
        )
    }
}

impl std::fmt::Display for ErroMcp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.mensagem, self.codigo)
    }
}

impl std::error::Error for ErroMcp {}

/// Nome, versão e instruções do servidor.
#[derive(Debug, Clone)]
pub struct InfoServidor {
    pub nome: String,
    pub titulo: Option<String>,
    pub versao: String,
    pub instrucoes: Option<String>,
}

/// Dicas sobre o efeito de uma ferramenta (`annotations`, desde 2025-03-26).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dicas {
    pub read_only_hint: bool,
    pub destructive_hint: bool,
    pub idempotent_hint: bool,
    pub open_world_hint: bool,
}

/// Uma ferramenta anunciada em `tools/list`.
#[derive(Debug, Clone, PartialEq)]
pub struct Ferramenta {
    pub nome: String,
    pub titulo: Option<String>,
    pub descricao: String,
    pub esquema_entrada: Value,
    /// Esquema da saída estruturada (desde 2025-06-18).
    pub esquema_saida: Option<Value>,
    pub dicas: Option<Dicas>,
}

impl Ferramenta {
    pub fn nova(nome: impl Into<String>, descricao: impl Into<String>, esquema: Value) -> Self {
        Ferramenta {
            nome: nome.into(),
            titulo: None,
            descricao: descricao.into(),
            esquema_entrada: esquema,
            esquema_saida: None,
            dicas: None,
        }
    }

    /// O JSON da ferramenta com só os campos que `versao` conhece.
    pub fn para_versao(&self, versao: &str) -> Value {
        let mut v = json!({
            "name": self.nome,
            "description": self.descricao,
            "inputSchema": self.esquema_entrada,
        });
        if desde(versao, "2025-03-26") {
            if let Some(d) = &self.dicas {
                v["annotations"] = serde_json::to_value(d).unwrap_or(Value::Null);
            }
        }
        if desde(versao, "2025-06-18") {
            if let Some(t) = &self.titulo {
                v["title"] = json!(t);
            }
            if let Some(s) = &self.esquema_saida {
                v["outputSchema"] = s.clone();
            }
        }
        v
    }
}

/// Um bloco de conteúdo do resultado.
#[derive(Debug, Clone, PartialEq)]
pub enum Conteudo {
    Texto(String),
    Imagem { mime: String, base64: String },
}

impl Conteudo {
    fn json(&self) -> Value {
        match self {
            Conteudo::Texto(t) => json!({"type": "text", "text": t}),
            Conteudo::Imagem { mime, base64 } => {
                json!({"type": "image", "mimeType": mime, "data": base64})
            }
        }
    }
}

/// O resultado de `tools/call`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resultado {
    pub conteudo: Vec<Conteudo>,
    /// `structuredContent` (desde 2025-06-18; antes, vai como texto JSON).
    pub estruturado: Option<Value>,
    pub erro: bool,
}

impl Resultado {
    pub fn texto(t: impl Into<String>) -> Self {
        Resultado {
            conteudo: vec![Conteudo::Texto(t.into())],
            ..Default::default()
        }
    }
    /// Falha que o modelo do cliente deve ler (não é erro de protocolo).
    pub fn falha(t: impl Into<String>) -> Self {
        Resultado {
            conteudo: vec![Conteudo::Texto(t.into())],
            estruturado: None,
            erro: true,
        }
    }

    pub fn para_versao(&self, versao: &str) -> Value {
        let mut conteudo: Vec<Value> = self.conteudo.iter().map(Conteudo::json).collect();
        let mut v = json!({"isError": self.erro});
        if let Some(e) = &self.estruturado {
            if desde(versao, "2025-06-18") {
                v["structuredContent"] = e.clone();
            } else if conteudo.is_empty() {
                conteudo.push(json!({"type": "text", "text": e.to_string()}));
            }
        }
        v["content"] = Value::Array(conteudo);
        v
    }
}

/// Um recurso de `resources/list`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recurso {
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Um modelo de recurso (`resources/templates/list`, RFC 6570).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModeloRecurso {
    pub uri_template: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// O conteúdo de `resources/read` (texto).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConteudoRecurso {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    pub text: String,
}

/// Argumento de um prompt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ArgPrompt {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub required: bool,
}

/// Um prompt de `prompts/list`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Prompt {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub arguments: Vec<ArgPrompt>,
}

/// Uma mensagem do prompt (texto).
#[derive(Debug, Clone, PartialEq)]
pub struct MensagemPrompt {
    /// `user` ou `assistant`.
    pub papel: String,
    pub texto: String,
}

/// O que `prompts/get` devolve.
#[derive(Debug, Clone, PartialEq)]
pub struct PromptObtido {
    pub descricao: Option<String>,
    pub mensagens: Vec<MensagemPrompt>,
}

/// O que o servidor oferece. As implementações recebem um [`Ctx`] por chamada.
#[async_trait]
pub trait Backend: Send + Sync {
    fn info(&self) -> InfoServidor;
    /// Anuncia `resources` no `initialize`.
    fn tem_recursos(&self) -> bool {
        false
    }
    /// Anuncia `prompts` no `initialize`.
    fn tem_prompts(&self) -> bool {
        false
    }
    async fn ferramentas(&self, ctx: &Ctx) -> Result<Vec<Ferramenta>, ErroMcp>;
    /// Erro de protocolo só para nome desconhecido ou argumentos ruins; falha da ferramenta
    /// vai em [`Resultado::falha`].
    async fn chamar(&self, ctx: &Ctx, nome: &str, args: Value) -> Result<Resultado, ErroMcp>;
    async fn recursos(&self, _ctx: &Ctx) -> Result<Vec<Recurso>, ErroMcp> {
        Ok(Vec::new())
    }
    async fn modelos_de_recurso(&self, _ctx: &Ctx) -> Result<Vec<ModeloRecurso>, ErroMcp> {
        Ok(Vec::new())
    }
    async fn ler_recurso(&self, _ctx: &Ctx, uri: &str) -> Result<Vec<ConteudoRecurso>, ErroMcp> {
        Err(ErroMcp::recurso_inexistente(uri))
    }
    async fn prompts(&self, _ctx: &Ctx) -> Result<Vec<Prompt>, ErroMcp> {
        Ok(Vec::new())
    }
    async fn prompt(
        &self,
        _ctx: &Ctx,
        nome: &str,
        _args: &Map<String, Value>,
    ) -> Result<PromptObtido, ErroMcp> {
        Err(ErroMcp::params(format!("prompt desconhecido: {nome}")))
    }
}

type Pendente = oneshot::Sender<Result<Value, Value>>;

/// Estado de uma sessão MCP: versão, capacidades do cliente, chamadas em curso e pedidos
/// do servidor esperando resposta.
pub struct Sessao {
    pub id: String,
    versao: Mutex<String>,
    cliente: Mutex<Value>,
    iniciada: AtomicBool,
    proximo: AtomicU64,
    pendentes: Mutex<HashMap<String, Pendente>>,
    em_curso: Mutex<HashMap<String, CancellationToken>>,
}

impl Sessao {
    pub fn nova(id: impl Into<String>) -> Arc<Sessao> {
        Arc::new(Sessao {
            id: id.into(),
            versao: Mutex::new(VERSAO_ATUAL.to_string()),
            cliente: Mutex::new(json!({})),
            iniciada: AtomicBool::new(false),
            proximo: AtomicU64::new(1),
            pendentes: Mutex::new(HashMap::new()),
            em_curso: Mutex::new(HashMap::new()),
        })
    }

    pub fn versao(&self) -> String {
        self.versao
            .lock()
            .map(|v| v.clone())
            .unwrap_or_else(|_| VERSAO_ATUAL.into())
    }

    /// O `initialize` já passou.
    pub fn iniciada(&self) -> bool {
        self.iniciada.load(Ordering::Relaxed)
    }

    /// O cliente declarou esta capacidade (`elicitation`, `roots`, `sampling`).
    pub fn cliente_suporta(&self, capacidade: &str) -> bool {
        self.cliente
            .lock()
            .map(|c| c.pointer(&format!("/capabilities/{capacidade}")).is_some())
            .unwrap_or(false)
    }

    /// `clientInfo.name`, quando veio.
    pub fn nome_cliente(&self) -> Option<String> {
        self.cliente.lock().ok().and_then(|c| {
            c.pointer("/clientInfo/name")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
    }

    /// Entrega a resposta do cliente a um pedido do servidor. `false` se ninguém esperava.
    pub fn entregar_resposta(&self, msg: &Value) -> bool {
        let id = chave_id(msg.get("id").unwrap_or(&Value::Null));
        let Some(tx) = self.pendentes.lock().ok().and_then(|mut p| p.remove(&id)) else {
            return false;
        };
        let r = match msg.get("error") {
            Some(e) => Err(e.clone()),
            None => Ok(msg.get("result").cloned().unwrap_or(Value::Null)),
        };
        tx.send(r).is_ok()
    }

    /// Cancela a chamada `id` em curso (por `notifications/cancelled`).
    pub fn cancelar(&self, id: &Value) {
        if let Some(t) = self
            .em_curso
            .lock()
            .ok()
            .and_then(|m| m.get(&chave_id(id)).cloned())
        {
            t.cancel();
        }
    }

    /// Cancela tudo (o cliente foi embora).
    pub fn cancelar_tudo(&self) {
        if let Ok(m) = self.em_curso.lock() {
            for t in m.values() {
                t.cancel();
            }
        }
    }

    fn registrar(&self, id: &Value, t: CancellationToken) {
        if let Ok(mut m) = self.em_curso.lock() {
            m.insert(chave_id(id), t);
        }
    }

    fn terminar(&self, id: &Value) {
        if let Ok(mut m) = self.em_curso.lock() {
            m.remove(&chave_id(id));
        }
    }
}

fn chave_id(id: &Value) -> String {
    match id {
        Value::String(s) => format!("s:{s}"),
        outro => format!("n:{outro}"),
    }
}

/// Por onde saem notificações e pedidos do servidor durante uma chamada.
#[derive(Clone)]
pub struct Canal {
    tx: mpsc::UnboundedSender<Value>,
    sessao: Arc<Sessao>,
}

impl Canal {
    pub fn novo(tx: mpsc::UnboundedSender<Value>, sessao: Arc<Sessao>) -> Self {
        Canal { tx, sessao }
    }

    pub fn notificar(&self, metodo: &str, params: Value) {
        let _ = self
            .tx
            .send(json!({"jsonrpc": "2.0", "method": metodo, "params": params}));
    }

    /// Pede algo ao cliente e espera a resposta até `prazo`.
    pub async fn pedir(
        &self,
        metodo: &str,
        params: Value,
        prazo: Duration,
    ) -> Result<Value, ErroMcp> {
        let n = self.sessao.proximo.fetch_add(1, Ordering::Relaxed);
        let id = json!(format!("zylos-{n}"));
        let (tx, rx) = oneshot::channel();
        if let Ok(mut p) = self.sessao.pendentes.lock() {
            p.insert(chave_id(&id), tx);
        }
        let enviado = self
            .tx
            .send(json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": params}));
        let limpar = || {
            if let Ok(mut p) = self.sessao.pendentes.lock() {
                p.remove(&chave_id(&id));
            }
        };
        if enviado.is_err() {
            limpar();
            return Err(ErroMcp::interno("o cliente não está mais ouvindo"));
        }
        match tokio::time::timeout(prazo, rx).await {
            Ok(Ok(Ok(v))) => Ok(v),
            Ok(Ok(Err(e))) => Err(ErroMcp::novo(
                e["code"].as_i64().unwrap_or(codigo::INTERNO),
                e["message"].as_str().unwrap_or("erro do cliente"),
            )),
            Ok(Err(_)) => Err(ErroMcp::interno("pedido abandonado")),
            Err(_) => {
                limpar();
                Err(ErroMcp::interno("o cliente não respondeu a tempo"))
            }
        }
    }
}

/// O contexto de uma chamada: sessão, canal de saída, progresso e cancelamento.
pub struct Ctx {
    pub sessao: Arc<Sessao>,
    pub canal: Canal,
    pub cancelar: CancellationToken,
    token_progresso: Option<Value>,
    passos: AtomicU64,
}

impl Ctx {
    pub fn novo(sessao: Arc<Sessao>, canal: Canal, cancelar: CancellationToken) -> Self {
        Ctx {
            sessao,
            canal,
            cancelar,
            token_progresso: None,
            passos: AtomicU64::new(0),
        }
    }

    pub fn com_progresso(mut self, token: Option<Value>) -> Self {
        self.token_progresso = token;
        self
    }

    /// Manda `notifications/progress` (se o cliente deu `progressToken`). O progresso só cresce.
    pub fn progresso(&self, mensagem: &str) {
        let Some(token) = &self.token_progresso else {
            return;
        };
        let n = self.passos.fetch_add(1, Ordering::Relaxed) + 1;
        let mut p = json!({"progressToken": token, "progress": n});
        if desde(&self.sessao.versao(), "2025-03-26") {
            p["message"] = json!(mensagem);
        }
        self.canal.notificar("notifications/progress", p);
    }

    /// O cliente sabe responder `elicitation/create` (e a versão tem elicitation).
    pub fn pode_perguntar(&self) -> bool {
        desde(&self.sessao.versao(), "2025-06-18") && self.sessao.cliente_suporta("elicitation")
    }

    /// Pergunta "aprovar?" na tela do cliente. `Some(true)` aprovou, `Some(false)` recusou,
    /// `None` não respondeu, cancelou ou não sabe perguntar.
    pub async fn perguntar_aprovacao(&self, mensagem: &str, prazo: Duration) -> Option<bool> {
        if !self.pode_perguntar() {
            return None;
        }
        let params = json!({
            "message": mensagem,
            "requestedSchema": {
                "type": "object",
                "properties": {
                    "aprovar": {
                        "type": "boolean",
                        "title": "Aprovar",
                        "description": "Marque para permitir esta ação uma vez"
                    }
                },
                "required": ["aprovar"]
            }
        });
        let r = self
            .canal
            .pedir("elicitation/create", params, prazo)
            .await
            .ok()?;
        match r["action"].as_str() {
            Some("accept") => {
                Some(r.pointer("/content/aprovar").and_then(Value::as_bool) == Some(true))
            }
            Some("decline") => Some(false),
            _ => None,
        }
    }
}

fn resposta(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// Uma resposta de erro JSON-RPC.
/// Resposta de erro. `error.data` leva o código fixo do contrato de erros (F60.12), igual ao
/// que o HTTP do gateway devolve para a mesma falha.
pub fn erro(id: &Value, e: &ErroMcp) -> Value {
    use zylos_contrato::erros;
    let c = erros::Codigo::do_erro_mcp(e.codigo);
    json!({"jsonrpc": "2.0", "id": id, "error": {
        "code": e.codigo,
        "message": e.mensagem,
        "data": {
            (erros::CAMPO_CODIGO): c.nome(),
            (erros::CAMPO_TENTAR): c.tentar_de_novo(),
            (erros::CAMPO_VERSAO): erros::VERSAO,
        },
    }})
}

/// O tipo de uma mensagem que chegou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Pedido,
    Notificacao,
    Resposta,
    Invalida,
}

pub fn tipo(msg: &Value) -> Tipo {
    let tem_metodo = msg.get("method").and_then(Value::as_str).is_some();
    let tem_id = msg.get("id").is_some_and(|i| !i.is_null());
    match (tem_metodo, tem_id) {
        (true, true) => Tipo::Pedido,
        (true, false) => Tipo::Notificacao,
        (false, true) if msg.get("result").is_some() || msg.get("error").is_some() => {
            Tipo::Resposta
        }
        _ => Tipo::Invalida,
    }
}

/// Trata uma notificação ou resposta do cliente (nada a devolver).
pub fn receber(sessao: &Sessao, msg: &Value) {
    match tipo(msg) {
        Tipo::Resposta => {
            if !sessao.entregar_resposta(msg) {
                tracing::debug!("resposta do cliente sem pedido esperando");
            }
        }
        Tipo::Notificacao => match msg["method"].as_str().unwrap_or("") {
            "notifications/initialized" => sessao.iniciada.store(true, Ordering::Relaxed),
            "notifications/cancelled" => {
                if let Some(id) = msg.pointer("/params/requestId") {
                    sessao.cancelar(id);
                }
            }
            _ => {}
        },
        _ => {}
    }
}

/// Trata um pedido do cliente e devolve a resposta. Notificações de progresso e pedidos ao
/// cliente saem por `tx` enquanto isso. `cancelar` cai quando o transporte perde o cliente.
pub async fn tratar(
    b: &dyn Backend,
    sessao: &Arc<Sessao>,
    msg: Value,
    tx: mpsc::UnboundedSender<Value>,
    cancelar: CancellationToken,
) -> Value {
    let id = msg.get("id").cloned().unwrap_or(Value::Null);
    let metodo = msg["method"].as_str().unwrap_or("").to_string();
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    sessao.registrar(&id, cancelar.clone());
    let progresso = params.pointer("/_meta/progressToken").cloned();
    let ctx = Ctx::novo(sessao.clone(), Canal::novo(tx, sessao.clone()), cancelar)
        .com_progresso(progresso);
    let r = despachar(b, &ctx, &metodo, &params).await;
    sessao.terminar(&id);
    match r {
        Ok(v) => resposta(&id, v),
        Err(e) => erro(&id, &e),
    }
}

async fn despachar(
    b: &dyn Backend,
    ctx: &Ctx,
    metodo: &str,
    params: &Value,
) -> Result<Value, ErroMcp> {
    let versao = ctx.sessao.versao();
    match metodo {
        "initialize" => {
            let v = negociar(params["protocolVersion"].as_str());
            if let Ok(mut s) = ctx.sessao.versao.lock() {
                *s = v.to_string();
            }
            if let Ok(mut c) = ctx.sessao.cliente.lock() {
                *c = params.clone();
            }
            let info = b.info();
            let mut caps = json!({"tools": {"listChanged": false}});
            if b.tem_recursos() {
                caps["resources"] = json!({"subscribe": false, "listChanged": false});
            }
            if b.tem_prompts() {
                caps["prompts"] = json!({"listChanged": false});
            }
            let mut server = json!({"name": info.nome, "version": info.versao});
            if desde(v, "2025-06-18") {
                if let Some(t) = &info.titulo {
                    server["title"] = json!(t);
                }
            }
            let mut r = json!({"protocolVersion": v, "capabilities": caps, "serverInfo": server});
            if let Some(i) = info.instrucoes {
                r["instructions"] = json!(i);
            }
            // Lançado pelo zylos (F76.7): devolve o id do lançamento, para ele saber que
            // está falando com o processo que abriu.
            if let Ok(id) = std::env::var("ZYLOS_LANCAMENTO") {
                r["_meta"] = json!({"zylos/lancamento": id});
            }
            Ok(r)
        }
        "ping" => Ok(json!({})),
        // Aceito sem anunciar `logging`: alguns clientes mandam assim mesmo.
        "logging/setLevel" => Ok(json!({})),
        "tools/list" => {
            let fs = b.ferramentas(ctx).await?;
            Ok(json!({"tools": fs.iter().map(|f| f.para_versao(&versao)).collect::<Vec<_>>()}))
        }
        "tools/call" => {
            let nome = params["name"]
                .as_str()
                .ok_or_else(|| ErroMcp::params("falta `name`"))?;
            let args = match params.get("arguments") {
                None | Some(Value::Null) => json!({}),
                Some(a @ Value::Object(_)) => a.clone(),
                Some(_) => return Err(ErroMcp::params("`arguments` precisa ser um objeto")),
            };
            let r = b.chamar(ctx, nome, args).await?;
            Ok(r.para_versao(&versao))
        }
        "resources/list" if b.tem_recursos() => {
            let r = b.recursos(ctx).await?;
            Ok(json!({"resources": r}))
        }
        "resources/templates/list" if b.tem_recursos() => {
            let r = b.modelos_de_recurso(ctx).await?;
            Ok(json!({"resourceTemplates": r}))
        }
        "resources/read" if b.tem_recursos() => {
            let uri = params["uri"]
                .as_str()
                .ok_or_else(|| ErroMcp::params("falta `uri`"))?;
            let c = b.ler_recurso(ctx, uri).await?;
            Ok(json!({"contents": c}))
        }
        "prompts/list" if b.tem_prompts() => {
            let p = b.prompts(ctx).await?;
            Ok(json!({"prompts": p}))
        }
        "prompts/get" if b.tem_prompts() => {
            let nome = params["name"]
                .as_str()
                .ok_or_else(|| ErroMcp::params("falta `name`"))?;
            let vazio = Map::new();
            let args = params["arguments"].as_object().unwrap_or(&vazio);
            let p = b.prompt(ctx, nome, args).await?;
            let mut r = json!({
                "messages": p.mensagens.iter().map(|m| json!({
                    "role": m.papel,
                    "content": {"type": "text", "text": m.texto}
                })).collect::<Vec<_>>()
            });
            if let Some(d) = p.descricao {
                r["description"] = json!(d);
            }
            Ok(r)
        }
        outro => Err(ErroMcp::novo(
            codigo::METODO_INEXISTENTE,
            format!("método não suportado: {outro}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negocia_versao() {
        assert_eq!(negociar(Some("2024-11-05")), "2024-11-05");
        assert_eq!(negociar(Some("2025-06-18")), "2025-06-18");
        assert_eq!(negociar(Some("1999-01-01")), VERSAO_ATUAL);
        assert_eq!(negociar(None), VERSAO_ATUAL);
    }

    #[test]
    fn ferramenta_por_versao() {
        let mut f = Ferramenta::nova("a", "b", json!({"type": "object"}));
        f.titulo = Some("A".into());
        f.esquema_saida = Some(json!({"type": "object"}));
        f.dicas = Some(Dicas {
            read_only_hint: true,
            ..Default::default()
        });
        let velha = f.para_versao("2024-11-05");
        assert!(velha.get("annotations").is_none() && velha.get("title").is_none());
        let media = f.para_versao("2025-03-26");
        assert_eq!(media["annotations"]["readOnlyHint"], true);
        assert!(media.get("outputSchema").is_none());
        let nova = f.para_versao("2025-06-18");
        assert_eq!(nova["title"], "A");
        assert!(nova.get("outputSchema").is_some());
    }

    #[test]
    fn resultado_estruturado_por_versao() {
        let r = Resultado {
            conteudo: vec![],
            estruturado: Some(json!({"x": 1})),
            erro: false,
        };
        assert_eq!(r.para_versao("2025-06-18")["structuredContent"]["x"], 1);
        let velho = r.para_versao("2025-03-26");
        assert!(velho.get("structuredContent").is_none());
        assert_eq!(velho["content"][0]["text"], "{\"x\":1}");
    }

    #[test]
    fn tipos_de_mensagem() {
        assert_eq!(tipo(&json!({"id": 1, "method": "ping"})), Tipo::Pedido);
        assert_eq!(tipo(&json!({"method": "x"})), Tipo::Notificacao);
        assert_eq!(tipo(&json!({"id": 1, "result": {}})), Tipo::Resposta);
        assert_eq!(tipo(&json!({"id": 1})), Tipo::Invalida);
    }
}
