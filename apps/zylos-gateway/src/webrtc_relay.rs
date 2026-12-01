//! WebRTC Relay — WebSocket endpoint para streaming de tela e controle remoto.
//!
//! ## Endpoint
//! - `GET /ws/computer-view/:session_id` — upgrade para WebSocket
//!
//! ## Protocolo (JSON frames)
//! ### Server → Client
//! - `{"type":"frame","data":"<base64_png>","ts":1234567890,"seq":42}`
//! - `{"type":"quality","fps":15.2,"latency_ms":85,"bitrate_kbps":1200}`
//! - `{"type":"error","message":"..."}`
//!
//! ### Client → Server
//! - `{"type":"click","x":100,"y":200,"button":"left"}`
//! - `{"type":"touch","x":100,"y":200,"action":"start"}` (aceito, mas **não suportado**: o gateway
//!   responde com um aviso `error` e não injeta nada)
//! - `{"type":"key","code":"Enter","pressed":true}`
//! - `{"type":"ping","ts":1234567890}`
//!
//! ## Related Documents
//! - Playbook: `playbooks/pb-webrtc-setup.md`
//! - POP: `playbooks/pop-relay-emergency-stop.md`
//! - Runbook: `runbooks/rb-webrtc-relay.md`
//! - SOAR: `docs/soar/soar-relay-latency-alert.md`

use crate::identidade::Identidade;
use axum::{
    extract::{Path, State, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
    Router,
};
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;
use tracing::{info, warn};

/// Mensagem do servidor para o cliente (relay frame ou métrica).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RelayServerMsg {
    #[serde(rename = "frame")]
    Frame { data: String, ts: u64, seq: u64 },
    #[serde(rename = "quality")]
    Quality {
        fps: f64,
        latency_ms: u64,
        bitrate_kbps: u64,
    },
    #[serde(rename = "error")]
    Error { message: String },
}

/// Mensagem do cliente para o servidor (controle ou ping).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RelayClientMsg {
    #[serde(rename = "click")]
    Click { x: i32, y: i32, button: String },
    #[serde(rename = "touch")]
    Touch { x: i32, y: i32, action: String },
    #[serde(rename = "key")]
    Key { code: String, pressed: bool },
    #[serde(rename = "ping")]
    Ping { ts: u64 },
}

/// Limite padrão de sessões WS relay simultâneas (F15).
const DEFAULT_MAX_RELAY_SESSIONS: usize = 64;

/// Tenant de cada sessão de visão do computador (id → tenant), dividido entre a API de sessões
/// (que grava na criação) e o WebSocket de quem assiste (que confere).
pub type TenantDasSessoes = Arc<DashMap<String, String>>;

/// A sessão é do tenant de quem pede? Sessão sem tenant gravado (não criada pela API de sessões)
/// só vale para o modo local.
pub fn sessao_do_tenant(mapa: &TenantDasSessoes, id: &str, quem: &Identidade) -> bool {
    match mapa.get(id) {
        Some(t) => quem.pode_ver(t.value()),
        None => quem.tenant == zylos_agente::TENANT_LOCAL,
    }
}

/// Estado compartilhado do relay: broadcast channels por sessão.
#[derive(Clone)]
pub struct WebRtcRelayState {
    /// Canal de broadcast por session_id para frames de tela.
    pub sessions: Arc<DashMap<String, broadcast::Sender<RelayServerMsg>>>,
    /// F15: limite máximo de sessões simultâneas.
    pub max_sessions: usize,
    /// Entrada remota (cliques e teclas). `None` = desligada: o relay só repassa imagem.
    pub entrada: Option<Arc<crate::remote_input::Entrada>>,
    /// Serviço de tokens do gateway, para conferir de novo (a cada evento de entrada) se o login da
    /// conexão ainda vale. `None` = gateway sem login (a entrada já recusa quem não tem usuário).
    pub verificador: Option<zylos_auth::TokenService>,
    /// Tenant de cada sessão (o mesmo mapa da API de sessões).
    pub tenant_das_sessoes: TenantDasSessoes,
    /// A sessão existe (e não terminou) no gerenciador de sessões? Ligado por
    /// `ComputerViewHandle::with_relay`; sem ele (relay avulso) toda sessão vale. Impede que um
    /// WebSocket para um id inventado crie canal e esgote o teto de sessões do relay.
    pub sessao_existe: Arc<std::sync::OnceLock<ExisteSessao>>,
}

/// Consulta se uma sessão existe e segue viva.
pub type ExisteSessao = Arc<dyn Fn(&str) -> bool + Send + Sync>;

impl WebRtcRelayState {
    pub fn new() -> Self {
        let max_sessions = std::env::var("ZYLOS_MAX_RELAY_SESSIONS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(DEFAULT_MAX_RELAY_SESSIONS);
        Self {
            sessions: Arc::new(DashMap::new()),
            max_sessions,
            entrada: None,
            verificador: None,
            tenant_das_sessoes: Default::default(),
            sessao_existe: Default::default(),
        }
    }

    /// A sessão existe para o relay? Sem consulta ligada, toda sessão vale.
    pub fn sessao_existe(&self, id: &str) -> bool {
        self.sessao_existe.get().is_none_or(|f| f(id))
    }

    /// Liga a conferência de login a cada evento de entrada (logout e expiração derrubam a conexão).
    pub fn with_verificador(mut self, svc: Option<zylos_auth::TokenService>) -> Self {
        self.verificador = svc;
        self
    }

    /// A entrada remota está ligada? Se sim, os quadros de uma sessão local só podem vir da captura
    /// do próprio gateway: um quadro empurrado por fora mostraria ao dono do controle uma tela que
    /// não é a deste computador, e o clique dele cairia no lugar errado.
    pub fn entrada_ligada(&self) -> bool {
        self.entrada.is_some()
    }

    /// Liga a entrada remota (já com as travas de `remote_input`).
    pub fn with_entrada(mut self, entrada: Arc<crate::remote_input::Entrada>) -> Self {
        self.entrada = Some(entrada);
        self
    }

    /// Obtém ou cria um canal de broadcast para a sessão.
    /// F15: retorna `None` se o limite de sessões simultâneas for atingido.
    pub fn get_or_create_channel(
        &self,
        session_id: &str,
    ) -> Option<broadcast::Sender<RelayServerMsg>> {
        // Se já existe, retorna sem checar limite (reconexão na mesma sessão).
        if let Some(tx) = self.sessions.get(session_id) {
            return Some(tx.value().clone());
        }
        // Limite de sessões simultâneas.
        if self.sessions.len() >= self.max_sessions {
            warn!(
                session_id = %session_id,
                max = self.max_sessions,
                "F15: relay session limit reached, rejecting new connection"
            );
            return None;
        }
        Some(
            self.sessions
                .entry(session_id.to_string())
                .or_insert_with(|| {
                    let (tx, _) = broadcast::channel(64);
                    info!(session_id = %session_id, "WebRTC relay channel created");
                    tx
                })
                .value()
                .clone(),
        )
    }

    /// Remove canal quando não há mais consumidores.
    /// Publica um frame de imagem (PNG/JPEG já validado) para quem assiste a sessão.
    /// Devolve quantos espectadores estavam ligados; `None` se o limite de sessões do relay
    /// foi atingido. Sem espectador o frame é descartado (o relay não guarda histórico).
    pub fn publish_frame(&self, session_id: &str, image: &[u8]) -> Option<usize> {
        use base64::Engine as _;
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let tx = self.get_or_create_channel(session_id)?;
        let msg = RelayServerMsg::Frame {
            data: base64::engine::general_purpose::STANDARD.encode(image),
            ts: now_millis(),
            seq: SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        };
        Some(tx.send(msg).unwrap_or(0))
    }

    /// Quantos espectadores (WebSockets) estão ligados à sessão agora.
    pub fn viewers(&self, session_id: &str) -> usize {
        self.sessions
            .get(session_id)
            .map(|tx| tx.value().receiver_count())
            .unwrap_or(0)
    }

    pub fn cleanup_session(&self, session_id: &str) {
        // Conferir e remover numa operação só (sob a trava do shard): remover, olhar e reinserir
        // deixava uma janela em que uma reconexão criava um canal novo, depois sobrescrito.
        if self
            .sessions
            .remove_if(session_id, |_, tx| tx.receiver_count() == 0)
            .is_some()
        {
            info!(session_id = %session_id, "WebRTC relay channel cleaned up");
        }
    }
}

impl Default for WebRtcRelayState {
    fn default() -> Self {
        Self::new()
    }
}

/// O login desta conexão ainda vale? Confere a validade (`exp`) e, havendo serviço de tokens, a lista
/// de tokens revogados (logout). Sem login (`claims` ausente) não há o que conferir: a entrada já
/// recusa quem não tem usuário.
fn login_vale(svc: Option<&zylos_auth::TokenService>, claims: Option<&zylos_auth::Claims>) -> bool {
    login_vale_em(svc, claims, now_millis())
}

/// [`login_vale`] com o relógio (em ms) injetado, para testar sem esperar nem mexer na hora do sistema.
fn login_vale_em(
    svc: Option<&zylos_auth::TokenService>,
    claims: Option<&zylos_auth::Claims>,
    agora_ms: u64,
) -> bool {
    let Some(c) = claims else {
        return true;
    };
    let agora = (agora_ms / 1000) as i64;
    if c.exp <= agora {
        return false;
    }
    !svc.is_some_and(|s| s.is_revoked(&c.jti))
}

/// Relógio que nunca anda para trás: se o relógio do sistema recuar (ajuste de NTP, hora mudada à
/// mão), devolve a maior leitura já vista. Sem isso um token vencido voltaria a parecer válido.
fn nao_volta(marca: &std::sync::atomic::AtomicU64, agora: u64) -> u64 {
    marca
        .fetch_max(agora, std::sync::atomic::Ordering::Relaxed)
        .max(agora)
}

fn now_millis() -> u64 {
    static MARCA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    now_millis_com(&MARCA, || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    })
}

/// Lê o relógio (`sistema`) e passa a leitura por [`nao_volta`]. Separada de [`now_millis`] para o
/// teste trocar o relógio do sistema por um que recua.
fn now_millis_com(marca: &std::sync::atomic::AtomicU64, sistema: impl FnOnce() -> u64) -> u64 {
    nao_volta(marca, sistema())
}

/// Handler de upgrade WebSocket para relay de computer view.
async fn ws_computer_view(
    ws: WebSocketUpgrade,
    Path(session_id): Path<String>,
    State(state): State<WebRtcRelayState>,
    quem: Identidade,
    auth: Option<axum::Extension<zylos_auth::middleware::AuthContext>>,
) -> impl IntoResponse {
    // Só assiste quem é do tenant da sessão.
    if !state.sessao_existe(&session_id)
        || !sessao_do_tenant(&state.tenant_das_sessoes, &session_id, &quem)
    {
        return (axum::http::StatusCode::NOT_FOUND, "session not found").into_response();
    }
    // Quem é, segundo o JWT que o gateway JÁ verificou (nunca um campo mandado pelo cliente).
    // Sem login (gateway sem segredo, ou sem token) não há usuário: a entrada fica recusada.
    let claims = auth.map(|a| a.0.claims.clone());
    info!(session_id = %session_id, "WebSocket upgrade requested for computer-view relay");
    let Some(tx) = state.get_or_create_channel(&session_id) else {
        return (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "relay session limit reached",
        )
            .into_response();
    };
    let session_id_clone = session_id.clone();
    let state_clone = state.clone();

    ws.on_upgrade(move |socket| handle_ws_socket(socket, session_id_clone, tx, state_clone, claims))
        .into_response()
}

/// Evita repetir o mesmo aviso a cada evento (uma sequência de teclas recusadas gera um aviso só).
#[derive(Default)]
struct Avisos {
    ultimo: Option<String>,
}

impl Avisos {
    /// O aviso vai só para a conexão que mandou o evento (não para os outros espectadores).
    fn avisar(&mut self, tx: &tokio::sync::mpsc::Sender<RelayServerMsg>, texto: String) {
        if self.ultimo.as_deref() != Some(texto.as_str()) {
            let _ = tx.try_send(RelayServerMsg::Error {
                message: texto.clone(),
            });
            self.ultimo = Some(texto);
        }
    }

    /// Um evento aceito: o próximo problema volta a ser avisado.
    fn limpar(&mut self) {
        self.ultimo = None;
    }
}

/// Gerencia conexão WebSocket individual: lê comandos do cliente e envia frames.
async fn handle_ws_socket(
    socket: axum::extract::ws::WebSocket,
    session_id: String,
    tx: broadcast::Sender<RelayServerMsg>,
    state: WebRtcRelayState,
    claims: Option<zylos_auth::Claims>,
) {
    use axum::extract::ws::Message;
    use futures_util::{SinkExt, StreamExt};

    let (mut sink, mut stream) = socket.split();
    let mut rx = tx.subscribe();
    // Canal só desta conexão: avisos de recusa não vão para os outros espectadores.
    let (aviso_tx, mut aviso_rx) = tokio::sync::mpsc::channel::<RelayServerMsg>(16);

    // Clones para cada task + cleanup pós-select
    let session_id_send = session_id.clone();
    let session_id_cleanup = session_id.clone();
    let mut send_task = tokio::spawn(async move {
        loop {
            let recebida = tokio::select! {
                r = rx.recv() => r,
                Some(m) = aviso_rx.recv() => Ok(m),
            };
            match recebida {
                Ok(msg) => {
                    let json = match serde_json::to_string(&msg) {
                        Ok(j) => j,
                        Err(e) => {
                            warn!(error = %e, "Failed to serialize relay message");
                            continue;
                        }
                    };
                    if sink.send(Message::Text(json)).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    warn!(lagged = n, session_id = %session_id_send, "Client lagged, skipping frames");
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Task para ler mensagens do cliente (controle/ping)
    let session_id_for_recv = session_id.clone();
    let entrada = state.entrada.clone();
    let usuario_recv = claims.as_ref().map(crate::remote_input::dono_da_concessao);
    let verificador = state.verificador.clone();
    let mut recv_task = tokio::spawn(async move {
        let mut limite = crate::remote_input::LimiteDeTaxa::new();
        let mut avisos = Avisos::default();
        // Teclas que ESTA conexão apertou e ainda não soltou: soltas à força quando ela acaba.
        let mut apertadas = std::collections::HashSet::<String>::new();
        while let Some(Ok(msg)) = stream.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(client_msg) = serde_json::from_str::<RelayClientMsg>(&text) {
                        match client_msg {
                            RelayClientMsg::Click { .. }
                            | RelayClientMsg::Key { .. }
                            | RelayClientMsg::Ping { .. }
                                if !login_vale(verificador.as_ref(), claims.as_ref()) =>
                            {
                                // Logout, token revogado ou vencido: a conexão já aberta não vale mais.
                                // Sair do laço solta as teclas que ela deixou apertadas.
                                warn!(session_id = %session_id_for_recv, "Login da conexão não vale mais; fechando a entrada remota");
                                avisos.avisar(
                                    &aviso_tx,
                                    "Seu login expirou ou foi encerrado: entre de novo".into(),
                                );
                                // Dá tempo de o aviso sair antes de a conexão ser fechada.
                                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                                break;
                            }
                            RelayClientMsg::Click { .. } | RelayClientMsg::Key { .. }
                                if !crate::remote_input::pode_injetar(claims.as_ref()) =>
                            {
                                // Só admin assume o controle; um token sem esse papel (mesmo com o
                                // mesmo dono) não injeta nada.
                                avisos.avisar(
                                    &aviso_tx,
                                    "Só administrador usa a entrada remota".into(),
                                );
                            }
                            RelayClientMsg::Click { x, y, button } => {
                                info!(session_id = %session_id_for_recv, x, y, button = %button, "Remote click received");
                                if !limite.permite() {
                                    avisos.avisar(&aviso_tx, "Eventos demais por segundo".into());
                                } else if let Some(e) = &entrada {
                                    match e.clique(
                                        &session_id_for_recv,
                                        usuario_recv.as_deref(),
                                        x,
                                        y,
                                        &button,
                                    ) {
                                        Ok(()) => avisos.limpar(),
                                        Err(r) => avisos.avisar(&aviso_tx, r.texto()),
                                    }
                                } else {
                                    avisos.avisar(
                                        &aviso_tx,
                                        "Entrada remota desligada neste gateway".into(),
                                    );
                                }
                            }
                            RelayClientMsg::Touch { x, y, action } => {
                                // Toque ainda não vira entrada no computador: avisar em vez de calar.
                                info!(session_id = %session_id_for_recv, x, y, action = %action, "Remote touch received (não suportado)");
                                avisos.avisar(
                                    &aviso_tx,
                                    "Toque ainda não é suportado: use o mouse e o teclado".into(),
                                );
                            }
                            RelayClientMsg::Key { code, pressed } => {
                                // O código da tecla NÃO vai para o log: seria senha digitada em texto puro.
                                info!(session_id = %session_id_for_recv, pressed, "Remote key received");
                                if let (false, Some(e)) = (pressed, &entrada) {
                                    // Soltar uma tecla que esta conexão apertou nunca é recusado
                                    // (nem pelo limite de taxa): senão ela fica presa no sistema.
                                    if apertadas.remove(&code) {
                                        let _ = e.soltar(&code);
                                        continue;
                                    }
                                }
                                if !limite.permite() {
                                    avisos.avisar(&aviso_tx, "Eventos demais por segundo".into());
                                } else if let Some(e) = &entrada {
                                    match e.tecla(
                                        &session_id_for_recv,
                                        usuario_recv.as_deref(),
                                        &code,
                                        pressed,
                                    ) {
                                        Ok(()) => {
                                            avisos.limpar();
                                            if pressed {
                                                apertadas.insert(code);
                                            }
                                        }
                                        Err(r) => avisos.avisar(&aviso_tx, r.texto()),
                                    }
                                } else {
                                    avisos.avisar(
                                        &aviso_tx,
                                        "Entrada remota desligada neste gateway".into(),
                                    );
                                }
                            }
                            RelayClientMsg::Ping { ts } => {
                                let latency = now_millis().saturating_sub(ts);
                                let quality = RelayServerMsg::Quality {
                                    fps: 0.0,
                                    latency_ms: latency,
                                    bitrate_kbps: 0,
                                };
                                let _ = tx.send(quality);
                            }
                        }
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
        // Conexão acabou: solta qualquer tecla que ficou apertada.
        if let Some(e) = &entrada {
            for tecla in &apertadas {
                let _ = e.soltar(tecla);
            }
        }
    });

    tokio::select! {
        // O cliente sumiu: `recv_task` segue sozinha até o fluxo acabar e solta as teclas apertadas.
        _ = &mut send_task => {},
        // Fim por nossa parte (cliente saiu, ou o login deixou de valer): sem isto a task de envio
        // ficaria viva com o socket aberto, e o WebSocket não fecharia.
        _ = &mut recv_task => send_task.abort(),
    }

    state.cleanup_session(&session_id_cleanup);
    info!(session_id = %session_id_cleanup, "WebSocket relay connection closed");
}

/// Cria o router de WebRTC relay.
pub fn create_webrtc_relay_router(state: WebRtcRelayState) -> Router {
    Router::new()
        .route("/ws/computer-view/:session_id", get(ws_computer_view))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_vale_so_enquanto_nao_venceu_nem_foi_revogado() {
        use zylos_auth::{Claims, TokenConfig, TokenService};
        let svc = TokenService::new(TokenConfig {
            secret: "relay-login-test-secret-0123456789abcdef".into(),
            ..TokenConfig::default()
        })
        .unwrap();
        let viva = Claims::new("u".into(), "t".into(), vec![], 600);
        let vencida = Claims::new("u".into(), "t".into(), vec![], -5);
        assert!(login_vale(Some(&svc), Some(&viva)));
        assert!(!login_vale(Some(&svc), Some(&vencida)), "token vencido");
        svc.revoke_jti(&viva.jti, viva.exp);
        assert!(!login_vale(Some(&svc), Some(&viva)), "token revogado");
        // Sem login (gateway local) não há o que conferir: a entrada já recusa quem não tem usuário.
        assert!(login_vale(None, None));
        // Sem serviço de tokens, vale só a validade.
        assert!(login_vale(None, Some(&viva)));
        assert!(!login_vale(None, Some(&vencida)));
    }

    #[test]
    fn relogio_que_recua_nao_faz_token_vencido_voltar_a_valer() {
        use std::sync::atomic::AtomicU64;
        let marca = AtomicU64::new(0);
        assert_eq!(nao_volta(&marca, 5_000), 5_000);
        assert_eq!(nao_volta(&marca, 9_000), 9_000);
        // O relógio do sistema recuou 4 s: continua valendo a maior leitura.
        assert_eq!(nao_volta(&marca, 5_000), 9_000);
        assert_eq!(nao_volta(&marca, 9_500), 9_500);
    }

    #[test]
    fn token_vencido_continua_recusado_se_o_relogio_do_sistema_recuar() {
        use std::sync::atomic::AtomicU64;
        use zylos_auth::{Claims, TokenConfig, TokenService};
        let svc = TokenService::new(TokenConfig {
            secret: "relay-relogio-test-secret-0123456789abcdef".into(),
            ..TokenConfig::default()
        })
        .unwrap();
        let mut c = Claims::new("u".into(), "t".into(), vec![], 600);
        c.exp = 1_000;
        let marca = AtomicU64::new(0);
        // Relógio do sistema em 999 s: o token ainda vale.
        let agora = now_millis_com(&marca, || 999_000);
        assert!(login_vale_em(Some(&svc), Some(&c), agora));
        // Passa de 1000 s: venceu.
        let agora = now_millis_com(&marca, || 1_001_000);
        assert!(!login_vale_em(Some(&svc), Some(&c), agora));
        // O relógio do sistema recua para 500 s (NTP, hora mudada à mão): segue vencido.
        let agora = now_millis_com(&marca, || 500_000);
        assert_eq!(agora, 1_001_000, "a leitura não pode andar para trás");
        assert!(!login_vale_em(Some(&svc), Some(&c), agora));
    }

    #[test]
    fn limpar_com_espectador_ligado_nunca_troca_o_canal_dele() {
        use std::sync::Arc;
        let estado = Arc::new(WebRtcRelayState::new());
        let tx = estado.get_or_create_channel("s").unwrap();
        let mut rx = tx.subscribe();
        // Uma thread limpa sem parar enquanto outra reconecta: a conferência tem de ser atômica.
        // Se a sessão sumir do mapa por um instante, a reconexão cria um canal novo e quem já
        // estava ligado fica falando com um canal que ninguém mais publica.
        let limpa = {
            let e = estado.clone();
            std::thread::spawn(move || {
                for _ in 0..200_000 {
                    e.cleanup_session("s");
                }
            })
        };
        for _ in 0..200_000 {
            let atual = estado.get_or_create_channel("s").unwrap();
            assert!(
                atual.same_channel(&tx),
                "a reconexão recebeu um canal diferente do de quem já estava ligado"
            );
        }
        limpa.join().unwrap();
        tx.send(RelayServerMsg::Error {
            message: "oi".into(),
        })
        .unwrap();
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn limpar_sem_espectador_remove_o_canal() {
        let estado = WebRtcRelayState::new();
        let _ = estado.get_or_create_channel("s").unwrap();
        estado.cleanup_session("s");
        assert!(estado.sessions.is_empty());
    }

    #[test]
    fn test_relay_state_new() {
        let state = WebRtcRelayState::new();
        assert!(state.sessions.is_empty());
    }

    #[test]
    fn test_get_or_create_channel() {
        let state = WebRtcRelayState::new();
        assert!(state.get_or_create_channel("test-session").is_some());
        assert_eq!(state.sessions.len(), 1);
        // Same session returns existing channel without hitting limit.
        assert!(state.get_or_create_channel("test-session").is_some());
        assert_eq!(state.sessions.len(), 1);
    }

    #[test]
    fn test_cleanup_session() {
        let state = WebRtcRelayState::new();
        assert!(state.get_or_create_channel("cleanup-test").is_some());
        assert_eq!(state.sessions.len(), 1);
        state.cleanup_session("cleanup-test");
        assert!(state.sessions.is_empty());
    }

    #[test]
    fn f15_relay_session_cap_enforced() {
        let mut state = WebRtcRelayState::new();
        state.max_sessions = 2;
        assert!(state.get_or_create_channel("s1").is_some());
        assert!(state.get_or_create_channel("s2").is_some());
        // Third distinct session must be rejected.
        assert!(state.get_or_create_channel("s3").is_none());
        // Reconnecting to an existing session still works.
        assert!(state.get_or_create_channel("s1").is_some());
    }

    #[test]
    fn test_server_msg_serialize() {
        let msg = RelayServerMsg::Frame {
            data: "abc123".to_string(),
            ts: 1000,
            seq: 1,
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"type\":\"frame\""));
    }

    #[test]
    fn test_client_msg_deserialize() {
        let json = r#"{"type":"click","x":100,"y":200,"button":"left"}"#;
        let msg: RelayClientMsg = serde_json::from_str(json).unwrap();
        match msg {
            RelayClientMsg::Click { x, y, button } => {
                assert_eq!(x, 100);
                assert_eq!(y, 200);
                assert_eq!(button, "left");
            }
            _ => panic!("Expected Click variant"),
        }
    }

    #[test]
    fn test_quality_msg_serialize() {
        let msg = RelayServerMsg::Quality {
            fps: 15.5,
            latency_ms: 85,
            bitrate_kbps: 1200,
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"type\":\"quality\""));
        assert!(json.contains("\"fps\":15.5"));
    }
}
