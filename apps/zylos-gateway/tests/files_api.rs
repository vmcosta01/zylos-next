//! `/api/v1/files`: guardar, listar, baixar e apagar de verdade numa pasta temporária.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use serde_json::Value;
use tower::ServiceExt;
use zylos_gateway::files_api::{create_files_router, FilesState, MAX_FILE_BYTES};
use zylos_gateway::identidade::{Identidade, Papel};

fn app(dir: &std::path::Path) -> Router {
    Router::new()
        .nest(
            "/api/v1",
            create_files_router(FilesState::new(dir.to_path_buf())),
        )
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
}

/// O roteador visto por alguém de outro tenant.
fn app_como(dir: &std::path::Path, tenant: &str, papel: Papel) -> Router {
    let i = Identidade {
        tenant: tenant.into(),
        dono: format!("{tenant}:x"),
        papeis: vec![papel],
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

#[tokio::test]
async fn cada_tenant_tem_os_seus_arquivos() {
    let tmp = tempfile::tempdir().unwrap();
    let local = app(tmp.path());
    let acme = app_como(tmp.path(), "acme", Papel::Operador);
    let fora = app_como(tmp.path(), "../fora", Papel::Admin);
    let leitor = app_como(tmp.path(), "acme", Papel::Leitor);

    let (st, _, _) = chamar(
        &acme,
        Method::POST,
        "/api/v1/files?folder=docs&name=a.txt",
        b"acme".to_vec(),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _, _) = chamar(
        &local,
        Method::POST,
        "/api/v1/files?folder=docs&name=a.txt",
        b"local".to_vec(),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "o mesmo nome em outro tenant não colide"
    );
    let (st, _, _) = chamar(
        &leitor,
        Method::POST,
        "/api/v1/files?name=b.txt",
        b"x".to_vec(),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    for (a, n) in [(&acme, 1), (&local, 1), (&fora, 0), (&leitor, 1)] {
        let (_, b, _) = chamar(a, Method::GET, "/api/v1/files", vec![]).await;
        assert_eq!(
            json(&b)["files"].as_array().unwrap().len(),
            n,
            "{}",
            json(&b)
        );
    }
    let (_, b, _) = chamar(
        &leitor,
        Method::GET,
        "/api/v1/files/content?folder=docs&name=a.txt",
        vec![],
    )
    .await;
    assert_eq!(b, b"acme");
    let (_, b, _) = chamar(
        &local,
        Method::GET,
        "/api/v1/files/content?folder=docs&name=a.txt",
        vec![],
    )
    .await;
    assert_eq!(b, b"local");
    let (st, _, _) = chamar(
        &fora,
        Method::GET,
        "/api/v1/files/content?folder=docs&name=a.txt",
        vec![],
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = chamar(
        &fora,
        Method::DELETE,
        "/api/v1/files?folder=docs&name=a.txt",
        vec![],
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    // O tenant estranho fica dentro da raiz, numa pasta com nome seguro.
    assert!(tmp
        .path()
        .join(".tenants")
        .join("acme")
        .join("docs")
        .join("a.txt")
        .is_file());
    assert!(!tmp.path().parent().unwrap().join("fora").exists());
}

async fn chamar(
    app: &Router,
    m: Method,
    uri: &str,
    corpo: Vec<u8>,
) -> (StatusCode, Vec<u8>, header_map::H) {
    let req = Request::builder()
        .method(m)
        .uri(uri)
        .body(Body::from(corpo))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let st = resp.status();
    let h = header_map::H(resp.headers().clone());
    let bytes = axum::body::to_bytes(resp.into_body(), 32 << 20)
        .await
        .unwrap();
    (st, bytes.to_vec(), h)
}

mod header_map {
    pub struct H(pub axum::http::HeaderMap);
    impl H {
        pub fn get(&self, k: &str) -> String {
            self.0
                .get(k)
                .map(|v| v.to_str().unwrap().to_string())
                .unwrap_or_default()
        }
    }
}

fn json(b: &[u8]) -> Value {
    serde_json::from_slice(b).unwrap_or(Value::Null)
}

#[tokio::test]
async fn guarda_lista_baixa_e_apaga() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());

    let (st, b, _) = chamar(&app, Method::GET, "/api/v1/files", vec![]).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(json(&b)["files"].as_array().unwrap().len(), 0);

    let (st, _, _) = chamar(
        &app,
        Method::POST,
        "/api/v1/files?name=nota.txt",
        b"oi".to_vec(),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _, _) = chamar(
        &app,
        Method::POST,
        "/api/v1/files?folder=docs&name=a.json",
        b"{}".to_vec(),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let (_, b, _) = chamar(&app, Method::GET, "/api/v1/files", vec![]).await;
    let v = json(&b);
    let lista = v["files"].as_array().unwrap();
    assert_eq!(lista.len(), 2);
    let nota = lista.iter().find(|f| f["name"] == "nota.txt").unwrap();
    assert_eq!(nota["folder"], "root");
    assert_eq!(nota["size_bytes"], 2);
    assert_eq!(nota["mime_type"], "text/plain");
    let a = lista.iter().find(|f| f["name"] == "a.json").unwrap();
    assert_eq!(a["folder"], "docs");
    assert!(a["uploaded_at"].as_str().unwrap().contains('T'));

    let (st, bytes, h) = chamar(
        &app,
        Method::GET,
        "/api/v1/files/content?folder=docs&name=a.json",
        vec![],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(bytes, b"{}");
    assert!(h.get("content-disposition").starts_with("attachment"));
    assert_eq!(h.get("x-content-type-options"), "nosniff");

    let (st, _, _) = chamar(&app, Method::DELETE, "/api/v1/files?name=nota.txt", vec![]).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _, _) = chamar(&app, Method::DELETE, "/api/v1/files?name=nota.txt", vec![]).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert!(!d.path().join("nota.txt").exists());
}

#[tokio::test]
async fn nunca_sobrescreve_e_recusa_nomes_perigosos() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());

    let (st, _, _) = chamar(
        &app,
        Method::POST,
        "/api/v1/files?name=a.txt",
        b"um".to_vec(),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _, _) = chamar(
        &app,
        Method::POST,
        "/api/v1/files?name=a.txt",
        b"dois".to_vec(),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(std::fs::read(d.path().join("a.txt")).unwrap(), b"um");

    for uri in [
        "/api/v1/files?name=..%2Fa.txt",
        "/api/v1/files?folder=..&name=a.txt",
        "/api/v1/files?name=.env",
        "/api/v1/files?folder=a%2Fb&name=x",
        "/api/v1/files?name=a%5Cb",
    ] {
        let (st, _, _) = chamar(&app, Method::POST, uri, b"x".to_vec()).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        let (st, _, _) = chamar(
            &app,
            Method::GET,
            &uri.replace("/files?", "/files/content?"),
            vec![],
        )
        .await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
    }
    // Nada vazou para fora da pasta: só o a.txt existe.
    let fora = d.path().parent().unwrap().join("a.txt");
    assert!(!fora.exists() || std::fs::read(&fora).unwrap() != b"x");
}

#[tokio::test]
async fn html_baixa_como_anexo_opaco_e_arquivo_grande_e_recusado() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());

    chamar(
        &app,
        Method::POST,
        "/api/v1/files?name=p.html",
        b"<script>1</script>".to_vec(),
    )
    .await;
    let (_, _, h) = chamar(
        &app,
        Method::GET,
        "/api/v1/files/content?name=p.html",
        vec![],
    )
    .await;
    assert_eq!(h.get("content-type"), "application/octet-stream");
    assert!(h.get("content-disposition").starts_with("attachment"));

    let grande = vec![0u8; MAX_FILE_BYTES + 1];
    let (st, _, _) = chamar(&app, Method::POST, "/api/v1/files?name=g.bin", grande).await;
    assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(!d.path().join("g.bin").exists());
    let _ = header::CONTENT_TYPE;
}

#[tokio::test]
async fn nome_com_acento_vai_e_volta() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let alvo = "name=a%C3%A7%C3%A3o%20c%C3%ADvel.txt";
    let uri = format!("/api/v1/files?{alvo}");
    let (st, _, _) = chamar(&app, Method::POST, &uri, b"oi".to_vec()).await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(
        std::fs::read(d.path().join("ação cível.txt")).unwrap(),
        b"oi"
    );
    let (_, lista, _) = chamar(&app, Method::GET, "/api/v1/files", vec![]).await;
    assert!(String::from_utf8(lista).unwrap().contains("ação cível.txt"));
    let baixar = format!("/api/v1/files/content?{alvo}");
    let (st, bytes, h) = chamar(&app, Method::GET, &baixar, vec![]).await;
    assert_eq!((st, bytes.as_slice()), (StatusCode::OK, b"oi".as_slice()));
    assert_eq!(
        h.get("content-disposition"),
        "attachment; filename=\"a__o c_vel.txt\"; filename*=UTF-8''a%C3%A7%C3%A3o%20c%C3%ADvel.txt"
    );
    let (st, _, _) = chamar(&app, Method::DELETE, &uri, vec![]).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
}
