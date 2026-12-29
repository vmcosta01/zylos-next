//! Extensão do zylos no Chrome e no Edge (F87): porta própria, decisão da pessoa, sites
//! liberados, perguntas sobre páginas, páginas guardadas, passos numa página e o registro deles.

pub mod acesso;
pub mod agir;
pub mod estado;
pub mod guardar;
pub mod instalacao;
pub mod pdf;
pub mod perguntar;
pub mod porta;
pub mod registro;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use acesso::{recusar, PelaPortaDaExtensao};
use estado::{Estado, ExtensaoState, Ligacao};

/// Rotas da extensão, relativas a `/api/v1`.
pub fn rotas(st: ExtensaoState, execucoes: ExecucoesState) -> Router {
    let das_paginas = Router::new()
        .route("/extensao/perguntar", post(perguntar::post_perguntar))
        .route("/extensao/agir", post(agir::post_agir))
        .route("/extensao/guardar", post(guardar::post_guardar))
        .route("/extensao/pdf", post(pdf::post_pdf).layer(pdf::limite()))
        .layer(axum::Extension(st.clone()))
        .with_state(execucoes);
    decisoes(st).merge(das_paginas)
}

fn decisoes(st: ExtensaoState) -> Router {
    let so_do_app = Router::new()
        .route("/extensao/ligacao", get(get_ligacao))
        .route("/extensao/ligacao/decidir", post(post_decidir))
        .route("/extensao/sites", post(post_liberar))
        .route("/extensao/sites/remover", post(post_remover_site))
        .route("/extensao/desligar", post(post_desligar_extensao))
        .route("/extensao/instalar", post(instalacao::post_instalar))
        .route("/extensao/desinstalar", post(instalacao::post_desinstalar))
        .route("/extensao/registro", get(registro::get_registro))
        .route_layer(middleware::from_fn(nunca_pela_extensao));
    Router::new()
        .route("/extensao/sites", get(get_sites))
        .route("/extensao/sites/pedir", post(post_pedir))
        .route("/extensao/registro", post(registro::post_registro))
        .merge(so_do_app)
        .route_layer(middleware::from_fn(so_quem_administra))
        .with_state(st)
}

/// Decidir é da pessoa, no aplicativo.
async fn nunca_pela_extensao(req: Request, next: Next) -> Response {
    if req.extensions().get::<PelaPortaDaExtensao>().is_some() {
        let frase = "decida isto no zylos, não no navegador";
        return recusar(StatusCode::FORBIDDEN, "so_no_app", frase);
    }
    next.run(req).await
}

/// A ligação e os sites são da instalação, não de um usuário. Pela porta da extensão, `quem` é
/// quem aceitou a ligação.
async fn so_quem_administra(quem: Identidade, req: Request, next: Next) -> Response {
    if !quem.administra_a_instalacao() {
        let frase = "só quem administra a instalação decide sobre a extensão";
        return recusar(StatusCode::FORBIDDEN, "sem_permissao", frase);
    }
    next.run(req).await
}

#[derive(Deserialize)]
struct Decisao {
    aceitar: bool,
}

#[derive(Deserialize)]
struct QualSite {
    site: String,
}

async fn get_ligacao(State(st): State<ExtensaoState>) -> Json<Estado> {
    Json(st.atual())
}

async fn post_decidir(
    State(st): State<ExtensaoState>,
    quem: Identidade,
    Json(d): Json<Decisao>,
) -> Response {
    if !d.aceitar {
        return com_estado(&st, st.desligar(), StatusCode::INTERNAL_SERVER_ERROR);
    }
    if st.atual().ligacao == Ligacao::NaoPedida {
        let frase = "nenhuma extensão pediu ligação ainda";
        return recusar(StatusCode::CONFLICT, "nao_pedida", frase);
    }
    com_estado(&st, st.aceitar(quem), StatusCode::INTERNAL_SERVER_ERROR)
}

async fn post_desligar_extensao(State(st): State<ExtensaoState>) -> Response {
    com_estado(&st, st.desligar(), StatusCode::INTERNAL_SERVER_ERROR)
}

async fn post_liberar(State(st): State<ExtensaoState>, Json(p): Json<QualSite>) -> Response {
    com_estado(
        &st,
        st.liberar_site(&p.site),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
}

async fn post_remover_site(State(st): State<ExtensaoState>, Json(p): Json<QualSite>) -> Response {
    com_estado(
        &st,
        st.remover_site(&p.site),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
}

async fn get_sites(State(st): State<ExtensaoState>) -> Response {
    Json(serde_json::json!({ "sites": st.atual().sites })).into_response()
}

async fn post_pedir(State(st): State<ExtensaoState>, Json(p): Json<QualSite>) -> Response {
    match st.pedir_site(&p.site) {
        Ok(()) => StatusCode::ACCEPTED.into_response(),
        Err(e) => recusar(StatusCode::UNPROCESSABLE_ENTITY, "site", &e),
    }
}

/// O estado depois da mudança, ou o motivo de não ter mudado.
fn com_estado(st: &ExtensaoState, feito: Result<(), String>, falha: StatusCode) -> Response {
    match feito {
        Ok(()) => Json(st.atual()).into_response(),
        Err(e) => recusar(falha, "nao_mudou", &e),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;

    fn novo() -> (tempfile::TempDir, ExtensaoState) {
        let pasta = tempfile::tempdir().unwrap();
        let st = ExtensaoState::carregar(pasta.path().to_path_buf());
        (pasta, st)
    }

    async fn postar(app: Router, quem: Identidade, caminho: &str, corpo: &str) -> StatusCode {
        let req = Request::post(caminho)
            .header("content-type", "application/json")
            .extension(quem)
            .body(Body::from(corpo.to_string()))
            .unwrap();
        app.oneshot(req).await.unwrap().status()
    }

    #[tokio::test]
    async fn so_quem_administra_aceita_e_so_depois_do_pedido() {
        let (_pasta, st) = novo();
        let app = decisoes(st.clone());
        let (rota, sim) = ("/extensao/ligacao/decidir", r#"{"aceitar":true}"#);
        let dono = Identidade::local();
        assert_eq!(postar(app.clone(), dono.clone(), rota, sim).await, 409);
        st.chegou().unwrap();
        let mut leitor = dono.clone();
        leitor.papeis = vec![crate::identidade::Papel::Leitor];
        assert_eq!(postar(app.clone(), leitor.clone(), rota, sim).await, 403);
        let (pedir, site) = ("/extensao/sites/pedir", r#"{"site":"exemplo.com"}"#);
        assert_eq!(postar(app.clone(), leitor, pedir, site).await, 403);
        assert_eq!(postar(app, dono, rota, sim).await, 200);
        assert!(matches!(st.atual().ligacao, Ligacao::Aceita { .. }));
    }

    #[tokio::test]
    async fn a_extensao_pede_site_mas_nao_libera() {
        let (_pasta, st) = novo();
        let app = decisoes(st.clone()).layer(axum::Extension(PelaPortaDaExtensao));
        let (dono, site) = (Identidade::local(), r#"{"site":"exemplo.com"}"#);
        let liberar = postar(app.clone(), dono.clone(), "/extensao/sites", site);
        assert_eq!(liberar.await, 403);
        assert_eq!(postar(app, dono, "/extensao/sites/pedir", site).await, 202);
        assert!(st.atual().sites.is_empty());
        assert_eq!(st.atual().pedidos[0].host, "exemplo.com");
    }
}
