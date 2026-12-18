//! Instantâneos do espaço de trabalho por passo (F25.1d), estilo sistema de arquivos virtual
//! do deepagents: o que havia no espaço em cada passo, o diff entre dois passos e voltar o
//! espaço a um passo.
//!
//! - `GET  /execucoes/:id/instantaneos`: um item por passo que mudou o espaço (o passo 0 é o
//!   estado antes da primeira escrita).
//! - `GET  /execucoes/:id/instantaneos/:passo`: os arquivos como estavam no passo.
//! - `GET  /execucoes/:id/instantaneos/:passo/arquivo?caminho=`: o conteúdo de um arquivo.
//! - `GET  /execucoes/:id/instantaneos/diff?de=&ate=`: diff unificado entre dois passos.
//! - `POST /execucoes/:id/instantaneos/:passo/restaurar`: volta o espaço (execução parada).

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use zylos_agente::instantaneos;

use crate::execucoes_api::{alteravel, nao_encontrada, problema_simples, visivel, ExecucoesState};
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/execucoes/:id/instantaneos", get(listar))
        .route("/execucoes/:id/instantaneos/:passo", get(arquivos))
        .route("/execucoes/:id/instantaneos/:passo/arquivo", get(arquivo))
        .route(
            "/execucoes/:id/instantaneos/:passo/restaurar",
            post(restaurar),
        )
        .route("/execucoes/:id/instantaneos/diff", get(diff))
}

/// A pasta dos instantâneos do tenant da execução (a mesma que o agente usa).
#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
fn raiz(st: &ExecucoesState, quem: &Identidade, id: &str) -> Result<std::path::PathBuf, Response> {
    let entrada = visivel(st, quem, id).ok_or_else(|| nao_encontrada(id))?;
    let tenant = entrada
        .execucao
        .lock()
        .map(|e| e.tenant.clone())
        .map_err(|_| nao_encontrada(id))?;
    Ok(st.espacos_do_tenant(&tenant).join(".instantaneos"))
}

fn falhou(e: std::io::Error) -> Response {
    let status = match e.kind() {
        std::io::ErrorKind::NotFound => StatusCode::NOT_FOUND,
        std::io::ErrorKind::InvalidInput => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    problema_simples(status, "instantaneo", "Instantâneo", e.to_string())
}

async fn listar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let r = match raiz(&st, &quem, &id) {
        Ok(r) => r,
        Err(r) => return r,
    };
    let id2 = id.clone();
    match tokio::task::spawn_blocking(move || instantaneos::listar(&r, &id2)).await {
        Ok(Ok(l)) => Json(json!({"execucao_id": id, "instantaneos": l})).into_response(),
        Ok(Err(e)) => falhou(e),
        Err(_) => falhou(std::io::Error::other("tarefa interrompida")),
    }
}

async fn arquivos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, passo)): Path<(String, u32)>,
) -> Response {
    let r = match raiz(&st, &quem, &id) {
        Ok(r) => r,
        Err(r) => return r,
    };
    let id2 = id.clone();
    match tokio::task::spawn_blocking(move || instantaneos::arquivos(&r, &id2, passo)).await {
        Ok(Ok(Some(m))) => Json(json!({
            "execucao_id": id,
            "passo": passo,
            "instantaneo": m.passo,
            "incompleto": m.incompleto,
            "grandes": m.grandes,
            "arquivos": m.arquivos.iter().map(|(k, i)| json!({"caminho": k, "bytes": i.bytes})).collect::<Vec<_>>(),
        }))
        .into_response(),
        Ok(Ok(None)) => falhou(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "sem instantâneo até esse passo",
        )),
        Ok(Err(e)) => falhou(e),
        Err(_) => falhou(std::io::Error::other("tarefa interrompida")),
    }
}

#[derive(Deserialize)]
struct QualArquivo {
    caminho: String,
}

async fn arquivo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, passo)): Path<(String, u32)>,
    Query(q): Query<QualArquivo>,
) -> Response {
    let r = match raiz(&st, &quem, &id) {
        Ok(r) => r,
        Err(r) => return r,
    };
    let caminho = q.caminho.clone();
    match tokio::task::spawn_blocking(move || instantaneos::ler(&r, &id, passo, &caminho)).await {
        Ok(Ok(Some(b))) => {
            let tipo = if std::str::from_utf8(&b).is_ok() {
                "text/plain; charset=utf-8"
            } else {
                "application/octet-stream"
            };
            ([(header::CONTENT_TYPE, tipo)], b).into_response()
        }
        Ok(Ok(None)) => falhou(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{} não existia nesse passo", q.caminho),
        )),
        Ok(Err(e)) => falhou(e),
        Err(_) => falhou(std::io::Error::other("tarefa interrompida")),
    }
}

#[derive(Deserialize)]
struct Entre {
    #[serde(default)]
    de: u32,
    ate: u32,
}

async fn diff(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<Entre>,
) -> Response {
    if q.de > q.ate {
        return problema_simples(
            StatusCode::BAD_REQUEST,
            "intervalo-invalido",
            "Intervalo inválido",
            format!(
                "o passo inicial ({}) não pode ser maior que o final ({})",
                q.de, q.ate
            ),
        );
    }
    let r = match raiz(&st, &quem, &id) {
        Ok(r) => r,
        Err(r) => return r,
    };
    match tokio::task::spawn_blocking(move || instantaneos::diff(&r, &id, q.de, q.ate)).await {
        Ok(Ok(d)) => ([(header::CONTENT_TYPE, "text/x-diff; charset=utf-8")], d).into_response(),
        Ok(Err(e)) => falhou(e),
        Err(_) => falhou(std::io::Error::other("tarefa interrompida")),
    }
}

async fn restaurar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, passo)): Path<(String, u32)>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let r = match raiz(&st, &quem, &id) {
        Ok(r) => r,
        Err(r) => return r,
    };
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let (pasta, rodando) = {
        let Ok(e) = entrada.execucao.lock() else {
            return nao_encontrada(&id);
        };
        let pasta = entrada.agente.as_ref().and_then(|a| a.pasta_da(&e));
        (pasta, !e.estado.terminou() && !e.estado.aguardando())
    };
    if rodando {
        return problema_simples(
            StatusCode::CONFLICT,
            "execucao-rodando",
            "Execução rodando",
            "espere a execução parar (ou cancele) antes de restaurar o espaço".into(),
        );
    }
    let Some(pasta) = pasta else {
        return problema_simples(
            StatusCode::CONFLICT,
            "sem-espaco",
            "Sem espaço de trabalho",
            "esta execução não tem espaço de trabalho carregado".into(),
        );
    };
    let id2 = id.clone();
    match tokio::task::spawn_blocking(move || instantaneos::restaurar(&r, &id2, passo, &pasta))
        .await
    {
        Ok(Ok((regravados, apagados))) => Json(json!({
            "execucao_id": id,
            "passo": passo,
            "regravados": regravados,
            "apagados": apagados,
        }))
        .into_response(),
        Ok(Err(e)) => falhou(e),
        Err(_) => falhou(std::io::Error::other("tarefa interrompida")),
    }
}
