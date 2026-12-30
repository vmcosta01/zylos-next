//! `POST /api/v1/voz/falar`: o painel pede o áudio de um trecho da resposta de um bot.
//!
//! Sem voz instalada responde 503 com o que falta, e o painel cai na voz do navegador.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use base64::Engine;
use serde::Deserialize;
use serde_json::json;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::sala_voz::{falador_do_painel, formato};

/// O painel manda poucas frases por vez, para começar a falar logo.
const MAX_TEXTO: usize = 1_000;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/voz/falar", post(falar))
}

#[derive(Deserialize)]
struct Pedido {
    texto: String,
}

fn erro(status: StatusCode, mensagem: &str) -> Response {
    (status, Json(json!({ "error": mensagem }))).into_response()
}

async fn falar(_: Identidade, Json(p): Json<Pedido>) -> Response {
    if p.texto.trim().is_empty() || p.texto.chars().count() > MAX_TEXTO {
        return erro(
            StatusCode::BAD_REQUEST,
            "mande de 1 a 1.000 caracteres por vez",
        );
    }
    let Some(falador) = falador_do_painel() else {
        return erro(
            StatusCode::SERVICE_UNAVAILABLE,
            "a voz do zylos ainda não foi baixada; rode `zylos voz baixar`",
        );
    };
    match falador.falar(&p.texto).await {
        Ok(a) => Json(json!({
            "formato": formato(&a),
            "audio": base64::engine::general_purpose::STANDARD.encode(a),
        }))
        .into_response(),
        Err(e) => erro(StatusCode::SERVICE_UNAVAILABLE, &e),
    }
}
