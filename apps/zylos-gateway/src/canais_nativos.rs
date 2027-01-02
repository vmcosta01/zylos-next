//! Canais nativos (F25.1k): Discord e WhatsApp Business sem ponte de terceiros. Os dois
//! chegam por webhook assinado e caem no mesmo [`crate::canais_api::receber`] do Telegram,
//! com ferramentas, limites e aprovação humana.
//!
//! - **Discord** (`POST /api/v1/canais/discord`, o "Interactions Endpoint URL" do app): o
//!   pedido vem assinado com Ed25519 (`X-Signature-Ed25519` sobre `X-Signature-Timestamp` +
//!   corpo) e a chave pública do app (`ZYLOS_DISCORD_CHAVE_PUBLICA`). Um comando de barra
//!   (por exemplo `/zylos texto:...`) responde "pensando" na hora e, quando o agente termina,
//!   edita a mensagem pelo webhook da interação (`ZYLOS_DISCORD_APP_ID`). Aprovação chega
//!   com os botões Aprovar e Recusar.
//! - **WhatsApp** (`GET`/`POST /api/v1/canais/whatsapp`, o webhook da Cloud API da Meta): o
//!   `GET` confirma o `hub.verify_token` (`ZYLOS_WHATSAPP_VERIFICAR`); o `POST` vem com
//!   `X-Hub-Signature-256`, um HMAC-SHA256 do corpo com o segredo do app
//!   (`ZYLOS_WHATSAPP_SEGREDO_APP`). A resposta sai por `/{numero}/messages` com
//!   `ZYLOS_WHATSAPP_TOKEN`; aprovação e perguntas com até 3 opções viram botões.
//!
//! Os dois só conversam com quem está na lista (`ZYLOS_DISCORD_USUARIOS`,
//! `ZYLOS_WHATSAPP_NUMEROS`; `*` libera todos), como o Telegram. A assinatura é a
//! autenticação dessas rotas: elas ficam fora do login e do filtro de `Host` (o serviço de
//! fora chega por um túnel com outro nome), mas nada passa sem assinatura válida.

use std::collections::{HashSet, VecDeque};
use std::sync::Mutex;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::Sha256;

use crate::canais_api::{id_do_botao, receber, receber_botao, Resposta};
use crate::execucoes_api::ExecucoesState;

/// Caminhos assinados que dispensam login e o filtro de `Host`.
pub const CAMINHOS: [&str; 2] = ["/api/v1/canais/discord", "/api/v1/canais/whatsapp"];

/// Quanto o relógio do Discord pode divergir do nosso (contra reenvio de pedido antigo).
const JANELA_DISCORD_S: i64 = 300;
/// O Discord aceita 2.000 caracteres por mensagem; o WhatsApp, 4.096.
const MAX_DISCORD: usize = 1990;
const MAX_WHATSAPP: usize = 4000;

/// `None` = todos (`*`). Sem a variável o canal não liga.
fn lista(v: Option<String>, nome: &str) -> Option<Option<HashSet<String>>> {
    match v {
        None => {
            tracing::warn!("{nome} vazio: o canal fica desligado (use * para todos)");
            None
        }
        Some(s) if s.trim() == "*" => Some(None),
        Some(s) => Some(Some(
            s.split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect(),
        )),
    }
}

fn permitido(lista: &Option<HashSet<String>>, quem: &str) -> bool {
    lista.as_ref().is_none_or(|l| l.contains(quem))
}

fn amb(k: &str) -> Option<String> {
    crate::bots_api::ambiente(k)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Configuração do Discord.
#[derive(Clone)]
pub struct Discord {
    pub chave_publica: ed25519_dalek::VerifyingKey,
    pub app_id: String,
    pub bot: String,
    /// `None` = todos os usuários.
    pub usuarios: Option<HashSet<String>>,
    pub api: String,
    /// Token do bot (`ZYLOS_DISCORD_TOKEN`), opcional: com ele, um resultado que não chegou
    /// pela interação (o token dela vale 15 min) é mandado de novo no canal (F61.3).
    pub token_bot: Option<String>,
}

impl std::fmt::Debug for Discord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Discord")
            .field("app_id", &self.app_id)
            .field("bot", &self.bot)
            .finish_non_exhaustive()
    }
}

impl Discord {
    /// Do ambiente; `None` se falta algo (com aviso no log quando a chave é inválida).
    pub fn do_ambiente() -> Option<Self> {
        let chave = amb("ZYLOS_DISCORD_CHAVE_PUBLICA")?;
        let app_id = amb("ZYLOS_DISCORD_APP_ID")?;
        let bot = amb("ZYLOS_DISCORD_BOT")?;
        let usuarios = lista(amb("ZYLOS_DISCORD_USUARIOS"), "ZYLOS_DISCORD_USUARIOS")?;
        let Some(chave_publica) = chave_de_hex(&chave) else {
            tracing::warn!("ZYLOS_DISCORD_CHAVE_PUBLICA inválida: o Discord fica desligado");
            return None;
        };
        Some(Discord {
            chave_publica,
            app_id,
            bot,
            usuarios,
            api: amb("ZYLOS_DISCORD_API").unwrap_or_else(|| "https://discord.com/api/v10".into()),
            token_bot: amb("ZYLOS_DISCORD_TOKEN"),
        })
    }

    fn webhook(&self, token: &str) -> String {
        format!(
            "{}/webhooks/{}/{token}",
            self.api.trim_end_matches('/'),
            self.app_id
        )
    }
}

/// A chave pública Ed25519 em hexadecimal, como o portal do Discord mostra.
pub fn chave_de_hex(h: &str) -> Option<ed25519_dalek::VerifyingKey> {
    let b: [u8; 32] = hex::decode(h.trim()).ok()?.try_into().ok()?;
    ed25519_dalek::VerifyingKey::from_bytes(&b).ok()
}

/// Confere a assinatura do Discord: Ed25519 de `timestamp + corpo`.
pub fn assinatura_discord_ok(
    chave: &ed25519_dalek::VerifyingKey,
    assinatura_hex: &str,
    timestamp: &str,
    corpo: &[u8],
) -> bool {
    let Some(sig) = hex::decode(assinatura_hex.trim())
        .ok()
        .and_then(|b| <[u8; 64]>::try_from(b).ok())
    else {
        return false;
    };
    let mut msg = timestamp.as_bytes().to_vec();
    msg.extend_from_slice(corpo);
    chave
        .verify_strict(&msg, &ed25519_dalek::Signature::from_bytes(&sig))
        .is_ok()
}

/// Configuração do WhatsApp Business (Cloud API).
#[derive(Clone)]
pub struct WhatsApp {
    pub token: String,
    pub segredo_app: String,
    pub verificar: String,
    pub bot: String,
    /// `None` = todos os números.
    pub numeros: Option<HashSet<String>>,
    pub api: String,
}

impl std::fmt::Debug for WhatsApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhatsApp")
            .field("bot", &self.bot)
            .finish_non_exhaustive()
    }
}

impl WhatsApp {
    pub fn do_ambiente() -> Option<Self> {
        Some(WhatsApp {
            token: amb("ZYLOS_WHATSAPP_TOKEN")?,
            segredo_app: amb("ZYLOS_WHATSAPP_SEGREDO_APP")?,
            verificar: amb("ZYLOS_WHATSAPP_VERIFICAR")?,
            bot: amb("ZYLOS_WHATSAPP_BOT")?,
            numeros: lista(amb("ZYLOS_WHATSAPP_NUMEROS"), "ZYLOS_WHATSAPP_NUMEROS")?,
            api: amb("ZYLOS_WHATSAPP_API")
                .unwrap_or_else(|| "https://graph.facebook.com/v21.0".into()),
        })
    }
}

/// Confere `X-Hub-Signature-256: sha256=<hex>` (HMAC-SHA256 do corpo com o segredo do app).
pub fn assinatura_meta_ok(segredo: &str, cabecalho: &str, corpo: &[u8]) -> bool {
    let Some(h) = cabecalho.trim().strip_prefix("sha256=") else {
        return false;
    };
    let Ok(esperado) = hex::decode(h) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(segredo.as_bytes()) else {
        return false;
    };
    mac.update(corpo);
    mac.verify_slice(&esperado).is_ok()
}

/// Os canais nativos ligados nesta instalação.
#[derive(Debug, Default)]
pub struct Nativos {
    pub discord: Option<Discord>,
    pub whatsapp: Option<WhatsApp>,
    /// Ids de mensagens do WhatsApp já tratadas (a Meta reenvia quando demora).
    vistas: Mutex<VecDeque<String>>,
}

impl Nativos {
    pub fn novo(discord: Option<Discord>, whatsapp: Option<WhatsApp>) -> Self {
        Nativos {
            discord,
            whatsapp,
            vistas: Mutex::default(),
        }
    }

    pub fn do_ambiente() -> Self {
        Self::novo(Discord::do_ambiente(), WhatsApp::do_ambiente())
    }

    /// `true` na primeira vez que vê o id.
    fn nova(&self, id: &str) -> bool {
        let mut v = self.vistas.lock().unwrap_or_else(|e| e.into_inner());
        if v.iter().any(|x| x == id) {
            return false;
        }
        v.push_back(id.to_string());
        if v.len() > 512 {
            v.pop_front();
        }
        true
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/canais/discord", post(post_discord))
        .route("/canais/whatsapp", get(get_whatsapp).post(post_whatsapp))
}

fn recusa(s: StatusCode, msg: &'static str) -> Response {
    (s, msg).into_response()
}

/// Grava o recibo de saída antes de enviar dados da pessoa.
fn recibo_saida(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let destino = Destino::de_url(TipoDestino::Conector, url);
    let consentimento = Consentimento::Configuracao {
        chave: chave.into(),
    };
    recibo::registrar(&destino, corpo, consentimento)
        .map(|_| ())
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))
}

fn partir(t: &str, max: usize) -> Vec<String> {
    // F72.3: como no Telegram, o que sai vem da versão mascarada.
    let cs: Vec<char> = zylos_egress::publicar::limpo(t).chars().collect();
    if cs.is_empty() {
        return vec![String::new()];
    }
    cs.chunks(max).map(|c| c.iter().collect()).collect()
}

fn curto(t: &str, max: usize) -> String {
    t.chars().take(max).collect()
}

// ---------------------------------------------------------------- Discord

/// F61.3: manda de novo, no canal `canal_id`, um resultado que a pessoa ainda não abriu.
/// Precisa do token do bot; `true` se o Discord aceitou todas as partes.
pub async fn entregar_discord(
    cli: &reqwest::Client,
    dc: &Discord,
    canal_id: &str,
    texto: &str,
) -> bool {
    let Some(token) = dc.token_bot.as_deref() else {
        return false;
    };
    if canal_id.is_empty() || !canal_id.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let url = format!(
        "{}/channels/{canal_id}/messages",
        dc.api.trim_end_matches('/')
    );
    for parte in partir(texto, MAX_DISCORD) {
        let m = json!({"content": parte, "allowed_mentions": {"parse": []}});
        let Ok(bytes) = serde_json::to_vec(&m) else {
            return false;
        };
        if let Err(e) = recibo_saida(&url, &bytes, "canal:discord") {
            tracing::warn!("{e}");
            return false;
        }
        let ok = cli
            .post(&url)
            .header("authorization", format!("Bot {token}"))
            .header("content-type", "application/json")
            .body(bytes)
            .send()
            .await
            .is_ok_and(|r| r.status().is_success());
        if !ok {
            return false;
        }
    }
    true
}

async fn post_discord(State(st): State<ExecucoesState>, cab: HeaderMap, corpo: Bytes) -> Response {
    let Some(dc) = st.areas.canais.nativos.discord.clone() else {
        return recusa(StatusCode::NOT_FOUND, "Discord desligado");
    };
    let h = |k: &str| cab.get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
    let ts = h("x-signature-timestamp");
    let recente = ts
        .parse::<i64>()
        .is_ok_and(|t| (chrono::Utc::now().timestamp() - t).abs() <= JANELA_DISCORD_S);
    if !recente || !assinatura_discord_ok(&dc.chave_publica, h("x-signature-ed25519"), ts, &corpo) {
        return recusa(StatusCode::UNAUTHORIZED, "assinatura inválida");
    }
    let Ok(v) = serde_json::from_slice::<Value>(&corpo) else {
        return recusa(StatusCode::BAD_REQUEST, "corpo inválido");
    };
    match v["type"].as_i64() {
        // PING
        Some(1) => Json(json!({"type": 1})).into_response(),
        // APPLICATION_COMMAND ou MESSAGE_COMPONENT
        Some(t @ (2 | 3)) => {
            let quem = v["member"]["user"]["id"]
                .as_str()
                .or_else(|| v["user"]["id"].as_str())
                .unwrap_or("")
                .to_string();
            if !permitido(&dc.usuarios, &quem) {
                return Json(json!({"type": 4, "data": {
                    "content": "Você não está na lista deste bot.", "flags": 64
                }}))
                .into_response();
            }
            let texto = if t == 2 {
                texto_do_comando(&v["data"])
            } else {
                v["data"]["custom_id"].as_str().unwrap_or("").to_string()
            };
            let conversa = v["channel_id"]
                .as_str()
                .or_else(|| v["channel"]["id"].as_str())
                .unwrap_or(&quem)
                .to_string();
            let token = v["token"].as_str().unwrap_or("").to_string();
            tokio::spawn(async move {
                let aberta = crate::mensagens_abertas::abrir("discord", &conversa);
                let rs = receber_toque(&st, "discord", &conversa, &dc.bot, &quem, &texto).await;
                if responder_discord(&st.cliente, &dc, &token, &rs).await {
                    crate::mensagens_abertas::fechar(&aberta);
                }
            });
            // DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE: "pensando...", editado depois.
            Json(json!({"type": 5})).into_response()
        }
        _ => recusa(StatusCode::BAD_REQUEST, "tipo de interação não tratado"),
    }
}

/// O texto de um comando de barra: as opções de texto juntas, senão o nome do comando.
fn texto_do_comando(d: &Value) -> String {
    fn juntar(ops: &Value, saida: &mut Vec<String>) {
        for o in ops.as_array().into_iter().flatten() {
            if let Some(s) = o["value"].as_str() {
                saida.push(s.to_string());
            } else if let Some(n) = o["value"].as_f64() {
                saida.push(n.to_string());
            }
            juntar(&o["options"], saida);
        }
    }
    let mut partes = Vec::new();
    juntar(&d["options"], &mut partes);
    if partes.is_empty() {
        d["name"].as_str().unwrap_or("").to_string()
    } else {
        partes.join(" ")
    }
}

/// O que um botão diz.
#[derive(Debug, PartialEq)]
enum Toque<'a> {
    /// Aprovar ou recusar o pedido com este começo de id (vazio num botão antigo, que não o
    /// levava).
    Decisao { aprovar: bool, pedido: &'a str },
    /// Uma opção escolhida ou o texto digitado.
    Texto(&'a str),
}

fn ler_toque(id: &str) -> Toque<'_> {
    let decisao = |resto: &'static str, aprovar| {
        let pedido = id.strip_prefix(resto)?;
        let pedido = match pedido.strip_prefix(':') {
            Some(p) => p,
            None if pedido.is_empty() => "",
            None => return None,
        };
        Some(Toque::Decisao { aprovar, pedido })
    };
    decisao("zylos:sim", true)
        .or_else(|| decisao("zylos:nao", false))
        .unwrap_or_else(|| Toque::Texto(id.strip_prefix("zylos:r:").unwrap_or(id)))
}

/// Um botão ou texto do Discord ou do WhatsApp. O botão só vale para o pedido dele (72.14).
async fn receber_toque(
    st: &ExecucoesState,
    canal: &str,
    conversa: &str,
    bot: &str,
    quem: &str,
    texto: &str,
) -> Vec<Resposta> {
    match ler_toque(texto) {
        Toque::Decisao { aprovar, pedido } => {
            receber_botao(st, canal, conversa, bot, quem, aprovar, pedido).await
        }
        Toque::Texto(t) => receber(st, canal, conversa, bot, quem, t).await,
    }
}

/// Uma resposta do agente no formato de mensagem do Discord (texto e botões).
fn mensagem_discord(r: &Resposta) -> Vec<Value> {
    let botao = |rotulo: &str, id: String, estilo: u8| json!({"type": 2, "style": estilo, "label": curto(rotulo, 80), "custom_id": curto(&id, 100)});
    let (t, botoes): (&str, Vec<Value>) = match r {
        Resposta::Texto { texto } => (texto, vec![]),
        // O sim do PR (F37.1) só tem botões no Telegram; aqui vai o texto.
        Resposta::PedidoPr { texto, .. } => (texto, vec![]),
        Resposta::Aprovacao {
            texto,
            execucao_id,
            pedido,
        } => {
            let id = id_do_botao(execucao_id, pedido.as_deref());
            (
                texto,
                vec![
                    botao("Aprovar", format!("zylos:sim:{id}"), 3),
                    botao("Recusar", format!("zylos:nao:{id}"), 4),
                ],
            )
        }
        Resposta::Pergunta { texto, opcoes } => (
            texto,
            opcoes
                .iter()
                .take(5)
                .map(|o| botao(o, format!("zylos:r:{o}"), 2))
                .collect(),
        ),
    };
    let partes = partir(t, MAX_DISCORD);
    let n = partes.len();
    partes
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let mut m = json!({"content": p, "allowed_mentions": {"parse": []}});
            if i + 1 == n && !botoes.is_empty() {
                m["components"] = json!([{"type": 1, "components": botoes}]);
            }
            m
        })
        .collect()
}

/// `true` se o Discord aceitou todas as partes.
async fn responder_discord(
    cli: &reqwest::Client,
    dc: &Discord,
    token: &str,
    rs: &[Resposta],
) -> bool {
    let mut ok = true;
    let msgs: Vec<Value> = rs.iter().flat_map(mensagem_discord).collect();
    let base = dc.webhook(token);
    for (i, m) in msgs.iter().enumerate() {
        let url = if i == 0 {
            format!("{base}/messages/@original")
        } else {
            base.clone()
        };
        let Ok(bytes) = serde_json::to_vec(m) else {
            tracing::warn!("falha ao serializar mensagem discord");
            ok = false;
            continue;
        };
        if let Err(e) = recibo_saida(&url, &bytes, "canal:discord") {
            tracing::warn!("{e}");
            ok = false;
            continue;
        }
        let pedido = if i == 0 {
            cli.patch(&url)
        } else {
            cli.post(&url)
        };
        match pedido
            .header("content-type", "application/json")
            .body(bytes)
            .send()
            .await
        {
            Ok(r) if !r.status().is_success() => {
                tracing::warn!("discord recusou a resposta: {}", r.status());
                ok = false;
            }
            Err(e) => {
                tracing::warn!("discord fora do ar: {e}");
                ok = false;
            }
            _ => {}
        }
    }
    ok
}

// ---------------------------------------------------------------- WhatsApp

async fn get_whatsapp(
    State(st): State<ExecucoesState>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> Response {
    let Some(wa) = st.areas.canais.nativos.whatsapp.as_ref() else {
        return recusa(StatusCode::NOT_FOUND, "WhatsApp desligado");
    };
    let g = |k: &str| q.get(k).map(String::as_str).unwrap_or("");
    let ok = g("hub.mode") == "subscribe"
        && crate::tempo_constante::iguais(
            g("hub.verify_token").as_bytes(),
            wa.verificar.as_bytes(),
        );
    if !ok {
        return recusa(StatusCode::FORBIDDEN, "token de verificação errado");
    }
    g("hub.challenge").to_string().into_response()
}

/// Uma mensagem recebida: (id, número, texto, id do número do negócio).
fn mensagens_whatsapp(v: &Value) -> Vec<(String, String, String, String)> {
    let mut saida = Vec::new();
    for mudanca in v["entry"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| e["changes"].as_array().into_iter().flatten())
    {
        let valor = &mudanca["value"];
        let numero_id = valor["metadata"]["phone_number_id"]
            .as_str()
            .unwrap_or("")
            .to_string();
        for m in valor["messages"].as_array().into_iter().flatten() {
            let texto = match m["type"].as_str() {
                Some("text") => m["text"]["body"].as_str(),
                Some("interactive") => m["interactive"]["button_reply"]["id"]
                    .as_str()
                    .or_else(|| m["interactive"]["list_reply"]["id"].as_str()),
                Some("button") => m["button"]["text"].as_str(),
                _ => None,
            };
            let (Some(id), Some(de), Some(texto)) = (m["id"].as_str(), m["from"].as_str(), texto)
            else {
                continue;
            };
            saida.push((
                id.to_string(),
                de.to_string(),
                texto.to_string(),
                numero_id.clone(),
            ));
        }
    }
    saida
}

async fn post_whatsapp(State(st): State<ExecucoesState>, cab: HeaderMap, corpo: Bytes) -> Response {
    let Some(wa) = st.areas.canais.nativos.whatsapp.clone() else {
        return recusa(StatusCode::NOT_FOUND, "WhatsApp desligado");
    };
    let sig = cab
        .get("x-hub-signature-256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !assinatura_meta_ok(&wa.segredo_app, sig, &corpo) {
        return recusa(StatusCode::UNAUTHORIZED, "assinatura inválida");
    }
    let Ok(v) = serde_json::from_slice::<Value>(&corpo) else {
        return recusa(StatusCode::BAD_REQUEST, "corpo inválido");
    };
    for (id, de, texto, numero_id) in mensagens_whatsapp(&v) {
        if !st.areas.canais.nativos.nova(&id) || !permitido(&wa.numeros, &de) {
            continue;
        }
        let st = st.clone();
        let wa = wa.clone();
        tokio::spawn(async move {
            let aberta = crate::mensagens_abertas::abrir("whatsapp", &de);
            let rs = receber_toque(&st, "whatsapp", &de, &wa.bot, &de, &texto).await;
            let mut ok = true;
            for r in &rs {
                for m in mensagem_whatsapp(&de, r) {
                    let url = format!("{}/{numero_id}/messages", wa.api.trim_end_matches('/'));
                    let Ok(bytes) = serde_json::to_vec(&m) else {
                        tracing::warn!("falha ao serializar mensagem whatsapp");
                        ok = false;
                        continue;
                    };
                    if let Err(e) = recibo_saida(&url, &bytes, "canal:whatsapp") {
                        tracing::warn!("{e}");
                        ok = false;
                        continue;
                    }
                    match st
                        .cliente
                        .post(&url)
                        .bearer_auth(&wa.token)
                        .header("content-type", "application/json")
                        .body(bytes)
                        .send()
                        .await
                    {
                        Ok(r) if !r.status().is_success() => {
                            tracing::warn!("whatsapp recusou a resposta: {}", r.status());
                            ok = false;
                        }
                        Err(e) => {
                            tracing::warn!("whatsapp fora do ar: {e}");
                            ok = false;
                        }
                        _ => {}
                    }
                }
            }
            if ok {
                crate::mensagens_abertas::fechar(&aberta);
            }
        });
    }
    // A Meta só quer o 200; a resposta vai depois pela API.
    StatusCode::OK.into_response()
}

/// Uma resposta do agente como mensagens da Cloud API (texto, ou botões de resposta).
fn mensagem_whatsapp(para: &str, r: &Resposta) -> Vec<Value> {
    let botoes = |texto: &str, b: Vec<(String, String)>| {
        json!({
            "messaging_product": "whatsapp", "to": para, "type": "interactive",
            "interactive": {
                "type": "button",
                "body": {"text": curto(&zylos_egress::publicar::limpo(texto), 1024)},
                "action": {"buttons": b.into_iter().map(|(id, t)| json!({
                    "type": "reply", "reply": {"id": curto(&id, 256), "title": curto(&t, 20)}
                })).collect::<Vec<_>>()}
            }
        })
    };
    let texto = |t: &str| {
        partir(t, MAX_WHATSAPP)
            .into_iter()
            .map(|p| {
                json!({"messaging_product": "whatsapp", "to": para, "type": "text",
                       "text": {"body": p, "preview_url": false}})
            })
            .collect::<Vec<_>>()
    };
    match r {
        Resposta::Texto { texto: t } => texto(t),
        Resposta::PedidoPr { texto: t, .. } => texto(t),
        Resposta::Aprovacao {
            texto: t,
            execucao_id,
            pedido,
        } => {
            let id = id_do_botao(execucao_id, pedido.as_deref());
            vec![botoes(
                t,
                vec![
                    (format!("zylos:sim:{id}"), "Aprovar".into()),
                    (format!("zylos:nao:{id}"), "Recusar".into()),
                ],
            )]
        }
        Resposta::Pergunta { texto: t, opcoes } if !opcoes.is_empty() && opcoes.len() <= 3 => {
            vec![botoes(
                t,
                opcoes
                    .iter()
                    .map(|o| (format!("zylos:r:{o}"), o.clone()))
                    .collect(),
            )]
        }
        Resposta::Pergunta { texto: t, opcoes } => {
            let mut s = t.clone();
            for o in opcoes {
                s.push_str(&format!("\n• {o}"));
            }
            texto(&s)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn assinatura_do_discord() {
        let k = SigningKey::from_bytes(&[7u8; 32]);
        let corpo = br#"{"type":1}"#;
        let mut msg = b"123".to_vec();
        msg.extend_from_slice(corpo);
        let sig = hex::encode(k.sign(&msg).to_bytes());
        let pubk = chave_de_hex(&hex::encode(k.verifying_key().to_bytes())).unwrap();
        assert!(assinatura_discord_ok(&pubk, &sig, "123", corpo));
        assert!(!assinatura_discord_ok(&pubk, &sig, "124", corpo));
        assert!(!assinatura_discord_ok(&pubk, &sig, "123", b"{}"));
        assert!(!assinatura_discord_ok(&pubk, "zz", "123", corpo));
    }

    #[test]
    fn assinatura_da_meta() {
        let mut mac = Hmac::<Sha256>::new_from_slice(b"segredo").unwrap();
        mac.update(b"{}");
        let h = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
        assert!(assinatura_meta_ok("segredo", &h, b"{}"));
        assert!(!assinatura_meta_ok("outro", &h, b"{}"));
        assert!(!assinatura_meta_ok("segredo", "sha1=00", b"{}"));
    }

    #[test]
    fn comando_e_botoes_viram_texto() {
        let d = json!({"name": "zylos", "options": [{"name": "texto", "value": "oi"}]});
        assert_eq!(texto_do_comando(&d), "oi");
        assert_eq!(texto_do_comando(&json!({"name": "ajuda"})), "ajuda");
        let decisao = |aprovar, pedido| Toque::Decisao { aprovar, pedido };
        assert_eq!(ler_toque("zylos:sim:ab12"), decisao(true, "ab12"));
        assert_eq!(ler_toque("zylos:nao"), decisao(false, ""));
        assert_eq!(ler_toque("zylos:simples"), Toque::Texto("zylos:simples"));
        assert_eq!(ler_toque("zylos:r:azul"), Toque::Texto("azul"));
        let m = mensagem_discord(&Resposta::Aprovacao {
            texto: "Posso?".into(),
            execucao_id: "e".into(),
            pedido: Some("p1".into()),
        });
        assert_eq!(
            m[0]["components"][0]["components"][0]["custom_id"],
            "zylos:sim:p1"
        );
        assert_eq!(
            mensagem_discord(&Resposta::Texto {
                texto: "a".repeat(4000)
            })
            .len(),
            3
        );
    }

    #[test]
    fn mensagens_do_whatsapp_e_repetidas() {
        let v = json!({"entry": [{"changes": [{"value": {
        "metadata": {"phone_number_id": "99"},
        "messages": [
            {"id": "m1", "from": "5511", "type": "text", "text": {"body": "oi"}},
            {"id": "m2", "from": "5511", "type": "interactive",
             "interactive": {"button_reply": {"id": "zylos:nao", "title": "Recusar"}}},
            {"id": "m3", "from": "5511", "type": "image"}
        ]}}]}]});
        let m = mensagens_whatsapp(&v);
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].2, "oi");
        assert_eq!(m[1].2, "zylos:nao");
        assert_eq!(m[0].3, "99");
        let n = Nativos::default();
        assert!(n.nova("m1"));
        assert!(!n.nova("m1"));
    }
}
