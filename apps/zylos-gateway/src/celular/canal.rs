//! `GET /celular/canal` (29.F1): um WebSocket por aparelho, por onde o PC pede ações.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::time::{timeout, timeout_at, Instant};
use zylos_celular_canal::{DoCelular, DoPc, BATIMENTO_S, MAX_MENSAGEM, VERSAO};

use super::aparelhos::CanaisCelular;
use crate::relay_api::{agora, AparelhoAtivo, RelayState};

const PRAZO_HELLO: Duration = Duration::from_secs(10);
/// Celular que não lê não prende a tarefa.
const PRAZO_ENVIO: Duration = Duration::from_secs(10);
const SILENCIO: Duration = Duration::from_secs(3 * BATIMENTO_S - 1);
const RUINS_MAX: u32 = 5;

/// A camada `so_celular` põe o [`AparelhoAtivo`]; sem ela a rota não existe.
pub async fn canal(
    State(st): State<RelayState>,
    aparelho: Option<Extension<AparelhoAtivo>>,
    ws: WebSocketUpgrade,
) -> Response {
    let Some(Extension(aparelho)) = aparelho else {
        let corpo = json!({ "error": "so_pela_porta_do_celular" });
        return (StatusCode::NOT_FOUND, Json(corpo)).into_response();
    };
    ws.max_message_size(MAX_MENSAGEM)
        .max_frame_size(MAX_MENSAGEM)
        .on_upgrade(move |socket| conversar(st, aparelho, socket))
}

/// Desliga em qualquer fim, inclusive com a tarefa largada.
struct AoSair {
    canais: Arc<CanaisCelular>,
    id: String,
    conexao: u64,
}

impl Drop for AoSair {
    fn drop(&mut self) {
        self.canais.desligar(&self.id, self.conexao);
    }
}

fn recusa(codigo: &str, mensagem: &str) -> DoPc {
    DoPc::Erro {
        codigo: codigo.into(),
        mensagem: mensagem.into(),
    }
}

async fn conversar(st: RelayState, aparelho: AparelhoAtivo, socket: WebSocket) {
    let (mut envio, mut entrada) = socket.split();
    let (capacidades, controle) = match esperar_hello(&mut entrada).await {
        Ok(hello) => hello,
        Err(erro) => {
            if let Some(erro) = erro {
                enviar(&mut envio, &erro).await;
                let _ = timeout(PRAZO_ENVIO, envio.close()).await;
            }
            return;
        }
    };
    let tenant = &aparelho.identidade.tenant;
    let (conexao, acoes) =
        st.canais
            .ligar(tenant, &aparelho.id, &aparelho.nome, capacidades, controle);
    let _ao_sair = AoSair {
        canais: st.canais.clone(),
        id: aparelho.id.clone(),
        conexao,
    };
    tracing::info!(target: "auditoria", aparelho = %aparelho.id, "celular: canal ligado");
    let motivo = lacos(&st, &aparelho.id, conexao, &mut envio, &mut entrada, acoes).await;
    if motivo == "revogado" {
        let erro = recusa("revogado", "este celular foi desconectado no PC");
        enviar(&mut envio, &erro).await;
    }
    let _ = timeout(PRAZO_ENVIO, envio.close()).await;
    tracing::info!(target: "auditoria", aparelho = %aparelho.id, motivo, "celular: canal desligado");
}

/// Atende até a conexão acabar e devolve o motivo.
async fn lacos(
    st: &RelayState,
    id: &str,
    conexao: u64,
    envio: &mut SplitSink<WebSocket, Message>,
    entrada: &mut SplitStream<WebSocket>,
    mut acoes: tokio::sync::mpsc::Receiver<DoPc>,
) -> &'static str {
    if !enviar(envio, &DoPc::Bemvindo { versao: VERSAO }).await {
        return "envio";
    }
    let mut ouvido = Instant::now();
    let mut ruins = 0;
    let mut relogio = tokio::time::interval(Duration::from_secs(BATIMENTO_S));
    relogio.tick().await;
    loop {
        tokio::select! {
            acao = acoes.recv() => {
                // O canal só fecha quando o aparelho é revogado ou liga de novo.
                let Some(acao) = acao else {
                    return if ainda_ativo(st, id).await { "substituido" } else { "revogado" };
                };
                if !enviar(envio, &acao).await {
                    return "envio";
                }
            }
            chegou = entrada.next() => {
                let Some(Ok(mensagem)) = chegou else {
                    return "queda";
                };
                ouvido = Instant::now();
                let lida = match &mensagem {
                    Message::Close(_) => return "fechado pelo celular",
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Text(t) => serde_json::from_str(t).ok(),
                    Message::Binary(_) => None,
                };
                match lida {
                    Some(DoCelular::Resultado { id: acao, desfecho }) => {
                        st.canais.resultado(id, conexao, &acao, desfecho);
                    }
                    Some(DoCelular::Situacao { controle }) => {
                        st.canais.situacao(id, conexao, controle);
                    }
                    Some(DoCelular::Batimento) => {}
                    Some(DoCelular::Hello { .. }) | None => {
                        ruins += 1;
                        tracing::warn!(aparelho = %id, "celular: mensagem fora do protocolo");
                        if ruins == RUINS_MAX {
                            return "mensagens ruins";
                        }
                        continue;
                    }
                }
                ruins = 0;
            }
            _ = relogio.tick() => {
                if ouvido.elapsed() > SILENCIO {
                    return "silencio";
                }
                if !ainda_ativo(st, id).await {
                    return "revogado";
                }
                if !enviar(envio, &DoPc::Batimento).await {
                    return "envio";
                }
            }
        }
    }
}

/// Erro do banco não derruba o canal: só a resposta clara de que o aparelho saiu.
async fn ainda_ativo(st: &RelayState, id: &str) -> bool {
    let (store, id) = (st.store.clone(), id.to_string());
    let r = tokio::task::spawn_blocking(move || store.ativo_por_id(&id, agora())).await;
    !matches!(r, Ok(Ok(None)))
}

/// Capacidades e controle do `Hello`. `Err(Some(_))` vai para o celular antes de fechar.
async fn esperar_hello(
    entrada: &mut SplitStream<WebSocket>,
) -> Result<(Vec<String>, bool), Option<DoPc>> {
    let fim = Instant::now() + PRAZO_HELLO;
    loop {
        let texto = match timeout_at(fim, entrada.next()).await {
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
            Ok(Some(Ok(Message::Text(t)))) => t,
            Ok(Some(Ok(Message::Binary(_)))) => String::new(),
            _ => return Err(None),
        };
        return match serde_json::from_str(&texto) {
            Ok(DoCelular::Hello {
                versao: VERSAO,
                capacidades,
                controle,
            }) => Ok((capacidades, controle)),
            Ok(DoCelular::Hello { .. }) => Err(Some(recusa(
                "versao",
                "atualize o zylos no celular e no PC para a mesma versão",
            ))),
            _ => Err(Some(recusa(
                "hello",
                "a primeira mensagem precisa ser Hello",
            ))),
        };
    }
}

async fn enviar(envio: &mut SplitSink<WebSocket, Message>, m: &DoPc) -> bool {
    let Ok(texto) = serde_json::to_string(m) else {
        return false;
    };
    matches!(
        timeout(PRAZO_ENVIO, envio.send(Message::Text(texto))).await,
        Ok(Ok(()))
    )
}
