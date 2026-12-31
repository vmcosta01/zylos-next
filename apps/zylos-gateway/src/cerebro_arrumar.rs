//! Juntar e separar páginas, e o mapa delas (F89.8).
//!
//! - `GET /api/v1/cerebro/mapa?cliente=&centro=&passos=2`: as páginas e as ligações entre elas.
//!   Sem `centro`, todas.
//! - `POST /api/v1/cerebro/paginas/:id/juntar` `{versao, outra, versao_outra}`: `outra` passa para
//!   dentro desta. `POST .../desjuntar` `{versao, antes, outra}` desfaz.
//! - `POST /api/v1/cerebro/paginas/:id/separar` `{versao, fatos: [0, 2], titulo}`: os fatos dessas
//!   posições vão para uma página nova.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_cerebro::cofre::Mapa;

use crate::caderno_api::{do_cerebro, no_cerebro, preenchido, sem_permissao};
use crate::execucoes_api::{Areas, ExecucoesState};
use crate::identidade::Identidade;

/// Mais pontos que isto não se leem na tela.
const MAX_PONTOS: usize = 1_000;
const PASSOS: usize = 2;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/cerebro/mapa", get(get_mapa))
        .route("/cerebro/paginas/:id/juntar", post(post_juntar))
        .route("/cerebro/paginas/:id/desjuntar", post(post_desjuntar))
        .route("/cerebro/paginas/:id/separar", post(post_separar))
}

#[derive(Deserialize)]
struct PedidoMapa {
    cliente: Option<String>,
    centro: Option<String>,
    passos: Option<usize>,
}

async fn get_mapa(
    State(st): State<Areas>,
    quem: Identidade,
    Query(p): Query<PedidoMapa>,
) -> Result<Json<Mapa>, Response> {
    let mapa = no_cerebro(&st.cadernos, &quem, move |c| {
        let centro = preenchido(p.centro);
        let centro = centro.as_deref().map(|id| (id, p.passos.unwrap_or(PASSOS)));
        c.mapa(preenchido(p.cliente).as_deref(), centro, MAX_PONTOS)
    })
    .await?;
    Ok(Json(mapa))
}

#[derive(Deserialize)]
struct Juncao {
    versao: i64,
    outra: String,
    versao_outra: i64,
}

async fn post_juntar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(j): Json<Juncao>,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let escritor = st.cadernos.escritor(&quem.tenant).map_err(do_cerebro)?;
    let junta = no_cerebro(&st.cadernos, &quem, move |c| {
        let junta = c.juntar((&id, j.versao), (&j.outra, j.versao_outra))?;
        escritor.copiar_provas(&j.outra, &id)?;
        Ok(json!({"pagina": junta, "desfazer": {"antes": j.versao, "outra": j.outra}}))
    })
    .await?;
    Ok(Json(junta))
}

#[derive(Deserialize)]
struct Desjuncao {
    versao: i64,
    antes: i64,
    outra: String,
}

async fn post_desjuntar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(d): Json<Desjuncao>,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let volta = no_cerebro(&st.cadernos, &quem, move |c| {
        c.desjuntar((&id, d.versao), d.antes, &d.outra)
    })
    .await?;
    Ok(Json(json!({ "pagina": volta })))
}

#[derive(Deserialize)]
struct Separacao {
    versao: i64,
    fatos: Vec<usize>,
    titulo: String,
}

async fn post_separar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(s): Json<Separacao>,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let escritor = st.cadernos.escritor(&quem.tenant).map_err(do_cerebro)?;
    let feita = no_cerebro(&st.cadernos, &quem, move |c| {
        let (ficou, nova) = c.separar(&id, s.versao, &s.fatos, &s.titulo)?;
        escritor.copiar_provas(&id, &nova.id)?;
        Ok(json!({"pagina": ficou, "nova": nova}))
    })
    .await?;
    Ok(Json(feita))
}
