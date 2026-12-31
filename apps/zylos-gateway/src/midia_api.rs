//! API de teto diário de mídia: consulta e ajuste do teto por tenant.
//!
//! O teto vale para todos os bots do tenant juntos. A chave do serviço
//! de mídia nunca é devolvida nem registrada: só se diz se ela existe.

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use zylos_ferramentas::midia::fal::CHAVE;
use zylos_ferramentas::midia::livro::{hoje, Livro};

use crate::execucoes_api::{segredos_da_execucao, ExecucoesState};
use crate::ferramentas_api::problema;
use crate::identidade::{Identidade, IdentidadeAdmin};

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/midia", get(consultar).put(ajustar))
}

/// Roda `f` no livro de gastos, fora do executor.
async fn no_livro<T: Send + 'static>(
    f: impl FnOnce(&Livro) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(move || {
        let casa = zylos_pensar::casa_zylos(&|n| crate::bots_api::ambiente(n));
        f(&Livro::abrir(&casa)?)
    })
    .await
    .map_err(|e| e.to_string())?
}

async fn estado(st: &ExecucoesState, tenant: String) -> Response {
    let cofres = st.seguranca.cofres.clone();
    let lido = no_livro(move |livro| {
        let valores = cofres.valores(&tenant)?;
        let chave = segredos_da_execucao(&tenant, &valores).valor(CHAVE);
        let dia = livro.dia(&tenant, &hoje())?;
        Ok(json!({
            "chave": chave.is_some(),
            "gasto_usd": dia.gasto_usd,
            "sem_preco": dia.sem_preco,
            "teto_usd": dia.teto_usd,
        }))
    })
    .await;
    match lido {
        Ok(v) => Json(v).into_response(),
        Err(e) => problema(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn consultar(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    estado(&st, quem.tenant).await
}

#[derive(Deserialize)]
struct NovoTeto {
    teto_usd: f64,
}

async fn ajustar(
    State(st): State<ExecucoesState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Json(NovoTeto { teto_usd }): Json<NovoTeto>,
) -> Response {
    let tenant = quem.tenant.clone();
    match no_livro(move |livro| livro.guardar_teto(&tenant, teto_usd)).await {
        Ok(()) => estado(&st, quem.tenant).await,
        Err(e) => problema(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}
