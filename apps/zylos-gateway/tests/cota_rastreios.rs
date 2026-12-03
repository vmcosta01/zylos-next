//! F16 (auditoria): teto de rastreamentos rodando por tenant. Arquivo próprio porque o teto vem
//! do ambiente (`ZYLOS_RASTREIOS_POR_TENANT`), que é do processo inteiro.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::get, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Um site que demora a responder: o rastreamento fica rodando enquanto o teste confere o teto.
async fn site_lento() -> String {
    let app = Router::new().route(
        "/",
        get(|| async {
            tokio::time::sleep(Duration::from_secs(3)).await;
            axum::response::Html("<html><body><p>devagar</p></body></html>")
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn estado(d: &std::path::Path) -> ExecucoesState {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::novo(),
    )
    .com_espacos(d.join("espacos"))
    .com_rastreios(d.join("rastreios"), true)
}

fn como(st: &ExecucoesState, tenant: &str) -> Router {
    let i = Identidade {
        tenant: tenant.into(),
        dono: format!("{tenant}:x"),
        papeis: vec![Papel::Operador],
    };
    Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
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

async fn rastrear(app: &Router, end: &str) -> (StatusCode, Value) {
    let corpo = json!({"url": format!("{end}/"), "profundidade": 0, "max_paginas": 1});
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/crawl")
                .header("content-type", "application/json")
                .body(Body::from(corpo.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let s = r.status();
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn cada_tenant_tem_teto_de_rastreamentos() {
    std::env::set_var("ZYLOS_RASTREIOS_POR_TENANT", "1");
    let end = site_lento().await;
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path());
    let (acme, beta) = (como(&st, "acme"), como(&st, "beta"));
    let (s, v) = rastrear(&acme, &end).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let (s, v) = rastrear(&acme, &end).await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS, "{v}");
    // O teto é de cada tenant.
    let (s, v) = rastrear(&beta, &end).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
}
