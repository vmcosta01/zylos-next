//! `/api/v1/crawl` contra um site falso nesta máquina.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::get, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

async fn site() -> String {
    let pag = |t: &'static str, links: &'static str| {
        move || async move {
            axum::response::Html(format!(
                "<html><head><title>{t}</title></head><body>{links}<article><h1>{t}</h1>\
                 <p>Conteúdo da página {t} com palavras suficientes para virar o texto principal \
                 da leitura, falando de assuntos variados e de mais algumas coisas.</p></article></body></html>"
            ))
        }
    };
    let app = Router::new()
        .route(
            "/",
            get(pag("Raiz", "<a href='/a'>a</a> <a href='/b'>b</a>")),
        )
        .route("/a", get(pag("A", "<a href='/c'>c</a>")))
        .route("/b", get(pag("B", "")))
        .route("/c", get(pag("C", "")));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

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
    .com_rastreios(d.join("rastreios"), true);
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
async fn rastreia_por_api_e_mostra_progresso() {
    let end = site().await;
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl",
        Some(json!({"url": format!("{end}/"), "profundidade": 2, "max_paginas": 10, "por_segundo": 50})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["crawl_id"].as_str().unwrap().to_string();
    let mut fim = Value::Null;
    for _ in 0..100 {
        let (_, v) = pedir(&app, Method::GET, &format!("/api/v1/crawl/{id}"), None).await;
        if v["situacao"] == "concluido" {
            fim = v;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(fim["paginas"], 4, "{fim}");
    let titulos: Vec<&str> = fim["resultados"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["documento"]["titulo"].as_str().unwrap())
        .collect();
    assert_eq!(titulos, ["Raiz", "A", "B", "C"]);
    let (_, l) = pedir(&app, Method::GET, "/api/v1/crawl", None).await;
    assert_eq!(l["rastreamentos"][0]["id"], id.as_str());
    // SSE de um terminado manda o estado e fecha.
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/crawl/{id}/eventos"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let txt = String::from_utf8(
        axum::body::to_bytes(r.into_body(), 1 << 20)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(
        txt.contains("event: estado") && txt.contains("concluido"),
        "{txt}"
    );
}

#[tokio::test]
async fn pedido_ruim_e_inexistente() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl",
        Some(json!({"url": "ftp://x"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl",
        Some(json!({"url": "https://x.example", "nada": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/crawl/nao-existe", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/crawl/..%2F..%2Fetc", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl/nao-existe/cancelar",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
