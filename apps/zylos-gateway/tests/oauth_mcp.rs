//! F27.6: OAuth 2.1 do servidor MCP de ponta a ponta (registro, autorização com PKCE, token,
//! renovação) e o que o token emitido pode e não pode fazer.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::routing::{get, post};
use axum::Router;
use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tower::ServiceExt;
use zylos_auth::tokens::CreateTokenRequest;
use zylos_auth::{TokenConfig, TokenService};
use zylos_gateway::api_auth::{exigir_auth, ApiAuth};
use zylos_gateway::oauth_mcp::OAuth;
use zylos_gateway::tokens_pessoais;

const SEGREDO: &str = "oauth-mcp-teste-0123456789abcdef0123456789";
const VOLTA: &str = "http://127.0.0.1:33418/callback";
const VERIFICADOR: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

fn svc() -> TokenService {
    TokenService::new(TokenConfig {
        secret: SEGREDO.into(),
        ..TokenConfig::default()
    })
    .unwrap()
}

fn jwt(roles: &[&str]) -> String {
    svc()
        .create_token(&CreateTokenRequest {
            user_id: "ana".into(),
            tenant_id: "t1".into(),
            roles: roles.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
}

fn desafio(v: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(v.as_bytes()))
}

/// Como no gateway de verdade: login ligado, endereço público configurado e a trava
/// "só desta máquina" por fora de tudo (ela aceita o endereço público só com login).
fn app(dir: &std::path::Path) -> Router {
    std::env::set_var("ZYLOS_AUTH_SECRET", SEGREDO);
    std::env::set_var("ZYLOS_URL_PUBLICA", "http://zylos.exemplo");
    let tokens = tokens_pessoais::em(dir.join("tokens.db"));
    let oauth = OAuth::novo(dir.join("oauth.json"), tokens.clone(), Some(svc()));
    let auth = ApiAuth::new(Some(svc())).com_tokens(tokens);
    Router::new()
        .route("/api/v1/mcp", post(|| async { "mcp" }))
        .route("/api/v1/bots", get(|| async { "bots" }))
        .layer(axum::middleware::from_fn_with_state(auth, exigir_auth))
        .merge(zylos_gateway::oauth_mcp::rotas(oauth))
        .layer(axum::middleware::from_fn(
            zylos_gateway::local_guard::so_desta_maquina,
        ))
}

async fn chamar(a: &Router, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, String) {
    let r = a.clone().oneshot(req).await.unwrap();
    let (s, h) = (r.status(), r.headers().clone());
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    (s, h, String::from_utf8_lossy(&b).into_owned())
}

fn form(uri: &str, pares: &[(&str, &str)]) -> Request<Body> {
    let corpo = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pares)
        .finish();
    Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::HOST, "zylos.exemplo")
        .body(Body::from(corpo))
        .unwrap()
}

fn com_token(metodo: &str, uri: &str, tok: Option<&str>) -> Request<Body> {
    let mut b = Request::builder()
        .method(metodo)
        .uri(uri)
        .header(header::HOST, "zylos.exemplo");
    if let Some(t) = tok {
        b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    b.body(Body::empty()).unwrap()
}

async fn registrar(a: &Router) -> String {
    let (s, _, b) = chamar(
        a,
        Request::post("/oauth/registrar")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"redirect_uris": [VOLTA], "client_name": "teste"}).to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    serde_json::from_str::<Value>(&b).unwrap()["client_id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn autorizar(a: &Router, cid: &str, token: &str) -> (StatusCode, String) {
    let ch = desafio(VERIFICADOR);
    let (s, h, b) = chamar(
        a,
        form(
            "/oauth/autorizar",
            &[
                ("response_type", "code"),
                ("client_id", cid),
                ("redirect_uri", VOLTA),
                ("code_challenge", &ch),
                ("code_challenge_method", "S256"),
                ("state", "xyz"),
                ("decisao", "permitir"),
                ("token", token),
            ],
        ),
    )
    .await;
    let destino = h
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or(b);
    (s, destino)
}

fn codigo_de(destino: &str) -> String {
    let u = url::Url::parse(destino).unwrap();
    assert_eq!(
        u.query_pairs().find(|(k, _)| k == "state").unwrap().1,
        "xyz"
    );
    u.query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.into_owned())
        .expect("code no redirect")
}

async fn trocar(a: &Router, cid: &str, code: &str, ver: &str) -> (StatusCode, Value) {
    let (s, _, b) = chamar(
        a,
        form(
            "/oauth/token",
            &[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("client_id", cid),
                ("redirect_uri", VOLTA),
                ("code_verifier", ver),
            ],
        ),
    )
    .await;
    (s, serde_json::from_str(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn metadados_e_401_com_www_authenticate() {
    let d = tempfile::tempdir().unwrap();
    let a = app(d.path());
    let (s, _, b) = chamar(
        &a,
        com_token("GET", "/.well-known/oauth-protected-resource", None),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let v: Value = serde_json::from_str(&b).unwrap();
    assert_eq!(v["resource"], "http://zylos.exemplo/api/v1/mcp");
    assert_eq!(v["authorization_servers"][0], "http://zylos.exemplo");

    let (s, _, b) = chamar(
        &a,
        com_token("GET", "/.well-known/oauth-authorization-server", None),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let v: Value = serde_json::from_str(&b).unwrap();
    assert_eq!(v["token_endpoint"], "http://zylos.exemplo/oauth/token");
    assert_eq!(v["code_challenge_methods_supported"], json!(["S256"]));

    // Outro domínio apontado para cá (DNS rebinding) continua recusado.
    let mut r = com_token("GET", "/.well-known/oauth-authorization-server", None);
    r.headers_mut()
        .insert(header::HOST, "evil.example".parse().unwrap());
    let (s, _, _) = chamar(&a, r).await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let (s, h, _) = chamar(&a, com_token("POST", "/api/v1/mcp", None)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let w = h.get(header::WWW_AUTHENTICATE).unwrap().to_str().unwrap();
    assert!(
        w.contains("resource_metadata=\"http://zylos.exemplo/.well-known/oauth-protected-resource"),
        "{w}"
    );
    // Fora do MCP o 401 não aponta OAuth.
    let (s, h, _) = chamar(&a, com_token("GET", "/api/v1/bots", None)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert!(h.get(header::WWW_AUTHENTICATE).is_none());
}

#[tokio::test]
async fn fluxo_completo_com_pkce_e_renovacao() {
    let d = tempfile::tempdir().unwrap();
    let a = app(d.path());
    let cid = registrar(&a).await;

    // Token do zylos errado: não sai código.
    let (s, _) = autorizar(&a, &cid, "nada").await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    let (s, destino) = autorizar(&a, &cid, &jwt(&["admin"])).await;
    assert!(s.is_redirection(), "{s} {destino}");
    assert!(destino.starts_with(VOLTA));
    let code = codigo_de(&destino);

    // Verificador errado não troca; e o código é de uso único mesmo depois do erro.
    let (s, v) = trocar(&a, &cid, &code, &"x".repeat(43)).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "invalid_grant");
    let (s, _) = trocar(&a, &cid, &code, VERIFICADOR).await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "código já gasto");

    // Do começo, agora certo.
    let (_, destino) = autorizar(&a, &cid, &jwt(&["admin"])).await;
    let code = codigo_de(&destino);
    let (s, v) = trocar(&a, &cid, &code, VERIFICADOR).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let acesso = v["access_token"].as_str().unwrap().to_string();
    let renovar = v["refresh_token"].as_str().unwrap().to_string();
    assert!(acesso.starts_with("zyl_pat_"));
    assert_eq!(v["token_type"], "Bearer");
    let (s, _) = trocar(&a, &cid, &code, VERIFICADOR).await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "código reaproveitado");

    // O token só serve ao MCP.
    let (s, _, b) = chamar(&a, com_token("POST", "/api/v1/mcp", Some(&acesso))).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let (s, _, b) = chamar(&a, com_token("GET", "/api/v1/bots", Some(&acesso))).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{b}");
    assert!(b.contains("MCP"));

    // Renovação gira os dois: o acesso velho cai, o refresh velho não vale de novo.
    let (s, _, b) = chamar(
        &a,
        form(
            "/oauth/token",
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &renovar),
                ("client_id", &cid),
            ],
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let v: Value = serde_json::from_str(&b).unwrap();
    let novo = v["access_token"].as_str().unwrap();
    assert_ne!(novo, acesso);
    let (s, _, _) = chamar(&a, com_token("POST", "/api/v1/mcp", Some(novo))).await;
    assert_eq!(s, StatusCode::OK);
    let (s, h, _) = chamar(&a, com_token("POST", "/api/v1/mcp", Some(&acesso))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert!(h.get(header::WWW_AUTHENTICATE).is_some());
    let (s, _, _) = chamar(
        &a,
        form(
            "/oauth/token",
            &[("grant_type", "refresh_token"), ("refresh_token", &renovar)],
        ),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Revogar o acesso em /api/v1/tokens corta também a renovação.
    let renovar2 = v["refresh_token"].as_str().unwrap();
    let id = novo
        .strip_prefix("zyl_pat_")
        .and_then(|r| r.split('_').next())
        .unwrap();
    assert!(tokens_pessoais::em(d.path().join("tokens.db"))
        .revogar(id)
        .unwrap());
    let (s, _, b) = chamar(
        &a,
        form(
            "/oauth/token",
            &[("grant_type", "refresh_token"), ("refresh_token", renovar2)],
        ),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{b}");
    assert!(b.contains("revogado"), "{b}");
}

#[tokio::test]
async fn registro_e_autorizacao_recusam_o_que_nao_deve() {
    let d = tempfile::tempdir().unwrap();
    let a = app(d.path());
    for ruim in [
        "http://exemplo.com/cb",
        "https://x.com/cb#f",
        "javascript:alert(1)",
    ] {
        let (s, _, _) = chamar(
            &a,
            Request::post("/oauth/registrar")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "redirect_uris": [ruim] }).to_string()))
                .unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{ruim}");
    }
    let cid = registrar(&a).await;
    // redirect_uri não registrado: erro na tela, sem redirecionar para lá.
    let (s, h, _) = chamar(
        &a,
        com_token(
            "GET",
            &format!(
                "/oauth/autorizar?response_type=code&client_id={cid}&redirect_uri=https%3A%2F%2Fmau.exemplo%2Fcb&code_challenge={}&code_challenge_method=S256",
                desafio(VERIFICADOR)
            ),
            None,
        ),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(h.get(header::LOCATION).is_none());
    // Página de consentimento para o pedido certo.
    let (s, _, b) = chamar(
        &a,
        com_token(
            "GET",
            &format!(
                "/oauth/autorizar?response_type=code&client_id={cid}&redirect_uri={}&code_challenge={}&code_challenge_method=S256",
                url::form_urlencoded::byte_serialize(VOLTA.as_bytes()).collect::<String>(),
                desafio(VERIFICADOR)
            ),
            None,
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert!(b.contains("<form"));
    // Negar volta ao cliente com access_denied.
    let ch = desafio(VERIFICADOR);
    let (s, h, _) = chamar(
        &a,
        form(
            "/oauth/autorizar",
            &[
                ("response_type", "code"),
                ("client_id", &cid),
                ("redirect_uri", VOLTA),
                ("code_challenge", &ch),
                ("code_challenge_method", "S256"),
                ("decisao", "negar"),
            ],
        ),
    )
    .await;
    assert!(s.is_redirection());
    assert!(h
        .get(header::LOCATION)
        .unwrap()
        .to_str()
        .unwrap()
        .contains("error=access_denied"));
}
