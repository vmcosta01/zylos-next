//! WebSocket endpoint for AG-UI streaming (Task 6.1.2)
//!
//! Provides a bidirectional WebSocket connection as an alternative to SSE.
//! Supports the same event filtering and heartbeat mechanism.

use axum::{
    extract::{Query, State, WebSocketUpgrade},
    response::IntoResponse,
};
use futures::{SinkExt, Stream, StreamExt};
use std::collections::VecDeque;

use crate::event_bus::EventBus;
use crate::routes::FilterParams;

/// WebSocket upgrade handler for AG-UI streaming
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(bus): State<EventBus>,
    headers: axum::http::HeaderMap,
    Query(mut params): Query<FilterParams>,
) -> impl IntoResponse {
    params.cursor = crate::routes::cursor_do_pedido(&headers, params.cursor);
    ws.on_upgrade(move |socket| handle_socket(socket, bus, params))
}

/// Texto que o `/ws` manda para cada item da retomada (F46.3).
fn saida_ws(s: crate::routes::Saida) -> Option<String> {
    match s {
        crate::routes::Saida::Lacuna(l) => Some(
            serde_json::json!({"tipo": "lacuna", "desde": l.desde, "ate": l.ate, "motivo": l.motivo})
                .to_string(),
        ),
        crate::routes::Saida::Evento(e) => serde_json::to_string(&e).ok(),
    }
}

async fn handle_socket(socket: axum::extract::ws::WebSocket, bus: EventBus, params: FilterParams) {
    let (mut sender, mut receiver) = socket.split();

    // Parse filter types
    let allowed_types = params
        .filter
        .as_deref()
        .map(crate::routes::parse_event_types)
        .unwrap_or_default();

    // Primeiro assina o barramento, depois retoma do cursor (nada se perde no meio).
    let mut stream: std::pin::Pin<
        Box<
            dyn Stream<
                    Item = Result<
                        crate::event_types::EventEnvelope,
                        tokio_stream::wrappers::errors::BroadcastStreamRecvError,
                    >,
                > + Send,
        >,
    > = Box::pin(
        bus.subscribe_filtered_legacy(crate::routes::predicado_filtro(allowed_types.clone())),
    );

    let cursor = params.cursor.unwrap_or(0);
    let mut maior_enviada: u64 = 0;
    let mut pendentes: VecDeque<String> =
        crate::routes::retomada_para_cliente(&bus, cursor, &allowed_types, &mut maior_enviada)
            .into_iter()
            .filter_map(saida_ws)
            .collect();

    // Spawn event forwarding task
    let mut forward_task = tokio::spawn(async move {
        loop {
            // Eventos da retomada (ou da lacuna) saem primeiro.
            if let Some(texto) = pendentes.pop_front() {
                if sender
                    .send(axum::extract::ws::Message::Text(texto))
                    .await
                    .is_err()
                {
                    break; // Client disconnected
                }
                continue;
            }
            match stream.next().await {
                // Evento ao vivo novo: pula o que já foi enviado na retomada.
                Some(Ok(envelope)) => {
                    if envelope.sequence <= maior_enviada {
                        continue;
                    }
                    maior_enviada = envelope.sequence;
                    let json = match serde_json::to_string(&envelope) {
                        // Variante Ok.
                        Ok(j) => j,
                        // Variante Err.
                        Err(_) => continue,
                    };
                    if sender
                        .send(axum::extract::ws::Message::Text(json))
                        .await
                        .is_err()
                    {
                        break; // Client disconnected
                    }
                }
                // Lagged: não para, retoma do último enviado e segue.
                Some(Err(_lagged)) => {
                    let desde = maior_enviada;
                    pendentes.extend(
                        crate::routes::retomada_para_cliente(
                            &bus,
                            desde,
                            &allowed_types,
                            &mut maior_enviada,
                        )
                        .into_iter()
                        .filter_map(saida_ws),
                    );
                }
                // Barramento encerrado.
                None => break,
            }
        }
    });

    // Até o cliente fechar ou o repasse acabar. A tarefa de repasse é abortada ao sair: antes uma
    // tarefa de "batimento" vazia ficava rodando para sempre a cada conexão (F16, auditoria).
    tokio::select! {
        _ = &mut forward_task => {},
        _ = receiver.next() => {}, // Client message or close
    }
    forward_task.abort();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_ws_route_is_registered() {
        // axum::test::oneshot cannot perform real WebSocket upgrades (no TCP handshake),
        // so we verify the route is registered by checking that a non-upgrade request
        // returns 426 Upgrade Required rather than 404 Not Found.
        let bus = EventBus::new(16, None);
        let app = axum::Router::new()
            .route("/ws", axum::routing::get(ws_handler))
            .with_state(bus);

        let request = Request::builder().uri("/ws").body(Body::empty()).unwrap();

        let response = app.oneshot(request).await.unwrap();
        // 426 = Upgrade Required (route exists but missing WS headers)
        // 400 = Bad Request (also indicates route matched)
        // Anything other than 404 proves the route is registered
        assert_ne!(
            response.status(),
            404,
            "WebSocket route /ws should be registered"
        );
    }
}
