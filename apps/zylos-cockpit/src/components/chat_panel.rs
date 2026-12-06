//! Chat Panel — Interface de conversa com bots via `/api/v1/bots/:nome/perguntar` (Fase 8).
//!
//! Padrão visual inspirado no OpenBot (nightly-labs/openbot):
//! - Sidebar esquerda com lista de bots disponíveis
//! - Área central de mensagens com bolhas diferenciadas (usuário vs bot)
//! - Input na parte inferior com envio via Enter ou botão
//! - Estados: Loading, Empty, Success, Error, Disabled
//!
//! Consome: `POST /api/v1/bots/:nome/executar` e o fluxo AG-UI de
//! `/api/v1/execucoes/:id/eventos` (fase F3): o texto, as ferramentas, as aprovações e as
//! perguntas do agente aparecem enquanto acontecem. Gateway antigo (sem `executar`) cai para
//! `POST /api/v1/bots/:nome/perguntar`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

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

    #[allow(dead_code)]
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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BotEntry {
    pub name: String,
    pub display_name: String,
    pub provider: String,
    /// O bot está respondendo uma pergunta agora (`estado = "trabalhando"` no gateway).
    #[serde(default)]
    pub working: bool,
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
}

/// Bots que podem responder: os com `problema` (sem ALMA.md, sem provedor...) ficam de fora.
fn bots_prontos(r: BotsResp) -> Vec<BotEntry> {
    r.bots
        .into_iter()
        .filter(|b| b.problema.is_none())
        .filter_map(|b| {
            Some(BotEntry {
                display_name: b.nome_exibicao.unwrap_or_else(|| b.nome.clone()),
                name: b.nome,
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
        bots: RwSignal::new(Vec::new()),
        bots_loading: RwSignal::new(true),
        bots_error: RwSignal::new(None),
    };
    provide_context(ctx);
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

/// Iniciais para o avatar (até duas letras, maiúsculas).
pub fn initials(name: &str) -> String {
    name.chars().take(2).collect::<String>().to_uppercase()
}

fn now_ms() -> u64 {
    // `SystemTime::now()` dá panic no wasm ("time not implemented on this platform").
    js_sys::Date::now() as u64
}

pub(crate) async fn send_question(bot_name: &str, question: &str) -> Result<String, String> {
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/bots/{}/perguntar",
        crate::auth::url_encode(bot_name)
    ))?;
    let body = serde_json::json!({ "pergunta": question });
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&body).map_err(|e| e.to_string())?)
        .map_err(|e| format!("request error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("fetch error: {e}"))?;

    if !resp.ok() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("HTTP {}: {}", status, text));
    }

    let json: serde_json::Value = resp.json().await.map_err(|e| format!("json parse: {e}"))?;
    json.get("resposta")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| {
            crate::t!(
                "Resposta sem campo 'resposta'",
                "Answer without the 'resposta' field"
            )
            .into()
        })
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

/// Começa uma execução do agente; `Ok(None)` = gateway sem `executar` (use `perguntar`).
pub(crate) async fn start_run(
    bot_name: &str,
    task: &str,
    anexos: &[super::anexos::Anexo],
) -> Result<Option<String>, String> {
    start_run_com(bot_name, task, anexos, None, None, Vec::new(), false).await
}

/// Como [`start_run`], com o modelo e o raciocínio escolhidos no seletor (F37.23, F37.24),
/// o modo de permissão do seletor de modo (F37.4), o histórico da conversa (F37.26) e o
/// modo temporário.
pub(crate) async fn start_run_com(
    bot_name: &str,
    task: &str,
    anexos: &[super::anexos::Anexo],
    escolha: Option<&super::seletor_modelo::EscolhaFixa>,
    modo: Option<&str>,
    historico: Vec<serde_json::Value>,
    temporaria: bool,
) -> Result<Option<String>, String> {
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/bots/{}/executar",
        crate::auth::url_encode(bot_name)
    ))?;
    let mut body = super::anexos::corpo_executar(task, anexos);
    if let Some(e) = escolha {
        e.aplicar(&mut body);
    }
    super::seletor_modo::aplicar(modo, &mut body);
    if !historico.is_empty() {
        body["historico"] = serde_json::Value::Array(historico);
    }
    if temporaria {
        body["temporaria"] = serde_json::json!(true);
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
    if resp.status() == 404 || resp.status() == 405 {
        return Ok(None);
    }
    if resp.status() == 409 {
        let text = resp.text().await.unwrap_or_default();
        if text.contains("operacao-em-andamento") {
            return Err(crate::t!(
                "este envio já está em andamento",
                "this send is already in progress"
            )
            .to_string());
        }
        return Err(format!("HTTP 409: {text}"));
    }
    if resp.ok() {
        // Aceito: o próximo envio, mesmo com o texto igual, é outro.
        SEQ_ENVIO.with(|c| c.set(seq + 1));
    }
    if !resp.ok() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("HTTP {status}: {text}"));
    }
    let json: serde_json::Value = resp.json().await.map_err(|e| format!("json parse: {e}"))?;
    json["execucao_id"]
        .as_str()
        .map(|s| Some(s.to_string()))
        .ok_or_else(|| "resposta sem execucao_id".into())
}

/// O começo da tarefa de uma pergunta lateral (F37.22).
pub const PREFIXO_LATERAL: &str = "[Pergunta lateral: responda curto e direto, sem usar \
    ferramentas que mudam coisas; isto não faz parte da conversa principal] ";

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

/// Guarda a mensagem no gateway; falha não interrompe o chat, só acende o aviso.
async fn persist(thread: Option<&str>, role: &str, content: &str, warning: RwSignal<bool>) {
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
}

/// O bot que entra sozinho no chat: só quando há exatamente um.
pub fn bot_unico(nomes: &[String]) -> Option<String> {
    match nomes {
        [b] => Some(b.clone()),
        _ => None,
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
    let input_text = RwSignal::new(String::new());
    let bots = shared
        .map(|c| c.bots)
        .unwrap_or_else(|| RwSignal::new(Vec::new()));
    let error_msg = RwSignal::new(None::<String>);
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
    // Muda a cada edição e a cada troca de Temporária: resposta de antes da mudança não entra
    // na tela nem na thread.
    let geracao = RwSignal::new(0u64);
    // Modelo e raciocínio escolhidos no chat (F37.23, F37.24), por bot.
    let escolha = super::seletor_modelo::Escolha::nova();
    Effect::new(move |_| escolha.trocar_bot(selected_bot.get()));
    let escolha_modo = super::seletor_modo::EscolhaModo::nova();
    Effect::new(move |_| escolha_modo.trocar_bot(selected_bot.get()));
    // F37.5: a última execução deste chat, para o `/desfazer`.
    let ultima_execucao = RwSignal::new(None::<String>);
    // F37.22: pergunta lateral (pergunta, resposta) e a execução dela; não entram na conversa.
    let lateral = RwSignal::new(None::<(String, Option<String>)>);
    // F37.22: resumo ao voltar (respostas novas, começo da última, desde quando).
    let ao_voltar = RwSignal::new(None::<(usize, String, u64)>);
    // A conversa (Space, bot) que está carregada em tela: só ela é marcada como vista.
    let carregada = RwSignal::new(None::<(String, String)>);
    let lateral_vivo = RwSignal::new(None::<super::execucao_ao_vivo::AoVivo>);
    let lateral_rodada = RwSignal::new(0u64);
    Effect::new(move |_| {
        selected_bot.track();
        ultima_execucao.set(None);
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
        let Some(bot) = bot else { return };
        spawn_local(async move {
            let loaded = load_conversation(&space, &bot).await;
            // Descarta o resultado se a seleção mudou enquanto carregava.
            let ainda_atual = selected_bot.get_untracked().as_deref() == Some(bot.as_str())
                && active_space() == space;
            if !ainda_atual {
                return;
            }
            match loaded {
                Ok(Some((id, msgs))) => {
                    let visto = ler_visto(&space, &bot);
                    ao_voltar
                        .set(resumo_ao_voltar(&msgs, visto, now_ms()).map(|(n, t)| (n, t, visto)));
                    thread_id.set(Some(id));
                    messages.set(msgs);
                    carregada.set(Some((space.clone(), bot.clone())));
                }
                Ok(None) => carregada.set(Some((space.clone(), bot.clone()))),
                Err(e) => {
                    let _ = crate::ui_error::report("conversa", &e);
                }
            }
            state.set(ChatState::Active);
        });
    });

    // Interruptor de conversa temporária (F37.26): limpa ao ligar, recarrega ao desligar.
    let ligar_temp = move || {
        geracao.update(|g| *g += 1);
        live.set(None);
        temporaria.set(true);
        messages.set(Vec::new());
        thread_id.set(None);
        save_warning.set(false);
        state.set(ChatState::Active);
    };
    let desligar_temp = move || {
        geracao.update(|g| *g += 1);
        live.set(None);
        temporaria.set(false);
        let bot = selected_bot.get_untracked();
        let space = active_space();
        messages.set(Vec::new());
        thread_id.set(None);
        save_warning.set(false);
        let Some(bot) = bot else { return };
        spawn_local(async move {
            let loaded = load_conversation(&space, &bot).await;
            let ainda_atual = selected_bot.get_untracked().as_deref() == Some(bot.as_str())
                && active_space() == space;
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

    // Scroll to bottom when messages change
    let scroll_ref = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        let _ = messages.get(); // trigger on change
                                // Um pedido de aprovação ou uma pergunta do bot também descem a tela: a caixa de
                                // mensagem fica presa embaixo e cobriria o botão de aprovar.
        let _ = live.with(|l| {
            l.as_ref()
                .map(|l| (l.aprovacao.is_some(), l.pergunta.is_some()))
        });
        if let Some(el) = scroll_ref.get() {
            el.set_scroll_top(el.scroll_height());
        }
        // Na casca v2.1 quem rola é a página, não a lista.
        if let Some(w) = web_sys::window() {
            let fim = w
                .document()
                .and_then(|d| d.document_element())
                .map(|e| e.scroll_height())
                .unwrap_or(0);
            w.scroll_to_with_x_and_y(0.0, f64::from(fim));
        }
    });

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
        let space = active_space();
        let display = bots
            .get_untracked()
            .iter()
            .find(|b| b.name == bot_name)
            .map(|b| b.display_name.clone())
            .unwrap_or_else(|| bot_name.clone());
        spawn_local(async move {
            // Mesma seleção de quando enviou? Senão a resposta só é guardada, não mostrada.
            let ainda_atual = {
                let bot_name = bot_name.clone();
                let space = space.clone();
                std::rc::Rc::new(move || {
                    selected_bot.get_untracked().as_deref() == Some(bot_name.as_str())
                        && active_space() == space
                        && geracao.get_untracked() == minha_geracao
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
            let hist = historico.clone();
            match start_run_com(
                &bot_name,
                &tarefa,
                &lista_anexos,
                Some(&fixa),
                modo_fixo.as_deref(),
                hist,
                temporario,
            )
            .await
            {
                Ok(Some(run_id)) => {
                    ultima_execucao.set(Some(run_id.clone()));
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
                        let mesma_geracao = geracao.get_untracked() == minha_geracao;
                        wasm_bindgen_futures::spawn_local(async move {
                            if !temporario && mesma_geracao {
                                persist(tid.as_deref(), "assistant", &guardar, save_warning).await;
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
                    return;
                }
                // Gateway antigo, sem `executar`: o `perguntar` não leva arquivos.
                Ok(None) if !lista_anexos.is_empty() => {
                    let e = crate::t!(
                        "este gateway não aceita anexos; atualize o Zylos",
                        "this gateway does not accept attachments; update Zylos"
                    )
                    .to_string();
                    if ainda_atual() {
                        error_msg.set(Some(e.clone()));
                        state.set(ChatState::Error(e));
                    }
                    return;
                }
                Ok(None) => {}
                Err(e) => {
                    if ainda_atual() {
                        error_msg.set(Some(e.clone()));
                        state.set(ChatState::Error(e));
                    }
                    return;
                }
            }
            match send_question(&bot_name, &text).await {
                Ok(answer) => {
                    if !temporario && geracao.get_untracked() == minha_geracao {
                        persist(tid.as_deref(), "assistant", &answer, save_warning).await;
                    }
                    if ainda_atual() {
                        match alvo {
                            Alvo::Nova => {
                                let bot_msg = ChatMessage {
                                    role: MessageRole::Bot,
                                    content: answer,
                                    timestamp_ms: now_ms(),
                                    model: None,
                                    raciocinio: None,
                                    versoes: Vec::new(),
                                    versao: 0,
                                };
                                messages.update(|m| m.push(bot_msg));
                            }
                            Alvo::Versao(i) => messages.update(|m| {
                                if let Some(msg) =
                                    m.get_mut(i).filter(|x| x.role == MessageRole::Bot)
                                {
                                    super::versoes::adicionar_versao(
                                        msg,
                                        super::versoes::Versao {
                                            content: answer.clone(),
                                            raciocinio: None,
                                            model: None,
                                        },
                                    );
                                }
                            }),
                        }
                        state.set(ChatState::Active);
                    }
                }
                Err(e) => {
                    if ainda_atual() {
                        error_msg.set(Some(e.clone()));
                        state.set(ChatState::Error(e));
                    }
                }
            }
        });
    };

    let handle_send = move || {
        let text = input_text.get_untracked();
        let bot = selected_bot.get_untracked();
        if text.trim().is_empty() || bot.is_none() || anexos.ocupado_agora() {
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
                )
                .await
                {
                    Ok(Some(id)) => {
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
                    Ok(None) => responder("Este gateway não roda execuções.".into()),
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
                super::comandos_contexto::ComandoContexto::Desfazer => {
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

    view! {
        <div class="cockpit-layout">
            <div class="cockpit-main" style="position:relative"
                on:dragenter=move |ev| anexos.arrastando(&ev)
                on:dragover=move |ev| anexos.arrastando(&ev)
                on:dragleave=move |ev| {
                    // Só sai de verdade quando deixa a área (não ao passar para um filho).
                    if ev.related_target().is_none() { anexos.saiu() }
                }
                on:drop=move |ev| anexos.soltou(&ev)>
                <super::anexos::SoltarAqui estado=anexos />
                // Título do Space e quem tem acesso (DESIGN_SYSTEM v2.1 §5.2)
                <div class="chat-header">
                    <h1 class="page-title">{move || space_title()}</h1>
                    <p class="sub">{move || space_subtitle()}</p>
                </div>

                // Escolha de agente em telas estreitas, onde a lateral some
                // Interruptor de conversa temporária (F37.26).
                <button
                    class="btn btn-ghost btn-sm"
                    aria-pressed=move || temporaria.get().to_string()
                    on:click=move |_| {
                        if temporaria.get_untracked() { desligar_temp() } else { ligar_temp() }
                    }
                >{crate::t!("Temporária", "Temporary")}</button>
                {move || {
                    temporaria.get().then(|| {
                        view! {
                            <div class="temporaria-aviso">
                                {crate::t!(
                                    "Conversa temporária: não fica guardada e não usa nem grava memória.",
                                    "Temporary conversation: not saved and neither uses nor stores memory."
                                )}
                            </div>
                        }
                    })
                }}

                <div class="chat-agents" role="group" aria-label={crate::t!("Agentes", "Agents")}>
                    {move || {
                        let spaces = crate::spaces::use_spaces();
                        bots.get().iter().filter(|b| spaces.map(|s| s.allows(&b.name)).unwrap_or(true)).map(|bot| {
                            let name = bot.name.clone();
                            let name_click = bot.name.clone();
                            let label = bot.display_name.clone();
                            view! {
                                <button
                                    class="btn"
                                    aria-pressed=move || (selected_bot.get().as_deref() == Some(name.as_str())).to_string()
                                    on:click=move |_| selected_bot.set(Some(name_click.clone()))
                                >{label}</button>
                            }
                        }).collect_view()
                    }}
                </div>

                // Messages area (design-system: .chat-messages)
                <div node_ref=scroll_ref class="chat-messages">
                    {move || {
                        match state.get() {
                            ChatState::Empty => view! {
                                <div class="empty-state">
                                    <div class="empty-state-icon"><i class="ph ph-chats-circle" aria-hidden="true"></i></div>
                                    <div class="empty-state-text">{move || {
                                        if bots.get().is_empty() {
                                            match shared.and_then(|c| c.bots_error.get()) {
                                                Some(e) => crate::tf!("Não foi possível ler os bots do gateway: {e}", "Could not read the gateway's bots: {e}"),
                                                None if shared.is_some_and(|c| c.bots_loading.get()) => "Carregando os bots…".to_string(),
                                                None => "Nenhum bot configurado. Crie uma pasta com bot.toml e ALMA.md na pasta de bots do gateway.".to_string(),
                                            }
                                        } else {
                                            "Selecione um bot na barra lateral para iniciar uma conversa".to_string()
                                        }
                                    }}</div>
                                </div>
                            }.into_any(),
                            ChatState::Error(err) => view! {
                                <div class="empty-state">
                                    <div class="empty-state-icon"><i class="ph ph-x-circle" aria-hidden="true"></i></div>
                                    <div class="empty-state-text" style="color:var(--status-error);">{err}</div>
                                    <button
                                        class="btn btn-primary"
                                        style="margin-top:var(--space-3);"
                                        on:click=move |_| {
                                            state.set(ChatState::Active);
                                            error_msg.set(None);
                                        }
                                    >{crate::t!("Tentar novamente", "Try again")}</button>
                                </div>
                            }.into_any(),
                            _ => {
                                let msgs = messages.get();
                                if msgs.is_empty() && matches!(state.get(), ChatState::Active) {
                                    view! {
                                        <div class="empty-state">
                                            <div class="empty-state-icon"><i class="ph ph-hand-waving" aria-hidden="true"></i></div>
                                            <div class="empty-state-text">{crate::t!("Envie uma mensagem para começar", "Send a message to start")}</div>
                                        </div>
                                    }.into_any()
                                } else {
                                    // O agente responde com o nome dele, não com "Bot".
                                    let bot_display = selected_bot
                                        .get()
                                        .and_then(|n| bots.get().iter().find(|b| b.name == n).map(|b| b.display_name.clone()))
                                        .unwrap_or_else(|| MessageRole::Bot.label().to_string());
                                    let loading = matches!(state.get(), ChatState::Loading);
                                    let editando_agora = editando.get();
                                    let total = msgs.len();
                                    msgs.iter().enumerate().map(|(i, msg)| {
                                        let role_label = if msg.role == MessageRole::Bot {
                                            bot_display.clone()
                                        } else {
                                            msg.role.label().to_string()
                                        };
                                        let content = msg.content.clone();
                                        let pensado = msg.raciocinio.clone();
                                        let modelo = msg.model.clone();
                                        let is_user = msg.role == MessageRole::User;
                                        let is_system = msg.role == MessageRole::System;
                                        let css_role = if is_user { "user" } else if is_system { "system" } else { "agent" };
                                        let initials: String = role_label.chars().take(2).collect::<String>().to_uppercase();
                                        let msg_user = msgs[..i].iter().rposition(|m| m.role == MessageRole::User);
                                        let user_text = msg_user.map(|j| msgs[j].content.clone());
                                        let hist_j = msg_user.map(|j| super::versoes::historico_ate(&msgs, j));
                                        let hist_i = super::versoes::historico_ate(&msgs, i);
                                        let manter_i = super::versoes::guardadas_antes(&msgs, i);
                                        let em_edicao = editando_agora.as_ref().is_some_and(|(j, _)| *j == i);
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
                                        view! {
                                            <div class={format!("message {}", css_role)}>
                                                {if !is_user && !is_system {
                                                    view! {
                                                        <div class="message-header">
                                                            <div class="message-avatar">{initials.clone()}</div>
                                                            <span>{role_label}</span>
                                                            {modelo.map(|m| view! { <span class="message-model">{m}</span> })}
                                                            {super::versoes::rotulo_versao(msg).map(|rotulo| view! {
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
                                                    }.into_any()
                                                } else if is_user && !loading {
                                                    view! {
                                                        <div class="message-actions">
                                                            <button
                                                                class="btn btn-ghost btn-xs"
                                                                on:click={
                                                                    let texto = content.clone();
                                                                    move |_| editando.set(Some((i, texto.clone())))
                                                                }
                                                            >{crate::t!("Editar", "Edit")}</button>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    ().into_any()
                                                }}
                                                {if em_edicao {
                                                    view! {
                                                        <div class="message-edit">
                                                            <textarea
                                                                class="chat-textarea"
                                                                prop:value={move || editando.get().map(|(_, t)| t).unwrap_or_default()}
                                                                on:input=move |ev| {
                                                                    let t = event_target_value(&ev);
                                                                    editando.update(|e| if let Some((j, txt)) = e { if *j == i { *txt = t } });
                                                                }
                                                            />
                                                            <button class="btn btn-primary btn-xs" on:click=move |_| salvar()>{crate::t!("Salvar e refazer", "Save and redo")}</button>
                                                            <button class="btn btn-ghost btn-xs" on:click=move |_| editando.set(None)>{crate::t!("Cancelar", "Cancel")}</button>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! { <div class="message-bubble">{content}</div> }.into_any()
                                                }}
                                                {if !is_user && !is_system && !loading && i + 1 == total {
                                                    let refazer = (user_text, hist_j, hist_i, manter_i);
                                                    view! {
                                                        <div class="message-actions">
                                                            <button
                                                                class="btn btn-ghost btn-xs"
                                                                on:click=move |_| {
                                                                    if let (Some(texto), Some(hist), _, _) = &refazer {
                                                                        responder(texto.clone(), texto.clone(), Vec::new(), hist.clone(), Alvo::Versao(i), Some(manter_i), false);
                                                                    }
                                                                }
                                                            >{crate::t!("Refazer", "Redo")}</button>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    ().into_any()
                                                }}
                                            </div>
                                        }
                                    }).collect_view().into_any()
                                }
                            }
                        }
                    }}

                    <super::execucao_ao_vivo::PainelAoVivo estado=live />

                    // Typing indicator (design-system: .typing-indicator)
                    {move || {
                        if matches!(state.get(), ChatState::Loading) && live.with(|l| l.as_ref().is_none_or(|l| l.texto.is_empty() && l.ferramentas.is_empty())) {
                            view! {
                                <div class="typing-indicator">
                                    <div class="typing-dots">
                                        <div class="typing-dot"></div>
                                        <div class="typing-dot"></div>
                                        <div class="typing-dot"></div>
                                    </div>
                                    <span>{crate::t!("Pensando...", "Thinking...")}</span>
                                </div>
                            }.into_any()
                        } else {
                            ().into_any()
                        }
                    }}
                </div>

                // Aprovações HITL pendentes inline no chat (ADR-001)
                <super::hitl_approval_panel::InlineApprovals />

                // Computador do agente inline (ADR-003)
                <super::inline_computer::InlineComputers />

                // Processos que os bots deixaram rodando (F37.14)
                <super::processos_fundo::ProcessosFundo />

                // Perguntas dos servidores MCP (F37.16) e prévia do app (F37.22): os cartões
                // vêm do módulo extras, carregado só quando há algo pendente.
                <super::cartoes_chat::CartoesChat />

                {move || save_warning.get().then(|| view! {
                    <div class="error-banner" role="status">
                        <p>{crate::t!("Não foi possível guardar esta conversa no gateway. Ela some ao recarregar.", "Could not save this conversation on the gateway. It disappears on reload.")}</p>
                    </div>
                })}

                // Input area (design-system: .chat-input-area)
                <div class="chat-input-area">
                    {move || {
                        if selected_bot.get().is_some() {
                            let disabled = matches!(state.get(), ChatState::Loading);
                            view! {
                                <super::seletor_modelo::SeletorModelo escolha=escolha />
                                <super::seletor_modo::SeletorModo escolha=escolha_modo />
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
                                <super::anexos::ListaAnexos estado=anexos />
                                <div class="chat-input-wrapper">
                                    <textarea
                                        class="chat-textarea"
                                        aria-label={crate::t!("Mensagem para o bot", "Message to the bot")}
                                        placeholder={crate::t!("Digite sua mensagem... (Enter para enviar, Shift+Enter para nova linha)", "Type your message... (Enter to send, Shift+Enter for a new line)")}
                                        rows="2"
                                        prop:value={move || input_text.get()}
                                        on:input=move |ev| {
                                            input_text.set(event_target_value(&ev));
                                        }
                                        on:keydown=handle_keydown
                                        disabled={move || disabled}
                                    />
                                    <super::ditado::Ditado
                                        texto=input_text
                                        desligado=Signal::derive(move || disabled)
                                    />
                                    <button
                                        class="chat-send-btn"
                                        on:click=move |_| handle_send()
                                        disabled={move || disabled || anexos.ocupado() || input_text.get().trim().is_empty()}
                                    >{crate::t!("Enviar", "Send")}</button>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div style="text-align:center;font-size:var(--text-sm);color:var(--text-secondary);padding:var(--space-2);">
                                    {crate::t!("Selecione um bot para enviar mensagens", "Select a bot to send messages")}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod testes_bots {
    use super::*;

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
                {"nome":"vigia","provedor":"nvidia","modelo":"m","problema":null},
                {"nome":"sem-alma","provedor":null,"modelo":null,"problema":"falta o arquivo ALMA.md"}
            ]}"#,
        )
        .unwrap();
        let l = bots_prontos(r);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].name, "vigia");
        assert_eq!(l[0].provider, "nvidia");
        assert!(!l[0].working, "gateway antigo (sem estado) = ocioso");
        assert_eq!(l[0].display_name, "vigia", "sem nome_exibicao: o da pasta");
    }

    #[test]
    fn nome_de_exibicao_vem_do_gateway() {
        let r: BotsResp = serde_json::from_str(
            r#"{"bots":[
                {"nome":"vigia","provedor":"nvidia","modelo":"m","problema":null,"nome_exibicao":"Vigia da Noite"}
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
                {"nome":"vigia","provedor":"nvidia","modelo":"m","problema":null,"estado":"trabalhando"},
                {"nome":"arq","provedor":"openai","modelo":"m","problema":null,"estado":"ocioso"}
            ]}"#,
        )
        .unwrap();
        let l = bots_prontos(r);
        assert!(l[0].working);
        assert!(!l[1].working);
    }
}
