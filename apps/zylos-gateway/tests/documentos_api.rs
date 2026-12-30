//! `/api/v1/documentos`: indexar, buscar, reindexar e importar um rastreamento.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::get, Router};
use base64::Engine;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn app(d: &std::path::Path) -> Router {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::novo(),
    )
    .com_espacos(d.join("espacos"))
    .com_rastreios(d.join("rastreios"), true)
    .com_documentos(d.join("documentos"));
    Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn indexa_busca_e_apaga() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let base = "/api/v1/documentos/colecoes/manual";
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/documentos"),
        Some(json!({"nome": "ferias.md", "texto": "# Férias\n\nCada pessoa tem 30 dias de férias por ano."})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["pedacos"], 1);
    // HTML em base64.
    let html = base64::engine::general_purpose::STANDARD
        .encode("<h1>Reembolso</h1><p>Despesas de viagem são reembolsadas em até 10 dias.</p>");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{base}/documentos"),
        Some(json!({"nome": "reembolso.html", "base64": html})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    // O mesmo texto não reindexa.
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/documentos"),
        Some(json!({"nome": "ferias.md", "texto": "# Férias\n\nCada pessoa tem 30 dias de férias por ano."})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["novo"], false);

    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/buscar"),
        Some(json!({"consulta": "despesas de viagem", "limite": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["itens"][0]["documento"], "reembolso.html", "{v}");

    let (_, v) = pedir(&app, Method::GET, "/api/v1/documentos/colecoes", None).await;
    assert_eq!(v["colecoes"][0]["nome"], "manual");
    assert_eq!(v["colecoes"][0]["documentos"], 2);
    let (_, v) = pedir(&app, Method::GET, base, None).await;
    assert_eq!(v["documentos"].as_array().unwrap().len(), 2);

    let (s, v) = pedir(&app, Method::POST, &format!("{base}/reindexar"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["documentos"], 2);
    assert_eq!((&v["refeitos"], &v["sem_texto"]), (&json!(0), &json!([])));

    // F74.11: como o documento foi cortado.
    let pedacos = format!("{base}/pedacos?nome=ferias.md");
    let (s, v) = pedir(&app, Method::GET, &pedacos, None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let p = &v["pedacos"][0];
    assert_eq!((&p["posicao"], &p["repete"]), (&json!(0), &json!(0)));
    assert!(p["tokens"].as_u64().unwrap() > 0 && !p["texto"].as_str().unwrap().is_empty());
    let (s, _) = pedir(
        &app,
        Method::GET,
        &format!("{base}/pedacos?nome=nada"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, _) = pedir(
        &app,
        Method::DELETE,
        &format!("{base}/documentos?nome=ferias.md"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(
        &app,
        Method::DELETE,
        &format!("{base}/documentos?nome=ferias.md"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // Pedidos ruins.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{base}/documentos"),
        Some(json!({"nome": "x.md"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    // Nome com caractere de controle é do pedido (422), decidido antes de chegar ao índice.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{base}/documentos"),
        Some(json!({"nome": "a\u{7}b.md", "texto": "oi"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/documentos/colecoes/nada/buscar",
        Some(json!({"consulta": "x"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, _) = pedir(&app, Method::DELETE, base, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(&app, Method::GET, base, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

/// Um HTML com um comentário de `kb` KB, em base64: grande no envio, pequeno no índice.
fn html_de(kb: usize) -> Value {
    let html = format!(
        "<!--{}--><p>O elevador comporta 8 pessoas.</p>",
        "x".repeat(kb * 1024)
    );
    json!({
        "nome": "elevador.html",
        "base64": base64::engine::general_purpose::STANDARD.encode(html),
    })
}

#[tokio::test]
async fn aceita_documento_ate_o_limite_e_explica_o_que_passa() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let uri = "/api/v1/documentos/colecoes/manual/documentos";
    for kb in [3 * 1024, 30 * 1024 - 1] {
        let (s, v) = pedir(&app, Method::POST, uri, Some(html_de(kb))).await;
        assert!(s.is_success(), "{kb} KB: {s} {v}");
    }
    // 30,5 MB cabem no corpo e são recusados depois de decodificar; 40 MB nem cabem no corpo.
    for kb in [30 * 1024 + 512, 40 * 1024] {
        let (s, v) = pedir(&app, Method::POST, uri, Some(html_de(kb))).await;
        assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE, "{kb} KB");
        assert_eq!(v["detail"], "o limite é 30 MB", "{kb} KB");
    }
}

async fn site() -> String {
    let pag = |t: &'static str, corpo: &'static str, links: &'static str| {
        move || async move {
            axum::response::Html(format!(
                "<html><head><title>{t}</title></head><body>{links}<article><h1>{t}</h1>\
                 <p>{corpo}</p></article></body></html>"
            ))
        }
    };
    let app = Router::new()
        .route(
            "/",
            get(pag(
                "Início",
                "Bem-vindo à documentação do produto, com guias e referências para começar bem.",
                "<a href='/precos'>preços</a>",
            )),
        )
        .route(
            "/precos",
            get(pag(
                "Preços",
                "O plano profissional custa cinquenta reais por mês e inclui suporte prioritário.",
                "",
            )),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

#[tokio::test]
async fn importa_as_paginas_de_um_rastreamento() {
    let end = site().await;
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl",
        Some(json!({"url": format!("{end}/"), "profundidade": 1, "max_paginas": 10, "por_segundo": 50})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["crawl_id"].as_str().unwrap().to_string();
    for _ in 0..100 {
        let (_, v) = pedir(&app, Method::GET, &format!("/api/v1/crawl/{id}"), None).await;
        if v["situacao"] == "concluido" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let base = "/api/v1/documentos/colecoes/site";
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/importar-rastreio"),
        Some(json!({"crawl_id": id})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["indexadas"], 2, "{v}");
    let (_, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/buscar"),
        Some(json!({"consulta": "quanto custa o plano profissional", "limite": 1})),
    )
    .await;
    assert_eq!(v["itens"][0]["documento"], format!("{end}/precos"), "{v}");
    // Importar de novo não muda nada.
    let (_, v) = pedir(
        &app,
        Method::POST,
        &format!("{base}/importar-rastreio"),
        Some(json!({"crawl_id": id})),
    )
    .await;
    assert_eq!(v["sem_mudanca"], 2, "{v}");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("{base}/importar-rastreio"),
        Some(json!({"crawl_id": "nao-existe"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
