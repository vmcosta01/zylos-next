use axum::{
    extract::{Query, State},
    response::sse::{Event as SseEvent, Sse},
    routing::get,
    Router,
};
use futures::stream::{Stream, StreamExt};
use serde::Deserialize;
use std::collections::VecDeque;
use std::convert::Infallible;
use std::pin::Pin;
use std::time::Duration;

use crate::agui::AgUiEvent;
use crate::event_bus::EventBus;

#[derive(Debug, Deserialize, utoipa::ToSchema, utoipa::IntoParams)]
/// Estrutura FilterParams.
pub struct FilterParams {
    /// Comma-separated event type names to include (e.g. "heartbeat,text_start").
    /// If absent or empty, all events are forwarded.
    pub filter: Option<String>,
    /// Última sequência já vista pelo cliente (cabeçalho Last-Event-ID ou ?cursor=N).
    pub cursor: Option<u64>,
}

/// Build the Axum router with the SSE and WebSocket endpoints.
///
/// Decidir uma aprovação não passa mais por aqui: a rota única fica no gateway
/// (`zylos-approval`, F15.4).
pub fn create_router(bus: EventBus) -> Router {
    Router::new()
        .route("/events", get(sse_handler))
        .route("/ws", axum::routing::get(crate::ws::ws_handler))
        .with_state(bus)
}

/// Função parse event types.
pub fn parse_event_types(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Função matches filter.
pub fn matches_filter(event: &AgUiEvent, types: &[String]) -> bool {
    if types.is_empty() {
        return true;
    }
    let name = match event {
        AgUiEvent::Heartbeat { .. } => "heartbeat",
        AgUiEvent::TextMessageStart { .. } => "text_message_start",
        AgUiEvent::TextMessageContent { .. } => "text_message_content",
        AgUiEvent::TextMessageEnd { .. } => "text_message_end",
        AgUiEvent::ToolCallStart { .. } => "tool_call_start",
        AgUiEvent::ToolCallResult { .. } => "tool_call_result",
        AgUiEvent::StateSnapshot { .. } => "state_snapshot",
        AgUiEvent::Error { .. } => "error",
        AgUiEvent::RunStarted { .. } => "run_started",
        AgUiEvent::RunFinished { .. } => "run_finished",
        AgUiEvent::ToolCallEnd { .. } => "tool_call_end",
        AgUiEvent::CustomEvent { .. } => "custom_event",
        AgUiEvent::ApprovalRequest { .. } => "approval_request",
        AgUiEvent::ApprovalResponse { .. } => "approval_response",
    };
    types.iter().any(|t| t.as_str() == name)
}

type SseStream = Pin<Box<dyn Stream<Item = Result<SseEvent, Infallible>> + Send>>;

/// Predicado de filtro compartilhado entre SSE e WebSocket.
/// Lista vazia aceita tudo; caso contrário, decodifica o AgUiEvent do envelope
/// e compara o nome do tipo com a lista pedida.
pub fn predicado_filtro(
    types: Vec<String>,
) -> impl Fn(&crate::event_types::EventEnvelope) -> bool + Clone + Send + Sync + 'static {
    move |envelope| {
        if types.is_empty() {
            return true;
        }
        if let crate::event_types::ZylosEvent::Custom(ref c) = envelope.payload {
            if c.name == "AgUiEvent" {
                if let Ok(agui) = serde_json::from_value::<AgUiEvent>(c.payload.clone()) {
                    return matches_filter(&agui, &types);
                }
            }
        }
        false
    }
}

/// Quantos eventos a retomada busca por vez.
const LOTE_RETOMADA: usize = 1_000;
/// Teto de eventos de uma retomada: um cliente muito atrasado recebe uma lacuna até o presente em
/// vez de prender o servidor lendo o histórico inteiro.
const TETO_RETOMADA: usize = 10 * LOTE_RETOMADA;

/// O que a retomada manda ao cliente antes do fluxo ao vivo.
pub(crate) enum Saida {
    /// Aviso de que algo se perdeu.
    Lacuna(crate::event_bus::Lacuna),
    /// Evento recuperado.
    Evento(crate::event_types::EventEnvelope),
}

/// Retomada do cursor para um cliente (F46.3), usada pelo `/events` e pelo `/ws`: busca em lotes
/// tudo o que veio depois do cursor, aplica o mesmo filtro de tipos do fluxo ao vivo e põe em
/// `maior_enviada` a sequência a partir da qual o ao vivo segue (nada se repete). Se o servidor
/// reiniciou, a numeração recomeçou: o ao vivo segue do que existe agora.
pub(crate) fn retomada_para_cliente(
    bus: &EventBus,
    cursor: u64,
    types: &[String],
    maior_enviada: &mut u64,
) -> Vec<Saida> {
    let mut saida = Vec::new();
    if cursor == 0 {
        return saida;
    }
    let pred = predicado_filtro(types.to_vec());
    let mut desde = cursor;
    let mut lidos = 0;
    loop {
        let ret = match bus.retomar(desde, LOTE_RETOMADA) {
            Ok(r) => r,
            Err(err) => {
                tracing::warn!(erro = %err, desde, "retomada interrompida");
                break;
            }
        };
        if desde == cursor {
            *maior_enviada = cursor.min(ret.ultima);
        }
        if let Some(lacuna) = ret.lacuna {
            saida.push(Saida::Lacuna(lacuna));
        }
        let cheio = ret.eventos.len() == LOTE_RETOMADA;
        lidos += ret.eventos.len();
        for envelope in ret.eventos {
            desde = envelope.sequence;
            if envelope.sequence > *maior_enviada {
                *maior_enviada = envelope.sequence;
                if pred(&envelope) {
                    saida.push(Saida::Evento(envelope));
                }
            }
        }
        if !cheio {
            break;
        }
        if lidos >= TETO_RETOMADA {
            saida.push(Saida::Lacuna(crate::event_bus::Lacuna {
                desde,
                ate: ret.ultima,
                motivo: crate::event_bus::MotivoLacuna::Descartados,
            }));
            *maior_enviada = ret.ultima;
            break;
        }
    }
    saida
}

fn saida_sse(s: Saida) -> Option<SseEvent> {
    match s {
        Saida::Lacuna(l) => Some(
            SseEvent::default()
                .event("lacuna")
                .data(serde_json::to_string(&l).ok()?),
        ),
        Saida::Evento(e) => evento_sse(&e),
    }
}

/// Evento SSE a partir de um envelope já aprovado pelo filtro e pela sequência.
fn evento_sse(envelope: &crate::event_types::EventEnvelope) -> Option<SseEvent> {
    let json = serde_json::to_string(envelope).ok()?;
    Some(
        SseEvent::default()
            .id(envelope.sequence.to_string())
            .data(json),
    )
}

/// Cursor de retomada (F46.3): o `?cursor=N` vence; senão, o cabeçalho `Last-Event-ID` que o
/// `EventSource` do navegador manda sozinho ao reconectar.
pub fn cursor_do_pedido(headers: &axum::http::HeaderMap, da_query: Option<u64>) -> Option<u64> {
    da_query.or_else(|| {
        headers
            .get("last-event-id")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok())
    })
}

async fn sse_handler(
    State(bus): State<EventBus>,
    headers: axum::http::HeaderMap,
    Query(params): Query<FilterParams>,
) -> Sse<SseStream> {
    let types = params
        .filter
        .as_deref()
        .map(parse_event_types)
        .unwrap_or_default();

    // Primeiro assina o barramento, depois retoma do cursor (nada se perde no meio).
    let recv = Box::pin(bus.subscribe_filtered_legacy(predicado_filtro(types.clone())));

    let cursor = cursor_do_pedido(&headers, params.cursor).unwrap_or(0);
    let mut maior_enviada: u64 = 0;
    let pendentes: VecDeque<SseEvent> =
        retomada_para_cliente(&bus, cursor, &types, &mut maior_enviada)
            .into_iter()
            .filter_map(saida_sse)
            .collect();

    let stream: SseStream = Box::pin(futures::stream::unfold(
        (recv, maior_enviada, pendentes, bus.clone(), types),
        |(mut recv, mut maior_enviada, mut pendentes, bus, types)| async move {
            loop {
                // Eventos da retomada (ou da lacuna) saem primeiro.
                if let Some(ev) = pendentes.pop_front() {
                    return Some((
                        Ok::<_, Infallible>(ev),
                        (recv, maior_enviada, pendentes, bus, types),
                    ));
                }
                match recv.next().await {
                    // Evento ao vivo novo: pula o que já foi enviado na retomada.
                    Some(Ok(envelope)) => {
                        if envelope.sequence <= maior_enviada {
                            continue;
                        }
                        maior_enviada = envelope.sequence;
                        let Some(ev) = evento_sse(&envelope) else {
                            continue;
                        };
                        return Some((Ok(ev), (recv, maior_enviada, pendentes, bus, types)));
                    }
                    // Lagged: não para, retoma do último enviado e segue.
                    Some(Err(_lagged)) => {
                        let desde = maior_enviada;
                        pendentes.extend(
                            retomada_para_cliente(&bus, desde, &types, &mut maior_enviada)
                                .into_iter()
                                .filter_map(saida_sse),
                        );
                    }
                    // Barramento encerrado.
                    None => return None,
                }
            }
        },
    ));

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("heartbeat"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_sse_endpoint_returns_200() {
        let bus = EventBus::new(16, None);
        let app = create_router(bus);

        let request = Request::builder()
            .uri("/events")
            .header("accept", "text/event-stream")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "text/event-stream"
        );
    }

    fn conteudo(bus: &EventBus, delta: &str) {
        let _ = bus.publish_agui(AgUiEvent::TextMessageContent {
            message_id: "m1".into(),
            delta: delta.into(),
        });
    }

    /// Lê o corpo do SSE até `ate` aparecer (o fluxo não termina sozinho).
    async fn ler_ate(resp: axum::response::Response, ate: &str) -> String {
        let mut corpo = String::new();
        let mut dados = resp.into_body().into_data_stream();
        while !corpo.contains(ate) {
            let pedaco = tokio::time::timeout(Duration::from_secs(5), dados.next())
                .await
                .expect("o SSE parou de mandar")
                .expect("o SSE fechou")
                .unwrap();
            corpo.push_str(&String::from_utf8_lossy(&pedaco));
        }
        corpo
    }

    async fn abrir(bus: &EventBus, uri: &str, ultimo: Option<&str>) -> axum::response::Response {
        let mut req = Request::builder()
            .uri(uri)
            .header("accept", "text/event-stream");
        if let Some(id) = ultimo {
            req = req.header("last-event-id", id);
        }
        create_router(bus.clone())
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn sse_com_cursor_recebe_so_o_que_falta_e_nada_se_repete() {
        let bus = EventBus::new(16, None);
        for d in ["a", "b", "c"] {
            conteudo(&bus, d);
        }
        // O EventSource do navegador manda o último id sozinho ao reconectar.
        let resp = abrir(&bus, "/events?filter=text_message_content", Some("1")).await;
        let bus2 = bus.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            conteudo(&bus2, "d");
        });
        let corpo = ler_ate(resp, "\"delta\":\"d\"").await;
        assert!(!corpo.contains("\"delta\":\"a\""), "{corpo}");
        for d in ["b", "c", "d"] {
            assert_eq!(
                corpo.matches(&format!("\"delta\":\"{d}\"")).count(),
                1,
                "{corpo}"
            );
        }
        assert!(corpo.contains("id: 2"), "cada evento leva o id: {corpo}");
        assert!(!corpo.contains("event: lacuna"), "{corpo}");
    }

    #[tokio::test]
    async fn sse_avisa_a_lacuna_quando_o_diario_ja_descartou() {
        let bus = EventBus::new(16, None).with_diario(2);
        for d in ["a", "b", "c", "d"] {
            conteudo(&bus, d);
        }
        let resp = abrir(&bus, "/events?cursor=1", None).await;
        let corpo = ler_ate(resp, "\"delta\":\"d\"").await;
        let lacuna = corpo.find("event: lacuna").expect("aviso de lacuna");
        assert!(corpo.contains("\"desde\":1,\"ate\":2"), "{corpo}");
        assert!(
            lacuna < corpo.find("\"delta\":\"c\"").unwrap(),
            "o aviso vem antes"
        );
    }
}
