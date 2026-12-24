// Provedor de identidade falso, só para testes, com um servidor MCP que pede login: discovery, JWKS, registro,
// authorize, token (PKCE S256, code de uso único, refresh com rotação) e
// token-exchange (RFC 8693). Tokens são JWT EdDSA assinados com chave
// gerada no teste; `girar_chave` mantém a antiga no JWKS até
// `esquecer_antigas`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Form, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;

// Chave pública em base64url sem padding, como o campo `x` de uma chave OKP.
fn x_de(chave: &VerifyingKey) -> String {
    URL_SAFE_NO_PAD.encode(chave.as_bytes())
}

// Assina um JWT EdDSA com a chave dada e o kid dela.
fn assinar(chave: &SigningKey, kid: &str, claims: Value) -> String {
    let cabecalho = json!({"alg": "EdDSA", "typ": "JWT", "kid": kid});
    let entrada = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(&cabecalho).unwrap()),
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims).unwrap())
    );
    let assinatura = chave.sign(entrada.as_bytes());
    format!(
        "{}.{}",
        entrada,
        URL_SAFE_NO_PAD.encode(assinatura.to_bytes())
    )
}

// Estado do servidor. `chaves` guarda (kid, chave de assinatura) em ordem de
// criação; a última é a atual. `antigas` são as que já giraram e ainda
// aparecem no JWKS até `esquecer_antigas`.
#[derive(Clone)]
struct Estado {
    base: Arc<Mutex<String>>,
    chaves: Arc<Mutex<Vec<(String, SigningKey)>>>,
    antigas: Arc<Mutex<Vec<(String, SigningKey)>>>,
    codigos: Arc<Mutex<HashMap<String, String>>>,
    refreshes: Arc<Mutex<HashMap<String, (String, String)>>>,
    contador: Arc<Mutex<u64>>,
}

impl Estado {
    fn nova_chave(&self) -> (String, SigningKey) {
        let mut n = self.contador.lock().unwrap();
        *n += 1;
        let kid = format!("chave-{n}");
        // Chave determinística a partir do contador: o teste não precisa de
        // aleatoriedade, e assim o kid nunca colide entre giros.
        let mut semente = [0u8; 32];
        semente[..8].copy_from_slice(&n.to_le_bytes());
        (kid, SigningKey::from_bytes(&semente))
    }

    fn atual(&self) -> (String, SigningKey) {
        let chaves = self.chaves.lock().unwrap();
        let (kid, chave) = chaves.last().unwrap();
        (kid.clone(), chave.clone())
    }

    fn jwks(&self) -> Value {
        let atuais = self.chaves.lock().unwrap();
        let antigas = self.antigas.lock().unwrap();
        let chaves: Vec<Value> = atuais
            .iter()
            .chain(antigas.iter())
            .map(|(kid, chave)| {
                let x = x_de(&chave.verifying_key());
                json!({"kty": "OKP", "crv": "Ed25519", "use": "sig", "kid": kid, "x": x})
            })
            .collect();
        json!({"keys": chaves})
    }

    fn emitir(&self, aud: &str, escopo: &str) -> String {
        let (kid, chave) = self.atual();
        let agora = chrono::Utc::now().timestamp();
        assinar(
            &chave,
            &kid,
            json!({
                "iss": self.base.lock().unwrap().clone(),
                "sub": "usuario-teste",
                "aud": aud,
                "scope": escopo,
                "iat": agora,
                "exp": agora + 3600,
            }),
        )
    }
}

pub struct IdpFalso {
    estado: Estado,
    base: String,
}

impl IdpFalso {
    pub async fn subir() -> Self {
        let estado = Estado {
            base: Arc::new(Mutex::new(String::new())),
            chaves: Arc::new(Mutex::new(Vec::new())),
            antigas: Arc::new(Mutex::new(Vec::new())),
            codigos: Arc::new(Mutex::new(HashMap::new())),
            refreshes: Arc::new(Mutex::new(HashMap::new())),
            contador: Arc::new(Mutex::new(0)),
        };
        let (kid, chave) = estado.nova_chave();
        estado.chaves.lock().unwrap().push((kid, chave));

        let app = axum::Router::new()
            .route("/.well-known/oauth-authorization-server", get(discovery))
            .route("/.well-known/openid-configuration", get(discovery))
            .route("/jwks", get(jwks))
            .route("/mcp", post(mcp_sem_login))
            .route("/.well-known/oauth-protected-resource/mcp", get(recurso))
            .route("/register", post(registro))
            .route("/authorize", get(autorizar))
            .route("/token", post(token))
            .route("/token-exchange", post(token_exchange))
            .with_state(estado.clone());

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let base = format!("http://{endereco}");
        *estado.base.lock().unwrap() = base.clone();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        Self { estado, base }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn url(&self, caminho: &str) -> String {
        format!("{}{caminho}", self.base)
    }

    // Cria uma chave nova e a torna a atual; a antiga vai para `antigas` e
    // continua no JWKS até `esquecer_antigas`.
    pub fn girar_chave(&self) {
        let (kid, chave) = self.estado.nova_chave();
        let mut chaves = self.estado.chaves.lock().unwrap();
        if let Some(antiga) = chaves.pop() {
            self.estado.antigas.lock().unwrap().push(antiga);
        }
        chaves.push((kid, chave));
    }

    // Tira as chaves antigas do JWKS: tokens assinados por elas passam a ser
    // recusados por falta de kid.
    pub fn esquecer_antigas(&self) {
        self.estado.antigas.lock().unwrap().clear();
    }

    // JWKS atual, como o cliente veria ao buscar `/jwks`.
    pub async fn jwks_json(&self) -> Value {
        let cliente = reqwest::Client::new();
        cliente
            .get(self.url("/jwks"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    }
}

async fn discovery(State(e): State<Estado>) -> axum::Json<Value> {
    let b = e.base.lock().unwrap().clone();
    axum::Json(json!({
        "issuer": b,
        "authorization_endpoint": format!("{b}/authorize"),
        "token_endpoint": format!("{b}/token"),
        "registration_endpoint": format!("{b}/register"),
        "jwks_uri": format!("{b}/jwks"),
        "token_exchange_endpoint": format!("{b}/token-exchange"),
        "code_challenge_methods_supported": ["S256"],
    }))
}

// Servidor MCP que só responde "faça login" e aponta para este provedor.
async fn mcp_sem_login(State(e): State<Estado>) -> Response {
    let b = e.base.lock().unwrap().clone();
    let onde =
        format!(r#"Bearer resource_metadata="{b}/.well-known/oauth-protected-resource/mcp""#);
    (StatusCode::UNAUTHORIZED, [("WWW-Authenticate", onde)]).into_response()
}

async fn recurso(State(e): State<Estado>) -> axum::Json<Value> {
    let b = e.base.lock().unwrap().clone();
    axum::Json(json!({"resource": format!("{b}/mcp"), "authorization_servers": [b]}))
}

async fn jwks(State(e): State<Estado>) -> axum::Json<Value> {
    axum::Json(e.jwks())
}

async fn registro(axum::Json(v): axum::Json<Value>) -> axum::Json<Value> {
    assert_eq!(v["token_endpoint_auth_method"], "none");
    axum::Json(json!({"client_id": "cid"}))
}

async fn autorizar(State(e): State<Estado>, Query(q): Query<HashMap<String, String>>) -> Response {
    if q.get("code_challenge_method").map(String::as_str) != Some("S256") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut n = e.contador.lock().unwrap();
    *n += 1;
    let codigo = format!("codigo-{n}");
    e.codigos
        .lock()
        .unwrap()
        .insert(codigo.clone(), q["code_challenge"].clone());
    let destino = format!("{}?code={codigo}&state={}", q["redirect_uri"], q["state"]);
    Redirect::to(&destino).into_response()
}

async fn token(State(e): State<Estado>, Form(f): Form<HashMap<String, String>>) -> Response {
    match f.get("grant_type").map(String::as_str) {
        Some("authorization_code") => {
            let Some(desafio) = e.codigos.lock().unwrap().remove(&f["code"]) else {
                return erro("invalid_grant");
            };
            let verificador = f.get("code_verifier").map(String::as_str).unwrap_or("");
            let mut h = Sha256::new();
            h.update(verificador.as_bytes());
            if URL_SAFE_NO_PAD.encode(h.finalize()) != desafio {
                return erro("invalid_grant");
            }
            let aud = f.get("resource").map(String::as_str).unwrap_or("");
            let escopo = f.get("scope").map(String::as_str).unwrap_or("");
            let mut refreshes = e.refreshes.lock().unwrap();
            let mut n = e.contador.lock().unwrap();
            *n += 1;
            let refresh = format!("refresh-{n}");
            refreshes.insert(refresh.clone(), (aud.to_string(), escopo.to_string()));
            axum::Json(json!({
                "access_token": e.emitir(aud, escopo),
                "token_type": "Bearer",
                "expires_in": 3600,
                "refresh_token": refresh,
            }))
            .into_response()
        }
        Some("refresh_token") => {
            let Some((aud, escopo)) = e.refreshes.lock().unwrap().remove(&f["refresh_token"])
            else {
                return erro("invalid_grant");
            };
            let mut n = e.contador.lock().unwrap();
            *n += 1;
            let refresh = format!("refresh-{n}");
            e.refreshes
                .lock()
                .unwrap()
                .insert(refresh.clone(), (aud.clone(), escopo.clone()));
            axum::Json(json!({
                "access_token": e.emitir(&aud, &escopo),
                "token_type": "Bearer",
                "expires_in": 3600,
                "refresh_token": refresh,
            }))
            .into_response()
        }
        _ => erro("unsupported_grant_type"),
    }
}

fn erro(motivo: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        axum::Json(json!({"error": motivo})),
    )
        .into_response()
}

async fn token_exchange(
    State(e): State<Estado>,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    if f.get("grant_type").map(String::as_str)
        != Some("urn:ietf:params:oauth:grant-type:token-exchange")
    {
        return erro("unsupported_grant_type");
    }
    if f.get("subject_token").is_none_or(|t| t.is_empty()) {
        return erro("invalid_request");
    }
    let Some(aud) = f.get("resource") else {
        return erro("invalid_target");
    };
    let escopo = f.get("scope").map(String::as_str).unwrap_or("");
    axum::Json(json!({
        "access_token": e.emitir(aud, escopo),
        "token_type": "Bearer",
        "expires_in": 3600,
    }))
    .into_response()
}

// Conferente de teste: valida alg=EdDSA, kid, assinatura, exp, aud e iss.
// `jwks_json` é o documento já buscado de `/jwks`; `aud` é a audiência
// esperada e `iss`, o emissor. Devolve as claims quando tudo confere.
pub fn conferir(jwt: &str, jwks_json: &Value, iss: &str, aud: &str) -> Result<Value, String> {
    let partes: Vec<&str> = jwt.split('.').collect();
    if partes.len() != 3 {
        return Err("jwt sem três partes".into());
    }
    let cabecalho: Value = serde_json::from_slice(
        &URL_SAFE_NO_PAD
            .decode(partes[0])
            .map_err(|_| "cabecalho nao base64url".to_string())?,
    )
    .map_err(|_| "cabecalho nao json".to_string())?;
    if cabecalho.get("alg").and_then(Value::as_str) != Some("EdDSA") {
        return Err(format!("alg inesperado: {:?}", cabecalho.get("alg")));
    }
    let kid = cabecalho
        .get("kid")
        .and_then(Value::as_str)
        .ok_or_else(|| "sem kid".to_string())?;
    let chave = jwks_json["keys"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c.get("kid").and_then(Value::as_str) == Some(kid))
        .ok_or_else(|| format!("kid {kid} fora do jwks"))?;
    let x = chave
        .get("x")
        .and_then(Value::as_str)
        .ok_or_else(|| "chave sem x".to_string())?;
    let bytes = URL_SAFE_NO_PAD
        .decode(x)
        .map_err(|_| "x nao base64url".to_string())?;
    let arr: [u8; 32] = bytes
        .try_into()
        .map_err(|_| "x com tamanho errado".to_string())?;
    let verificadora = VerifyingKey::from_bytes(&arr).map_err(|_| "x invalida".to_string())?;
    let assinatura = URL_SAFE_NO_PAD
        .decode(partes[2])
        .map_err(|_| "assinatura nao base64url".to_string())?;
    let assinatura = Signature::from_bytes(
        &assinatura
            .try_into()
            .map_err(|_| "assinatura com tamanho errado".to_string())?,
    );
    let entrada = format!("{}.{}", partes[0], partes[1]);
    verificadora
        .verify(entrada.as_bytes(), &assinatura)
        .map_err(|_| "assinatura invalida".to_string())?;
    let claims: Value = serde_json::from_slice(
        &URL_SAFE_NO_PAD
            .decode(partes[1])
            .map_err(|_| "payload nao base64url".to_string())?,
    )
    .map_err(|_| "payload nao json".to_string())?;
    let exp = claims
        .get("exp")
        .and_then(Value::as_i64)
        .ok_or_else(|| "sem exp".to_string())?;
    if exp <= chrono::Utc::now().timestamp() {
        return Err("token expirado".into());
    }
    if claims.get("aud").and_then(Value::as_str) != Some(aud) {
        return Err(format!("aud inesperada: {:?}", claims.get("aud")));
    }
    if claims.get("iss").and_then(Value::as_str) != Some(iss) {
        return Err(format!("iss inesperado: {:?}", claims.get("iss")));
    }
    Ok(claims)
}

// Assina um JWT com uma chave arbitrária (para os testes de recusa).
pub fn assinar_com(chave: &SigningKey, kid: &str, claims: Value) -> String {
    assinar(chave, kid, claims)
}

// Desafio S256 de um verificador, como o cliente calcula.
pub fn desafio_s256(verificador: &str) -> String {
    let mut h = Sha256::new();
    h.update(verificador.as_bytes());
    URL_SAFE_NO_PAD.encode(h.finalize())
}

// Chave de teste fixa, para montar tokens com outra chave e mesmo kid.
pub fn chave_outra() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

// Claims válidas para um token assinado à mão nos testes.
pub fn claims_validas(iss: &str, aud: &str) -> Value {
    let agora = chrono::Utc::now().timestamp();
    json!({
        "iss": iss,
        "sub": "usuario-teste",
        "aud": aud,
        "scope": "mcp",
        "iat": agora,
        "exp": agora + 3600,
    })
}
