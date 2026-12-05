//! F16 (auditoria): cota de espaço dos arquivos por tenant. Arquivo de teste próprio porque a
//! cota vem do ambiente (`ZYLOS_ARQUIVOS_MAX_MB_POR_TENANT`), que é do processo inteiro.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use tower::ServiceExt;
use zylos_gateway::files_api::{create_files_router, FilesState};
use zylos_gateway::identidade::{Identidade, Papel};

fn app_como(dir: &std::path::Path, tenant: &str) -> Router {
    let i = Identidade {
        tenant: tenant.into(),
        dono: format!("{tenant}:x"),
        papeis: vec![Papel::Operador],
    };
    Router::new()
        .nest(
            "/api/v1",
            create_files_router(FilesState::new(dir.to_path_buf())),
        )
        .layer(axum::middleware::from_fn(
            move |mut req: axum::extract::Request, next: axum::middleware::Next| {
                let i = i.clone();
                async move {
                    req.extensions_mut().insert(i);
                    next.run(req).await
                }
            },
        ))
}

async fn enviar(app: &Router, nome: &str, bytes: usize) -> StatusCode {
    app.clone()
        .oneshot(
            Request::post(format!("/api/v1/files?name={nome}"))
                .body(Body::from(vec![b'x'; bytes]))
                .unwrap(),
        )
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn cada_tenant_tem_cota_de_espaco() {
    std::env::set_var("ZYLOS_ARQUIVOS_MAX_MB_POR_TENANT", "1");
    let tmp = tempfile::tempdir().unwrap();
    let acme = app_como(tmp.path(), "acme");
    let beta = app_como(tmp.path(), "beta");
    let local = app_como(tmp.path(), "local");
    assert_eq!(enviar(&acme, "a.bin", 600_000).await, StatusCode::CREATED);
    // Passaria de 1 MB: recusado.
    assert_eq!(
        enviar(&acme, "b.bin", 600_000).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    // A cota é de cada tenant: o beta e o local seguem com a deles (a pasta do local contém a
    // `.tenants/` dos outros, que não conta para ele).
    assert_eq!(enviar(&beta, "a.bin", 600_000).await, StatusCode::CREATED);
    assert_eq!(enviar(&local, "a.bin", 600_000).await, StatusCode::CREATED);
}
