//! Abas do cockpit x rotas do gateway (F39.76): a lista mora em
//! `apps/zylos-cockpit/abas_rotas.txt`, lida pelos dois lados.

/// O arquivo compartilhado com o cockpit.
pub const ABAS_ROTAS: &str = include_str!("../../zylos-cockpit/abas_rotas.txt");

/// `(classe da aba, rota GET)`; `None` para aba que não depende do gateway.
pub fn abas() -> Vec<(&'static str, Option<&'static str>)> {
    ABAS_ROTAS
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut partes = l.split_whitespace();
            let (aba, rota) = (partes.next()?, partes.next()?);
            Some((aba, (rota != "-").then_some(rota)))
        })
        .collect()
}

use axum::{body::Body, http::Request, http::StatusCode, routing::get, Json, Router};
use std::sync::{Arc, OnceLock};
use tower::ServiceExt;

/// Abas que faltam, preenchido por `build_router` depois de montar as rotas (o roteador em si
/// não fica guardado, para não segurar estado e travar o encerramento).
pub type Faltam = Arc<OnceLock<Vec<&'static str>>>;

/// Abas cuja rota este gateway não tem. Pergunta com OPTIONS ao roteador interno: rota que
/// existe responde 405 (ou 200/204), rota que não existe responde 404, e nenhum handler roda.
pub async fn faltam(rotas: &Router) -> Vec<&'static str> {
    let mut v = Vec::new();
    for (aba, rota) in abas() {
        let Some(rota) = rota else { continue };
        let Ok(req) = Request::builder()
            .method("OPTIONS")
            .uri(rota)
            .body(Body::empty())
        else {
            continue;
        };
        let s = rotas.clone().oneshot(req).await.map(|r| r.status());
        if matches!(s, Ok(StatusCode::NOT_FOUND)) {
            v.push(aba);
        }
    }
    v
}

/// `GET /api/v1/rotas/abas`: `{"faltam": [classes das abas]}` para o cockpit esconder.
pub fn rotas(faltam: Faltam) -> Router {
    Router::new().route(
        "/rotas/abas",
        get(move || {
            let lista = faltam.get().cloned().unwrap_or_default();
            async move { Json(serde_json::json!({ "faltam": lista })) }
        }),
    )
}
