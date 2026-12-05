//! Processos em segundo plano (F37.14): a pessoa vê o que está rodando e para.
//!
//! `GET /api/v1/fundo` lista os processos das execuções do tenant (rodando e os que terminaram
//! há menos de uma hora); `POST /api/v1/fundo/:execucao/:id/parar` para um.

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::identidade::Identidade;

/// `GET /api/v1/fundo`.
pub async fn get_fundo(quem: Identidade) -> Response {
    let v = zylos_ferramentas::fundo::do_tenant(Some(&quem.tenant));
    Json(json!({ "processos": v })).into_response()
}

/// `POST /api/v1/fundo/:execucao/:id/parar`.
pub async fn post_parar(
    quem: Identidade,
    Path((execucao, id)): Path<(String, String)>,
) -> Response {
    match zylos_ferramentas::fundo::achar(&execucao, &id)
        .filter(|p| p.tenant.as_deref() == Some(quem.tenant.as_str()))
    {
        Some(p) => {
            p.parar();
            Json(json!({ "parado": true, "id": p.id })).into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({"type": "nao-encontrado", "title": "processo não encontrado"})),
        )
            .into_response(),
    }
}
