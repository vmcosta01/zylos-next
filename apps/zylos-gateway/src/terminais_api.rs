//! F32.13: repasse dos terminais vivos ao daemon (`/api/v1/terminais`).
//!
//! Quem guarda os terminais é o daemon (fechar a janela não os mata). O gateway só
//! confere a identidade (administrador) e repassa ao daemon em 127.0.0.1. O id do
//! terminal é conferido antes (`t-<número>`), para não montar caminho arbitrário no daemon.
//!
//! Rascunho: Sonnet 5.5 via GhostCLI.

use axum::{
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use reqwest::Method;
use serde::Deserialize;
use serde_json::json;
use std::sync::OnceLock;
use std::time::Duration;

use crate::identidade::IdentidadeAdmin;

/// Porta padrão do servidor local do daemon.
const PORTA_PADRAO: u16 = 3916;
/// Maior corpo aceito (o daemon recusa entrada acima de 64 KiB).
const MAX_CORPO: usize = 70 * 1024;

/// Porta do daemon: env `ZYLOS_DAEMON_PORTA_ESTADO`, senão 3916.
fn porta_daemon() -> u16 {
    std::env::var("ZYLOS_DAEMON_PORTA_ESTADO")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(PORTA_PADRAO)
}

/// `t-` seguido de 1 a 9 dígitos.
fn id_valido(id: &str) -> bool {
    id.strip_prefix("t-")
        .is_some_and(|n| (1..=9).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
}

fn cliente() -> &'static reqwest::Client {
    static CLIENTE: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENTE.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

fn falha(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({ "erro": msg }))).into_response()
}

/// Repassa ao daemon e devolve status + corpo dele.
async fn repassar(base: &str, metodo: Method, caminho: &str, corpo: Option<Bytes>) -> Response {
    let url = format!("{}/{}", base.trim_end_matches('/'), caminho);
    let mut req = cliente().request(metodo, url);
    if let Some(c) = corpo {
        req = req
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(c);
    }
    let Ok(resp) = req.send().await else {
        return falha(
            StatusCode::SERVICE_UNAVAILABLE,
            "o serviço do zylos (daemon) não respondeu",
        );
    };
    let status = StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let Ok(corpo) = resp.bytes().await else {
        return falha(
            StatusCode::SERVICE_UNAVAILABLE,
            "o serviço do zylos (daemon) não respondeu",
        );
    };
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(Body::from(corpo))
        .unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response())
}

#[derive(Deserialize)]
struct ConsultaSaida {
    desde: Option<u64>,
    max: Option<usize>,
}

/// Com o daemon fora do ar não há terminal vivo nenhum: a lista volta vazia (as outras rotas
/// continuam com 503), para a aba não mostrar erro só porque o serviço não está rodando.
async fn listar(_q: IdentidadeAdmin, State(base): State<String>) -> Response {
    let r = repassar(&base, Method::GET, "terminais", None).await;
    if r.status() == StatusCode::SERVICE_UNAVAILABLE {
        return Json(json!([])).into_response();
    }
    r
}

async fn abrir(_q: IdentidadeAdmin, State(base): State<String>, corpo: Bytes) -> Response {
    repassar(&base, Method::POST, "terminais", Some(corpo)).await
}

async fn saida(
    _q: IdentidadeAdmin,
    State(base): State<String>,
    Path(id): Path<String>,
    Query(q): Query<ConsultaSaida>,
) -> Response {
    if !id_valido(&id) {
        return falha(StatusCode::BAD_REQUEST, "id inválido");
    }
    let mut params = Vec::new();
    if let Some(d) = q.desde {
        params.push(format!("desde={d}"));
    }
    if let Some(m) = q.max {
        params.push(format!("max={m}"));
    }
    let mut caminho = format!("terminais/{id}/saida");
    if !params.is_empty() {
        caminho.push('?');
        caminho.push_str(&params.join("&"));
    }
    repassar(&base, Method::GET, &caminho, None).await
}

async fn entrada(
    _q: IdentidadeAdmin,
    State(base): State<String>,
    Path(id): Path<String>,
    corpo: Bytes,
) -> Response {
    if !id_valido(&id) {
        return falha(StatusCode::BAD_REQUEST, "id inválido");
    }
    repassar(
        &base,
        Method::POST,
        &format!("terminais/{id}/entrada"),
        Some(corpo),
    )
    .await
}

async fn tamanho(
    _q: IdentidadeAdmin,
    State(base): State<String>,
    Path(id): Path<String>,
    corpo: Bytes,
) -> Response {
    if !id_valido(&id) {
        return falha(StatusCode::BAD_REQUEST, "id inválido");
    }
    repassar(
        &base,
        Method::POST,
        &format!("terminais/{id}/tamanho"),
        Some(corpo),
    )
    .await
}

async fn visto(
    _q: IdentidadeAdmin,
    State(base): State<String>,
    Path(id): Path<String>,
) -> Response {
    if !id_valido(&id) {
        return falha(StatusCode::BAD_REQUEST, "id inválido");
    }
    repassar(&base, Method::POST, &format!("terminais/{id}/visto"), None).await
}

async fn fechar(
    _q: IdentidadeAdmin,
    State(base): State<String>,
    Path(id): Path<String>,
) -> Response {
    if !id_valido(&id) {
        return falha(StatusCode::BAD_REQUEST, "id inválido");
    }
    repassar(&base, Method::DELETE, &format!("terminais/{id}"), None).await
}

/// Rotas com a URL do daemon dada (testes usam um daemon falso).
pub fn router_com(base: String) -> Router {
    Router::new()
        .route("/terminais", get(listar).post(abrir))
        .route("/terminais/:id", axum::routing::delete(fechar))
        .route("/terminais/:id/saida", get(saida))
        .route("/terminais/:id/entrada", post(entrada))
        .route("/terminais/:id/tamanho", post(tamanho))
        .route("/terminais/:id/visto", post(visto))
        .layer(DefaultBodyLimit::max(MAX_CORPO))
        .with_state(base)
}

/// Rotas de produção: daemon em 127.0.0.1 na porta de `porta_daemon`.
pub fn router() -> Router {
    router_com(format!("http://127.0.0.1:{}", porta_daemon()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identidade::Identidade;
    use axum::body::to_bytes;
    use axum::http::Request;
    use tower::ServiceExt;

    fn com_identidade(base: &str) -> Router {
        router_com(base.to_string()).layer(axum::Extension(Identidade::local()))
    }

    async fn pedir(app: Router, uri: &str) -> (StatusCode, Bytes) {
        let r = app
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let s = r.status();
        (s, to_bytes(r.into_body(), usize::MAX).await.unwrap())
    }

    #[test]
    fn ids() {
        assert!(id_valido("t-1"));
        assert!(id_valido("t-123456789"));
        assert!(!id_valido("t-"));
        assert!(!id_valido("t-1234567890"));
        assert!(!id_valido("../estado"));
        assert!(!id_valido("t-1/x"));
    }

    #[tokio::test]
    async fn sem_identidade_e_401() {
        let (s, _) = pedir(router_com("http://127.0.0.1:1".into()), "/terminais").await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn daemon_fora_do_ar_e_503() {
        let (s, _) = pedir(com_identidade("http://127.0.0.1:1"), "/terminais/t-1/saida").await;
        assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn lista_vazia_com_daemon_fora_do_ar() {
        let (s, corpo) = pedir(com_identidade("http://127.0.0.1:1"), "/terminais").await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(&corpo[..], b"[]");
    }

    #[tokio::test]
    async fn id_invalido_e_400() {
        for uri in ["/terminais/..%2Festado/saida", "/terminais/x/saida"] {
            let (s, _) = pedir(com_identidade("http://127.0.0.1:1"), uri).await;
            assert_eq!(s, StatusCode::BAD_REQUEST, "{uri}");
        }
    }

    #[tokio::test]
    async fn repassa_ao_daemon() {
        let daemon = Router::new()
            .route("/terminais", get(|| async { Json(json!([{"id": "t-1"}])) }))
            .route(
                "/terminais/t-1/saida",
                get(|q: axum::extract::RawQuery| async move { q.0.unwrap_or_default() }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move {
            let _ = axum::serve(l, daemon).await;
        });
        let (s, corpo) = pedir(com_identidade(&base), "/terminais").await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(&corpo[..], br#"[{"id":"t-1"}]"#);
        // Só desde e max passam para o daemon.
        let (s, corpo) = pedir(com_identidade(&base), "/terminais/t-1/saida?desde=5&x=1").await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(&corpo[..], b"desde=5");
    }
}
