//! Perfis de login do rastreador (F25.1a) contra um site com área logada nesta máquina:
//! cookies importados, cookies do cofre do tenant e login de verdade num perfil do Chrome
//! (esse pula sem navegador).

use std::time::Duration;

use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const LOGIN: &str = r#"<html><body><input id="usuario"><input id="senha" type="password">
<button id="entrar" onclick="if (document.getElementById('usuario').value === 'ana' && document.getElementById('senha').value === 's3nha') { document.cookie = 'sessao=abc; path=/; max-age=3600'; location.href = '/conta'; }">Entrar</button>
</body></html>"#;

async fn servir(uri: Uri, h: HeaderMap) -> Response {
    let logado = h
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|c| c.contains("sessao=abc"));
    match uri.path() {
        "/login" => Html(LOGIN).into_response(),
        "/conta" if logado => Html(
            "<html><head><title>Conta</title></head><body><article><h1 id=\"saudacao\">Olá, Ana</h1>\
             <p>Seus pedidos: caneca e prato, entregues na semana passada com sucesso.</p></article></body></html>",
        )
        .into_response(),
        "/conta" => StatusCode::UNAUTHORIZED.into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn site() -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move {
        axum::serve(l, Router::new().fallback(servir))
            .await
            .unwrap()
    });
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
    .com_rastreios(d.join("rastreios"), true)
    .com_cofres(zylos_gateway::cofre_tenant::para_teste(&d.join("cofres")));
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

/// Rastreia e espera acabar; devolve o estado com os resultados.
async fn rastrear(app: &Router, corpo: Value) -> Value {
    let (s, v) = pedir(app, Method::POST, "/api/v1/crawl", Some(corpo)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["crawl_id"].as_str().unwrap().to_string();
    for _ in 0..600 {
        let (_, v) = pedir(app, Method::GET, &format!("/api/v1/crawl/{id}"), None).await;
        if v["situacao"] != "rodando" {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("não terminou");
}

fn titulo(v: &Value) -> String {
    v["resultados"][0]["documento"]["titulo"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn perfil_de_cookies_e_cofre_abrem_a_area_logada() {
    let end = site().await;
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let conta = format!("{end}/conta");
    let base =
        json!({"url": conta, "max_paginas": 1, "por_segundo": 50, "respeitar_robots": false});

    // Sem sessão: 401.
    let v = rastrear(&app, base.clone()).await;
    assert_eq!(v["paginas"], 0, "{v}");

    // Perfil só com cookies importados.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl/perfis",
        Some(json!({"nome": "loja", "cookies": "sessao=abc"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, l) = pedir(&app, Method::GET, "/api/v1/crawl/perfis", None).await;
    assert_eq!(l["perfis"][0]["nome"], "loja");
    assert_eq!(l["perfis"][0]["cookies"], 1);
    assert!(!l.to_string().contains("abc"), "a lista não mostra valores");
    let mut c = base.clone();
    c["sessao"] = json!({"perfil": "loja"});
    let v = rastrear(&app, c).await;
    assert_eq!(titulo(&v), "Conta", "{v}");

    // Cookies do cofre: lidos na hora, nunca gravados no estado.
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/cofre/COOKIES_LOJA",
        Some(json!({"valor": "[{\"name\":\"sessao\",\"value\":\"abc\"}]"})),
    )
    .await;
    assert!(s.is_success(), "{s}");
    let mut c = base.clone();
    c["sessao"] = json!({"cofre": "COOKIES_LOJA"});
    let v = rastrear(&app, c).await;
    assert_eq!(titulo(&v), "Conta", "{v}");
    let id = v["id"].as_str().unwrap();
    let estado =
        std::fs::read_to_string(d.path().join("rastreios").join(id).join("estado.json")).unwrap();
    assert!(!estado.contains("abc"));

    // Nome que não existe no cofre: falha com motivo.
    let mut c = base.clone();
    c["sessao"] = json!({"cofre": "NADA"});
    let v = rastrear(&app, c).await;
    assert_eq!(v["situacao"], "falhou");
    assert!(v["motivo"].as_str().unwrap().contains("NADA"));

    // Apagar o perfil: o próximo rastreamento com ele falha.
    let (s, _) = pedir(&app, Method::DELETE, "/api/v1/crawl/perfis/loja", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let mut c = base.clone();
    c["sessao"] = json!({"perfil": "loja"});
    let v = rastrear(&app, c).await;
    assert_eq!(v["situacao"], "falhou");
    let (s, _) = pedir(&app, Method::DELETE, "/api/v1/crawl/perfis/loja", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // Pedidos ruins.
    for corpo in [
        json!({"nome": "Loja!", "cookies": "a=1"}),
        json!({"nome": "x"}),
        json!({"nome": "x", "url": conta, "cookies": "a=1"}),
    ] {
        let (s, _) = pedir(&app, Method::POST, "/api/v1/crawl/perfis", Some(corpo)).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn login_no_navegador_com_senha_do_cofre() {
    if std::env::var("ZYLOS_CHROME").is_err() && zylos_browser::cdp::achar_executavel().is_none() {
        eprintln!("sem navegador; pulando");
        return;
    }
    let end = site().await;
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    let (s, _) = pedir(
        &app,
        Method::PUT,
        "/api/v1/cofre/SENHA_LOJA",
        Some(json!({"valor": "s3nha"})),
    )
    .await;
    assert!(s.is_success());
    let login = |senha: &str| {
        json!({"nome": "loja", "url": format!("{end}/login"), "verificar": "#saudacao", "acoes": [
            {"tipo": "digitar", "seletor": "#usuario", "texto": "ana"},
            {"tipo": "digitar", "seletor": "#senha", "texto": senha},
            {"tipo": "clicar", "seletor": "#entrar", "espera_ms": 500}
        ]})
    };
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl/perfis",
        Some(login("errada")),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (_, l) = pedir(&app, Method::GET, "/api/v1/crawl/perfis", None).await;
    assert_eq!(l["perfis"], json!([]), "login que falhou não deixa perfil");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/crawl/perfis",
        Some(login("{{cofre:SENHA_LOJA}}")),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["navegador"], true);
    assert!(v["url_final"].as_str().unwrap().ends_with("/conta"));

    // Com o perfil, a página abre no navegador logado (as ações forçam o navegador).
    let v = rastrear(
        &app,
        json!({"url": format!("{end}/conta"), "max_paginas": 1, "por_segundo": 50,
               "respeitar_robots": false, "sessao": {"perfil": "loja"},
               "acoes": [{"tipo": "esperar", "seletor": "#saudacao"}]}),
    )
    .await;
    assert_eq!(titulo(&v), "Conta", "{v}");
    assert_eq!(v["resultados"][0]["renderizada"], true);
    let (s, _) = pedir(&app, Method::DELETE, "/api/v1/crawl/perfis/loja", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}
