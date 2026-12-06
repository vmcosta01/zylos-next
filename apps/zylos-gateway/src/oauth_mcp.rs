//! OAuth 2.1 para clientes MCP remotos (F27.6, `docs/mcp.md` seção 5).
//!
//! A especificação de autorização do MCP pede: metadados do recurso protegido (RFC 9728), do
//! servidor de autorização (RFC 8414), registro dinâmico de cliente (RFC 7591) e código de
//! autorização com PKCE `S256`. O zylos é o próprio servidor de autorização:
//!
//! - `GET /.well-known/oauth-protected-resource[/api/v1/mcp]`
//! - `GET /.well-known/oauth-authorization-server`
//! - `POST /oauth/registrar` → `client_id` (cliente público, sem segredo)
//! - `GET /oauth/autorizar` → página de consentimento; `POST /oauth/autorizar` → redireciona com `code`
//! - `POST /oauth/token` → `authorization_code` (com `code_verifier`) ou `refresh_token`
//!
//! Quem autoriza prova quem é com um token do zylos que já tem (o do login ou um token pessoal
//! com `escrever`); no modo local, só quem está nesta máquina vê o botão. O token de acesso
//! emitido é um token pessoal `mcp:ferramentas mcp:bots` dessa pessoa, válido por 30 dias e
//! revogável em `/api/v1/tokens`. Clientes e `refresh_token` (só o hash) ficam em
//! `~/.zylos/oauth-mcp.json` (`ZYLOS_OAUTH_MCP_FILE`); códigos, só em memória por 60 s.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    extract::{ConnectInfo, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Json, Router,
};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::identidade::{Identidade, Papel};
use crate::mcp_servidor_api::{ESCOPO_BOTS, ESCOPO_FERRAMENTAS};
use crate::tokens_pessoais::TokensPessoais;

const VALIDADE_CODIGO: Duration = Duration::from_secs(60);
const DIAS_ACESSO: i64 = 30;
/// Validade de um `refresh_token` (cada troca emite outro com prazo novo).
const DIAS_RENOVACAO: i64 = 90;
const MAX_CLIENTES: usize = 500;

fn aleatorio() -> String {
    use rand::RngCore;
    let mut b = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

fn hash(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// Um cliente registrado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cliente {
    pub client_id: String,
    pub client_name: String,
    pub redirect_uris: Vec<String>,
    pub criado_em: i64,
}

/// O que um `refresh_token` permite emitir de novo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Renovacao {
    client_id: String,
    tenant: String,
    dono: String,
    papeis: Vec<String>,
    /// Token pessoal emitido por último (revogado na troca).
    token_id: String,
    /// Quando este `refresh_token` deixa de valer (segundos Unix). 0 = vencido.
    #[serde(default)]
    expira_em: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Arquivo {
    #[serde(default)]
    clientes: Vec<Cliente>,
    /// hash do refresh_token → renovação
    #[serde(default)]
    renovacoes: HashMap<String, Renovacao>,
}

struct Codigo {
    client_id: String,
    redirect_uri: String,
    desafio: String,
    quem: Identidade,
    criado: Instant,
}

/// Estado do servidor de autorização.
#[derive(Clone)]
pub struct OAuth {
    arquivo: PathBuf,
    dados: Arc<Mutex<Arquivo>>,
    codigos: Arc<Mutex<HashMap<String, Codigo>>>,
    tokens: Arc<TokensPessoais>,
    svc: Option<zylos_auth::TokenService>,
}

impl OAuth {
    pub fn novo(
        arquivo: impl Into<PathBuf>,
        tokens: Arc<TokensPessoais>,
        svc: Option<zylos_auth::TokenService>,
    ) -> Self {
        let arquivo = arquivo.into();
        let dados = std::fs::read_to_string(&arquivo)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        OAuth {
            arquivo,
            dados: Arc::new(Mutex::new(dados)),
            codigos: Arc::new(Mutex::new(HashMap::new())),
            tokens,
            svc,
        }
    }

    /// `ZYLOS_OAUTH_MCP_FILE`, senão `~/.zylos/oauth-mcp.json`.
    pub fn do_ambiente(tokens: Arc<TokensPessoais>, svc: Option<zylos_auth::TokenService>) -> Self {
        let arq = std::env::var("ZYLOS_OAUTH_MCP_FILE")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()).join("oauth-mcp.json")
            });
        Self::novo(arq, tokens, svc)
    }

    fn gravar(&self, a: &Arquivo) {
        if let Some(p) = self.arquivo.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let tmp = self.arquivo.with_extension("json.tmp");
        if let Ok(t) = serde_json::to_string_pretty(a) {
            if std::fs::write(&tmp, t).is_ok() {
                let _ = std::fs::rename(&tmp, &self.arquivo);
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.arquivo, std::fs::Permissions::from_mode(0o600));
        }
    }

    fn cliente(&self, id: &str) -> Option<Cliente> {
        self.dados
            .lock()
            .ok()?
            .clientes
            .iter()
            .find(|c| c.client_id == id)
            .cloned()
    }

    /// Quem é o dono deste token (JWT do login ou token pessoal com `escrever`).
    fn identidade_do_token(&self, token: &str) -> Option<Identidade> {
        let token = token.trim();
        if token.starts_with(crate::tokens_pessoais::PREFIXO) {
            let f = self.tokens.validar(token)?;
            return f.pode_escrever().then(|| Identidade::do_token(&f.claims()));
        }
        let c = self.svc.as_ref()?.validate_token(token).ok()?;
        Some(Identidade::do_token(&c))
    }

    fn emitir(&self, quem: &Identidade, cliente: &Cliente) -> Result<(String, String), String> {
        let escopos = vec![ESCOPO_FERRAMENTAS.to_string(), ESCOPO_BOTS.to_string()];
        let (acesso, ficha) = self.tokens.criar(
            quem,
            &format!("oauth: {}", cliente.client_name),
            &quem.papeis,
            &escopos,
            DIAS_ACESSO,
            // Sem login ligado, o token vale só enquanto o login continuar desligado.
            self.svc.is_none(),
        )?;
        let renovar = aleatorio();
        let agora = chrono::Utc::now().timestamp();
        if let Ok(mut d) = self.dados.lock() {
            d.renovacoes.retain(|_, r| r.expira_em > agora);
            d.renovacoes.insert(
                hash(&renovar),
                Renovacao {
                    client_id: cliente.client_id.clone(),
                    tenant: quem.tenant.clone(),
                    dono: quem.dono.clone(),
                    papeis: quem
                        .papeis
                        .iter()
                        .map(|p| crate::tokens_pessoais::nome_do_papel(*p).to_string())
                        .collect(),
                    token_id: ficha.id,
                    expira_em: agora + DIAS_RENOVACAO * 86_400,
                },
            );
            self.gravar(&d);
        }
        Ok((acesso, renovar))
    }
}

/// A URL de fora do gateway: `ZYLOS_URL_PUBLICA`, senão `http(s)://<Host>`.
pub fn base(cab: &HeaderMap) -> String {
    if let Some(u) = std::env::var("ZYLOS_URL_PUBLICA")
        .ok()
        .filter(|u| !u.trim().is_empty())
    {
        return u.trim().trim_end_matches('/').to_string();
    }
    let host = cab
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .filter(|h| {
            h.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        })
        .unwrap_or("127.0.0.1:3000");
    let proto = cab
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .filter(|p| *p == "https")
        .unwrap_or("http");
    format!("{proto}://{host}")
}

/// O `WWW-Authenticate` do 401 em `/api/v1/mcp` (RFC 9728).
pub fn www_authenticate(cab: &HeaderMap) -> String {
    format!(
        "Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource/api/v1/mcp\"",
        base(cab)
    )
}

pub fn rotas(o: OAuth) -> Router {
    Router::new()
        .route("/.well-known/oauth-protected-resource", get(get_recurso))
        .route(
            "/.well-known/oauth-protected-resource/api/v1/mcp",
            get(get_recurso),
        )
        .route("/.well-known/oauth-authorization-server", get(get_servidor))
        .route("/oauth/registrar", post(post_registrar))
        .route("/oauth/autorizar", get(get_autorizar).post(post_autorizar))
        .route("/oauth/token", post(post_token))
        .with_state(o)
}

async fn get_recurso(cab: HeaderMap) -> Response {
    let b = base(&cab);
    Json(json!({
        "resource": format!("{b}/api/v1/mcp"),
        "authorization_servers": [b],
        "scopes_supported": [ESCOPO_FERRAMENTAS, ESCOPO_BOTS],
        "bearer_methods_supported": ["header"],
        "resource_name": "zylos (servidor MCP)"
    }))
    .into_response()
}

async fn get_servidor(cab: HeaderMap) -> Response {
    let b = base(&cab);
    Json(json!({
        "issuer": b,
        "authorization_endpoint": format!("{b}/oauth/autorizar"),
        "token_endpoint": format!("{b}/oauth/token"),
        "registration_endpoint": format!("{b}/oauth/registrar"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "scopes_supported": [ESCOPO_FERRAMENTAS, ESCOPO_BOTS]
    }))
    .into_response()
}

fn erro_oauth(status: StatusCode, codigo: &str, descricao: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({"error": codigo, "error_description": descricao})),
    )
        .into_response()
}

/// `https`, ou `http` só para esta máquina (clientes nativos com servidor local).
pub fn redirect_valido(u: &str) -> bool {
    let Ok(url) = url::Url::parse(u) else {
        return false;
    };
    if url.fragment().is_some() {
        return false;
    }
    match url.scheme() {
        "https" => url.host_str().is_some(),
        "http" => matches!(
            url.host_str(),
            Some("127.0.0.1") | Some("localhost") | Some("[::1]")
        ),
        _ => false,
    }
}

#[derive(Debug, Deserialize)]
struct PedidoRegistro {
    redirect_uris: Vec<String>,
    #[serde(default)]
    client_name: Option<String>,
}

async fn post_registrar(State(o): State<OAuth>, Json(p): Json<PedidoRegistro>) -> Response {
    if p.redirect_uris.is_empty() || p.redirect_uris.len() > 10 {
        return erro_oauth(
            StatusCode::BAD_REQUEST,
            "invalid_redirect_uri",
            "mande de 1 a 10 redirect_uris",
        );
    }
    if let Some(r) = p.redirect_uris.iter().find(|r| !redirect_valido(r)) {
        return erro_oauth(
            StatusCode::BAD_REQUEST,
            "invalid_redirect_uri",
            &format!("{r}: só https, ou http em 127.0.0.1/localhost"),
        );
    }
    let nome: String = p
        .client_name
        .unwrap_or_else(|| "cliente MCP".into())
        .chars()
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    let c = Cliente {
        client_id: format!("zyl_cli_{}", &aleatorio()[..22]),
        client_name: nome,
        redirect_uris: p.redirect_uris,
        criado_em: chrono::Utc::now().timestamp(),
    };
    if let Ok(mut d) = o.dados.lock() {
        if d.clientes.len() >= MAX_CLIENTES {
            // Abre espaço só tirando clientes sem nenhuma renovação viva (registros largados);
            // um registro em massa não derruba quem já autorizou.
            let agora = chrono::Utc::now().timestamp();
            let em_uso: std::collections::HashSet<String> = d
                .renovacoes
                .values()
                .filter(|r| r.expira_em > agora)
                .map(|r| r.client_id.clone())
                .collect();
            match d
                .clientes
                .iter()
                .position(|c| !em_uso.contains(&c.client_id))
            {
                Some(i) => {
                    d.clientes.remove(i);
                }
                None => {
                    return erro_oauth(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "temporarily_unavailable",
                        "limite de clientes registrados atingido",
                    );
                }
            }
        }
        d.clientes.push(c.clone());
        o.gravar(&d);
    }
    (
        StatusCode::CREATED,
        Json(json!({
            "client_id": c.client_id,
            "client_id_issued_at": c.criado_em,
            "client_name": c.client_name,
            "redirect_uris": c.redirect_uris,
            "token_endpoint_auth_method": "none",
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"]
        })),
    )
        .into_response()
}

#[derive(Debug, Clone, Deserialize)]
struct PedidoAutorizar {
    #[serde(default)]
    response_type: String,
    #[serde(default)]
    client_id: String,
    #[serde(default)]
    redirect_uri: String,
    #[serde(default)]
    code_challenge: String,
    #[serde(default)]
    code_challenge_method: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    scope: Option<String>,
}

/// Confere o pedido; erro antes de saber o `redirect_uri` não redireciona (RFC 6749 4.1.2.1).
fn conferir(o: &OAuth, p: &PedidoAutorizar) -> Result<Cliente, Box<Response>> {
    let Some(c) = o.cliente(&p.client_id) else {
        return Err(Box::new(erro_oauth(
            StatusCode::BAD_REQUEST,
            "invalid_client",
            "client_id desconhecido",
        )));
    };
    if !c.redirect_uris.contains(&p.redirect_uri) {
        return Err(Box::new(erro_oauth(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "redirect_uri não registrado para este cliente",
        )));
    }
    if p.response_type != "code" {
        return Err(Box::new(redirecionar_erro(p, "unsupported_response_type")));
    }
    if p.code_challenge_method != "S256"
        || p.code_challenge.len() < 43
        || p.code_challenge.len() > 128
    {
        return Err(Box::new(redirecionar_erro(p, "invalid_request")));
    }
    Ok(c)
}

fn com_query(base: &str, pares: &[(&str, &str)]) -> String {
    let mut u = match url::Url::parse(base) {
        Ok(u) => u,
        Err(_) => return base.to_string(),
    };
    {
        let mut q = u.query_pairs_mut();
        for (k, v) in pares {
            q.append_pair(k, v);
        }
    }
    u.to_string()
}

fn redirecionar_erro(p: &PedidoAutorizar, erro: &str) -> Response {
    let mut pares = vec![("error", erro)];
    if let Some(s) = &p.state {
        pares.push(("state", s.as_str()));
    }
    Redirect::to(&com_query(&p.redirect_uri, &pares)).into_response()
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn do_loopback(addr: Option<&ConnectInfo<std::net::SocketAddr>>) -> bool {
    addr.is_none_or(|a| a.0.ip().is_loopback())
}

async fn get_autorizar(
    State(o): State<OAuth>,
    addr: Option<ConnectInfo<std::net::SocketAddr>>,
    Query(p): Query<PedidoAutorizar>,
) -> Response {
    let c = match conferir(&o, &p) {
        Ok(c) => c,
        Err(r) => return *r,
    };
    let local = o.svc.is_none();
    if local && !do_loopback(addr.as_ref()) {
        return erro_oauth(
            StatusCode::FORBIDDEN,
            "access_denied",
            "sem ZYLOS_AUTH_SECRET, só quem está nesta máquina autoriza",
        );
    }
    let oculto = |k: &str, v: &str| {
        format!(
            "<input type=\"hidden\" name=\"{k}\" value=\"{}\">",
            escapar(v)
        )
    };
    let campos = [
        oculto("response_type", &p.response_type),
        oculto("client_id", &p.client_id),
        oculto("redirect_uri", &p.redirect_uri),
        oculto("code_challenge", &p.code_challenge),
        oculto("code_challenge_method", &p.code_challenge_method),
        oculto("state", p.state.as_deref().unwrap_or("")),
        oculto("scope", p.scope.as_deref().unwrap_or("")),
    ]
    .join("\n");
    let prova = if local {
        "<p>Este zylos roda sem login: autorizar daqui vale como o dono desta máquina.</p>"
            .to_string()
    } else {
        "<label>Token do zylos (o do login ou um token pessoal com <code>escrever</code>)<br>\
         <input name=\"token\" type=\"password\" autocomplete=\"off\" required style=\"width:100%\"></label>"
            .to_string()
    };
    let destino = url::Url::parse(&p.redirect_uri)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    let html = format!(
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Autorizar no zylos</title></head>\
         <body style=\"font-family:system-ui,sans-serif;max-width:32rem;margin:3rem auto;padding:0 1rem\">\
         <h1>Autorizar {nome}</h1>\
         <p><strong>{nome}</strong> quer usar as ferramentas e os bots deste zylos em seu nome. \
         Ações que mudam algo fora da máquina continuam pedindo aprovação no zylos.</p>\
         <p>Depois de autorizar, você volta para <code>{destino}</code>.</p>\
         <form method=\"post\" action=\"/oauth/autorizar\">{campos}{prova}\
         <p><button name=\"decisao\" value=\"permitir\">Permitir</button> \
         <button name=\"decisao\" value=\"negar\">Negar</button></p></form></body></html>",
        nome = escapar(&c.client_name),
        destino = escapar(&destino),
    );
    (
        [
            (header::CACHE_CONTROL, "no-store"),
            (header::X_FRAME_OPTIONS, "DENY"),
        ],
        Html(html),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
struct FormAutorizar {
    #[serde(flatten)]
    pedido: PedidoAutorizar,
    #[serde(default)]
    decisao: String,
    #[serde(default)]
    token: Option<String>,
}

async fn post_autorizar(
    State(o): State<OAuth>,
    addr: Option<ConnectInfo<std::net::SocketAddr>>,
    Form(f): Form<FormAutorizar>,
) -> Response {
    let p = f.pedido;
    if let Err(r) = conferir(&o, &p) {
        return *r;
    }
    if f.decisao != "permitir" {
        return redirecionar_erro(&p, "access_denied");
    }
    let quem = if o.svc.is_none() {
        if !do_loopback(addr.as_ref()) {
            return redirecionar_erro(&p, "access_denied");
        }
        Identidade::local()
    } else {
        let token = f.token.unwrap_or_default();
        let (oo, t) = (o.clone(), token.clone());
        match tokio::task::spawn_blocking(move || oo.identidade_do_token(&t))
            .await
            .ok()
            .flatten()
        {
            Some(q) => q,
            None => {
                return (
                    StatusCode::UNAUTHORIZED,
                    Html("<p>Token do zylos inválido. Volte e tente de novo.</p>".to_string()),
                )
                    .into_response()
            }
        }
    };
    let codigo = aleatorio();
    if let Ok(mut m) = o.codigos.lock() {
        m.retain(|_, c| c.criado.elapsed() < VALIDADE_CODIGO);
        m.insert(
            hash(&codigo),
            Codigo {
                client_id: p.client_id.clone(),
                redirect_uri: p.redirect_uri.clone(),
                desafio: p.code_challenge.clone(),
                quem,
                criado: Instant::now(),
            },
        );
    }
    let mut pares = vec![("code", codigo.as_str())];
    if let Some(s) = p.state.as_deref().filter(|s| !s.is_empty()) {
        pares.push(("state", s));
    }
    Redirect::to(&com_query(&p.redirect_uri, &pares)).into_response()
}

#[derive(Debug, Deserialize)]
struct PedidoToken {
    grant_type: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    redirect_uri: Option<String>,
    #[serde(default)]
    client_id: Option<String>,
    #[serde(default)]
    code_verifier: Option<String>,
    #[serde(default)]
    refresh_token: Option<String>,
}

/// `BASE64URL(SHA256(verifier)) == challenge` (RFC 7636).
pub fn pkce_ok(verificador: &str, desafio: &str) -> bool {
    if verificador.len() < 43 || verificador.len() > 128 {
        return false;
    }
    let calc = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(Sha256::digest(verificador.as_bytes()));
    calc.len() == desafio.len()
        && calc
            .bytes()
            .zip(desafio.bytes())
            .fold(0u8, |a, (x, y)| a | (x ^ y))
            == 0
}

fn resposta_token(acesso: String, renovar: String) -> Response {
    (
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({
            "access_token": acesso,
            "token_type": "Bearer",
            "expires_in": DIAS_ACESSO * 86_400,
            "refresh_token": renovar,
            "scope": format!("{ESCOPO_FERRAMENTAS} {ESCOPO_BOTS}"),
        })),
    )
        .into_response()
}

async fn post_token(State(o): State<OAuth>, Form(p): Form<PedidoToken>) -> Response {
    let invalido = |d: &str| erro_oauth(StatusCode::BAD_REQUEST, "invalid_grant", d);
    match p.grant_type.as_str() {
        "authorization_code" => {
            let (Some(code), Some(cid), Some(ver)) = (&p.code, &p.client_id, &p.code_verifier)
            else {
                return erro_oauth(
                    StatusCode::BAD_REQUEST,
                    "invalid_request",
                    "faltam code, client_id ou code_verifier",
                );
            };
            // Uso único: sai do mapa antes de qualquer conferência.
            let c = o
                .codigos
                .lock()
                .ok()
                .and_then(|mut m| m.remove(&hash(code)));
            let Some(c) = c else {
                return invalido("código inválido ou já usado");
            };
            if c.criado.elapsed() > VALIDADE_CODIGO {
                return invalido("código vencido");
            }
            if c.client_id != *cid || p.redirect_uri.as_deref() != Some(c.redirect_uri.as_str()) {
                return invalido("client_id ou redirect_uri diferentes dos da autorização");
            }
            if !pkce_ok(ver, &c.desafio) {
                return invalido("code_verifier não confere");
            }
            let Some(cliente) = o.cliente(cid) else {
                return erro_oauth(
                    StatusCode::UNAUTHORIZED,
                    "invalid_client",
                    "cliente desconhecido",
                );
            };
            let (oo, quem) = (o.clone(), c.quem);
            match tokio::task::spawn_blocking(move || oo.emitir(&quem, &cliente)).await {
                Ok(Ok((a, r))) => resposta_token(a, r),
                Ok(Err(e)) => erro_oauth(StatusCode::BAD_REQUEST, "invalid_request", &e),
                Err(e) => erro_oauth(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "server_error",
                    &e.to_string(),
                ),
            }
        }
        "refresh_token" => {
            let Some(rt) = &p.refresh_token else {
                return erro_oauth(
                    StatusCode::BAD_REQUEST,
                    "invalid_request",
                    "falta refresh_token",
                );
            };
            // Troca: o refresh_token antigo some, o token de acesso antigo é revogado.
            let r = o.dados.lock().ok().and_then(|mut d| {
                let r = d.renovacoes.remove(&hash(rt));
                o.gravar(&d);
                r
            });
            let Some(r) = r else {
                return invalido("refresh_token inválido");
            };
            if r.expira_em <= chrono::Utc::now().timestamp() {
                return invalido("refresh_token vencido");
            }
            // Revogar o acesso em /api/v1/tokens também corta a renovação.
            let (tk, velho) = (o.tokens.clone(), r.token_id.clone());
            let vivo = tokio::task::spawn_blocking(move || tk.ficha(&velho))
                .await
                .ok()
                .and_then(Result::ok)
                .flatten()
                .is_some();
            if !vivo {
                return invalido("o acesso deste cliente foi revogado; autorize de novo");
            }
            if p.client_id.as_deref().is_some_and(|c| c != r.client_id) {
                return invalido("refresh_token de outro cliente");
            }
            let Some(cliente) = o.cliente(&r.client_id) else {
                return erro_oauth(
                    StatusCode::UNAUTHORIZED,
                    "invalid_client",
                    "cliente desconhecido",
                );
            };
            let quem = Identidade {
                tenant: r.tenant.clone(),
                dono: r.dono.clone(),
                papeis: r.papeis.iter().filter_map(|p| Papel::do_texto(p)).collect(),
            };
            let oo = o.clone();
            let velho = r.token_id.clone();
            match tokio::task::spawn_blocking(move || {
                let _ = oo.tokens.revogar(&velho);
                oo.emitir(&quem, &cliente)
            })
            .await
            {
                Ok(Ok((a, r))) => resposta_token(a, r),
                Ok(Err(e)) => erro_oauth(StatusCode::BAD_REQUEST, "invalid_request", &e),
                Err(e) => erro_oauth(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "server_error",
                    &e.to_string(),
                ),
            }
        }
        _ => erro_oauth(
            StatusCode::BAD_REQUEST,
            "unsupported_grant_type",
            "use authorization_code ou refresh_token",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_e_redirects() {
        // Exemplo do apêndice B da RFC 7636.
        assert!(pkce_ok(
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk",
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        ));
        assert!(!pkce_ok(
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXx",
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        ));
        assert!(!pkce_ok(
            "curto",
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        ));
        assert!(redirect_valido("https://claude.ai/api/mcp/auth_callback"));
        assert!(redirect_valido("http://127.0.0.1:33418/callback"));
        assert!(redirect_valido("http://localhost:6274/oauth/callback"));
        assert!(!redirect_valido("http://exemplo.com/cb"));
        assert!(!redirect_valido("javascript:alert(1)"));
        assert!(!redirect_valido("https://x.com/cb#frag"));
    }
}
