//! F18.4: `POST /api/v1/sistema/backup` grava o `.zip` na pasta de dados, e só quem administra
//! a instalação chama.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::Router;
use tower::ServiceExt;
use zylos_gateway::identidade::{Identidade, Papel};

fn app() -> Router {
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
    Router::new()
        .nest("/api/v1", zylos_gateway::encerramento::rotas())
        .layer(axum::middleware::from_fn(quem))
}

async fn pedir(quem: Option<(&str, &str)>) -> (StatusCode, serde_json::Value) {
    let mut r = Request::post("/api/v1/sistema/backup");
    if let Some((t, p)) = quem {
        r = r.header("x-tenant", t).header("x-papel", p);
    }
    let resp = app().oneshot(r.body(Body::empty()).unwrap()).await.unwrap();
    let st = resp.status();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (st, serde_json::from_slice(&b).unwrap_or_default())
}

#[tokio::test]
async fn backup_pela_rota_so_para_quem_administra() {
    let d = tempfile::tempdir().unwrap();
    // Único teste deste binário: o ambiente é dele.
    std::env::set_var("ZYLOS_DADOS", d.path());
    rusqlite::Connection::open(d.path().join("metas.db"))
        .unwrap()
        .execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (7);")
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
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let arq = std::path::PathBuf::from(v["arquivo"].as_str().unwrap());
    assert!(arq.starts_with(d.path().join("backups")), "{v}");
    assert!(arq.is_file());
    assert_eq!(v["manifesto"]["bancos"][0]["nome"], "metas.db", "{v}");
    // O próprio backup não entra no backup seguinte.
    let m = zylos_gateway::backup::manifesto(&arq, d.path(), &|| None).unwrap();
    assert_eq!(m.bancos.len(), 1);
}
