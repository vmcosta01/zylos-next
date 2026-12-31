//! O que só a pessoa decide na leitura do PJe (F85.1), no cartão "Processos do PJe" da aba
//! Tokens e cofre: tentar de novo depois de senha recusada e liberar processo sigiloso. Os bots
//! não têm ferramenta para isto; as chaves ficam no cofre do tenant (`PJE_*`).
//!
//! - `GET /api/v1/pje`: a trava, se houver, e as liberações vigentes.
//! - `POST /api/v1/pje/tentar-de-novo`: tira a trava da senha recusada.
//! - `PUT /api/v1/pje/liberacoes/:numero` `{ "motivo": "..." }`: libera um processo sigiloso.
//! - `DELETE /api/v1/pje/liberacoes/:numero`: revoga.

use std::path::PathBuf;

use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Extension, Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_juridico_ferramentas::pje::estado::{conferir_numero, Estado};

use crate::identidade::Identidade;

#[derive(Clone)]
struct Casa(PathBuf);

pub fn rotas<S: Clone + Send + Sync + 'static>() -> Router<S> {
    rotas_em(zylos_pensar::casa_zylos(&crate::bots_api::ambiente))
}

fn rotas_em<S: Clone + Send + Sync + 'static>(casa: PathBuf) -> Router<S> {
    Router::new()
        .route("/pje", get(situacao))
        .route("/pje/tentar-de-novo", post(tentar_de_novo))
        .route("/pje/liberacoes/:numero", put(liberar).delete(revogar))
        .layer(Extension(Casa(casa)))
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

/// Faz `f` no estado do tenant de quem pede; só dono ou admin.
async fn com_estado(
    quem: Identidade,
    Casa(casa): Casa,
    f: impl FnOnce(&Estado, &str) -> anyhow::Result<Value> + Send + 'static,
) -> Response {
    if !quem.papel_amplo() {
        return erro(
            StatusCode::FORBIDDEN,
            "só o dono ou o admin mexe na leitura do PJe",
        );
    }
    let feito =
        tokio::task::spawn_blocking(move || f(&Estado::novo(&casa, &quem.tenant), &quem.dono))
            .await;
    match feito {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn situacao(quem: Identidade, Extension(casa): Extension<Casa>) -> Response {
    com_estado(quem, casa, |e, _| {
        Ok(json!({ "trava": e.trava()?, "liberacoes": e.liberacoes()? }))
    })
    .await
}

async fn tentar_de_novo(quem: Identidade, Extension(casa): Extension<Casa>) -> Response {
    com_estado(quem, casa, |e, _| {
        Ok(json!({ "destravado": e.destravar()? }))
    })
    .await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Liberar {
    motivo: String,
}

async fn liberar(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(numero): Path<String>,
    Json(pedido): Json<Liberar>,
) -> Response {
    if let Err(e) = conferir_numero(&numero) {
        return erro(StatusCode::BAD_REQUEST, e.to_string());
    }
    let tamanho = pedido.motivo.trim().chars().count();
    if !(1..=300).contains(&tamanho) {
        return erro(
            StatusCode::BAD_REQUEST,
            "escreva o motivo da liberação (até 300 caracteres)",
        );
    }
    com_estado(quem, casa, move |e, dono| {
        Ok(serde_json::to_value(e.liberar(
            &numero,
            dono,
            &pedido.motivo,
        )?)?)
    })
    .await
}

async fn revogar(
    quem: Identidade,
    Extension(casa): Extension<Casa>,
    Path(numero): Path<String>,
) -> Response {
    if let Err(e) = conferir_numero(&numero) {
        return erro(StatusCode::BAD_REQUEST, e.to_string());
    }
    com_estado(quem, casa, move |e, dono| {
        Ok(json!({ "revogada": e.revogar(&numero, dono)? }))
    })
    .await
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Papel;
    use axum::{body::Body, http::Request};
    use std::path::Path as Caminho;
    use tower::ServiceExt;

    const NUMERO: &str = "/pje/liberacoes/0000001-75.2026.8.08.0001";

    async fn pedir(
        casa: &Caminho,
        (tenant, papel): (&str, Papel),
        metodo: &str,
        uri: &str,
        corpo: &str,
    ) -> (StatusCode, Value) {
        let quem = Identidade {
            tenant: tenant.into(),
            dono: "ana".into(),
            papeis: vec![papel],
        };
        let pedido = Request::builder()
            .method(metodo)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let r = rotas_em::<()>(casa.into())
            .layer(Extension(quem))
            .oneshot(pedido)
            .await
            .unwrap();
        let status = r.status();
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn liberar_registra_quem_so_no_proprio_tenant_e_revoga() {
        let casa = tempfile::tempdir().unwrap();
        let (casa, a, b) = (casa.path(), ("a", Papel::Admin), ("b", Papel::DonoTenant));
        let (s, v) = pedir(casa, a, "PUT", NUMERO, r#"{"motivo":"causa"}"#).await;
        assert_eq!((s, &v["quem"]), (StatusCode::OK, &json!("ana")));
        let (_, v) = pedir(casa, a, "GET", "/pje", "").await;
        assert_eq!(v["trava"], Value::Null);
        assert_eq!(v["liberacoes"][0]["numero"], "00000017520268080001");
        assert_eq!(v["liberacoes"][0]["motivo"], "causa");
        let (_, v) = pedir(casa, b, "GET", "/pje", "").await;
        assert_eq!(v["liberacoes"], json!([]));
        let (_, v) = pedir(casa, a, "DELETE", NUMERO, "").await;
        assert_eq!(v["revogada"], true);
        let (_, v) = pedir(casa, a, "GET", "/pje", "").await;
        assert_eq!(v["liberacoes"], json!([]));
    }

    #[tokio::test]
    async fn numero_errado_ou_sem_motivo_e_400() {
        let casa = tempfile::tempdir().unwrap();
        let ruim = "/pje/liberacoes/0000001-76.2026.8.08.0001";
        for (uri, corpo) in [(ruim, r#"{"motivo":"x"}"#), (NUMERO, r#"{"motivo":" "}"#)] {
            let (s, _) = pedir(casa.path(), ("a", Papel::Admin), "PUT", uri, corpo).await;
            assert_eq!(s, StatusCode::BAD_REQUEST, "{uri}");
        }
    }

    #[tokio::test]
    async fn tentar_de_novo_tira_a_trava() {
        let casa = tempfile::tempdir().unwrap();
        let estado = Estado::novo(casa.path(), "a");
        estado.travar(1).unwrap();
        let quem = ("a", Papel::Admin);
        let (_, v) = pedir(casa.path(), quem, "GET", "/pje", "").await;
        assert_eq!(v["trava"]["grau"], 1);
        let (_, v) = pedir(casa.path(), quem, "POST", "/pje/tentar-de-novo", "").await;
        assert_eq!(v["destravado"], true);
        assert_eq!(estado.trava().unwrap(), None);
    }

    #[tokio::test]
    async fn so_dono_ou_admin() {
        let casa = tempfile::tempdir().unwrap();
        for papel in [Papel::Leitor, Papel::Operador, Papel::Aprovador] {
            for (metodo, uri) in [
                ("GET", "/pje"),
                ("POST", "/pje/tentar-de-novo"),
                ("PUT", NUMERO),
                ("DELETE", NUMERO),
            ] {
                let (s, _) =
                    pedir(casa.path(), ("a", papel), metodo, uri, r#"{"motivo":"x"}"#).await;
                assert_eq!(s, StatusCode::FORBIDDEN, "{metodo} {uri}");
            }
        }
    }
}
