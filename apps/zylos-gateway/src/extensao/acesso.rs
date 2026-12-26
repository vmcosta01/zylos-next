//! Quem entra pela porta da extensão do navegador.
//!
//! A porta serve o mesmo roteador da principal, com [`so_extensao`] por fora no lugar do
//! `local_guard`: sem `Origin`, só a lista fechada de rotas, com o token desta partida e
//! depois do sim da pessoa.

use axum::extract::{Request, State};
use axum::http::{header, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::StreamExt;
use zylos_extensao_nucleo::mensagem::Metodo;
use zylos_extensao_nucleo::rotas::rota_da_extensao;

use super::estado::{ExtensaoState, Ligacao};

/// Marca posta por [`so_extensao`]; as camadas de dentro confiam nela.
#[derive(Debug, Clone, Copy)]
pub struct PelaPortaDaExtensao;

/// Resposta de erro com o código que a ponte e o painel entendem.
pub(super) fn recusar(status: StatusCode, erro: &str, frase: &str) -> Response {
    let corpo = serde_json::json!({ "erro": erro, "error": frase });
    (status, Json(corpo)).into_response()
}

/// Camada mais externa da porta da extensão. Ver o comentário do módulo.
pub async fn so_extensao(
    State(st): State<ExtensaoState>,
    mut req: Request,
    next: Next,
) -> Response {
    if req.headers().contains_key(header::ORIGIN) {
        let frase = "esta porta não atende página de navegador";
        return recusar(StatusCode::FORBIDDEN, "origem", frase);
    }
    if !rota_permitida(&req) {
        let frase = "rota fora do que a extensão pode usar";
        return recusar(StatusCode::FORBIDDEN, "rota", frase);
    }
    if !token_certo(&req, st.token()) {
        return recusar(StatusCode::UNAUTHORIZED, "token", "token inválido");
    }
    // Pego antes de conferir: um desligamento no meio do caminho também corta este pedido.
    let parar = st.parar();
    let quem = match st.chegou() {
        Ok(Ligacao::Aceita { por, .. }) => por,
        Ok(Ligacao::Recusada) => {
            return recusar(
                StatusCode::FORBIDDEN,
                "recusada",
                "a extensão está desligada no zylos",
            );
        }
        Ok(_) => {
            return recusar(
                StatusCode::CONFLICT,
                "esperando_sim",
                "aceite a extensão no zylos",
            );
        }
        Err(e) => return recusar(StatusCode::INTERNAL_SERVER_ERROR, "estado", &e),
    };
    req.headers_mut().remove(header::AUTHORIZATION);
    req.extensions_mut().insert(PelaPortaDaExtensao);
    req.extensions_mut().insert(quem);
    let (partes, corpo) = next.run(req).await.into_parts();
    let corpo = corpo.into_data_stream().take_until(parar.cancelled_owned());
    Response::from_parts(partes, axum::body::Body::from_stream(corpo))
}

fn rota_permitida(req: &Request) -> bool {
    let metodo = match *req.method() {
        Method::GET => Metodo::Get,
        Method::POST => Metodo::Post,
        _ => return false,
    };
    req.uri().query().is_none() && rota_da_extensao(metodo, req.uri().path())
}

fn token_certo(req: &Request, esperado: &str) -> bool {
    req.headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|t| crate::tempo_constante::iguais(t.as_bytes(), esperado.as_bytes()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Identidade;
    use axum::body::{Body, Bytes};
    use axum::routing::get;
    use axum::{Extension, Router};
    use tower::ServiceExt;

    fn novo() -> (tempfile::TempDir, ExtensaoState, Router) {
        let pasta = tempfile::tempdir().unwrap();
        let st = ExtensaoState::carregar(pasta.path().to_path_buf());
        let sem_fim = || async {
            let inicio = futures_util::stream::iter([Ok::<_, std::io::Error>(Bytes::from("oi"))]);
            Body::from_stream(inicio.chain(futures_util::stream::pending()))
        };
        let app = Router::new()
            // Sem a marca, o extrator responde 500.
            .route(
                "/api/v1/bots",
                get(|_: Extension<PelaPortaDaExtensao>| async { "ok" }),
            )
            .route("/api/v1/execucoes/:id/eventos", get(sem_fim))
            .route("/api/v1/provedores", get(|| async { "segredo" }))
            .layer(axum::middleware::from_fn_with_state(
                st.clone(),
                so_extensao,
            ));
        (pasta, st, app)
    }

    async fn pedir(app: &Router, caminho: &str, token: &str) -> Response {
        let req = Request::get(caminho)
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();
        app.clone().oneshot(req).await.unwrap()
    }

    #[tokio::test]
    async fn so_entra_depois_do_sim() {
        let (_pasta, st, app) = novo();
        let bots = "/api/v1/bots";
        assert_eq!(pedir(&app, bots, "errado").await.status(), 401);
        assert_eq!(st.atual().ligacao, Ligacao::NaoPedida);
        assert_eq!(pedir(&app, bots, st.token()).await.status(), 409);
        st.aceitar(Identidade::local()).unwrap();
        assert_eq!(pedir(&app, bots, st.token()).await.status(), 200);
        st.desligar().unwrap();
        assert_eq!(pedir(&app, bots, st.token()).await.status(), 403);
    }

    #[tokio::test]
    async fn rota_de_fora_query_e_pagina_sao_recusadas_mesmo_ligada() {
        let (_pasta, st, app) = novo();
        st.aceitar(Identidade::local()).unwrap();
        for caminho in ["/api/v1/provedores", "/api/v1/bots?x=1"] {
            assert_eq!(pedir(&app, caminho, st.token()).await.status(), 403);
        }
        let da_pagina = Request::get("/api/v1/bots")
            .header("authorization", format!("Bearer {}", st.token()))
            .header("origin", "https://exemplo.com")
            .body(Body::empty())
            .unwrap();
        assert_eq!(app.oneshot(da_pagina).await.unwrap().status(), 403);
    }

    #[tokio::test]
    async fn desligar_termina_o_stream_aberto() {
        let (_pasta, st, app) = novo();
        st.aceitar(Identidade::local()).unwrap();
        let resposta = pedir(&app, "/api/v1/execucoes/1/eventos", st.token()).await;
        let mut corpo = resposta.into_body().into_data_stream();
        assert_eq!(corpo.next().await.unwrap().unwrap(), "oi");
        st.desligar().unwrap();
        let prazo = std::time::Duration::from_secs(5);
        let fim = tokio::time::timeout(prazo, corpo.next()).await;
        assert!(fim.expect("o stream continuou aberto").is_none());
    }
}
