//! Token do processo (F19 19.D3).
//!
//! O app desktop sobe o gateway embutido com `ZYLOS_TOKEN_PROCESSO`, um segredo aleatório novo
//! a cada partida que só ele e o cockpit dele conhecem. Com a variável definida, todo pedido
//! precisa trazer esse token (`Authorization: Bearer` ou, nas rotas de WebSocket/EventSource,
//! `?access_token=`), menos a saúde. Outro programa desta máquina, ou uma página aberta no
//! navegador, não consegue ler execuções nem aprovar nada sem ele. É uma camada a mais: a trava
//! "só desta máquina" e as regras do `api_auth` continuam valendo.
//!
//! Sem a variável (gateway rodando sozinho, pela CLI ou como serviço) nada muda.

use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};

/// Tamanho mínimo aceito: um token curto vira senha adivinhável.
const MINIMO: usize = 32;

/// Estado do middleware: o token esperado, se houver.
#[derive(Clone, Default)]
pub struct TokenProcesso(Option<std::sync::Arc<str>>);

impl TokenProcesso {
    /// Lê `ZYLOS_TOKEN_PROCESSO`. Token curto demais é ignorado com aviso (o gateway segue
    /// no modo sem token, como antes).
    pub fn do_ambiente() -> Self {
        Self::novo(std::env::var("ZYLOS_TOKEN_PROCESSO").ok().as_deref())
    }

    pub fn novo(valor: Option<&str>) -> Self {
        match valor.map(str::trim) {
            Some(t) if t.len() >= MINIMO => Self(Some(t.into())),
            Some(t) if !t.is_empty() => {
                tracing::warn!(
                    "ZYLOS_TOKEN_PROCESSO com menos de {MINIMO} caracteres foi ignorado"
                );
                Self(None)
            }
            _ => Self(None),
        }
    }

    pub fn ligado(&self) -> bool {
        self.0.is_some()
    }
}

/// Compara sem sair cedo no primeiro byte diferente.
fn iguais(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Rotas que respondem sem token: só a saúde (o desktop e o supervisor perguntam por ela).
fn livre(path: &str) -> bool {
    matches!(
        path,
        "/api/v1/health" | "/api/v1/cockpit/health" | "/health"
    )
}

pub async fn exigir_token_processo(
    State(st): State<TokenProcesso>,
    req: Request,
    next: Next,
) -> Response {
    let Some(esperado) = st.0.as_deref() else {
        return next.run(req).await;
    };
    // A porta do celular tem a própria camada (`so_celular`, token do aparelho).
    if req.method() == Method::OPTIONS
        || livre(req.uri().path())
        || req
            .extensions()
            .get::<crate::celular::acesso::PelaPortaDoCelular>()
            .is_some()
    {
        return next.run(req).await;
    }
    match crate::api_auth::token_do_pedido(&req) {
        Some(t) if iguais(t.as_bytes(), esperado.as_bytes()) => next.run(req).await,
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "este gateway pertence ao app Zylos e só aceita pedidos dele"
            })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::{body::Body, routing::get, Router};
    use tower::ServiceExt;

    const T: &str = "0123456789abcdef0123456789abcdef";

    fn app(t: TokenProcesso) -> Router {
        Router::new()
            .route("/api/v1/health", get(|| async { "ok" }))
            .route("/api/v1/execucoes", get(|| async { "lista" }))
            .route("/api/v1/execucoes/:id/eventos", get(|| async { "sse" }))
            .layer(axum::middleware::from_fn_with_state(
                t,
                exigir_token_processo,
            ))
    }

    async fn status(r: &Router, uri: &str, auth: Option<&str>) -> StatusCode {
        let mut b = Request::builder().uri(uri);
        if let Some(a) = auth {
            b = b.header("authorization", a);
        }
        r.clone()
            .oneshot(b.body(Body::empty()).unwrap())
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn sem_o_token_so_a_saude_responde() {
        let r = app(TokenProcesso::novo(Some(T)));
        assert_eq!(status(&r, "/api/v1/health", None).await, StatusCode::OK);
        assert_eq!(
            status(&r, "/api/v1/execucoes", None).await,
            StatusCode::UNAUTHORIZED
        );
        let errado = format!("Bearer {}x", &T[..31]);
        assert_eq!(
            status(&r, "/api/v1/execucoes", Some(&errado)).await,
            StatusCode::UNAUTHORIZED
        );
        let certo = format!("Bearer {T}");
        assert_eq!(
            status(&r, "/api/v1/execucoes", Some(&certo)).await,
            StatusCode::OK
        );
        // EventSource não manda cabeçalho: vale a query, só nas rotas de fluxo ao vivo.
        let sse = format!("/api/v1/execucoes/abc/eventos?access_token={T}");
        assert_eq!(status(&r, &sse, None).await, StatusCode::OK);
        let lista = format!("/api/v1/execucoes?access_token={T}");
        assert_eq!(status(&r, &lista, None).await, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn sem_variavel_ou_token_curto_nada_muda() {
        for t in [
            TokenProcesso::novo(None),
            TokenProcesso::novo(Some("curto")),
        ] {
            assert!(!t.ligado());
            let r = app(t);
            assert_eq!(status(&r, "/api/v1/execucoes", None).await, StatusCode::OK);
        }
    }

    #[test]
    fn compara_tamanho_e_conteudo() {
        assert!(iguais(b"abc", b"abc"));
        assert!(!iguais(b"abc", b"abd"));
        assert!(!iguais(b"abc", b"abcd"));
    }
}
