//! Tela de ajustes da instalação: cópia de segurança e resumo da manhã.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;

use crate::ajustes::Ajustes;
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/ajustes", get(get_ajustes).put(put_ajustes))
}

fn erro(status: StatusCode, mensagem: &str) -> Response {
    (status, Json(json!({ "error": mensagem }))).into_response()
}

fn travado_por(var: &'static str) -> Option<&'static str> {
    let valor = crate::bots_api::ambiente(var)?;
    if valor.trim().is_empty() {
        return None;
    }
    Some(var)
}

async fn get_ajustes(quem: Identidade) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "só o administrador da instalação");
    }
    match Ajustes::ler() {
        Ok(a) => mostrar(&a),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, &e),
    }
}

fn mostrar(ajustes: &Ajustes) -> Response {
    let ultima =
        crate::backup::ultima_copia(&crate::dados::caminho("backups")).map(|d| d.to_rfc3339());
    Json(json!({
        "ajustes": ajustes,
        "travado_por": {
            "copia": travado_por("ZYLOS_BACKUP_A_CADA_HORAS"),
            "resumo_manha": travado_por("ZYLOS_RESUMO_MANHA"),
            "resumo_antes": travado_por("ZYLOS_RESUMO_ANTES"),
        },
        "ultima_copia": ultima,
    }))
    .into_response()
}

async fn put_ajustes(quem: Identidade, Json(a): Json<Ajustes>) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "só o administrador da instalação");
    }
    if let Err(e) = a.conferir() {
        return erro(StatusCode::BAD_REQUEST, &e);
    }
    match a.gravar() {
        Ok(()) => mostrar(&a),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, &e),
    }
}
