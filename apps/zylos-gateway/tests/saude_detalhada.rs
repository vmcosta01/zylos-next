//! F18.8: `GET /api/v1/health/detalhada` traz bancos, executores, provedores e pendências, e
//! só quem administra a instalação lê.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::Router;
use std::sync::Arc;
use tower::ServiceExt;
use zylos_gateway::identidade::{Identidade, Papel};

async fn app() -> Router {
    async fn quem(mut req: Request<Body>, next: axum::middleware::Next) -> Response {
        let id = {
            let h = |n: &str| {
                req.headers()
                    .get(n)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_string)
            };
            h("x-tenant").map(|tenant| Identidade {
                dono: format!("{tenant}:pessoa"),
                papeis: vec![Papel::do_texto(&h("x-papel").unwrap_or_default()).unwrap()],
                tenant,
            })
        };
        if let Some(id) = id {
            req.extensions_mut().insert(id);
        }
        next.run(req).await
    }
    let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
        .await
        .unwrap();
    store.run_migrations().await.unwrap();
    Router::new()
        .nest("/api/v1", zylos_gateway::saude::rotas(Arc::new(store)))
        .layer(axum::middleware::from_fn(quem))
}

async fn pedir(quem: Option<(&str, &str)>) -> (StatusCode, serde_json::Value) {
    let mut r = Request::get("/api/v1/health/detalhada");
    if let Some((t, p)) = quem {
        r = r.header("x-tenant", t).header("x-papel", p);
    }
    let resp = app()
        .await
        .oneshot(r.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let st = resp.status();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (st, serde_json::from_slice(&b).unwrap_or_default())
}

#[tokio::test]
async fn saude_detalhada_so_para_quem_administra() {
    let d = tempfile::tempdir().unwrap();
    // Único teste deste binário: o ambiente é dele.
    std::env::set_var("ZYLOS_DADOS", d.path());
    rusqlite::Connection::open(d.path().join("execucoes.db"))
        .unwrap()
        .execute_batch("CREATE TABLE t(x)")
        .unwrap();

    assert_eq!(pedir(None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        pedir(Some(("acme", "admin"))).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        pedir(Some(("local", "leitor"))).await.0,
        StatusCode::FORBIDDEN
    );

    let (st, v) = pedir(Some(("local", "dono_tenant"))).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["versao"], env!("CARGO_PKG_VERSION"));
    assert!(v["uptime_s"].is_u64(), "{v}");
    assert_eq!(v["bancos"]["execucoes.db"], "ok", "{v}");
    assert!(
        v["executores"].is_object() || v["executores"].is_array(),
        "{v}"
    );
    assert!(v["provedores_configurados"].is_array(), "{v}");
    assert_eq!(v["pendentes_aprovacao"], 0);
}
