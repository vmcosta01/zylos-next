//! `/api/v1/files/tus`: criação, retomada, consulta e término do upload TUS.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use tower::ServiceExt;
use zylos_gateway::files_api::FilesState;
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_gateway::tus_api::create_tus_router;

fn app(dir: &std::path::Path) -> Router {
    Router::new()
        .nest(
            "/api/v1",
            create_tus_router(FilesState::new(dir.to_path_buf())),
        )
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
}

fn app_como(dir: &std::path::Path, tenant: &str, papel: Papel) -> Router {
    let i = Identidade {
        tenant: tenant.into(),
        dono: format!("{tenant}:x"),
        papeis: vec![papel],
    };
    Router::new()
        .nest(
            "/api/v1",
            create_tus_router(FilesState::new(dir.to_path_buf())),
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

fn cabecalho_b64(valor: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(valor)
}

async fn chamar(
    app: &Router,
    metodo: Method,
    uri: &str,
    cabecalhos: &[(&str, &str)],
    corpo: Vec<u8>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut req = Request::builder()
        .method(metodo)
        .uri(uri)
        .header(header::CONTENT_LENGTH, corpo.len().to_string());
    for (nome, valor) in cabecalhos {
        req = req.header(*nome, *valor);
    }
    let req = req.body(Body::from(corpo)).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cabecalhos = resp.headers().clone();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    (status, cabecalhos, bytes)
}

async fn criar_upload(app: &Router, tamanho: u64, nome: &str, pasta: Option<&str>) -> String {
    let mut meta = format!("filename {}", cabecalho_b64(nome));
    if let Some(p) = pasta {
        meta.push_str(&format!(",folder {}", cabecalho_b64(p)));
    }
    let (st, cabecalhos, _) = chamar(
        app,
        Method::POST,
        "/api/v1/files/tus",
        &[
            ("Tus-Resumable", "1.0.0"),
            ("Upload-Length", &tamanho.to_string()),
            ("Upload-Metadata", &meta),
        ],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "criar upload de {nome}");
    let location = cabecalhos
        .get("Location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    location.rsplit('/').next().unwrap_or("").to_owned()
}

async fn enviar(
    app: &Router,
    id: &str,
    offset: u64,
    corpo: &[u8],
) -> (StatusCode, axum::http::HeaderMap) {
    let (st, cabecalhos, _) = chamar(
        app,
        Method::PATCH,
        &format!("/api/v1/files/tus/{id}"),
        &[
            ("Tus-Resumable", "1.0.0"),
            ("Content-Type", "application/offset+octet-stream"),
            ("Upload-Offset", &offset.to_string()),
        ],
        corpo.to_vec(),
    )
    .await;
    (st, cabecalhos)
}

/// O `Upload-Offset` que o `HEAD` responde.
async fn consultar(app: &Router, id: &str) -> Option<String> {
    let uri = format!("/api/v1/files/tus/{id}");
    let (st, cabecalhos, _) = chamar(app, Method::HEAD, &uri, &[], Vec::new()).await;
    (st == StatusCode::OK)
        .then(|| {
            cabecalhos
                .get("Upload-Offset")?
                .to_str()
                .ok()
                .map(str::to_owned)
        })
        .flatten()
}

#[tokio::test]
async fn tus_nao_sobrescreve_arquivo_que_ja_existe() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let id = criar_upload(&app, 4, "a.bin", None).await;
    // Outro arquivo com o mesmo nome chega enquanto o envio está aberto.
    let destino = tmp.path().join("a.bin");
    std::fs::write(&destino, "outro").unwrap();
    let (st, _) = enviar(&app, &id, 0, b"novo").await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(std::fs::read_to_string(&destino).unwrap(), "outro");
}

#[tokio::test]
async fn tus_retoma_apos_desconexao() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let dados: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
    let id = criar_upload(&app, 1000, "a.bin", Some("docs")).await;
    let (st, _) = enviar(&app, &id, 0, &dados[..400]).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, cabecalhos, _) = chamar(
        &app,
        Method::HEAD,
        &format!("/api/v1/files/tus/{id}"),
        &[],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        cabecalhos
            .get("Upload-Offset")
            .and_then(|v| v.to_str().ok()),
        Some("400")
    );
    let (st, _) = enviar(&app, &id, 400, &dados[400..]).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let guardado = std::fs::read(tmp.path().join("docs").join("a.bin")).unwrap();
    assert_eq!(guardado, dados);
    // Quem perdeu a última resposta pergunta de novo e descobre que terminou.
    assert_eq!(consultar(&app, &id).await, Some("1000".into()));
}

#[tokio::test]
async fn tus_rejeita_offset_invalido() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let id = criar_upload(&app, 100, "a.bin", None).await;
    let (st, _) = enviar(&app, &id, 10, b"abc").await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, cabecalhos, _) = chamar(
        &app,
        Method::HEAD,
        &format!("/api/v1/files/tus/{id}"),
        &[],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        cabecalhos
            .get("Upload-Offset")
            .and_then(|v| v.to_str().ok()),
        Some("0")
    );
}

#[tokio::test]
async fn tus_exige_versao() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let (st, cabecalhos, _) = chamar(
        &app,
        Method::POST,
        "/api/v1/files/tus",
        &[("Upload-Length", "10")],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::PRECONDITION_FAILED);
    assert_eq!(
        cabecalhos.get("Tus-Version").and_then(|v| v.to_str().ok()),
        Some("1.0.0")
    );
}

#[tokio::test]
async fn tus_nome_invalido() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let meta = format!("filename {}", cabecalho_b64("../x"));
    let (st, _, _) = chamar(
        &app,
        Method::POST,
        "/api/v1/files/tus",
        &[
            ("Tus-Resumable", "1.0.0"),
            ("Upload-Length", "10"),
            ("Upload-Metadata", &meta),
        ],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn tus_passar_do_tamanho() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let id = criar_upload(&app, 10, "a.bin", None).await;
    let (st, _) = enviar(&app, &id, 0, b"0123456789A").await;
    assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn tus_outro_tenant_nao_ve() {
    let tmp = tempfile::tempdir().unwrap();
    let local = app(tmp.path());
    let outro = app_como(tmp.path(), "acme", Papel::Operador);
    let id = criar_upload(&local, 10, "a.bin", None).await;
    let (st, _, _) = chamar(
        &outro,
        Method::HEAD,
        &format!("/api/v1/files/tus/{id}"),
        &[],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn tus_termination() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let id = criar_upload(&app, 10, "a.bin", None).await;
    let (st, _, _) = chamar(
        &app,
        Method::DELETE,
        &format!("/api/v1/files/tus/{id}"),
        &[("Tus-Resumable", "1.0.0")],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _, _) = chamar(
        &app,
        Method::HEAD,
        &format!("/api/v1/files/tus/{id}"),
        &[],
        Vec::new(),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn tus_options() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let (st, cabecalhos, _) =
        chamar(&app, Method::OPTIONS, "/api/v1/files/tus", &[], Vec::new()).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(
        cabecalhos.get("Tus-Version").and_then(|v| v.to_str().ok()),
        Some("1.0.0")
    );
    assert_eq!(
        cabecalhos
            .get("Tus-Extension")
            .and_then(|v| v.to_str().ok()),
        Some("creation,termination")
    );
}

/// Uma queda entre pôr o arquivo no lugar e anotar isso na ficha: o envio termina, e só quando
/// o arquivo do destino é mesmo o dele.
#[tokio::test]
async fn tus_queda_ao_publicar_termina_so_com_o_mesmo_conteudo() {
    let dir = tempfile::tempdir().unwrap();
    let app = app(dir.path());
    let achar = |nome: &str| {
        let mut pastas = vec![dir.path().to_path_buf()];
        while let Some(p) = pastas.pop() {
            for e in std::fs::read_dir(p).unwrap().flatten() {
                if e.path().is_dir() {
                    pastas.push(e.path());
                } else if e.file_name() == nome {
                    return Some(e.path());
                }
            }
        }
        None
    };
    // (nome, o que está no destino, a parte ainda existe?, termina?)
    for (nome, no_destino, com_parte, termina) in [
        ("ligado.txt", "0123456789", true, true),
        ("movido.txt", "0123456789", false, true),
        ("alheio.txt", "abcdefghij", true, false),
    ] {
        let id = criar_upload(&app, 10, nome, None).await;
        assert_eq!(
            enviar(&app, &id, 0, b"0123").await.0,
            StatusCode::NO_CONTENT
        );
        let parte = achar(&format!("{id}.parte")).unwrap();
        let raiz = parte.parent().unwrap().parent().unwrap();
        std::fs::write(raiz.join(nome), no_destino).unwrap();
        if com_parte {
            std::fs::write(&parte, "0123456789").unwrap();
        } else {
            std::fs::remove_file(&parte).unwrap();
        }
        let chegou = consultar(&app, &id).await;
        assert_eq!(chegou.as_deref(), termina.then_some("10"), "{nome}");
        assert_eq!(
            std::fs::read_to_string(raiz.join(nome)).unwrap(),
            no_destino
        );
        assert_eq!(parte.exists(), !termina, "{nome}");
    }
}

#[tokio::test]
async fn tus_nome_com_acento() {
    let tmp = tempfile::tempdir().unwrap();
    let app = app(tmp.path());
    let id = criar_upload(&app, 5, "ação.bin", None).await;
    let (st, _) = enviar(&app, &id, 0, b"12345").await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert_eq!(
        std::fs::read(tmp.path().join("ação.bin")).unwrap(),
        b"12345"
    );
}

#[tokio::test]
async fn tus_limita_envios_sem_terminar() {
    let dir = tempfile::tempdir().unwrap();
    let app = app(dir.path());
    let mut ultimo = String::new();
    for i in 0..100 {
        ultimo = criar_upload(&app, 1, &format!("a{i}.txt"), None).await;
    }
    let meta = format!("filename {}", cabecalho_b64("demais.txt"));
    let pedido = [
        ("Tus-Resumable", "1.0.0"),
        ("Upload-Length", "1"),
        ("Upload-Metadata", &*meta),
    ];
    let uri = "/api/v1/files/tus";
    let (st, _, _) = chamar(&app, Method::POST, uri, &pedido, Vec::new()).await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);

    // Terminar um abre a vaga.
    assert_eq!(
        enviar(&app, &ultimo, 0, b"x").await.0,
        StatusCode::NO_CONTENT
    );
    let (st, _, _) = chamar(&app, Method::POST, uri, &pedido, Vec::new()).await;
    assert_eq!(st, StatusCode::CREATED);
}
