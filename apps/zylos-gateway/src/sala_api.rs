//! F49.4: rotas da sala de reunião.
//!
//! - `POST /api/v1/salas` e `POST /api/v1/salas/:id/convites` (com login): criam a sala e os
//!   convites. O token vai no fragmento `#` do link, que o navegador não manda ao servidor,
//!   então não cai em log de acesso.
//! - `GET /sala/:id/sinal` (WebSocket, sem login: o convite é a credencial): a 1ª mensagem é
//!   `{"tipo":"entrar","convite":"…","nome":"…"}`; depois vêm os pedidos de
//!   [`zylos_live_comm::salas::Pedido`]. A lógica (espera, aprovação do dono, sinalização só
//!   entre aprovados, DTLS-SRTP obrigatório) fica em `zylos_live_comm::salas`; aqui só há
//!   transporte. Nunca vão para o log o token nem o SDP.
//! - F49.10: logo antes do `aprovado`, quem entra recebe `{"tipo":"ice",…}` com o STUN/TURN
//!   embutido ([`crate::sala_turn`]) e credenciais de vida curta, para funcionar fora da
//!   mesma rede. O TURN só sobe (na 1ª entrada) se `ZYLOS_TURN_IP_PUBLICO` estiver definida.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use futures_util::stream::SplitStream;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;
use tokio::sync::OnceCell;
use zylos_live_comm::salas::{Aviso, Envios, ErroSala, Pedido, Salas};

use crate::identidade::Identidade;
use crate::sala_escuta::{self, ConfigTranscricao, Fala, Transcritor, TranscritorHttp};
use crate::sala_sfu::{Comando, ConfigSfu, Sfu};
use crate::sala_turn::{ConfigTurn, Turn};

/// Tamanho máximo de uma mensagem do WebSocket (um SDP cabe com folga).
pub const MAX_MENSAGEM: usize = 64 * 1024;

/// Prazo para a mensagem de entrada chegar.
const PRAZO_ENTRADA: Duration = Duration::from_secs(10);

/// Validade das credenciais TURN entregues a quem foi aprovado (um dia de reuniões).
const VIDA_CREDENCIAL: Duration = Duration::from_secs(8 * 60 * 60);

type Conexoes = HashMap<(String, String), mpsc::UnboundedSender<Message>>;

/// Salas abertas e o canal de envio de cada participante conectado.
#[derive(Clone, Default)]
pub struct SalasApi {
    salas: Arc<Mutex<Salas>>,
    conexoes: Arc<Mutex<Conexoes>>,
    turn: Arc<OnceCell<Option<Turn>>>,
    sfu: Arc<std::sync::OnceLock<Option<Sfu>>>,
    transcritor: Arc<std::sync::OnceLock<Option<Arc<dyn Transcritor>>>>,
    /// Salas que o agente está ouvindo (F49.7).
    escutando: Arc<Mutex<std::collections::HashSet<String>>>,
}

/// Maior SDP aceito pela sinalização do SFU.
const MAX_SDP: usize = 64 * 1024;

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn texto(valor: &impl serde::Serialize) -> Message {
    Message::Text(serde_json::to_string(valor).unwrap_or_default())
}

fn erro(mensagem: impl std::fmt::Display) -> Message {
    texto(&json!({ "tipo": "erro", "mensagem": mensagem.to_string() }))
}

impl SalasApi {
    fn salas(&self) -> MutexGuard<'_, Salas> {
        travar(&self.salas)
    }

    /// O TURN da sala, se configurado; sobe na 1ª vez.
    async fn turn(&self) -> Option<&Turn> {
        self.turn
            .get_or_init(|| async {
                let Some(cfg) = ConfigTurn::do_ambiente() else {
                    if std::env::var_os("ZYLOS_TURN_IP_PUBLICO").is_some() {
                        tracing::warn!(
                            "configuração ZYLOS_TURN_* inválida ou incompleta; a sala segue sem STUN/TURN"
                        );
                    }
                    return None;
                };
                match Turn::iniciar(cfg).await {
                    Ok(turn) => Some(turn),
                    Err(e) => {
                        tracing::warn!("{e}; a sala segue sem STUN/TURN");
                        None
                    }
                }
            })
            .await
            .as_ref()
    }

    /// O SFU da sala (F49.6), se configurado; sobe na 1ª vez.
    fn sfu(&self) -> Option<&Sfu> {
        self.sfu
            .get_or_init(|| {
                let cfg = ConfigSfu::do_ambiente()?;
                Sfu::iniciar(cfg)
                    .map_err(|e| {
                        tracing::warn!("SFU da sala não subiu: {e}; a sala segue em malha P2P")
                    })
                    .ok()
            })
            .as_ref()
    }

    /// Quem transcreve as falas (F49.7), se configurado.
    fn transcritor(&self) -> Option<&Arc<dyn Transcritor>> {
        self.transcritor
            .get_or_init(|| {
                ConfigTranscricao::do_ambiente()
                    .map(|c| Arc::new(TranscritorHttp::new(c)) as Arc<dyn Transcritor>)
            })
            .as_ref()
    }

    /// F49.7: o agente ouve a sala só enquanto todos aceitaram gravar (F49.5); liga e
    /// desliga a escuta conforme isso muda.
    fn ajustar_escuta(&self, sala: &str) {
        let (Some(sfu), Some(transcritor)) = (self.sfu(), self.transcritor()) else {
            return;
        };
        let liberada = self.salas().pode_gravar(sala).is_ok();
        let mut escutando = travar(&self.escutando);
        if liberada == escutando.contains(sala) {
            return;
        }
        if !liberada {
            escutando.remove(sala);
            sfu.enviar(Comando::PararDeOuvir {
                sala: sala.to_string(),
            });
            return;
        }
        escutando.insert(sala.to_string());
        let (tx, pacotes) = mpsc::unbounded_channel();
        let (tx_fala, mut falas) = mpsc::unbounded_channel();
        sfu.enviar(Comando::Ouvir {
            sala: sala.to_string(),
            tx,
        });
        let liberada = {
            let (salas, sala) = (self.salas.clone(), sala.to_string());
            Arc::new(move || travar(&salas).pode_gravar(&sala).is_ok())
        };
        sala_escuta::ouvir(pacotes, transcritor.clone(), liberada, tx_fala);
        let (api, sala) = (self.clone(), sala.to_string());
        tokio::spawn(async move {
            while let Some(fala) = falas.recv().await {
                api.publicar_fala(&sala, fala);
            }
        });
    }

    /// Manda a fala transcrita a quem está na chamada, com o nome de quem falou. Confere
    /// o aceite de novo: uma fala que chega depois de alguém recusar não sai.
    fn publicar_fala(&self, sala: &str, fala: Fala) {
        let (nome, aprovados) = {
            let salas = self.salas();
            if salas.pode_gravar(sala).is_err() {
                return;
            }
            let pessoas = salas.participantes(sala);
            let Some(nome) = pessoas
                .iter()
                .find(|p| p.id == fala.pessoa)
                .map(|p| p.nome.clone())
            else {
                return;
            };
            (nome, pessoas.into_iter().map(|p| p.id).collect::<Vec<_>>())
        };
        let aviso = texto(&json!({ "tipo": "transcricao", "quem": nome, "texto": fala.texto }));
        let conexoes = travar(&self.conexoes);
        for id in aprovados {
            if let Some(tx) = conexoes.get(&(sala.to_string(), id)) {
                let _ = tx.send(aviso.clone());
            }
        }
    }

    /// Manda cada aviso a quem está conectado; quem foi recusado tem a conexão fechada e
    /// quem foi aprovado recebe antes os servidores ICE, com credencial só dele.
    fn entregar(&self, sala: &str, envios: Envios, turn: Option<&Turn>) {
        let conexoes = travar(&self.conexoes);
        for (destino, aviso) in envios {
            let Some(tx) = conexoes.get(&(sala.to_string(), destino)) else {
                continue;
            };
            if let (Aviso::Aprovado { voce, .. }, Some(turn)) = (&aviso, turn) {
                let ice = turn.servidores_ice(&format!("{sala}/{voce}"), VIDA_CREDENCIAL);
                let _ = tx.send(texto(&ice));
            }
            if matches!(aviso, Aviso::Aprovado { .. }) && self.sfu().is_some() {
                let _ = tx.send(texto(&json!({ "tipo": "modo", "sfu": true })));
            }
            let _ = tx.send(texto(&aviso));
            if aviso == Aviso::Recusado {
                let _ = tx.send(Message::Close(None));
            }
        }
    }
}

fn resposta_erro(e: ErroSala) -> Response {
    let status = match e {
        ErroSala::SalaInexistente => StatusCode::NOT_FOUND,
        _ => StatusCode::BAD_REQUEST,
    };
    (status, Json(json!({ "error": e.to_string() }))).into_response()
}

fn link(sala: &str, token: &str) -> String {
    format!("/sala/{sala}#convite={token}")
}

async fn criar_sala(State(api): State<SalasApi>, quem: Identidade) -> Response {
    let criada = api.salas().criar(&quem.tenant, &quem.dono, Utc::now());
    match criada {
        Ok((sala, token)) => {
            Json(json!({ "sala": sala, "link_dono": link(&sala, &token) })).into_response()
        }
        Err(e) => resposta_erro(e),
    }
}

#[derive(Deserialize, Default)]
struct PedidoConvite {
    usos: Option<u32>,
    validade_min: Option<i64>,
}

async fn criar_convite(
    State(api): State<SalasApi>,
    Path(sala): Path<String>,
    quem: Identidade,
    corpo: Option<Json<PedidoConvite>>,
) -> Response {
    let pedido = corpo.map(|Json(p)| p).unwrap_or_default();
    let usos = pedido.usos.unwrap_or(1);
    // Fora de 1 minuto a 30 dias o convite já seria recusado; aqui só evita o estouro.
    let minutos = pedido.validade_min.unwrap_or(60).clamp(0, 30 * 24 * 60 + 1);
    let validade = chrono::Duration::minutes(minutos);
    let convite = api
        .salas()
        .convidar(&sala, &quem.tenant, &quem.dono, usos, validade, Utc::now());
    match convite {
        Ok(token) => Json(json!({ "link": link(&sala, &token) })).into_response(),
        Err(e) => resposta_erro(e),
    }
}

/// Rotas com login, para montar dentro de `/api/v1`.
pub fn rotas_api(api: SalasApi) -> Router {
    Router::new()
        .route("/salas", post(criar_sala))
        .route("/salas/:id/convites", post(criar_convite))
        .with_state(api)
}

/// Rota pública do WebSocket de sinalização (fora de `/api/v1`).
pub fn rotas_publicas(api: SalasApi) -> Router {
    Router::new()
        .route("/sala/:id/sinal", get(sinal))
        .with_state(api)
}

async fn sinal(
    State(api): State<SalasApi>,
    Path(sala): Path<String>,
    origem: Option<ConnectInfo<SocketAddr>>,
    ws: WebSocketUpgrade,
) -> Response {
    let origem = origem.map_or("desconhecida".to_string(), |ConnectInfo(a)| {
        a.ip().to_string()
    });
    ws.max_message_size(MAX_MENSAGEM)
        .on_upgrade(move |socket| conexao(api, sala, origem, socket))
}

#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum SinalSfu {
    SfuOferta { sdp: String },
    SfuResposta { sdp: String },
}

#[derive(Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Entrada {
    Entrar { convite: String, nome: String },
}

/// Próxima mensagem de texto do cliente; `None` quando a conexão acaba.
async fn proximo_texto(rx: &mut SplitStream<WebSocket>) -> Option<String> {
    while let Some(Ok(msg)) = rx.next().await {
        match msg {
            Message::Text(t) => return Some(t),
            Message::Close(_) => return None,
            _ => {}
        }
    }
    None
}

async fn conexao(api: SalasApi, sala: String, origem: String, socket: WebSocket) {
    let (mut para_cliente, mut do_cliente) = socket.split();
    let (tx, mut fila) = mpsc::unbounded_channel::<Message>();
    let envio = tokio::spawn(async move {
        while let Some(msg) = fila.recv().await {
            let fechar = matches!(msg, Message::Close(_));
            if para_cliente.send(msg).await.is_err() || fechar {
                break;
            }
        }
    });

    let id = match tokio::time::timeout(PRAZO_ENTRADA, proximo_texto(&mut do_cliente)).await {
        Ok(Some(t)) => entrar(&api, &sala, &origem, &t, &tx, api.turn().await),
        _ => Err("a entrada não chegou a tempo".to_string()),
    };
    let id = match id {
        Ok(id) => id,
        Err(motivo) => {
            let _ = tx.send(erro(motivo));
            let _ = tx.send(Message::Close(None));
            drop(tx);
            let _ = envio.await;
            return;
        }
    };

    let mut no_sfu = false;
    while let Some(t) = proximo_texto(&mut do_cliente).await {
        if let Ok(sinal) = serde_json::from_str::<SinalSfu>(&t) {
            sinal_sfu(&api, &sala, &id, sinal, &tx, &mut no_sfu);
            continue;
        }
        let Ok(pedido) = serde_json::from_str::<Pedido>(&t) else {
            let _ = tx.send(erro("mensagem inválida: esperado um pedido em JSON"));
            continue;
        };
        let aprovar = matches!(pedido, Pedido::Aprovar { .. });
        let decidido = api.salas().decidir(&sala, &id, pedido);
        match decidido {
            Ok(envios) => {
                let turn = if aprovar { api.turn().await } else { None };
                api.entregar(&sala, envios, turn);
                api.ajustar_escuta(&sala);
            }
            Err(e) => {
                let _ = tx.send(erro(e));
            }
        }
    }

    envio.abort();
    if let (true, Some(sfu)) = (no_sfu, api.sfu()) {
        sfu.enviar(Comando::Sair {
            sala: sala.clone(),
            pessoa: id.clone(),
        });
    }
    travar(&api.conexoes).remove(&(sala.clone(), id.clone()));
    let saida = api.salas().sair(&sala, &id);
    api.entregar(&sala, saida, None);
    api.ajustar_escuta(&sala);
}

/// Oferta ou resposta para o SFU; só de quem está na chamada.
fn sinal_sfu(
    api: &SalasApi,
    sala: &str,
    id: &str,
    sinal: SinalSfu,
    tx: &mpsc::UnboundedSender<Message>,
    no_sfu: &mut bool,
) {
    let Some(sfu) = api.sfu() else {
        let _ = tx.send(erro("esta sala não tem servidor de mídia"));
        return;
    };
    if !api.salas().aprovado(sala, id) {
        let _ = tx.send(erro("só quem está na chamada fala com o servidor de mídia"));
        return;
    }
    *no_sfu = true;
    let (sala, pessoa) = (sala.to_string(), id.to_string());
    let comando = match sinal {
        SinalSfu::SfuOferta { sdp } | SinalSfu::SfuResposta { sdp } if sdp.len() > MAX_SDP => {
            let _ = tx.send(erro("SDP grande demais"));
            return;
        }
        SinalSfu::SfuOferta { sdp } => Comando::Oferta {
            sala,
            pessoa,
            sdp,
            tx: tx.clone(),
        },
        SinalSfu::SfuResposta { sdp } => Comando::Resposta { sala, pessoa, sdp },
    };
    sfu.enviar(comando);
}

/// Trata a 1ª mensagem: registra a conexão e entrega os avisos da entrada.
fn entrar(
    api: &SalasApi,
    sala: &str,
    origem: &str,
    t: &str,
    tx: &mpsc::UnboundedSender<Message>,
    turn: Option<&Turn>,
) -> Result<String, String> {
    let Ok(Entrada::Entrar { convite, nome }) = serde_json::from_str::<Entrada>(t) else {
        return Err(r#"envie primeiro {"tipo":"entrar","convite":"…","nome":"…"}"#.to_string());
    };
    let entrou = api
        .salas()
        .entrar(sala, &convite, &nome, origem, Utc::now());
    let (id, envios) = entrou.map_err(|e| e.to_string())?;
    travar(&api.conexoes).insert((sala.to_string(), id.clone()), tx.clone());
    api.entregar(sala, envios, turn);
    Ok(id)
}
