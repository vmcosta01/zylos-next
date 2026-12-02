//! WebSocket endpoint for AG-UI streaming (Task 6.1.2)
//!
//! Provides a bidirectional WebSocket connection as an alternative to SSE.
//! Supports the same event filtering and heartbeat mechanism.

use axum::{
    extract::{Query, State, WebSocketUpgrade},
    response::IntoResponse,
};
use futures::{SinkExt, Stream, StreamExt};

use crate::agui::AgUiEvent;
use crate::event_bus::EventBus;
use crate::routes::FilterParams;

/// WebSocket upgrade handler for AG-UI streaming
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(bus): State<EventBus>,
    Query(params): Query<FilterParams>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, bus, params))
}

async fn handle_socket(socket: axum::extract::ws::WebSocket, bus: EventBus, params: FilterParams) {
    let (mut sender, mut receiver) = socket.split();

    // Parse filter types
    let allowed_types = params
        .filter
        .as_deref()
        .map(crate::routes::parse_event_types)
        .unwrap_or_default();

    // Spawn event forwarding task
    let mut forward_task = tokio::spawn(async move {
        let mut stream: std::pin::Pin<
            Box<
                dyn Stream<
                        Item = Result<
                            crate::event_types::EventEnvelope,
                            tokio_stream::wrappers::errors::BroadcastStreamRecvError,
                        >,
                    > + Send,
            >,
        > = if allowed_types.is_empty() {
            Box::pin(bus.subscribe_legacy())
        } else {
            let types = allowed_types.clone();
            Box::pin(bus.subscribe_filtered_legacy(move |envelope| {
                if let crate::event_types::ZylosEvent::Custom(ref c) = envelope.payload {
                    if c.name == "AgUiEvent" {
                        if let Ok(agui) = serde_json::from_value::<AgUiEvent>(c.payload.clone()) {
                            return crate::routes::matches_filter(&agui, &types);
                        }
                    }
                }
                false
            }))
        };

        while let Some(Ok(envelope)) = stream.next().await {
            let json = match serde_json::to_string(&envelope) {
                // Variante Ok.
                Ok(j) => j,
                // Variante Err.
                Err(_) => continue,
            };
            let msg = axum::extract::ws::Message::Text(json);
            if sender.send(msg).await.is_err() {
                break; // Client disconnected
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
