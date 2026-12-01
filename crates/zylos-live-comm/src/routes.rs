use axum::{
    extract::{Query, State},
    response::sse::{Event as SseEvent, Sse},
    routing::get,
    Router,
};
use futures::stream::{Stream, StreamExt};
use serde::Deserialize;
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

async fn sse_handler(
    State(bus): State<EventBus>,
    Query(params): Query<FilterParams>,
) -> Sse<SseStream> {
    let allowed_types = params
        .filter
        .as_deref()
        .map(parse_event_types)
        .unwrap_or_default();

    let stream: SseStream = if allowed_types.is_empty() {
        Box::pin(bus.subscribe_legacy().filter_map(|item| async move {
            match item {
                // Variante Ok.
                Ok(envelope) => {
                    let json = serde_json::to_string(&envelope).ok()?;
                    // Variante Some.
                    Some(Ok::<_, Infallible>(SseEvent::default().data(json)))
                }
                // Variante Err.
                Err(_) => None,
            }
        }))
    } else {
        let types = allowed_types.clone();
        Box::pin(
            bus.subscribe_filtered_legacy(move |envelope| {
                // Extract AgUiEvent name from Custom payload for legacy filter compat
                if let crate::event_types::ZylosEvent::Custom(ref c) = envelope.payload {
                    if c.name == "AgUiEvent" {
                        if let Ok(agui) = serde_json::from_value::<AgUiEvent>(c.payload.clone()) {
                            return matches_filter(&agui, &types);
                        }
                    }
                }
                false
            })
            .filter_map(|item| async move {
                match item {
                    // Variante Ok.
                    Ok(envelope) => {
                        let json = serde_json::to_string(&envelope).ok()?;
                        // Variante Some.
                        Some(Ok::<_, Infallible>(SseEvent::default().data(json)))
                    }
                    // Variante Err.
                    Err(_) => None,
                }
            }),
        )
    };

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
}
