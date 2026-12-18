//! API pública de sandbox (F25.1f), no estilo do `vercel/sandbox`, sobre o Docker:
//!
//! - `POST   /api/v1/sandboxes` `{imagem?, instantaneo?, rede?, portas?, cpus?, memoria_mb?,
//!   ttl_s?, env?}` → `201` com o sandbox (`id`, `portas[].url` para pré-visualizar, `expira_em`).
//! - `GET    /api/v1/sandboxes` e `GET /api/v1/sandboxes/:id`.
//! - `POST   /api/v1/sandboxes/:id/exec` `{comando, pasta?, env?, prazo_s?, segundo_plano?}`.
//! - `PUT    /api/v1/sandboxes/:id/arquivos?caminho=app.py` (corpo = conteúdo) e
//!   `GET    /api/v1/sandboxes/:id/arquivos?caminho=app.py`.
//! - `POST   /api/v1/sandboxes/:id/instantaneo` → `{instantaneo}` para criar outro igual.
//! - `POST   /api/v1/sandboxes/:id/renovar` `{ttl_s}` e `DELETE /api/v1/sandboxes/:id`.
//!
//! Cada sandbox é do tenant de quem criou (outro tenant recebe 404). Criar, rodar e mexer em
//! arquivos pede papel que executa (dono, admin ou operador); listar e ler, qualquer papel
//! do tenant. Cota: `max_sandboxes` da cota do tenant, senão `ZYLOS_SANDBOX_MAX_POR_TENANT`.
//! `ZYLOS_SANDBOX_API=0` desliga a API (503).

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use zylos_sandbox::sandboxes::{ErroSandbox, Gerente, Limites, PedidoComando, PedidoSandbox};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

/// O gerente da instalação, se a API estiver ligada.
pub struct Sandboxes {
    pub gerente: Option<Arc<Gerente>>,
}

impl Sandboxes {
    pub fn do_ambiente(amb: &dyn Fn(&str) -> Option<String>) -> Self {
        let desligada = matches!(
            amb("ZYLOS_SANDBOX_API").as_deref().map(str::trim),
            Some("0") | Some("false") | Some("nao") | Some("não")
        );
        let gerente = if desligada {
            None
        } else {
            match Gerente::novo(Limites::do_ambiente(amb)) {
                Ok(g) => Some(Arc::new(g)),
                Err(e) => {
                    tracing::warn!(erro = %e, "API de sandbox sem cliente Docker");
                    None
                }
            }
        };
        Sandboxes { gerente }
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/sandboxes", post(post_criar).get(get_listar))
        .route("/sandboxes/:id", get(get_um).delete(delete_um))
        .route("/sandboxes/:id/exec", post(post_exec))
        .route("/sandboxes/:id/arquivos", get(get_arquivo).put(put_arquivo))
        .route("/sandboxes/:id/instantaneo", post(post_instantaneo))
        .route("/sandboxes/:id/renovar", post(post_renovar))
}

/// Apaga os vencidos a cada 30 s e as sobras de um gateway anterior na partida.
pub fn ligar(st: &ExecucoesState) {
    let Some(g) = st.areas.sandboxes.gerente.clone() else {
        return;
    };
    tokio::spawn(async move {
        if g.disponivel().await {
            let n = g.limpar_orfaos().await;
            if n > 0 {
                tracing::info!(sandboxes = n, "sandboxes de antes apagados");
            }
        }
        let mut t = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            t.tick().await;
            let n = g.limpar_expirados().await;
            if n > 0 {
                tracing::info!(sandboxes = n, "sandboxes vencidos apagados");
            }
        }
    });
}

fn erro(e: ErroSandbox) -> Response {
    let (status, tipo) = match &e {
        ErroSandbox::NaoEncontrado => (StatusCode::NOT_FOUND, "sandbox-nao-encontrado"),
        ErroSandbox::Invalido(_) => (StatusCode::BAD_REQUEST, "sandbox-pedido-invalido"),
        ErroSandbox::Cota(_) => (StatusCode::TOO_MANY_REQUESTS, "sandbox-cota"),
        ErroSandbox::Docker(_) => (StatusCode::BAD_GATEWAY, "sandbox-docker"),
    };
    problema_simples(status, tipo, "Sandbox", e.to_string())
}

#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
fn gerente(st: &ExecucoesState) -> Result<Arc<Gerente>, Response> {
    st.areas.sandboxes.gerente.clone().ok_or_else(|| {
        problema_simples(
            StatusCode::SERVICE_UNAVAILABLE,
            "sandbox-desligada",
            "API de sandbox desligada",
            "ligue o Docker e não defina ZYLOS_SANDBOX_API=0".into(),
        )
    })
}

#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
fn pode_mexer(quem: &Identidade) -> Result<(), Response> {
    if quem.pode_executar() {
        Ok(())
    } else {
        Err(problema_simples(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "criar e usar sandboxes pede papel de dono, admin ou operador".into(),
        ))
    }
}

macro_rules! tentar {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(r) => return r,
        }
    };
}

async fn post_criar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoSandbox>,
) -> Response {
    tentar!(pode_mexer(&quem));
    let g = tentar!(gerente(&st));
    let max = st.seguranca.cotas.da(&quem.tenant).max_sandboxes;
    match g.criar(&quem.tenant, &quem.dono, p, max).await {
        Ok(i) => (StatusCode::CREATED, Json(i)).into_response(),
        Err(e) => erro(e),
    }
}

async fn get_listar(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let g = tentar!(gerente(&st));
    Json(json!({"sandboxes": g.listar(&quem.tenant)})).into_response()
}

async fn get_um(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let g = tentar!(gerente(&st));
    match g.info(&quem.tenant, &id) {
        Ok(i) => Json(i).into_response(),
        Err(e) => erro(e),
    }
}

async fn delete_um(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    tentar!(pode_mexer(&quem));
    let g = tentar!(gerente(&st));
    match g.apagar(&quem.tenant, &id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => erro(e),
    }
}

async fn post_exec(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(c): Json<PedidoComando>,
) -> Response {
    tentar!(pode_mexer(&quem));
    let g = tentar!(gerente(&st));
    tracing::info!(sandbox = %id, tenant = %quem.tenant, dono = %quem.dono, "sandbox exec");
    match g.executar(&quem.tenant, &id, c).await {
        Ok(s) => Json(s).into_response(),
        Err(e) => erro(e),
    }
}

#[derive(Debug, Deserialize)]
struct QueryCaminho {
    caminho: String,
}

async fn put_arquivo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<QueryCaminho>,
    corpo: Bytes,
) -> Response {
    tentar!(pode_mexer(&quem));
    let g = tentar!(gerente(&st));
    match g.escrever(&quem.tenant, &id, &q.caminho, &corpo).await {
        Ok(c) => Json(json!({"caminho": c, "bytes": corpo.len()})).into_response(),
        Err(e) => erro(e),
    }
}

async fn get_arquivo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(q): Query<QueryCaminho>,
) -> Response {
    let g = tentar!(gerente(&st));
    match g.ler(&quem.tenant, &id, &q.caminho).await {
        Ok(b) => (
            [(header::CONTENT_TYPE, "application/octet-stream")],
            Bytes::from(b),
        )
            .into_response(),
        Err(e) => erro(e),
    }
}

async fn post_instantaneo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    tentar!(pode_mexer(&quem));
    let g = tentar!(gerente(&st));
    match g.instantaneo(&quem.tenant, &id).await {
        Ok(i) => (StatusCode::CREATED, Json(json!({"instantaneo": i}))).into_response(),
        Err(e) => erro(e),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoRenovar {
    ttl_s: u64,
}

async fn post_renovar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<PedidoRenovar>,
) -> Response {
    tentar!(pode_mexer(&quem));
    let g = tentar!(gerente(&st));
    match g.renovar(&quem.tenant, &id, p.ttl_s) {
        Ok(i) => Json(i).into_response(),
        Err(e) => erro(e),
    }
}
