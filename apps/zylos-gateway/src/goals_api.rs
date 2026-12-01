//! Goals API — expõe o GoalStore via HTTP para o cockpit.
//!
//! Rotas (montadas sob `/api/v1`):
//! - `GET /goals` — lista todos os goals com status e progresso
//! - `GET /goals/stats` — resumo agregado (total, ativos, concluídos, progresso médio)
//! - `GET /goals/:id` — detalhes de um goal específico
//!
//! Tenant (F16): o GoalStore não tem tenant nem rota de escrita; os goals que existem são do
//! tenant local. Outro tenant vê a lista vazia, resumo zerado e 404.
//!
//! O GoalStore usa rusqlite::Connection (não Send+Sync), então usamos
//! std::sync::Mutex + spawn_blocking para acesso thread-safe no Axum.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;
use std::sync::Arc;
use zylos_goals::GoalStore;

use crate::identidade::Identidade;

/// Os goals são todos do tenant local (ver o topo do módulo).
fn e_do_local(quem: &Identidade) -> bool {
    quem.tenant == zylos_agente::TENANT_LOCAL
}

/// Wrapper Send+Sync para GoalStore (rusqlite Connection não é Sync).
/// SAFETY: O acesso à Connection é serializado via std::sync::Mutex.
/// GoalStore internamente usa `Arc<tokio::sync::RwLock<Connection>>`, mas
/// como só acessamos via Mutex externo, nunca há acesso concorrente real.
pub struct GoalsHandleInner {
    pub store: GoalStore,
}
unsafe impl Send for GoalsHandleInner {}
unsafe impl Sync for GoalsHandleInner {}

pub type GoalsHandle = Arc<GoalsHandleInner>;

/// Cria o router de goals com seu próprio handle.
pub fn create_goals_router(handle: GoalsHandle) -> Router {
    Router::new()
        .route("/goals", get(list_goals))
        .route("/goals/stats", get(goals_stats))
        .route("/goals/:id", get(get_goal))
        .with_state(handle)
}

async fn list_goals(State(handle): State<GoalsHandle>, quem: Identidade) -> Response {
    if !e_do_local(&quem) {
        return Json(json!({ "goals": [] })).into_response();
    }
    let rt = tokio::runtime::Handle::current();
    let result =
        tokio::task::spawn_blocking(move || rt.block_on(handle.store.list_goals(None))).await;

    match result {
        Ok(Ok(goals)) => Json(json!({ "goals": goals })).into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("spawn_blocking failed: {}", e) })),
        )
            .into_response(),
    }
}

async fn goals_stats(State(handle): State<GoalsHandle>, quem: Identidade) -> Response {
    let rt = tokio::runtime::Handle::current();
    let result =
        tokio::task::spawn_blocking(move || rt.block_on(handle.store.dashboard_summary())).await;

    match result {
        Ok(Ok(summary)) if e_do_local(&quem) => Json(summary).into_response(),
        // Outro tenant: o mesmo formato, tudo zerado.
        Ok(Ok(summary)) => {
            let mut v = serde_json::to_value(summary).unwrap_or_default();
            if let Some(m) = v.as_object_mut() {
                for x in m.values_mut() {
                    *x = match x {
                        serde_json::Value::Number(_) => json!(0),
                        serde_json::Value::Array(_) => json!([]),
                        serde_json::Value::Object(_) => json!({}),
                        _ => serde_json::Value::Null,
                    };
                }
            }
            Json(v).into_response()
        }
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("spawn_blocking failed: {}", e) })),
        )
            .into_response(),
    }
}

async fn get_goal(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !e_do_local(&quem) {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Goal '{id}' not found") })),
        )
            .into_response();
    }
    let id_for_error = id.clone();
    let rt = tokio::runtime::Handle::current();
    let result = tokio::task::spawn_blocking(move || rt.block_on(handle.store.get_goal(&id))).await;

    match result {
        Ok(Ok(goal)) => Json(goal).into_response(),
        Ok(Err(e)) => {
            let msg = e.to_string();
            if msg.contains("not found") || msg.contains("NotFound") {
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": format!("Goal '{}' not found", id_for_error) })),
                )
                    .into_response()
            } else {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": msg })),
                )
                    .into_response()
            }
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("spawn_blocking failed: {}", e) })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn outro_tenant_nao_ve_os_goals_do_local() {
        let store = GoalStore::in_memory().unwrap();
        let agora = chrono::Utc::now();
        store
            .create_goal(&zylos_goals::Goal {
                id: "g1".into(),
                title: "Lançar".into(),
                description: None,
                owner: None,
                status: zylos_goals::GoalStatus::Active,
                priority: zylos_goals::Priority::High,
                created_at: agora,
                updated_at: agora,
                due_date: None,
                parent_goal_id: None,
                tags: vec![],
            })
            .await
            .unwrap();
        let base = create_goals_router(Arc::new(GoalsHandleInner { store }));
        let fora = Identidade {
            tenant: "acme".into(),
            dono: "acme:x".into(),
            papeis: vec![crate::identidade::Papel::Admin],
        };
        let app = base.layer(axum::middleware::from_fn(
            move |mut req: axum::extract::Request, next: axum::middleware::Next| {
                let i = fora.clone();
                async move {
                    req.extensions_mut().insert(i);
                    next.run(req).await
                }
            },
        ));
        let get = |uri: &str| Request::get(uri).body(Body::empty()).unwrap();
        let r = app.clone().oneshot(get("/goals")).await.unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let r = app.clone().oneshot(get("/goals/stats")).await.unwrap();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        assert_eq!(v["total_goals"], 0, "{v}");
        let b = axum::body::to_bytes(
            app.clone()
                .oneshot(get("/goals"))
                .await
                .unwrap()
                .into_body(),
            1 << 20,
        )
        .await
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&b).unwrap()["goals"],
            serde_json::json!([])
        );
        let r = app.oneshot(get("/goals/g1")).await.unwrap();
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }
}
