//! Chat Panel — Interface de conversa com bots via `/api/v1/bots/:nome/executar` (Fase 8).
//!
//! Padrão visual inspirado no OpenBot (nightly-labs/openbot):
//! - Sidebar esquerda com lista de bots disponíveis
//! - Área central de mensagens com bolhas diferenciadas (usuário vs bot)
//! - Input na parte inferior com envio via Enter ou botão
//! - Estados: Loading, Empty, Success, Error, Disabled
//!
//! Consome: `POST /api/v1/bots/:nome/executar` e o fluxo AG-UI de
//! `/api/v1/execucoes/:id/eventos` (fase F3): o texto, as ferramentas, as aprovações e as
//! perguntas do agente aparecem enquanto acontecem. O cockpit é servido pelo próprio gateway,
//! então não há caminho para gateway antigo: um 404 aqui é bot que não existe.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;
use zylos_contrato::robo::Robo;

/// Uma mensagem individual no chat.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
    pub timestamp_ms: u64,
    pub model: Option<String>,
    /// O raciocínio que o modelo mostrou (F37.24), dobrado embaixo do nome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raciocinio: Option<String>,
    /// Versões de resposta do bot (F37.26); vazio em mensagens nunca refeitas.
    #[serde(default)]
    pub versoes: Vec<super::versoes::Versao>,
    /// Índice da versão ativa dentro de `versoes`.
    #[serde(default)]
    pub versao: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    User,
    Bot,
    System,
}

impl MessageRole {
    pub fn label(&self) -> &'static str {
        match self {
            Self::User => crate::t!("Você", "You"),
            Self::Bot => "Bot",
            Self::System => crate::t!("Sistema", "System"),
        }
    }

    #[allow(
        dead_code,
        reason = "classe CSS das bolhas pronta, ainda não aplicada no CSS"
    )]
    pub fn css_class(&self) -> &'static str {
        match self {
            Self::User => "msg-user",
            Self::Bot => "msg-bot",
            Self::System => "msg-system",
        }
    }
}

/// Estado do painel de chat.
#[derive(Debug, Clone, PartialEq)]
pub enum ChatState {
    /// Nenhum bot selecionado ainda.
    Empty,
    /// Aguardando resposta do bot.
    Loading,
    /// Chat ativo com mensagens.
    Active,
    /// Erro de conexão ou API.
    Error(String),
}

/// Entrada de bot disponível na sidebar.
#[derive(Debug, Clone, PartialEq)]
pub struct BotEntry {
    pub name: String,
    pub display_name: String,
    pub provider: String,
    /// O bot está respondendo uma pergunta agora (`estado = "trabalhando"` no gateway).
    pub working: bool,
    /// F49.20: o robô dele.
    pub robo: Robo,
    /// F49.21: id da voz dele.
    pub voz: String,
}

/// Resposta de `GET /api/v1/bots`.
#[derive(Debug, Deserialize)]
struct BotsResp {
    bots: Vec<BotInfo>,
}

#[derive(Debug, Deserialize)]
struct BotInfo {
    nome: String,
    provedor: Option<String>,
    /// Nome para mostrar (do `bot.toml`); ausente = o nome da pasta.
    #[serde(default)]
    nome_exibicao: Option<String>,
    problema: Option<String>,
    /// `trabalhando` ou `ocioso`; ausente em gateway antigo (vira ocioso).
    #[serde(default)]
    estado: Option<String>,
    /// F49.20: `{"forma", "cor"}`; ausente em gateway antigo (vira o automático do nome).
    #[serde(default)]
    robo: serde_json::Value,
    /// F49.21: ausente em gateway antigo.
    #[serde(default)]
    voz: String,
}

/// Bots que podem responder: os com `problema` (sem ALMA.md, sem provedor...) ficam de fora.
fn bots_prontos(r: BotsResp) -> Vec<BotEntry> {
    r.bots
        .into_iter()
        .filter(|b| b.problema.is_none())
        .filter_map(|b| {
            Some(BotEntry {
                robo: super::robo::ler(&b.robo).unwrap_or_else(|| Robo::automatico(&b.nome)),
                display_name: b.nome_exibicao.unwrap_or_else(|| b.nome.clone()),
                name: b.nome,
                voz: b.voz,
                provider: b.provedor?,
                working: b.estado.as_deref() == Some("trabalhando"),
            })
        })
        .collect()
}

/// Lê os bots do gateway.
pub async fn fetch_bots() -> Result<Vec<BotEntry>, String> {
    let r: BotsResp = crate::gateway_http::get_json("/api/v1/bots").await?;
    Ok(bots_prontos(r))
}

/// Agente escolhido e lista de agentes, compartilhados entre o chat e a barra lateral
/// (DESIGN_SYSTEM v2.1 §5.1: os agentes moram na lateral, o chat é uma coluna só).
#[derive(Clone, Copy)]
pub struct ChatCtx {
    pub selected_bot: RwSignal<Option<String>>,
    /// Hora (ms) da mensagem a mostrar quando a conversa carregar (79.9).
    pub ir_para: RwSignal<Option<u64>>,
    /// O botão "Nova conversa" ou o Ctrl+N: o chat começa outra quando terminar de carregar.
    pub pediu_nova: RwSignal<bool>,
    pub bots: RwSignal<Vec<BotEntry>>,
    /// Enquanto a lista não chegou (a tela mostra "carregando", não "nenhum bot").
    pub bots_loading: RwSignal<bool>,
    /// Falha ao ler a lista do gateway.
    pub bots_error: RwSignal<Option<String>>,
}

/// Cria o contexto na raiz do app.
pub fn provide_chat() -> ChatCtx {
    let live = crate::agent_state::use_agent_states();
    let ctx = ChatCtx {
        selected_bot: RwSignal::new(None),
        ir_para: RwSignal::new(None),
        pediu_nova: RwSignal::new(false),
        bots: RwSignal::new(Vec::new()),
        bots_loading: RwSignal::new(true),
        bots_error: RwSignal::new(None),
    };
    provide_context(ctx);
    // F49.20: a tela de escolha gravou outro robô; relê a lista para trocar na hora.
    let troca = window_event_listener_untyped(super::robo::EVENTO_TROCA, move |_| {
        spawn_local(async move {
            if let Ok(list) = fetch_bots().await {
                ctx.bots.set(list);
            }
        });
    });
    on_cleanup(move || troca.remove());
    spawn_local(async move {
        match fetch_bots().await {
            Ok(list) => ctx.bots.set(list),
            Err(e) => ctx
                .bots_error
                .set(Some(crate::ui_error::report("bots", &e))),
        }
        ctx.bots_loading.set(false);
        // O estado trabalhando/ocioso chega ao vivo pelo SSE (`agent_state`). Esta releitura é só
        // reconciliação: corrige a lista e zera o mapa ao vivo com o que o gateway diz agora,
        // para um evento perdido (queda do SSE) não deixar o bot preso em "trabalhando".
        // Falha na releitura mantém a lista anterior, sem acender o erro da tela.
        loop {
            gloo_timers::future::sleep(std::time::Duration::from_secs(BOTS_POLL_SECS)).await;
            if let Ok(list) = fetch_bots().await {
                if let Some(live) = live {
                    live.set(list.iter().map(|b| (b.name.clone(), b.working)).collect());
                }
                if ctx.bots.get_untracked() != list {
                    ctx.bots.set(list);
                }
            }
        }
    });
    ctx
}

/// De quanto em quanto tempo o cockpit reconcilia a lista de bots e o estado ao vivo com o gateway.
const BOTS_POLL_SECS: u64 = 30;

/// Contexto do chat, se o app o criou.
pub fn use_chat() -> Option<ChatCtx> {
    use_context::<ChatCtx>()
}

fn now_ms() -> u64 {
    // `SystemTime::now()` dá panic no wasm ("time not implemented on this platform").
    js_sys::Date::now() as u64
}

// F39.77: duplo clique em "enviar" vira um envio só. A chave de operação junta um prefixo
// sorteado por aba, a contagem de envios aceitos e o hash do pedido: o mesmo pedido repetido
// antes de ser aceito leva a mesma chave, e o gateway não cria duas execuções.
thread_local! {
    static PREFIXO_ENVIO: String = uuid::Uuid::new_v4().simple().to_string();
    static SEQ_ENVIO: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A chave de operação (`Idempotency-Key`) de um envio: `{prefixo}-{seq}-{hash:016x}`,
/// só ASCII visível.
pub(crate) fn chave_envio(prefixo: &str, seq: u64, bot: &str, corpo: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bot.hash(&mut h);
    corpo.hash(&mut h);
    format!("{prefixo}-{seq}-{:016x}", h.finish())
}

/// Para onde vai a resposta do bot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Alvo {
    /// Resposta nova: empurra uma mensagem nova no chat.
    Nova,
    /// Refazer: adiciona uma versão à mensagem de índice `i`.
    Versao(usize),
}

/// Começa uma execução do agente e devolve o id dela.
pub(crate) async fn start_run(
    bot_name: &str,
    task: &str,
    anexos: &[super::anexos::Anexo],
) -> Result<String, String> {
    start_run_com(bot_name, task, anexos, None, None, Vec::new(), false, None).await
}

/// Como [`start_run`], com o modelo e o raciocínio escolhidos no seletor (F37.23, F37.24),
/// o modo de permissão do seletor de modo (F37.4), o histórico da conversa (F37.26), o
/// modo temporário e o id da thread guardada, que vira a conversa da tela (com `true` quando
/// a mensagem foi editada ou refeita).
#[allow(
    clippy::too_many_arguments,
    reason = "cada escolha da caixa de mensagem vai no pedido"
)]
pub(crate) async fn start_run_com(
    bot_name: &str,
    task: &str,
    anexos: &[super::anexos::Anexo],
    escolha: Option<&super::seletor_modelo::EscolhaFixa>,
    modo: Option<&str>,
    historico: Vec<serde_json::Value>,
    temporaria: bool,
    conversa: Option<(&str, bool)>,
) -> Result<String, String> {
    let extras = Extras {
        historico,
        temporaria,
        conversa,
        anotar: false,
        a_partir_de: None,
    };
    let comecou = iniciar_tarefa(bot_name, task, anexos, escolha, modo, extras)
        .await
        .map_err(|r| r.motivo)?;
    match comecou {
        Comecou::Execucao(id) => Ok(id),
        Comecou::Pronta(_) => Err("resposta sem execucao_id".into()),
    }
}

/// O que vai com a tarefa além do texto, do modelo e do modo.
struct Extras<'a> {
    historico: Vec<serde_json::Value>,
    temporaria: bool,
    /// A conversa guardada, e se a resposta é refeita (F71.1).
    conversa: Option<(&'a str, bool)>,
    /// O "anota isso" vai para o caderno, sem chamar modelo (F89.12).
    anotar: bool,
    /// De onde a primeira mensagem herda o resumo (C10).
    a_partir_de: Option<String>,
}

/// Como o gateway recebeu o envio.
enum Comecou {
    Execucao(String),
    /// Respondido na hora, sem execução: o "anota isso" (F89.12).
    Pronta(String),
}

/// Recusa do envio: o motivo para a tela e, quando o gateway manda, as regras mudadas.
struct Recusa {
    motivo: String,
    regras: Option<super::regras_mudadas::RegrasMudadas>,
}

impl Recusa {
    fn de(motivo: impl Into<String>) -> Self {
        Self {
            motivo: motivo.into(),
            regras: None,
        }
    }
}

impl From<String> for Recusa {
    fn from(motivo: String) -> Self {
        Self::de(motivo)
    }
}

async fn iniciar_tarefa(
    bot_name: &str,
    task: &str,
    anexos: &[super::anexos::Anexo],
    escolha: Option<&super::seletor_modelo::EscolhaFixa>,
    modo: Option<&str>,
    extras: Extras<'_>,
) -> Result<Comecou, Recusa> {
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/bots/{}/executar",
        crate::auth::url_encode(bot_name)
    ))?;
    let mut body = super::anexos::corpo_executar(task, anexos);
    if let Some(e) = escolha {
        e.aplicar(&mut body);
    }
    super::seletor_modo::aplicar(modo, &mut body);
    if !extras.historico.is_empty() {
        body["historico"] = serde_json::Value::Array(extras.historico);
    }
    if extras.temporaria {
        body["temporaria"] = serde_json::json!(true);
    }
    if extras.anotar {
        body["anotar"] = serde_json::json!(true);
    }
    if let Some(de) = &extras.a_partir_de {
        body["a_partir_de"] = serde_json::json!(de);
    }
    if let Some((t, refeita)) = extras.conversa {
        body["conversa_id"] = serde_json::json!(format!("tela:{t}"));
        if refeita {
            body["refeita"] = serde_json::json!(true);
        }
    }
    let corpo = serde_json::to_string(&body).map_err(|e| e.to_string())?;
    let seq = SEQ_ENVIO.with(|c| c.get());
    let chave = PREFIXO_ENVIO.with(|p| chave_envio(p, seq, bot_name, &corpo));
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .header("Idempotency-Key", &chave)
        .body(corpo)
        .map_err(|e| format!("request error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("fetch error: {e}"))?;
    if resp.status() == 404 {
        return Err(Recusa::de(crate::tf!(
            "o bot {bot_name} não existe (mais) neste gateway",
            "the bot {bot_name} does not exist (anymore) on this gateway"
        )));
    }
    if resp.status() == 409 {
        let text = resp.text().await.unwrap_or_default();
        if text.contains("operacao-em-andamento") {
            return Err(Recusa::de(
                crate::t!(
                    "este envio já está em andamento",
                    "this send is already in progress"
                )
                .to_string(),
            ));
        }
        return Err(Recusa::de(format!("HTTP 409: {text}")));
    }
    if resp.ok() {
        // Aceito: o próximo envio, mesmo com o texto igual, é outro.
        SEQ_ENVIO.with(|c| c.set(seq + 1));
    }
    if !resp.ok() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        let regras = super::regras_mudadas::ler(&text);
        return Err(Recusa {
            motivo: motivo_da_recusa(status, &text),
            regras,
        });
    }
    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| Recusa::de(format!("json parse: {e}")))?;
    if let Some(resposta) = json["resposta"].as_str() {
        return Ok(Comecou::Pronta(resposta.to_string()));
    }
    json["execucao_id"]
        .as_str()
        .map(|id| Comecou::Execucao(id.to_string()))
        .ok_or_else(|| Recusa::de("resposta sem execucao_id"))
}

/// O que mostrar quando o gateway recusa o envio: o `detail` do problem+json, ou a resposta crua.
fn motivo_da_recusa(status: u16, corpo: &str) -> String {
    serde_json::from_str::<serde_json::Value>(corpo)
        .ok()
        .and_then(|v| v["detail"].as_str().map(str::to_string))
        .filter(|motivo| !motivo.trim().is_empty())
        .unwrap_or_else(|| format!("HTTP {status}: {corpo}"))
}

/// O começo da tarefa de uma pergunta lateral (F37.22).
pub const PREFIXO_LATERAL: &str = "[Pergunta lateral: responda curto e direto, sem usar \
    ferramentas que mudam coisas; isto não faz parte da conversa principal] ";

#[cfg(test)]
mod testes_recusa {
    use super::motivo_da_recusa;

    #[test]
    fn mostra_o_motivo_do_gateway_e_nao_o_json() {
        let corpo =
            r#"{"title":"Histórico inválido","status":422,"detail":"histórico tem 148 turnos"}"#;
        assert_eq!(motivo_da_recusa(422, corpo), "histórico tem 148 turnos");
        assert_eq!(motivo_da_recusa(502, "fora do ar"), "HTTP 502: fora do ar");
    }
}

#[cfg(test)]
mod testes_chave_envio {
    use super::chave_envio;

    #[test]
    fn mesmo_envio_mesma_chave_e_outro_envio_outra() {
        let a = chave_envio("p", 0, "calc", r#"{"tarefa":"oi"}"#);
        assert_eq!(a, chave_envio("p", 0, "calc", r#"{"tarefa":"oi"}"#));
        assert_ne!(a, chave_envio("p", 1, "calc", r#"{"tarefa":"oi"}"#));
        assert_ne!(a, chave_envio("p", 0, "calc", r#"{"tarefa":"olá"}"#));
        assert_ne!(a, chave_envio("p", 0, "outro", r#"{"tarefa":"oi"}"#));
        let longa = chave_envio(
            &uuid::Uuid::new_v4().simple().to_string(),
            u64::MAX,
            "b",
            "ç",
        );
        assert!(longa.len() <= 200);
        assert!(longa.bytes().all(|b| (0x21..=0x7E).contains(&b)), "{longa}");
    }
}

/// `/lado pergunta` ou `/btw pergunta` → a pergunta; outro texto → `None`.
pub fn pergunta_lateral(texto: &str) -> Option<String> {
    let t = texto.trim();
    let (cabeca, resto) = t.split_once(char::is_whitespace)?;
    matches!(cabeca.to_lowercase().as_str(), "/lado" | "/btw")
        .then(|| resto.trim().to_string())
        .filter(|r| !r.is_empty())
}

/// Mensagem guardada no gateway → mensagem do chat (`system` e desconhecidos viram Sistema).
fn to_chat(m: crate::chat_store::StoredMessage) -> ChatMessage {
    let role = match m.role.as_str() {
        "user" => MessageRole::User,
        "assistant" => MessageRole::Bot,
        _ => MessageRole::System,
    };
    // RFC 3339 → ms; se não vier, 0 (a ordem já é a da lista).
    let timestamp_ms = js_sys::Date::parse(&m.created_at);
    ChatMessage {
        role,
        content: m.content,
        timestamp_ms: if timestamp_ms.is_nan() {
            0
        } else {
            timestamp_ms as u64
        },
        model: None,
        raciocinio: None,
        versoes: Vec::new(),
        versao: 0,
    }
}

/// Ausência a partir da qual o chat mostra o resumo ao voltar (F37.22).
pub const AUSENCIA_MS: u64 = 30 * 60 * 1000;

/// Resumo ao voltar (F37.22): se a pessoa ficou fora pelo menos [`AUSENCIA_MS`] e o bot
/// respondeu nesse tempo, (quantas respostas novas, começo da última).
pub fn resumo_ao_voltar(
    msgs: &[ChatMessage],
    visto_ms: u64,
    agora_ms: u64,
) -> Option<(usize, String)> {
    if visto_ms == 0 || agora_ms.saturating_sub(visto_ms) < AUSENCIA_MS {
        return None;
    }
    let novas: Vec<&ChatMessage> = msgs
        .iter()
        .filter(|m| m.role == MessageRole::Bot && m.timestamp_ms > visto_ms)
        .collect();
    let ultima = novas.last()?;
    let mut comeco: String = ultima.content.chars().take(240).collect();
    if ultima.content.chars().count() > 240 {
        comeco.push('…');
    }
    Some((novas.len(), comeco))
}

/// "14:05" no idioma da tela.
fn hora_curta(ms: u64) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    let opcoes = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opcoes, &"hour".into(), &"2-digit".into());
    let _ = js_sys::Reflect::set(&opcoes, &"minute".into(), &"2-digit".into());
    let lingua = if crate::i18n::ingles() {
        "en-US"
    } else {
        "pt-BR"
    };
    d.to_locale_time_string_with_options(lingua, &opcoes)
        .as_string()
        .unwrap_or_default()
}

fn chave_visto(space: &str, bot: &str) -> String {
    format!("zylos.chat.visto.{space}.{bot}")
}

/// Quando a pessoa viu esta conversa pela última vez (ms); 0 se nunca.
fn ler_visto(space: &str, bot: &str) -> u64 {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(&chave_visto(space, bot)).ok().flatten())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

fn marcar_visto(space: &str, bot: &str) {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(&chave_visto(space, bot), &now_ms().to_string());
    }
}

/// Conversa guardada do (Space, bot): id da thread e mensagens; `None` se ainda não começou.
async fn load_conversation(
    space: &str,
    bot: &str,
) -> Result<Option<(String, Vec<ChatMessage>)>, String> {
    let Some(thread) = crate::chat_store::load_thread(space, bot).await? else {
        return Ok(None);
    };
    let msgs = crate::chat_store::load_messages(&thread.id).await?;
    Ok(Some((thread.id, msgs.into_iter().map(to_chat).collect())))
}

/// Id da thread do (Space, bot): a já carregada ou uma nova, criada na primeira mensagem.
async fn ensure_thread(
    current: RwSignal<Option<String>>,
    space: &str,
    bot: &str,
    display: &str,
) -> Option<String> {
    if let Some(id) = current.get_untracked() {
        return Some(id);
    }
    match crate::chat_store::create_thread(space, bot, display).await {
        Ok(t) => {
            current.set(Some(t.id.clone()));
            Some(t.id)
        }
        Err(e) => {
            let _ = crate::ui_error::report("conversa", &e);
            None
        }
    }
}

/// Guarda a mensagem no gateway; falha não interrompe o chat, só acende o aviso. Diz se gravou.
async fn persist(thread: Option<&str>, role: &str, content: &str, warning: RwSignal<bool>) -> bool {
    let ok = match thread {
        Some(id) => match crate::chat_store::save_message(id, role, content).await {
            Ok(()) => true,
            Err(e) => {
                let _ = crate::ui_error::report("conversa", &e);
                false
            }
        },
        None => false,
    };
    if !ok {
        warning.set(true);
    }
    ok
}

/// O bot que entra sozinho no chat: só quando há exatamente um.
pub fn bot_unico(nomes: &[String]) -> Option<String> {
    match nomes {
        [b] => Some(b.clone()),
        _ => None,
    }
}

/// Altura estimada de uma mensagem ainda não medida (px).
const ALTURA_ESTIMADA: f64 = 160.0;
/// A partir de quantas mensagens a lista desenha só o que aparece (F62.6). Abaixo disso
/// desenha tudo, como sempre.
const LIMIAR_LISTA_LONGA: usize = 60;

/// `(início, fim, espaço antes, espaço depois)` das mensagens a desenhar; sem janela (lista
/// curta), todas. Limita à lista de agora (a janela pode ser de antes de ela encolher).
fn faixa(janela: Option<crate::lista_virtual::Janela>, total: usize) -> (usize, usize, f64, f64) {
    match janela {
        Some(j) if total > LIMIAR_LISTA_LONGA => {
            let fim = j.fim.min(total);
            (j.inicio.min(fim), fim, j.espaco_antes, j.espaco_depois)
        }
        _ => (0, total, 0.0, 0.0),
    }
}

/// Componente ChatPanel para o cockpit.
#[component]
pub fn ChatPanel() -> impl IntoView {
    let messages = RwSignal::new(Vec::<ChatMessage>::new());
    let shared = use_chat();
    let state = RwSignal::new(
        if shared.is_some_and(|c| c.selected_bot.get_untracked().is_some()) {
            ChatState::Active
        } else {
            ChatState::Empty
        },
    );
    let selected_bot = shared
        .map(|c| c.selected_bot)
        .unwrap_or_else(|| RwSignal::new(None::<String>));
    let ir_para = shared
        .map(|c| c.ir_para)
        .unwrap_or_else(|| RwSignal::new(None));
    let input_text = RwSignal::new(String::new());
    let bots = shared
        .map(|c| c.bots)
        .unwrap_or_else(|| RwSignal::new(Vec::new()));
    let error_msg = RwSignal::new(None::<String>);
    let regras_mudadas = RwSignal::new(None::<super::regras_mudadas::RegrasMudadas>);
    // Conversa guardada no gateway: uma por (Space, bot).
    let thread_id = RwSignal::new(None::<String>);
    let save_warning = RwSignal::new(false);
    // Execução do agente em andamento (texto, ferramentas, aprovação).
    let live = RwSignal::new(None::<super::execucao_ao_vivo::AoVivo>);
    // Arquivos soltos na tela, que vão com a próxima mensagem (F19.B7).
    let anexos = super::anexos::Anexos::novo();
    // Mensagem do usuário em edição: (índice, texto).
    let editando = RwSignal::new(None::<(usize, String)>);
    // Conversa temporária (F37.26): nada é salvo nem cortado, e o pedido leva "temporaria".
    let temporaria = RwSignal::new(false);
    // 👍, 👎 e correções da conversa aberta (84.8).
    let avaliacoes = super::avaliar_resposta::Avaliacoes::nova();
    Effect::new(move |_| avaliacoes.carregar(thread_id.get()));
    // Muda a cada edição e a cada troca de Temporária: resposta de antes da mudança não entra
    // na tela nem na thread.
    let geracao = RwSignal::new(0u64);
    // Conversa `tela:<thread>` de onde a primeira mensagem da nova conversa parte (C10).
    let herdar_de = RwSignal::new(None::<String>);
    // Modelo e raciocínio escolhidos no chat (F37.23, F37.24), por bot.
    let escolha = super::seletor_modelo::Escolha::nova();
    Effect::new(move |_| escolha.trocar_bot(selected_bot.get()));
    let escolha_modo = super::seletor_modo::EscolhaModo::nova();
    let escolha_fluxo = super::seletor_fluxo::EscolhaFluxo::nova();
    Effect::new(move |_| escolha_modo.trocar_bot(selected_bot.get()));
    // F37.5: a última execução deste chat, para o `/desfazer`.
    let ultima_execucao = RwSignal::new(None::<String>);
    // F37.22: pergunta lateral (pergunta, resposta) e a execução dela; não entram na conversa.
    let lateral = RwSignal::new(None::<(String, Option<String>)>);
    // F37.22: resumo ao voltar (respostas novas, começo da última, desde quando).
    let ao_voltar = RwSignal::new(None::<(usize, String, u64)>);
    // Conversa guardada ainda chegando: mandar agora faria a lista carregada cobrir a pergunta, e
    // a resposta iria para outra conversa. O texto fica no campo até ela chegar.
    let carregando = RwSignal::new(false);
    // A conversa (Space, bot) que está carregada em tela: só ela é marcada como vista.
    let carregada = RwSignal::new(None::<(String, String)>);
    let lateral_vivo = RwSignal::new(None::<super::execucao_ao_vivo::AoVivo>);
    let lateral_rodada = RwSignal::new(0u64);
    Effect::new(move |_| {
        selected_bot.track();
        ultima_execucao.set(None);
        herdar_de.set(None);
    });
    // F37.11: comandos com barra do usuário e do bot selecionado.
    let comandos_usuario = RwSignal::new(Vec::<super::comandos_contexto::ComandoUsuario>::new());
    Effect::new(move |_| {
        let bot = selected_bot.get();
        comandos_usuario.set(Vec::new());
        if let Some(b) = bot {
            spawn_local(async move {
                let cs = super::comandos_contexto::carregar(&b).await;
                if selected_bot.get_untracked().as_deref() == Some(b.as_str()) {
                    comandos_usuario.set(cs);
                }
            });
        }
    });
    let spaces = crate::spaces::use_spaces();
    let active_space = move || {
        spaces
            .map(|s| s.active_id.get_untracked())
            .unwrap_or_else(|| crate::spaces::GENERAL_ID.to_string())
    };

    // Um bot só neste Space: já fica escolhido (quem acabou de instalar não precisa achar a
    // lateral para começar).
    Effect::new(move |_| {
        if selected_bot.get().is_some() {
            return;
        }
        let nomes: Vec<String> = bots
            .get()
            .iter()
            .filter(|b| spaces.map(|s| s.allows(&b.name)).unwrap_or(true))
            .map(|b| b.name.clone())
            .collect();
        if let Some(b) = bot_unico(&nomes) {
            selected_bot.set(Some(b));
        }
    });

    // O erro é da conversa em que aconteceu: trocar de bot ou de Space o tira da tela.
    Effect::new(move |antes: Option<(Option<String>, Option<String>)>| {
        let agora = (selected_bot.get(), spaces.map(|s| s.active_id.get()));
        if antes.is_some_and(|a| a != agora) {
            error_msg.set(None);
            regras_mudadas.set(None);
        }
        agora
    });

    // Trocar de bot ou de Space carrega a conversa daquele par.
    Effect::new(move |_| {
        let bot = selected_bot.get();
        let space = spaces
            .map(|s| s.active_id.get())
            .unwrap_or_else(|| crate::spaces::GENERAL_ID.to_string());
        messages.set(Vec::new());
        thread_id.set(None);
        save_warning.set(false);
        ao_voltar.set(None);
        carregada.set(None);
        herdar_de.set(None);
        carregando.set(bot.is_some());
        let Some(bot) = bot else { return };
        let era_temporaria = temporaria.get_untracked();
        spawn_local(async move {
            let loaded = load_conversation(&space, &bot).await;
            // Descarta o resultado se a seleção mudou enquanto carregava, ou se a pessoa ligou a
            // conversa temporária: a guardada não pode aparecer nela.
            let ainda_atual = selected_bot.get_untracked().as_deref() == Some(bot.as_str())
                && active_space() == space
                && temporaria.get_untracked() == era_temporaria;
            if !ainda_atual {
                return;
            }
            match loaded {
                Ok(Some((id, msgs))) => {
                    let visto = ler_visto(&space, &bot);
                    ao_voltar
                        .set(resumo_ao_voltar(&msgs, visto, now_ms()).map(|(n, t)| (n, t, visto)));
                    // F46.6: resposta que pode ter sido cortada por fechamento do app:
                    // religa o fluxo para gravar a mensagem que ficou faltando.
                    // A marca nasce depois da pergunta gravada: se a última mensagem guardada já é
                    // do bot, a resposta entrou e só a limpeza da marca não chegou a rodar.
                    let respondida = msgs.last().is_some_and(|m| m.role == MessageRole::Bot);
                    if respondida {
                        super::resposta_pendente::limpar(&id);
                    }
                    let pendente = (!respondida)
                        .then(|| super::resposta_pendente::ler(&id, now_ms()))
                        .flatten();
                    if let (Some(run), None) = (pendente, live.get_untracked()) {
                        live.set(Some(super::execucao_ao_vivo::AoVivo::novo(run.clone())));
                        let (espaco, nome, id_run) = (space.clone(), bot.clone(), id.clone());
                        let encerrar = move |fim: super::execucao_ao_vivo::AoVivo| {
                            let answer = fim.texto_final();
                            let pensado =
                                (!fim.raciocinio.trim().is_empty()).then(|| fim.raciocinio.clone());
                            let t = id_run.clone();
                            let guardar = answer.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                if persist(Some(t.as_str()), "assistant", &guardar, save_warning)
                                    .await
                                {
                                    super::resposta_pendente::limpar(&t);
                                }
                            });
                            live.set(None);
                            // Só mostra se a conversa continua em tela: mesmo bot, Space e thread.
                            if selected_bot.get_untracked().as_deref() == Some(nome.as_str())
                                && active_space() == espaco
                                && thread_id.get_untracked().as_deref() == Some(id_run.as_str())
                            {
                                messages.update(|m| {
                                    m.push(ChatMessage {
                                        role: MessageRole::Bot,
                                        content: answer,
                                        timestamp_ms: now_ms(),
                                        // O AoVivo não traz o modelo da execução religada.
                                        model: None,
                                        raciocinio: pensado,
                                        versoes: Vec::new(),
                                        versao: 0,
                                    })
                                });
                                state.set(ChatState::Active);
                            }
                        };
                        if super::execucao_ao_vivo::acompanhar(live, encerrar).is_err() {
                            live.set(None);
                        }
                    }
                    thread_id.set(Some(id));
                    messages.set(msgs);
                    carregada.set(Some((space.clone(), bot.clone())));
                }
                Ok(None) => carregada.set(Some((space.clone(), bot.clone()))),
                Err(e) => {
                    let _ = crate::ui_error::report("conversa", &e);
                }
            }
            carregando.set(false);
            state.set(ChatState::Active);
        });
    });

    // Interruptor de conversa temporária (F37.26): limpa ao ligar, recarrega ao desligar.
    let ligar_temp = move || {
        geracao.update(|g| *g += 1);
        live.set(None);
        error_msg.set(None);
        herdar_de.set(None);
        temporaria.set(true);
        carregando.set(false);
        messages.set(Vec::new());
        thread_id.set(None);
        save_warning.set(false);
        state.set(ChatState::Active);
    };
    let desligar_temp = move || {
        geracao.update(|g| *g += 1);
        live.set(None);
        error_msg.set(None);
        temporaria.set(false);
        let bot = selected_bot.get_untracked();
        let space = active_space();
        messages.set(Vec::new());
        thread_id.set(None);
        save_warning.set(false);
        let Some(bot) = bot else { return };
        carregando.set(true);
        spawn_local(async move {
            let loaded = load_conversation(&space, &bot).await;
            let ainda_atual = selected_bot.get_untracked().as_deref() == Some(bot.as_str())
                && active_space() == space
                && !temporaria.get_untracked();
            if !ainda_atual {
                return;
            }
            match loaded {
                Ok(Some((id, msgs))) => {
                    thread_id.set(Some(id));
                    messages.set(msgs);
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = crate::ui_error::report("conversa", &e);
                }
            }
            carregando.set(false);
            state.set(ChatState::Active);
        });
    };

    // F37.22: a conversa aberta conta como vista (só depois de carregada, para não apagar o
    // "desde quando" antes do resumo ao voltar).
    Effect::new(move |_| {
        let _ = messages.with(Vec::len);
        let Some((space, bot)) = carregada.get() else {
            return;
        };
        // Só a que está em tela: na troca, a nova ainda não terminou de carregar.
        if selected_bot.get_untracked().as_deref() == Some(bot.as_str()) && active_space() == space
        {
            marcar_visto(&space, &bot);
        }
    });

    // O campo de escrever acompanha o texto até o limite do CSS, também quando quem muda o texto é
    // o programa: enviar esvazia o campo, e ele volta a uma linha.
    let campo_ref = NodeRef::<leptos::html::Textarea>::new();
    Effect::new(move |_| {
        input_text.track();
        let Some(campo) = campo_ref.get() else { return };
        // No próximo quadro, com o texto novo já no campo.
        request_animation_frame(move || {
            let estilo = web_sys::HtmlElement::style(&campo);
            let _ = estilo.set_property("height", "auto");
            let altura = campo.scroll_height();
            if altura > 0 && !campo.value().is_empty() {
                let _ = estilo.set_property("height", &format!("{altura}px"));
            }
        });
    });

    // F62.6: a lista segue o fim só quando a pessoa está no fim; quem subiu para ler fica
    // parado mesmo com mensagem crescendo acima; conversa longa desenha só o que aparece.
    let scroll_ref = NodeRef::<leptos::html::Div>::new();
    let coluna_ref = NodeRef::<leptos::html::Div>::new();
    let janela = RwSignal::new(None::<crate::lista_virtual::Janela>);
    let alturas = StoredValue::new(crate::lista_virtual::Alturas::nova(ALTURA_ESTIMADA));
    let rolagem_da_lista = StoredValue::new(crate::lista_virtual::Rolagem::nova());
    let ancora = StoredValue::new(None::<crate::lista_virtual::Ancora>);
    // Nada quando a pessoa já saiu da conversa: o quadro pedido antes ainda chega.
    let caixas = move || {
        let rol = scroll_ref.try_get_untracked().flatten()?;
        Some((rol, coluna_ref.try_get_untracked().flatten()?))
    };
    // Onde a pessoa está e quais mensagens desenhar; não mexe na rolagem.
    let olhar = move || {
        let Some((rol, col)) = caixas() else {
            return;
        };
        let Some(origem) = col.query_selector(".chat2-lista-topo").ok().flatten() else {
            return;
        };
        let caixa = super::rolagem_chat::Caixa::de(&rol);
        let (rolagem, visivel) = caixa.geometria(&origem);
        alturas.with_value(|a| {
            ancora.set_value(crate::lista_virtual::Ancora::de(a, rolagem));
            let nova = (a.len() > LIMIAR_LISTA_LONGA)
                .then(|| crate::lista_virtual::janela(a, rolagem, visivel, visivel));
            let mudou = match (janela.get_untracked(), nova) {
                (Some(x), Some(y)) => (x.inicio, x.fim) != (y.inicio, y.fim),
                (x, y) => x.is_some() != y.is_some(),
            };
            if mudou {
                janela.set(nova);
            }
        });
    };
    // Depois de o DOM mudar: mede, segue o fim ou devolve a âncora ao lugar, e olha de novo.
    let ajustar = move || {
        let Some((rol, col)) = caixas() else {
            return;
        };
        let Some(origem) = col.query_selector(".chat2-lista-topo").ok().flatten() else {
            return;
        };
        let n = messages.with_untracked(Vec::len);
        alturas.update_value(|a| {
            a.ajustar(n);
            for (i, h) in super::rolagem_chat::medidas(&col) {
                a.medir(i, h);
            }
        });
        let caixa = super::rolagem_chat::Caixa::de(&rol);
        match (rolagem_da_lista.get_value().seguir, ancora.get_value()) {
            (crate::lista_virtual::Seguir::Fim, _) => caixa.ao_fim(),
            (crate::lista_virtual::Seguir::Livre, Some(a)) => {
                let (agora, _) = caixa.geometria(&origem);
                let alvo = alturas.with_value(|al| a.rolagem(al));
                caixa.rolar_por(alvo - agora);
            }
            _ => {}
        }
        let (posicao, _) = caixa.geometria(&origem);
        rolagem_da_lista.update_value(|r| r.rolamos(posicao));
        olhar();
    };
    let depois_de_desenhar = move || {
        request_animation_frame(ajustar);
    };
    let ao_rolar = move || {
        let Some((rol, col)) = caixas() else {
            return;
        };
        let Some(origem) = col.query_selector(".chat2-lista-topo").ok().flatten() else {
            return;
        };
        let caixa = super::rolagem_chat::Caixa::de(&rol);
        let (rolagem, _) = caixa.geometria(&origem);
        rolagem_da_lista.update_value(|r| r.evento(rolagem, caixa.no_fim()));
        olhar();
    };
    super::rolagem_chat::ao_rolar(scroll_ref, ao_rolar);
    let rolar_pagina = window_event_listener(leptos::ev::scroll, move |_| ao_rolar());
    on_cleanup(move || rolar_pagina.remove());
    let mensagens_antes = StoredValue::new(0usize);
    Effect::new(move |_| {
        // Mensagem nova da pessoa volta a seguir o fim (ela acabou de mandar).
        let (n, ultima_da_pessoa) = messages.with(|m| {
            (
                m.len(),
                m.last().is_some_and(|x| x.role == MessageRole::User),
            )
        });
        if n > mensagens_antes.get_value() && ultima_da_pessoa {
            rolagem_da_lista.update_value(|r| r.seguir = crate::lista_virtual::Seguir::Fim);
        }
        mensagens_antes.set_value(n);
        // Um pedido de aprovação ou uma pergunta do bot também descem a tela: a caixa de
        // mensagem fica presa embaixo e cobriria o botão de aprovar.
        let pausa = live.with(|l| {
            l.as_ref()
                .is_some_and(|l| l.aprovacao.is_some() || l.pergunta.is_some())
        });
        if pausa {
            rolagem_da_lista.update_value(|r| r.seguir = crate::lista_virtual::Seguir::Fim);
        }
        // 79.9: a mensagem achada na busca vai para o topo, mesmo fora da parte desenhada.
        let achada = ir_para.get_untracked().and_then(|ms| {
            let item = messages.with_untracked(|m| m.iter().position(|x| x.timestamp_ms == ms))?;
            Some((ms, item))
        });
        if let Some((ms, item)) = achada {
            ir_para.set(None);
            rolagem_da_lista.update_value(|r| r.seguir = crate::lista_virtual::Seguir::Livre);
            ancora.set_value(Some(crate::lista_virtual::Ancora { item, dentro: 0.0 }));
            crate::rolar_ate::rolar_ate(format!("chat-msg-{ms}"));
        }
        // A resposta crescendo também mexe nas alturas.
        let _ = live.with(|l| l.as_ref().map(|l| (l.texto.len(), l.ferramentas.len())));
        let _ = janela.get();
        depois_de_desenhar();
    });

    // Comandos com barra: "/projetos" abre a tela em vez de ir para o modelo.
    let sugestao = RwSignal::new(0usize);
    let sugestoes = Memo::new(move |_| {
        crate::comandos::prefixo_digitado(&input_text.get())
            .map(crate::comandos::filtrar)
            .unwrap_or_default()
    });
    // Começa uma conversa nova; com `herdar`, a primeira mensagem leva o resumo da atual.
    let comecar_nova = move |herdar: bool| {
        if carregando.get_untracked() {
            return;
        }
        if matches!(state.get_untracked(), ChatState::Loading) {
            error_msg.set(Some(
                crate::t!(
                    "Espere a resposta terminar para começar outra conversa.",
                    "Wait for the answer to finish before starting another conversation."
                )
                .to_string(),
            ));
            return;
        }
        let focar = || crate::nativo::pedir_abertura("nova-conversa", "foco");
        let (Some(bot_name), Some(antiga)) =
            (selected_bot.get_untracked(), thread_id.get_untracked())
        else {
            return focar();
        };
        if temporaria.get_untracked() || messages.with_untracked(Vec::is_empty) {
            return focar();
        }
        let space = active_space();
        let display = bots
            .get_untracked()
            .iter()
            .find(|b| b.name == bot_name)
            .map(|b| b.display_name.clone())
            .unwrap_or_else(|| bot_name.clone());
        // Nada é enviado enquanto a conversa nova não existe.
        carregando.set(true);
        let minha_geracao = geracao.get_untracked();
        spawn_local(async move {
            let nova = crate::chat_store::thread_nova_no_topo(&space, &bot_name, &display).await;
            // Trocou de bot ou de Space no meio: a tela já é de outra conversa.
            if geracao.get_untracked() != minha_geracao
                || selected_bot.get_untracked().as_deref() != Some(bot_name.as_str())
                || active_space() != space
            {
                return;
            }
            carregando.set(false);
            match nova {
                Ok(nova) => {
                    geracao.update(|g| *g += 1);
                    thread_id.set(Some(nova.id));
                    messages.set(Vec::new());
                    ao_voltar.set(None);
                    ultima_execucao.set(None);
                    error_msg.set(None);
                    live.set(None);
                    save_warning.set(false);
                    herdar_de.set(herdar.then(|| format!("tela:{antiga}")));
                }
                Err(e) => error_msg.set(Some(e)),
            }
            focar();
        });
    };

    if let Some(pediu_nova) = shared.map(|c| c.pediu_nova) {
        Effect::new(move |_| {
            if pediu_nova.get() && !carregando.get() {
                pediu_nova.set(false);
                comecar_nova(false);
            }
        });
    }

    let executar = move |cmd: &crate::comandos::Comando| {
        use crate::comandos::Acao;
        input_text.set(String::new());
        sugestao.set(0);
        match cmd.acao {
            Acao::Tela(tab) => crate::nativo::pedir_abertura("tela", tab.chave()),
            Acao::NovaConversa => comecar_nova(false),
            Acao::ContinuarEmNova => comecar_nova(true),
            Acao::Buscar => crate::nativo::pedir_abertura("paleta", ""),
            Acao::Atalhos => crate::nativo::pedir_abertura("atalhos", ""),
            Acao::Escrever => input_text.set(format!("/{} ", cmd.nome)),
        }
    };

    // Resposta do bot: nova mensagem (Alvo::Nova) ou versão de uma existente (Alvo::Versao).
    let responder = move |texto: String,
                          tarefa: String,
                          anexos: Vec<super::anexos::Anexo>,
                          historico: Vec<serde_json::Value>,
                          alvo: Alvo,
                          manter: Option<usize>,
                          salvar_usuario: bool| {
        let temporario = temporaria.get_untracked();
        let minha_geracao = geracao.get_untracked();
        let text = texto.clone();
        let lista_anexos = anexos;
        let fixa = escolha.agora();
        let modo_fixo = escolha_modo.agora();
        // F50.11: fluxo forçado no seletor (sem escolha, o gateway entende pelo texto).
        let tarefa = super::seletor_fluxo::aplicar(escolha_fluxo.agora().as_deref(), &tarefa);
        let user_texto = match super::anexos::linha_na_conversa(&lista_anexos) {
            Some(l) => format!("{text}\n\n{l}"),
            None => text.clone(),
        };
        // Índice da mensagem do usuário em `messages` (para guardar o histórico antes dela).
        // A mensagem do usuário já está na tela (quem chama põe); aqui só a resposta.
        let Some(bot_name) = selected_bot.get_untracked() else {
            return;
        };
        state.set(ChatState::Loading);
        error_msg.set(None);
        regras_mudadas.set(None);
        let space = active_space();
        let display = bots
            .get_untracked()
            .iter()
            .find(|b| b.name == bot_name)
            .map(|b| b.display_name.clone())
            .unwrap_or_else(|| bot_name.clone());
        spawn_local(async move {
            // Mesma seleção de quando enviou? Senão a resposta só é guardada, não mostrada. Os
            // sinais somem quando a pessoa sai do chat no meio da resposta.
            let ainda_atual = {
                let bot_name = bot_name.clone();
                let space = space.clone();
                std::rc::Rc::new(move || {
                    geracao.try_get_untracked() == Some(minha_geracao)
                        && selected_bot.get_untracked().as_deref() == Some(bot_name.as_str())
                        && active_space() == space
                })
            };
            // Em conversa temporária nada é criado, cortado nem gravado na thread.
            let tid = if temporario {
                None
            } else {
                ensure_thread(thread_id, &space, &bot_name, &display).await
            };
            // Edição e refazer: a thread guardada volta ao ponto da mensagem mexida.
            if let (Some(n), Some(t)) = (manter, tid.as_deref()) {
                // Sem o corte, a resposta nova ficaria depois das velhas na thread guardada.
                if let Err(e) = crate::chat_store::cortar_mensagens(t, n).await {
                    if ainda_atual() {
                        error_msg.set(Some(e.clone()));
                        state.set(ChatState::Error(e));
                    }
                    return;
                }
            }
            if salvar_usuario && !temporario {
                persist(tid.as_deref(), "user", &user_texto, save_warning).await;
            }
            let extras = Extras {
                historico: historico.clone(),
                temporaria: temporario,
                conversa: tid.as_deref().map(|t| (t, manter.is_some())),
                anotar: matches!(alvo, Alvo::Nova) && !temporario,
                a_partir_de: herdar_de
                    .get_untracked()
                    .filter(|_| matches!(alvo, Alvo::Nova)),
            };
            let comecou = iniciar_tarefa(
                &bot_name,
                &tarefa,
                &lista_anexos,
                Some(&fixa),
                modo_fixo.as_deref(),
                extras,
            )
            .await;
            match comecou {
                Ok(Comecou::Pronta(resposta)) => {
                    persist(tid.as_deref(), "assistant", &resposta, save_warning).await;
                    if ainda_atual() {
                        messages.update(|m| {
                            m.push(ChatMessage {
                                role: MessageRole::Bot,
                                content: resposta,
                                timestamp_ms: now_ms(),
                                model: None,
                                raciocinio: None,
                                versoes: Vec::new(),
                                versao: 0,
                            })
                        });
                        state.set(ChatState::Active);
                    }
                }
                Ok(Comecou::Execucao(run_id)) => {
                    herdar_de.set(None);
                    ultima_execucao.set(Some(run_id.clone()));
                    // F46.6: marca a execução em andamento, para religar o fluxo se o
                    // app fechar antes da resposta terminar.
                    if !temporario {
                        if let Some(t) = tid.as_deref() {
                            super::resposta_pendente::marcar(t, &run_id, now_ms());
                        }
                    }
                    live.set(Some(super::execucao_ao_vivo::AoVivo::novo(run_id)));
                    let ainda = ainda_atual.clone();
                    let modelo_usado = fixa.nome.clone();
                    let iniciou = super::execucao_ao_vivo::acompanhar(live, move |fim| {
                        let answer = fim.texto_final();
                        let pensado =
                            (!fim.raciocinio.trim().is_empty()).then(|| fim.raciocinio.clone());
                        let tid = tid.clone();
                        let mostrar = ainda();
                        let guardar = answer.clone();
                        let alvo = alvo;
                        let mesma_geracao = geracao.try_get_untracked() == Some(minha_geracao);
                        wasm_bindgen_futures::spawn_local(async move {
                            if !temporario && mesma_geracao {
                                let gravou =
                                    persist(tid.as_deref(), "assistant", &guardar, save_warning)
                                        .await;
                                // F46.6: a resposta já está na thread; a marca pode sair. Se não
                                // gravou, a marca fica e a próxima abertura tenta de novo.
                                if let (true, Some(t)) = (gravou, tid.as_deref()) {
                                    super::resposta_pendente::limpar(t);
                                }
                            }
                        });
                        live.set(None);
                        if mostrar {
                            match alvo {
                                Alvo::Nova => messages.update(|m| {
                                    m.push(ChatMessage {
                                        role: MessageRole::Bot,
                                        content: answer,
                                        timestamp_ms: now_ms(),
                                        model: modelo_usado.clone(),
                                        raciocinio: pensado,
                                        versoes: Vec::new(),
                                        versao: 0,
                                    })
                                }),
                                Alvo::Versao(i) => messages.update(|m| {
                                    if let Some(msg) =
                                        m.get_mut(i).filter(|x| x.role == MessageRole::Bot)
                                    {
                                        super::versoes::adicionar_versao(
                                            msg,
                                            super::versoes::Versao {
                                                content: answer.clone(),
                                                raciocinio: pensado.clone(),
                                                model: modelo_usado.clone(),
                                            },
                                        );
                                    }
                                }),
                            }
                            state.set(ChatState::Active);
                        }
                    });
                    if let Err(e) = iniciou {
                        live.set(None);
                        error_msg.set(Some(e.clone()));
                        state.set(ChatState::Error(e));
                    }
                }
                Err(recusa) => {
                    if ainda_atual() {
                        error_msg.set(Some(recusa.motivo.clone()));
                        regras_mudadas.set(recusa.regras);
                        state.set(ChatState::Error(recusa.motivo));
                    }
                }
            }
        });
    };

    let handle_send = move || {
        let text = input_text.get_untracked();
        if let Some(cmd) = crate::comandos::exato(&text) {
            executar(cmd);
            return;
        }
        let bot = selected_bot.get_untracked();
        if text.trim().is_empty()
            || bot.is_none()
            || carregando.get_untracked()
            || anexos.ocupado_agora()
        {
            return;
        }
        let bot_name = bot.unwrap();
        // F37.22: `/lado pergunta` (ou `/btw`) responde ao lado, sem entrar na conversa.
        if let Some(pergunta) = pergunta_lateral(&text) {
            input_text.set(String::new());
            // Cada pergunta tem a sua rodada: a resposta de uma antiga não cai na nova.
            let rodada = lateral_rodada.get_untracked() + 1;
            lateral_rodada.set(rodada);
            lateral.set(Some((pergunta.clone(), None)));
            let fixa = escolha.agora();
            spawn_local(async move {
                let tarefa = format!("{PREFIXO_LATERAL}{pergunta}");
                let atual = move || lateral_rodada.try_get_untracked() == Some(rodada);
                let responder = move |t: String| {
                    if atual() {
                        lateral.try_update(|l| {
                            if let Some(x) = l {
                                x.1 = Some(t);
                            }
                        });
                    }
                };
                match start_run_com(
                    &bot_name,
                    &tarefa,
                    &[],
                    Some(&fixa),
                    None,
                    Vec::new(),
                    temporaria.get_untracked(),
                    None,
                )
                .await
                {
                    Ok(id) => {
                        if !atual() {
                            return;
                        }
                        lateral_vivo.try_set(Some(super::execucao_ao_vivo::AoVivo::novo(id)));
                        if let Err(e) =
                            super::execucao_ao_vivo::acompanhar(lateral_vivo, move |fim| {
                                if atual() {
                                    lateral_vivo.try_set(None);
                                }
                                responder(fim.texto_final());
                            })
                        {
                            responder(format!("Não deu para acompanhar a resposta: {e}"));
                        }
                    }
                    Err(e) => responder(crate::ui_error::user_message(&e)),
                }
            });
            return;
        }
        // `/contexto`, `/compactar` e `/ajuda` (F37.6, F37.11) não vão ao bot.
        if let Some(c) = super::comandos_contexto::comando(&text) {
            let sistema = move |conteudo: String| {
                messages.update(|m| {
                    m.push(ChatMessage {
                        role: MessageRole::System,
                        content: conteudo,
                        timestamp_ms: now_ms(),
                        model: None,
                        raciocinio: None,
                        versoes: Vec::new(),
                        versao: 0,
                    })
                })
            };
            messages.update(|m| {
                m.push(ChatMessage {
                    role: MessageRole::User,
                    content: text.clone(),
                    timestamp_ms: now_ms(),
                    model: None,
                    raciocinio: None,
                    versoes: Vec::new(),
                    versao: 0,
                })
            });
            input_text.set(String::new());
            let rodando = live.get_untracked().map(|l| l.execucao_id.clone());
            let id = match c {
                super::comandos_contexto::ComandoContexto::Desfazer
                | super::comandos_contexto::ComandoContexto::Estado => {
                    rodando.or_else(|| ultima_execucao.get_untracked())
                }
                _ => rodando,
            };
            let do_usuario: Vec<(String, String)> = comandos_usuario
                .get_untracked()
                .into_iter()
                .map(|c| (c.nome, c.descricao))
                .collect();
            spawn_local(async move {
                use super::comandos_contexto as cc;
                let resposta = match (c, id) {
                    (cc::ComandoContexto::Ajuda, _) => cc::texto_ajuda(&do_usuario),
                    (_, None) => cc::SEM_EXECUCAO.to_string(),
                    (c, Some(id)) => cc::executar(c, &id).await,
                };
                sistema(resposta);
            });
            return;
        }
        // `/modelo`, `/esforco` e `/modo` (sem tarefa) mexem nos seletores e não vão ao bot.
        let resposta_seletor = super::seletor_modelo::comando(&text)
            .map(|c| escolha.executar(c))
            .or_else(|| super::seletor_modo::comando(&text).map(|c| escolha_modo.executar(c)));
        if let Some(resposta) = resposta_seletor {
            messages.update(|m| {
                m.push(ChatMessage {
                    role: MessageRole::User,
                    content: text.clone(),
                    timestamp_ms: now_ms(),
                    model: None,
                    raciocinio: None,
                    versoes: Vec::new(),
                    versao: 0,
                });
                m.push(ChatMessage {
                    role: MessageRole::System,
                    content: resposta,
                    timestamp_ms: now_ms(),
                    model: None,
                    raciocinio: None,
                    versoes: Vec::new(),
                    versao: 0,
                });
            });
            input_text.set(String::new());
            state.set(ChatState::Active);
            return;
        }
        // F37.11: `/comando args` do usuário vira o texto do comando (a conversa mostra o que
        // foi digitado; o bot recebe o texto expandido).
        let tarefa = super::comandos_contexto::expandir(&text, &comandos_usuario.get_untracked())
            .unwrap_or_else(|| text.clone());
        let lista_anexos = anexos.tirar();
        let historico = messages.with_untracked(|m| super::versoes::historico_ate(m, m.len()));
        let conteudo = match super::anexos::linha_na_conversa(&lista_anexos) {
            Some(l) => format!("{text}\n\n{l}"),
            None => text.clone(),
        };
        messages.update(|m| {
            m.push(ChatMessage {
                role: MessageRole::User,
                content: conteudo,
                timestamp_ms: now_ms(),
                model: None,
                raciocinio: None,
                versoes: Vec::new(),
                versao: 0,
            })
        });
        input_text.set(String::new());
        responder(
            text,
            tarefa,
            lista_anexos,
            historico,
            Alvo::Nova,
            None,
            true,
        );
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        let lista = sugestoes.get_untracked();
        if !lista.is_empty() {
            let n = lista.len();
            let i = sugestao.get_untracked().min(n - 1);
            let tecla = ev.key();
            if let Some(p) = crate::teclado::proximo(&tecla, crate::teclado::Eixo::Vertical, i, n) {
                ev.prevent_default();
                sugestao.set(p);
                return;
            }
            match tecla.as_str() {
                "Tab" | "Enter" if !ev.shift_key() => {
                    ev.prevent_default();
                    executar(lista[i]);
                    return;
                }
                "Escape" => {
                    ev.prevent_default();
                    input_text.set(String::new());
                    return;
                }
                _ => {}
            }
        }
        if ev.key() == "Enter" && !ev.shift_key() {
            ev.prevent_default();
            handle_send();
        }
    };

    // Título e subtítulo da página: nome do Space e quantos agentes têm acesso.
    let space_title = move || {
        spaces
            .and_then(|s| s.active())
            .map(|sp| sp.name)
            .unwrap_or_else(|| crate::t!("Geral", "General").to_string())
    };
    let space_subtitle = move || {
        let n = bots
            .get()
            .iter()
            .filter(|b| spaces.map(|s| s.allows(&b.name)).unwrap_or(true))
            .count();
        match (selected_bot.get(), n) {
            (Some(name), _) => bots
                .get()
                .iter()
                .find(|b| b.name == name)
                .map(|b| crate::tf!("Conversando com {}", "Talking to {}", b.display_name))
                .unwrap_or_default(),
            (None, 1) => crate::t!(
                "1 agente com acesso a este Space",
                "1 agent with access to this Space"
            )
            .to_string(),
            (None, n) => crate::tf!(
                "{n} agentes com acesso a este Space",
                "{n} agents with access to this Space"
            ),
        }
    };

    // Saudação do estado vazio, pela hora local.
    let saudacao = move || {
        let h = js_sys::Date::new_0().get_hours();
        match h {
            5..=11 => crate::t!("Bom dia", "Good morning"),
            12..=17 => crate::t!("Boa tarde", "Good afternoon"),
            _ => crate::t!("Boa noite", "Good evening"),
        }
    };
    let conversa_vazia = move || {
        messages.with(|m| m.is_empty())
            && !matches!(state.get(), ChatState::Loading | ChatState::Error(_))
    };

    // F85.8: as telas ao vivo da conversa ficam aqui, para o filtro que a pessoa mexeu não se
    // perder quando a lista é desenhada de novo.
    let telas = super::telas_do_chat::Telas::default();
    let falar_pela_tela = Callback::new(move |mensagem: String| {
        if matches!(state.get_untracked(), ChatState::Loading) {
            return;
        }
        let rascunho = input_text.get_untracked();
        input_text.set(mensagem);
        handle_send();
        input_text.set(rascunho);
    });
    let lugar_das_telas = move |mensagem: usize| super::telas_do_chat::Lugar {
        telas,
        conversa: thread_id.get_untracked(),
        mensagem,
        bot: selected_bot.get_untracked().unwrap_or_default(),
        falar: falar_pela_tela,
    };

    // Arquivos soltos em qualquer ponto da janela viram anexo enquanto a conversa está
    // aberta, não só em cima da caixa: um aviso flutuante (o "Conectado ao gateway" no canto
    // de baixo) fica fora da conversa e recusaria o arrasto. Escuta na janela e solta ao sair.
    let arrastos = [
        window_event_listener(leptos::ev::dragenter, move |ev| anexos.arrastando(&ev)),
        window_event_listener(leptos::ev::dragover, move |ev| anexos.arrastando(&ev)),
        window_event_listener(leptos::ev::dragleave, move |ev| {
            // Só sai de verdade quando deixa a janela (não ao passar de um elemento a outro).
            if ev.related_target().is_none() {
                anexos.saiu()
            }
        }),
        window_event_listener(leptos::ev::drop, move |ev| anexos.soltou(&ev)),
    ];
    on_cleanup(move || {
        arrastos.into_iter().for_each(|h| h.remove());
    });

    view! {
        <div class="chat2" class:chat2-vazio=conversa_vazia>
            <super::anexos::SoltarAqui estado=anexos />
            <div class="chat2-topo">
                <span class="chat2-space">{move || space_title()}</span>
                <span class="chat2-sub">{move || space_subtitle()}</span>
                // Conversa temporária (F37.26): não fica guardada nem usa memória.
                <button
                    class="chat2-temporaria"
                    aria-pressed=move || temporaria.get().to_string()
                    title={crate::t!("Conversa temporária: não fica guardada", "Temporary conversation: not saved")}
                    on:click=move |_| {
                        if temporaria.get_untracked() { desligar_temp() } else { ligar_temp() }
                    }
                >{crate::t!("Temporária", "Temporary")}</button>
                <super::avaliar_resposta::NaoUsarParaEnsinar avaliacoes=avaliacoes />
            </div>

            <div node_ref=scroll_ref class="chat-messages chat2-rolagem">
                <div node_ref=coluna_ref class="chat2-coluna">
                    {move || temporaria.get().then(|| view! {
                        <div class="chat2-aviso temporaria-aviso" role="status">
                            <span>{crate::t!(
                                "Conversa temporária: não fica guardada e não usa nem grava memória.",
                                "Temporary conversation: not saved and neither uses nor stores memory."
                            )}</span>
                        </div>
                    })}
                    {move || herdar_de.get().map(|_| view! {
                        <div class="chat2-aviso" role="status">
                            <span>{crate::t!(
                                "Conversa nova. O bot vai receber o resumo da anterior com a sua primeira mensagem.",
                                "New conversation. The bot will get a summary of the previous one with your first message."
                            )}</span>
                            <button
                                type="button"
                                on:click=move |_| herdar_de.set(None)
                            >
                                {crate::t!("Começar sem o resumo", "Start without the summary")}
                            </button>
                        </div>
                    })}
                    {move || {
                        let msgs = messages.get();
                        let (bot_display, robo) = selected_bot
                            .get()
                            .and_then(|n| bots.get().into_iter().find(|b| b.name == n))
                            .map(|b| (b.display_name, Some(b.robo)))
                            .unwrap_or_else(|| (MessageRole::Bot.label().to_string(), None));
                        let loading = matches!(state.get(), ChatState::Loading);
                        let editando_agora = editando.get();
                        let total = msgs.len();
                        let (ini, fim, antes, depois) = faixa(janela.get(), total);
                        let itens = msgs.iter().enumerate().skip(ini).take(fim - ini).map(|(i, msg)| {
                            let content = msg.content.clone();
                            let ancora_dom = format!("chat-msg-{}", msg.timestamp_ms);
                            let item = match msg.role {
                                MessageRole::User => {
                                    let em_edicao = editando_agora.as_ref().is_some_and(|(j, _)| *j == i);
                                    // F37.26: editar a mensagem refaz a conversa a partir dela.
                                    let salvar = move || {
                                        let Some((j, novo)) = editando.get_untracked() else { return };
                                        if novo.trim().is_empty() || matches!(state.get_untracked(), ChatState::Loading) { return; }
                                        geracao.update(|g| *g += 1);
                                        let (manter, hist) = messages.with_untracked(|m| {
                                            (super::versoes::guardadas_antes(m, j), super::versoes::historico_ate(m, j))
                                        });
                                        editando.set(None);
                                        messages.update(|m| {
                                            m.truncate(j);
                                            m.push(ChatMessage {
                                                role: MessageRole::User,
                                                content: novo.clone(),
                                                timestamp_ms: now_ms(),
                                                model: None,
                                                raciocinio: None,
                                                versoes: Vec::new(),
                                                versao: 0,
                                            });
                                        });
                                        responder(novo.clone(), novo, Vec::new(), hist, Alvo::Nova, Some(manter), true);
                                    };
                                    if em_edicao {
                                        view! {
                                            <div class="chat2-msg chat2-usuario">
                                                <div class="message-edit chat2-edicao">
                                                    // Sem a classe do campo principal: os testes acham o campo pela classe.
                                                    <textarea
                                                        class="chat2-edicao-texto"
                                                        aria-label={crate::t!("Editar mensagem", "Edit message")}
                                                        prop:value={move || editando.get().map(|(_, t)| t).unwrap_or_default()}
                                                        on:input=move |ev| {
                                                            let t = event_target_value(&ev);
                                                            editando.update(|e| if let Some((j, txt)) = e { if *j == i { *txt = t } });
                                                        }
                                                    />
                                                    <div class="message-actions">
                                                        <button class="btn btn-ghost btn-xs" on:click=move |_| editando.set(None)>{crate::t!("Cancelar", "Cancel")}</button>
                                                        <button class="btn btn-primary btn-xs" on:click=move |_| salvar()>{crate::t!("Salvar e refazer", "Save and redo")}</button>
                                                    </div>
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        let texto = content.clone();
                                        view! {
                                            <div class="chat2-msg chat2-usuario" id=ancora_dom>
                                                <div class="chat2-balao">{content}</div>
                                                {(!loading).then(|| view! {
                                                    <div class="message-actions">
                                                        <button class="btn btn-ghost btn-xs" on:click=move |_| editando.set(Some((i, texto.clone())))>
                                                            {crate::t!("Editar", "Edit")}
                                                        </button>
                                                    </div>
                                                })}
                                            </div>
                                        }.into_any()
                                    }
                                }
                                MessageRole::System => view! {
                                    <div class="chat2-msg chat2-sistema" id=ancora_dom>{content}</div>
                                }.into_any(),
                                MessageRole::Bot => {
                                    let (texto, origens) = super::origens_resposta::separar(&content);
                                    let corpo = {
                                        let origens = origens.clone();
                                        super::telas_do_chat::partes_da_resposta(&texto, true, &lugar_das_telas(i), move |t| {
                                            let html = markdown_seguro(&super::origens_resposta::ligar(t, &origens, i));
                                            view! { <div class="chat2-md" on:click=move |ev| super::origens_resposta::ao_clicar(&ev) inner_html=html></div> }.into_any()
                                        })
                                    };
                                    let pensado = msg.raciocinio.clone();
                                    let modelo = msg.model.clone();
                                    let rotulo = super::versoes::rotulo_versao(msg);
                                    let msg_user = msgs[..i].iter().rposition(|m| m.role == MessageRole::User);
                                    let refazer = msg_user.map(|j| (msgs[j].content.clone(), super::versoes::historico_ate(&msgs, j)));
                                    let manter_i = super::versoes::guardadas_antes(&msgs, i);
                                    let ultima = !loading && super::versoes::ultima_da_conversa(&msgs, i);
                                    // Só a versão mais nova está na conversa guardada, e só ensina com a pergunta antes.
                                    let avaliavel = !loading
                                        && msg.versao + 1 >= msg.versoes.len()
                                        && msgs[..i].iter().rfind(|m| m.role != MessageRole::System).is_some_and(|m| m.role == MessageRole::User)
                                        && thread_id.with(Option::is_some);
                                    view! {
                                        <div class="chat2-msg chat2-agente" id=ancora_dom>
                                            <div class="chat2-autor">
                                                {robo.map(|robo| view! { <super::robo::DesenhoDoRobo robo=robo tamanho=28 /> })}{bot_display.clone()}
                                                {modelo.map(|m| view! { <span class="message-model">{m}</span> })}
                                                {rotulo.map(|rotulo| view! {
                                                    <span class="versao-nav">
                                                        <button
                                                            class="btn btn-ghost btn-xs"
                                                            aria-label=crate::t!("Versão anterior", "Previous version")
                                                            on:click=move |_| messages.update(|m| if let Some(x) = m.get_mut(i) { super::versoes::trocar_versao(x, -1) })
                                                        >{"‹"}</button>
                                                        <span>{rotulo}</span>
                                                        <button
                                                            class="btn btn-ghost btn-xs"
                                                            aria-label=crate::t!("Próxima versão", "Next version")
                                                            on:click=move |_| messages.update(|m| if let Some(x) = m.get_mut(i) { super::versoes::trocar_versao(x, 1) })
                                                        >{"›"}</button>
                                                    </span>
                                                })}
                                            </div>
                                            {pensado.map(|t| view! { <super::execucao_ao_vivo::RaciocinioDobrado texto=t /> })}
                                            {corpo}
                                            <super::origens_resposta::OrigensDaResposta origens resposta=i />
                                            <div class="chat2-resposta-acoes">
                                                {(ultima && refazer.is_some()).then(|| view! {
                                                    <div class="message-actions refazer">
                                                        <button
                                                            class="btn btn-ghost btn-xs"
                                                            on:click=move |_| {
                                                                if let Some((texto, hist)) = &refazer {
                                                                    responder(texto.clone(), texto.clone(), Vec::new(), hist.clone(), Alvo::Versao(i), Some(manter_i), false);
                                                                }
                                                            }
                                                        >{crate::t!("Refazer", "Redo")}</button>
                                                    </div>
                                                })}
                                                {avaliavel.then(|| view! {
                                                    <super::avaliar_resposta::BotoesDaResposta
                                                        avaliacoes=avaliacoes posicao=manter_i texto=content.clone()
                                                    />
                                                })}
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                            };
                            view! { <div class="chat2-item" data-i=i.to_string()>{item}</div> }
                        }).collect_view();
                        view! {
                            <div class="chat2-lista-topo" style:height=format!("{antes}px")></div>
                            {itens}
                            <div class="chat2-lista-fundo" style:height=format!("{depois}px")></div>
                        }
                    }}

                    <super::execucao_ao_vivo::PainelAoVivo
                        estado=live
                        telas=Signal::derive(move || lugar_das_telas(messages.with(Vec::len)))
                    />

                    {move || (matches!(state.get(), ChatState::Loading) && live.with(|l| l.as_ref().is_none_or(|l| l.texto.is_empty() && l.ferramentas.is_empty()))).then(|| view! {
                        <div class="typing-indicator chat2-pensando">
                            <div class="typing-dots">
                                <div class="typing-dot"></div>
                                <div class="typing-dot"></div>
                                <div class="typing-dot"></div>
                            </div>
                            <span>{crate::t!("Pensando...", "Thinking...")}</span>
                        </div>
                    })}

                    // Aprovações HITL pendentes inline no chat (ADR-001)
                    <super::hitl_approval_panel::InlineApprovals />
                    // Computador do agente inline (ADR-003)
                    <super::inline_computer::InlineComputers />
                    // Processos que os bots deixaram rodando (F37.14)
                    <super::processos_fundo::ProcessosFundo />
                    // Perguntas dos servidores MCP (F37.16) e prévia do app (F37.22): os cartões
                    // vêm do módulo extras, carregado só quando há algo pendente.
                    <super::cartoes_chat::CartoesChat />
                </div>
            </div>

            <div class="chat2-base">
                <div class="chat2-coluna">
                    <h1 class="chat2-saudacao">{move || saudacao()}</h1>
                    // O erro fica junto da caixa de mensagem, sempre visível: numa conversa longa o
                    // topo da lista está fora da tela, e a lista não pode sumir por causa dele.
                    {move || error_msg.get().map(|erro| view! {
                        <div class="chat2-aviso" role="alert">
                            <i class="ph ph-warning-circle" aria-hidden="true"></i>
                            <span>{erro}</span>
                            {move || regras_mudadas.get().map(|regras| view! {
                                <super::regras_mudadas::BotaoAceitarRegras
                                    regras=regras
                                    aceitou=Callback::new(move |_| {
                                        error_msg.set(None);
                                        regras_mudadas.set(None);
                                        state.set(ChatState::Active);
                                    })
                                    falhou=Callback::new(move |e: String| {
                                        error_msg.set(Some(e));
                                        // O que foi visto não vale mais: o próximo envio mostra de novo.
                                        regras_mudadas.set(None);
                                    })
                                />
                            })}
                            <button class="chat2-link" on:click=move |_| {
                                error_msg.set(None);
                                regras_mudadas.set(None);
                            }>{crate::t!("Fechar", "Close")}</button>
                        </div>
                    })}
                    {move || save_warning.get().then(|| view! {
                        <div class="chat2-aviso" role="status">
                            <span>{crate::t!("Não foi possível guardar esta conversa no gateway. Ela some ao recarregar.", "Could not save this conversation on the gateway. It disappears on reload.")}</span>
                        </div>
                    })}
                    {move || selected_bot.get().is_some().then(|| view! {
                        <super::seletor_modelo::SeletorModelo escolha=escolha />
                        <super::seletor_modo::SeletorModo escolha=escolha_modo />
                        <super::seletor_fluxo::SeletorFluxo escolha=escolha_fluxo />
                    })}
                    {move || ao_voltar.get().map(|(n, comeco, desde)| {
                        let hora = hora_curta(desde);
                        let pedido = crate::tf!(
                            "/lado Resuma em poucas linhas o que aconteceu nesta conversa desde {hora}.",
                            "/btw Summarize in a few lines what happened in this conversation since {hora}."
                        );
                        view! {
                            <aside class="chat-lateral chat-ao-voltar" aria-live="polite">
                                <header>
                                    <span>{crate::tf!(
                                        "Enquanto você esteve fora: {n} resposta(s) nova(s) desde {hora}.",
                                        "While you were away: {n} new answer(s) since {hora}."
                                    )}</span>
                                    <button class="btn-link" type="button" on:click=move |_| {
                                        input_text.set(pedido.clone());
                                        ao_voltar.set(None);
                                    }>
                                        {crate::t!("pedir resumo", "ask for a summary")}
                                    </button>
                                    <button class="btn-link" on:click=move |_| ao_voltar.set(None)>
                                        {crate::t!("fechar", "close")}
                                    </button>
                                </header>
                                <p>{comeco}</p>
                            </aside>
                        }
                    })}
                    {move || lateral.get().map(|(p, r)| view! {
                        <aside class="chat-lateral" aria-live="polite">
                            <header>
                                <span>{format!("Pergunta lateral: {p}")}</span>
                                <button class="btn-link" on:click=move |_| lateral.set(None)>
                                    {crate::t!("fechar", "close")}
                                </button>
                            </header>
                            <p>{r.unwrap_or_else(|| crate::t!("pensando…", "thinking…").to_string())}</p>
                        </aside>
                    })}
                    {move || selected_bot.get().is_some().then(|| view! {
                        <super::barra_status::BarraStatus
                            escolha=escolha
                            ultima=ultima_execucao
                            rodando=Signal::derive(move || live.with(|l| l.is_some()))
                        />
                        <super::revisao_diff::RevisaoDiff
                            execucao=Signal::derive(move || {
                                if live.with(|l| l.is_some()) { None } else { ultima_execucao.get() }
                            })
                            texto=input_text
                        />
                    })}
                    <div class="chat2-caixa">
                        {move || {
                            let lista = sugestoes.get();
                            (!lista.is_empty()).then(|| {
                                let en = crate::i18n::ingles();
                                let atual = sugestao.get().min(lista.len() - 1);
                                view! {
                                    <ul id="chat-comandos" class="chat2-comandos" role="listbox" aria-label={crate::t!("Comandos", "Commands")}>
                                        {lista.into_iter().enumerate().map(|(i, cmd)| view! {
                                            <li id=format!("chat-comando-{i}") role="option" aria-selected={(i == atual).to_string()}
                                                class:ativo={i == atual}
                                                on:mousedown=move |ev| { ev.prevent_default(); executar(cmd); }
                                                on:mouseenter=move |_| sugestao.set(i)>
                                                <span class="chat2-comando-nome">{format!("/{}", cmd.nome)}</span>
                                                <span class="chat2-comando-desc">{cmd.descricao(en)}</span>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }
                            })
                        }}
                        <super::anexos::ListaAnexos estado=anexos />
                        <textarea
                            node_ref=campo_ref
                            class="chat-textarea chat2-texto"
                            aria-label={crate::t!("Mensagem para o agente", "Message to the agent")}
                            placeholder={move || if selected_bot.get().is_some() {
                                crate::t!("Escreva sua mensagem", "Write your message")
                            } else {
                                crate::t!("Escolha um agente abaixo para começar", "Pick an agent below to start")
                            }}
                            rows="1"
                            aria-autocomplete="list"
                            aria-controls=move || sugestoes.with(|s| !s.is_empty()).then_some("chat-comandos")
                            aria-activedescendant=move || {
                                let n = sugestoes.with(Vec::len);
                                (n > 0).then(|| format!("chat-comando-{}", sugestao.get().min(n - 1)))
                            }
                            prop:value={move || input_text.get()}
                            on:input=move |ev| {
                                input_text.set(event_target_value(&ev));
                                sugestao.set(0);
                            }
                            on:keydown=handle_keydown
                            // Sem agente escolhido o campo continua ativo: dá para digitar, usar
                            // os comandos com barra e soltar arquivos (um campo desativado recusa
                            // o arrasto do disco). Enviar é que espera o agente.
                            disabled={move || matches!(state.get(), ChatState::Loading)}
                        />
                        <div class="chat2-acoes">
                            <label class="chat2-agente-escolha">
                                <i class="ph ph-robot" aria-hidden="true"></i>
                                <select
                                    aria-label={crate::t!("Agente", "Agent")}
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        selected_bot.set((!v.is_empty()).then_some(v));
                                    }
                                >
                                    <option value="" selected=move || selected_bot.get().is_none()>
                                        {move || if bots.get().is_empty() {
                                            match shared.and_then(|c| c.bots_error.get()) {
                                                Some(_) => crate::t!("Sem agentes (erro ao ler)", "No agents (read error)").to_string(),
                                                None => crate::t!("Nenhum agente", "No agents").to_string(),
                                            }
                                        } else {
                                            crate::t!("Escolher agente", "Choose agent").to_string()
                                        }}
                                    </option>
                                    {move || {
                                        let spaces = crate::spaces::use_spaces();
                                        bots.get().into_iter().filter(|b| spaces.map(|s| s.allows(&b.name)).unwrap_or(true)).map(|b| {
                                            let n = b.name.clone();
                                            let n2 = b.name.clone();
                                            view! { <option value=n selected=move || selected_bot.get().as_deref() == Some(n2.as_str())>{b.display_name}</option> }
                                        }).collect_view()
                                    }}
                                </select>
                            </label>
                            <super::anexos::BotaoAnexar estado=anexos />
                            <super::ditado::Ditado
                                texto=input_text
                                desligado=Signal::derive(move || matches!(state.get(), ChatState::Loading))
                            />
                            <button
                                class="chat-send-btn chat2-enviar"
                                aria-label={crate::t!("Enviar", "Send")}
                                title={crate::t!("Enviar (Enter)", "Send (Enter)")}
                                on:click=move |_| handle_send()
                                disabled={move || selected_bot.get().is_none() || carregando.get() || matches!(state.get(), ChatState::Loading) || anexos.ocupado() || input_text.get().trim().is_empty()}
                            ><i class="ph ph-arrow-up" aria-hidden="true"></i></button>
                        </div>
                    </div>
                    <p class="chat2-rodape">{crate::t!("Enter envia, Shift+Enter quebra a linha, / mostra os comandos. Solte arquivos aqui para anexar.", "Enter sends, Shift+Enter adds a line, / shows commands. Drop files here to attach.")}</p>
                </div>
            </div>
        </div>
    }
}

/// Markdown da resposta do agente em HTML. O HTML cru que vier do modelo vira texto (não
/// vira tag), e links ficam só com esquemas seguros: o resultado vai para `inner_html`.
pub(crate) fn markdown_seguro(md: &str) -> String {
    use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag};
    let mut op = Options::empty();
    op.insert(Options::ENABLE_STRIKETHROUGH);
    op.insert(Options::ENABLE_TABLES);
    op.insert(Options::ENABLE_TASKLISTS);
    let seguro = |u: &CowStr| {
        let l = u.trim().to_ascii_lowercase();
        l.starts_with("http://")
            || l.starts_with("https://")
            || l.starts_with("mailto:")
            || l.starts_with('#')
    };
    let eventos = Parser::new_ext(md, op).map(|e| match e {
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) if !seguro(&dest_url) => Event::Start(Tag::Link {
            link_type,
            dest_url: CowStr::Borrowed("#"),
            title,
            id,
        }),
        Event::Start(Tag::Image { dest_url, .. }) => Event::Text(dest_url),
        Event::End(pulldown_cmark::TagEnd::Image) => Event::Text(CowStr::Borrowed("")),
        outro => outro,
    });
    let mut s = String::new();
    html::push_html(&mut s, eventos);
    s
}

#[cfg(test)]
mod testes_bots {
    use super::*;

    #[test]
    fn markdown_vira_html_sem_html_cru() {
        let h = markdown_seguro("**oi**\n\n1. um\n\n<script>alert(1)</script>\n\n[x](javascript:alert(1)) [y](https://a.b)");
        assert!(h.contains("<strong>oi</strong>"));
        assert!(h.contains("<ol>"));
        assert!(!h.contains("<script>"), "{h}");
        assert!(!h.contains("javascript:"), "{h}");
        assert!(h.contains("href=\"https://a.b\""));
    }

    #[test]
    fn resumo_ao_voltar_so_depois_de_ausencia_e_com_resposta_nova() {
        let m = |role, t: u64, c: &str| ChatMessage {
            role,
            content: c.into(),
            timestamp_ms: t,
            model: None,
            raciocinio: None,
            versoes: Vec::new(),
            versao: 0,
        };
        let visto = 1_000_000;
        let agora = visto + AUSENCIA_MS + 1;
        let msgs = vec![
            m(MessageRole::Bot, visto - 1, "velha"),
            m(MessageRole::User, visto + 5, "oi"),
            m(MessageRole::Bot, visto + 10, "nova 1"),
            m(MessageRole::Bot, visto + 20, &"x".repeat(300)),
        ];
        let (n, comeco) = resumo_ao_voltar(&msgs, visto, agora).unwrap();
        assert_eq!(n, 2);
        assert_eq!(comeco.chars().count(), 241);
        assert!(resumo_ao_voltar(&msgs, visto, visto + 60_000).is_none());
        assert!(resumo_ao_voltar(&msgs, 0, agora).is_none());
        assert!(resumo_ao_voltar(&msgs[..2], visto, agora).is_none());
        // Mensagem no exato instante visto não é nova.
        let igual = vec![m(MessageRole::Bot, visto, "vista")];
        assert!(resumo_ao_voltar(&igual, visto, agora).is_none());
    }

    #[test]
    fn pergunta_lateral_so_com_texto() {
        assert_eq!(
            pergunta_lateral("/btw o que é X?").as_deref(),
            Some("o que é X?")
        );
        assert_eq!(pergunta_lateral("/Lado  isso"), Some("isso".into()));
        assert_eq!(pergunta_lateral("/lado"), None);
        assert_eq!(pergunta_lateral("lado x"), None);
    }

    #[test]
    fn so_um_bot_entra_sozinho() {
        assert_eq!(bot_unico(&["analista".into()]).as_deref(), Some("analista"));
        assert_eq!(bot_unico(&[]), None);
        assert_eq!(bot_unico(&["a".into(), "b".into()]), None);
    }

    #[test]
    fn so_bots_sem_problema_viram_agentes() {
        let r: BotsResp = serde_json::from_str(
            r#"{"bots":[
                {"nome":"vigia","provedor":"anthropic","modelo":"m","problema":null},
                {"nome":"sem-alma","provedor":null,"modelo":null,"problema":"falta o arquivo ALMA.md"}
            ]}"#,
        )
        .unwrap();
        let l = bots_prontos(r);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].name, "vigia");
        assert_eq!(l[0].provider, "anthropic");
        assert!(!l[0].working, "gateway antigo (sem estado) = ocioso");
        assert_eq!(l[0].display_name, "vigia", "sem nome_exibicao: o da pasta");
    }

    #[test]
    fn nome_de_exibicao_vem_do_gateway() {
        let r: BotsResp = serde_json::from_str(
            r#"{"bots":[
                {"nome":"vigia","provedor":"anthropic","modelo":"m","problema":null,"nome_exibicao":"Vigia da Noite"}
            ]}"#,
        )
        .unwrap();
        let l = bots_prontos(r);
        assert_eq!(l[0].name, "vigia", "o identificador não muda");
        assert_eq!(l[0].display_name, "Vigia da Noite");
    }

    #[test]
    fn estado_trabalhando_vira_working() {
        let r: BotsResp = serde_json::from_str(
            r#"{"bots":[
                {"nome":"vigia","provedor":"anthropic","modelo":"m","problema":null,"estado":"trabalhando"},
                {"nome":"arq","provedor":"openai","modelo":"m","problema":null,"estado":"ocioso"}
            ]}"#,
        )
        .unwrap();
        let l = bots_prontos(r);
        assert!(l[0].working);
        assert!(!l[1].working);
    }
}
