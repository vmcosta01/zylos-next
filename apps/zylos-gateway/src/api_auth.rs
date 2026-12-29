//! Autenticação das rotas `/api/v1/*` (falhas altas 11.11.8 #1 e #2).
//!
//! Política:
//! - **Segredo configurado** (`ZYLOS_AUTH_SECRET` ≥ 32 bytes): toda rota sob
//!   `/api/v1` exige `Authorization: Bearer <jwt>` válido, exceto as rotas
//!   públicas ([`rota_publica`]: health e `/auth/login|refresh`). Em
//!   WebSocket/EventSource (`/ws`, `/events`, `/crdt/sync/:doc`) o navegador
//!   não manda cabeçalho, então o token também é aceito como `?access_token=`.
//! - **Segredo ausente** (modo local, já protegido por `local_guard`): as rotas
//!   comuns continuam abertas. As rotas de decisão humana ([`rota_admin`]) só
//!   aceitam quem conecta pelo loopback (127.0.0.1 / ::1, conferido no endereço
//!   do socket, não em cabeçalho): é a pessoa sentada nesta máquina, pelo cockpit
//!   ou pela CLI. A autoria vira `local:<nome>` (o nome do corpo, ou `operador`).
//!   Conexão de fora (gateway exposto sem segredo) continua recebendo 503.
//!   `ZYLOS_APROVACAO_LOCAL=0` fecha as decisões no modo local, como antes.
//! - Rotas de decisão sempre exigem papel `admin`. O campo de autoria do corpo
//!   (`resolved_by` / `approver`) é sobrescrito com o `sub` do token, para que
//!   ninguém registre a aprovação em nome de outra pessoa.

use std::net::SocketAddr;

use axum::{
    body::Body,
    extract::{ConnectInfo, Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use zylos_auth::middleware::AuthContext;
use zylos_auth::{Claims, TokenService};

/// Limite do corpo lido nas rotas de decisão (são JSON pequenos).
const MAX_DECISION_BODY: usize = 64 * 1024;

/// Estado do middleware.
#[derive(Clone)]
pub struct ApiAuth {
    svc: Option<TokenService>,
    /// Modo local: quem conecta pelo loopback pode decidir aprovações.
    aprovacao_local: bool,
    /// Tokens pessoais (`zyl_pat_...`, F16 16.6), aceitos quando há login.
    tokens: Option<std::sync::Arc<crate::tokens_pessoais::TokensPessoais>>,
    /// De quanto em quanto tempo um stream SSE aberto confere se o token ainda vale.
    revalidar: std::time::Duration,
}

/// Padrão de [`ApiAuth::com_revalidacao`]: 30 s.
const REVALIDAR: std::time::Duration = std::time::Duration::from_secs(30);

impl ApiAuth {
    pub fn new(svc: Option<TokenService>) -> Self {
        let aprovacao_local = !matches!(
            std::env::var("ZYLOS_APROVACAO_LOCAL")
                .as_deref()
                .map(str::trim),
            Ok("0" | "false" | "nao" | "não" | "desligado")
        );
        Self {
            svc,
            aprovacao_local,
            tokens: None,
            revalidar: REVALIDAR,
        }
    }

    /// Aceita também os tokens pessoais deste banco.
    pub fn com_tokens(
        mut self,
        tokens: std::sync::Arc<crate::tokens_pessoais::TokensPessoais>,
    ) -> Self {
        self.tokens = Some(tokens);
        self
    }

    /// Muda o intervalo em que streams SSE abertos conferem o token (testes usam pouco).
    #[cfg(test)]
    pub fn com_revalidacao(mut self, d: std::time::Duration) -> Self {
        self.revalidar = d;
        self
    }

    /// Liga ou desliga as decisões pelo loopback no modo local.
    #[cfg(test)]
    pub fn com_aprovacao_local(mut self, ligada: bool) -> Self {
        self.aprovacao_local = ligada;
        self
    }

    /// `true` quando há segredo e a autenticação é obrigatória.
    pub fn enforced(&self) -> bool {
        self.svc.is_some()
    }
}

fn negar(status: StatusCode, msg: &str) -> Response {
    (status, Json(serde_json::json!({ "error": msg }))).into_response()
}

/// 401; no servidor MCP com o `WWW-Authenticate` que aponta os metadados do OAuth (F27.6).
fn sem_token(path: &str, cab: &axum::http::HeaderMap, msg: &str) -> Response {
    let mut r = negar(StatusCode::UNAUTHORIZED, msg);
    if path == "/api/v1/mcp" {
        if let Ok(v) = axum::http::HeaderValue::from_str(&crate::oauth_mcp::www_authenticate(cab)) {
            r.headers_mut()
                .insert(axum::http::header::WWW_AUTHENTICATE, v);
        }
    }
    r
}

/// Rotas sem token (caminho completo).
pub fn rota_publica(path: &str) -> bool {
    // O link assinado de aprovação (F15 15.8) traz a própria autorização no caminho.
    if let Some(t) = path.strip_prefix("/api/v1/aprovacoes/link/") {
        return !t.is_empty() && !t.contains('/');
    }
    // Gatilhos do projeto (F34.12): a assinatura do GitHub é a autorização (o GitHub não
    // manda token). Assinatura errada dá 401. Os serviços de alerta usam o segredo no caminho.
    if path == "/api/v1/gatilhos/github" {
        return true;
    }
    if let Some(t) = path.strip_prefix("/api/v1/gatilhos/webhook/") {
        return matches!(t.split_once('/'), Some((id, s)) if !id.is_empty() && !s.is_empty() && !s.contains('/'));
    }
    // O link de eventos (F37.19) também: quem posta é o CI ou um webhook. O token é sempre
    // `corpo.assinatura`; sem o ponto é outra rota (`/eventos/painel` pede login).
    if let Some(t) = path.strip_prefix("/api/v1/eventos/") {
        return t.contains('.') && !t.contains('/');
    }
    matches!(
        path,
        "/api/v1/health" | "/api/v1/cockpit/health" | "/api/v1/auth/login" | "/api/v1/auth/refresh"
    ) || crate::canais_nativos::CAMINHOS.contains(&path)
        || webhook_do_soar(path)
        || crate::a2a_api::rota_publica(path)
}

/// `POST /api/v1/soar/webhook/:origem` (F21): quem chama é o GitHub, um monitor, um SIEM,
/// sem token; a autenticação é a assinatura HMAC da origem, conferida no handler.
fn webhook_do_soar(path: &str) -> bool {
    path.strip_prefix("/api/v1/soar/webhook/")
        .is_some_and(|o| !o.is_empty() && !o.contains('/'))
}

/// Rotas que aceitam `?access_token=` (navegador não envia cabeçalho).
fn aceita_token_na_query(path: &str) -> bool {
    let eventos_de_fluxo = path
        .strip_prefix("/api/v1/fluxos/")
        .and_then(|r| r.strip_suffix("/eventos"))
        .and_then(|r| r.split_once("/execucoes/"))
        .is_some_and(|(f, e)| {
            !f.is_empty() && !f.contains('/') && !e.is_empty() && !e.contains('/')
        });
    eventos_de_fluxo
        || path == "/api/v1/ws"
        || path == "/api/v1/events"
        || path.starts_with("/api/v1/crdt/sync/")
        || path.starts_with("/api/v1/ws/computer-view/")
        || path
            .strip_prefix("/api/v1/execucoes/")
            .and_then(|r| r.strip_suffix("/eventos"))
            .is_some_and(|id| !id.is_empty() && !id.contains('/'))
}

/// Rotas de decisão humana: exigem papel admin. Retorna o campo de autoria do corpo.
pub fn rota_admin(method: &Method, path: &str) -> Option<&'static str> {
    // Assumir (POST) e liberar (DELETE) o controle de um computador remoto: só admin, e o dono da
    // concessão é SEMPRE o `sub` do token (o `user_id` do corpo é sobrescrito). É esse `sub` que a
    // entrada remota compara a cada clique e tecla.
    if (method == Method::POST || method == Method::DELETE)
        && path
            .strip_prefix("/api/v1/computer-view/sessions/")
            .and_then(|r| r.strip_suffix("/control"))
            .is_some_and(|id| !id.is_empty() && !id.contains('/'))
    {
        return Some("user_id");
    }
    if method != Method::POST {
        return None;
    }
    if path == "/api/v1/approval/resolve" || path == "/api/v1/approvals/resolve" {
        return Some("resolved_by");
    }
    if path
        .strip_prefix("/api/v1/aprovacoes/")
        .and_then(|r| r.strip_suffix("/decidir"))
        .is_some_and(|id| !id.is_empty() && !id.contains('/'))
    {
        return Some("decidido_por");
    }
    // Criar o link assinado de uma aprovação (F15 15.8) é dar o poder de decidir.
    if path
        .strip_prefix("/api/v1/aprovacoes/")
        .and_then(|r| r.strip_suffix("/link"))
        .is_some_and(|id| !id.is_empty() && !id.contains('/'))
    {
        return Some("decidido_por");
    }
    // Decidir um grupo de pedidos iguais de uma vez (F15.7).
    if path
        .strip_prefix("/api/v1/aprovacoes/grupos/")
        .and_then(|r| r.strip_suffix("/decidir"))
        .is_some_and(|h| !h.is_empty() && !h.contains('/'))
    {
        return Some("decidido_por");
    }
    if path
        .strip_prefix("/api/v1/aprovacoes/regras/")
        .and_then(|r| r.strip_suffix("/revogar"))
        .is_some_and(|id| !id.is_empty() && !id.contains('/'))
    {
        return Some("revogada_por");
    }
    if path == "/api/v1/approvals/rules/revoke" {
        return Some("revoked_by");
    }
    // Aprovar, recusar ou responder pelo agente: quem decide é o dono do token.
    if let Some(resto) = path.strip_prefix("/api/v1/execucoes/") {
        if let Some((id, acao)) = resto.split_once('/') {
            if !id.is_empty() && (acao == "decidir" || acao == "responder") {
                return Some("quem");
            }
        }
    }
    if let Some(resto) = path.strip_prefix("/api/v1/sentinel/remediations/") {
        let mut partes = resto.split('/');
        let id = partes.next().unwrap_or("");
        let acao = partes.next().unwrap_or("");
        if !id.is_empty() && partes.next().is_none() && (acao == "approve" || acao == "reject") {
            return Some("approver");
        }
    }
    None
}

pub(crate) fn token_do_pedido(req: &Request) -> Option<String> {
    if let Some(h) = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        return match h.split_once(' ') {
            Some((esquema, t))
                if esquema.eq_ignore_ascii_case("bearer") && !t.trim().is_empty() =>
            {
                Some(t.trim().to_string())
            }
            _ => None,
        };
    }
    if aceita_token_na_query(req.uri().path()) {
        let q = req.uri().query()?;
        for par in q.split('&') {
            if let Some(v) = par.strip_prefix("access_token=") {
                if !v.is_empty() {
                    // JWT é base64url + '.', não precisa de decodificação.
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

pub(crate) fn eh_admin(c: &Claims) -> bool {
    c.roles.iter().any(|r| r.eq_ignore_ascii_case("admin"))
}

/// O socket do pedido é de outro computador. Sem `ConnectInfo` é `false` (não há o que saber).
fn veio_de_fora(req: &Request) -> bool {
    req.extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|ConnectInfo(a)| !a.ip().is_loopback())
}

/// `ZYLOS_SEM_LOGIN_NA_REDE=1`: quem sabe o que faz (rede isolada, proxy com a própria
/// autenticação na frente) deixa o modo local atender outros endereços. Perigoso: quem alcança a
/// porta vira dono da instalação.
fn sem_login_na_rede() -> bool {
    std::env::var("ZYLOS_SEM_LOGIN_NA_REDE").is_ok_and(|v| v == "1")
}

/// O socket do pedido vem do loopback. Sem `ConnectInfo` (servidor montado sem ele) é `false`.
fn veio_do_loopback(req: &Request) -> bool {
    req.extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|ConnectInfo(a)| a.ip().is_loopback())
}

/// Grava a autoria no corpo JSON da decisão. Com `autor`, ele substitui o que veio; sem
/// (modo local), vira `local:<o que veio>` ou `local:operador`.
#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
async fn com_autoria(
    req: Request,
    campo: &'static str,
    autor: Option<String>,
) -> Result<Request, Response> {
    let (mut partes, corpo) = req.into_parts();
    let bytes = axum::body::to_bytes(corpo, MAX_DECISION_BODY)
        .await
        .map_err(|_| negar(StatusCode::PAYLOAD_TOO_LARGE, "corpo grande demais"))?;
    // Corpo vazio (ex.: `POST /aprovacoes/:id/link`) vale como `{}`.
    let lido = if bytes.iter().all(u8::is_ascii_whitespace) {
        Ok(serde_json::Value::Object(Default::default()))
    } else {
        serde_json::from_slice::<serde_json::Value>(&bytes)
    };
    let novo = match lido {
        Ok(serde_json::Value::Object(mut m)) => {
            let autor = autor.unwrap_or_else(|| {
                let dado = m
                    .get(campo)
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|v| !v.is_empty() && !v.starts_with("local:"))
                    .unwrap_or("operador")
                    .chars()
                    .take(64)
                    .collect::<String>();
                format!("local:{dado}")
            });
            m.insert(campo.into(), serde_json::Value::String(autor));
            serde_json::to_vec(&m).unwrap_or_else(|_| bytes.to_vec())
        }
        _ => return Err(negar(StatusCode::BAD_REQUEST, "corpo JSON inválido")),
    };
    partes.headers.remove(axum::http::header::CONTENT_LENGTH);
    Ok(Request::from_parts(partes, Body::from(novo)))
}

/// Middleware aplicado no roteador completo (vê o caminho com `/api/v1`).
pub async fn exigir_auth(State(st): State<ApiAuth>, mut req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if !path.starts_with("/api/v1/") || req.method() == Method::OPTIONS || rota_publica(&path) {
        return next.run(req).await;
    }
    let campo_autoria = rota_admin(req.method(), &path);

    // F87: pela porta da extensão, `so_extensao` já conferiu o token e pôs a identidade de quem
    // aceitou a ligação. A lista de rotas dela não tem nenhuma de decidir.
    if req
        .extensions()
        .get::<crate::extensao::acesso::PelaPortaDaExtensao>()
        .is_some()
    {
        return next.run(req).await;
    }

    // F29: pela porta do celular, `so_celular` já conferiu o token do aparelho. Quem fala é o
    // aparelho, com a identidade de quem o pareou, nos dois modos (com e sem segredo).
    if req
        .extensions()
        .get::<crate::celular::acesso::PelaPortaDoCelular>()
        .is_some()
    {
        let Some(a) = req
            .extensions()
            .get::<crate::relay_api::AparelhoAtivo>()
            .cloned()
        else {
            // Só o pareamento e o `/celular/eu` do pendente chegam aqui sem aparelho ativo.
            return next.run(req).await;
        };
        if let Some(campo) = campo_autoria {
            if !a.identidade.pode_aprovar() {
                return negar(StatusCode::FORBIDDEN, "este aparelho não pode decidir");
            }
            req = match com_autoria(req, campo, Some(a.identidade.dono.clone())).await {
                Ok(r) => r,
                Err(r) => return r,
            };
        }
        req.extensions_mut().insert(a.identidade);
        return next.run(req).await;
    }

    let Some(svc) = st.svc.as_ref() else {
        // F16 (auditoria): sem segredo, quem chega vira o dono da instalação. Isso só vale para
        // quem está nesta máquina: pedido que chega de outro endereço (gateway em 0.0.0.0, porta
        // de container publicada) é recusado, porque o `Host: localhost` qualquer um forja.
        // Sem `ConnectInfo` (roteador montado sem socket, como nos testes) não há o que conferir.
        if veio_de_fora(&req) && !sem_login_na_rede() {
            return negar(
                StatusCode::UNAUTHORIZED,
                "sem ZYLOS_AUTH_SECRET o gateway só atende esta máquina (127.0.0.1); \
                 para acessar de outro lugar configure ZYLOS_AUTH_SECRET e faça login",
            );
        }
        // F16 16.2: sem segredo, quem chega é o dono do modo local.
        req.extensions_mut()
            .insert(crate::identidade::Identidade::local());
        let Some(campo) = campo_autoria else {
            return next.run(req).await; // modo local sem segredo
        };
        if !st.aprovacao_local || !veio_do_loopback(&req) {
            return negar(
                StatusCode::SERVICE_UNAVAILABLE,
                "sem ZYLOS_AUTH_SECRET, só quem está nesta máquina (127.0.0.1) decide; \
                 para decidir de outro lugar configure ZYLOS_AUTH_SECRET e faça login",
            );
        }
        return match com_autoria(req, campo, None).await {
            Ok(req) => next.run(req).await,
            Err(r) => r,
        };
    };

    let Some(token) = token_do_pedido(&req) else {
        return sem_token(&path, req.headers(), "token ausente");
    };
    let mut via_pessoal = None;
    let claims = if token.starts_with(crate::tokens_pessoais::PREFIXO) {
        let ficha = match &st.tokens {
            Some(t) => {
                let (t, tk) = (t.clone(), token.clone());
                tokio::task::spawn_blocking(move || t.validar(&tk))
                    .await
                    .ok()
                    .flatten()
            }
            None => None,
        };
        let Some(ficha) = ficha else {
            tracing::warn!(path = %path, "token pessoal recusado");
            return sem_token(&path, req.headers(), "token inválido");
        };
        // Um token criado no modo local (sem login) não vale depois que o login é ligado: o
        // "dono da máquina" de antes não vira dono de um tenant só por ter guardado o token.
        if ficha.criado_sem_login {
            tracing::warn!(path = %path, token = %ficha.id, "token pessoal do modo local recusado com login ligado");
            return negar(
                StatusCode::UNAUTHORIZED,
                "este token foi criado sem login (modo local) e não vale com login; entre e crie outro",
            );
        }
        // O upgrade de WebSocket é um GET, mas nos sockets que escrevem (entrada remota na tela,
        // edição de documento CRDT) ele não é leitura (F16, auditoria).
        let socket_que_escreve = req
            .headers()
            .get(axum::http::header::UPGRADE)
            .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"))
            && (path.starts_with("/api/v1/ws/computer-view/")
                || path.starts_with("/api/v1/crdt/sync/"));
        let so_le = matches!(*req.method(), Method::GET | Method::HEAD) && !socket_que_escreve;
        // F27.6: os escopos `mcp:*` valem só no servidor MCP, e lá bastam.
        let rota_mcp = path == "/api/v1/mcp";
        if rota_mcp && ficha.pode_mcp() {
            // segue: o servidor MCP confere qual escopo cada chamada pede
        } else if !ficha.pode_ler_api() {
            return negar(
                StatusCode::FORBIDDEN,
                "este token pessoal só serve ao servidor MCP (escopos `mcp:*`)",
            );
        } else if !so_le && !ficha.pode_escrever() {
            return negar(
                StatusCode::FORBIDDEN,
                "este token pessoal só lê (escopo `ler`)",
            );
        }
        via_pessoal = Some(crate::tokens_pessoais::ViaTokenPessoal {
            id: ficha.id.clone(),
            escopos: ficha.escopos.clone(),
        });
        ficha.claims()
    } else {
        match svc.validate_token(&token) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!(error = %e, path = %path, "JWT recusado");
                return sem_token(&path, req.headers(), "token inválido");
            }
        }
    };

    if let Some(campo) = campo_autoria {
        if !eh_admin(&claims) {
            return negar(StatusCode::FORBIDDEN, "aprovação exige papel admin");
        }
        // Sobrescreve a autoria do corpo com o sub do token. Na concessão de controle remoto o dono
        // inclui o tenant (`tenant:sub`): o mesmo `sub` em outro tenant não é o mesmo dono.
        let autor = if campo == "user_id" {
            crate::remote_input::dono_da_concessao(&claims)
        } else {
            claims.sub.clone()
        };
        req = match com_autoria(req, campo, Some(autor)).await {
            Ok(r) => r,
            Err(r) => return r,
        };
    }

    req.extensions_mut()
        .insert(crate::identidade::Identidade::do_token(&claims));
    if let Some(v) = via_pessoal {
        req.extensions_mut().insert(v);
    }
    req.extensions_mut().insert(AuthContext { claims });
    let resp = next.run(req).await;
    vigiar_stream(resp, st, token)
}

/// Um stream SSE aberto (eventos, painel, execução) segue até o cliente fechar. Sem isto, o
/// logout ou o vencimento do token não o derrubavam (F16, auditoria): a cada intervalo o token é
/// conferido de novo e, se não vale mais, o stream acaba.
fn vigiar_stream(resp: Response, st: ApiAuth, token: String) -> Response {
    let sse = resp
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .is_some_and(|v| v.as_bytes().starts_with(b"text/event-stream"));
    if !sse {
        return resp;
    }
    let (parts, body) = resp.into_parts();
    let vigiado = async_stream::stream! {
        use futures_util::StreamExt;
        let mut dados = body.into_data_stream();
        let mut relogio = tokio::time::interval(st.revalidar);
        relogio.tick().await;
        loop {
            tokio::select! {
                d = dados.next() => match d {
                    Some(d) => yield d,
                    None => break,
                },
                _ = relogio.tick() => {
                    if !ainda_vale(&st, &token).await {
                        tracing::info!("stream encerrado: o token não vale mais");
                        break;
                    }
                }
            }
        }
    };
    Response::from_parts(parts, Body::from_stream(vigiado))
}

/// O token (JWT ou pessoal) ainda vale: não venceu, não foi revogado nem saiu do banco.
async fn ainda_vale(st: &ApiAuth, token: &str) -> bool {
    if token.starts_with(crate::tokens_pessoais::PREFIXO) {
        let Some(t) = st.tokens.clone() else {
            return false;
        };
        let tk = token.to_string();
        return tokio::task::spawn_blocking(move || t.validar(&tk))
            .await
            .ok()
            .flatten()
            .is_some();
    }
    st.svc
        .as_ref()
        .is_some_and(|s| s.validate_token(token).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::post, Router};
    use tower::ServiceExt;
    use zylos_auth::tokens::CreateTokenRequest;
    use zylos_auth::TokenConfig;

    const SECRET: &str = "api-auth-test-secret-0123456789abcdef";

    /// Roteador com o `exigir_auth` e, por fora, o que `so_celular` põe num pedido de
    /// aparelho ativo. O handler devolve a identidade vista e a autoria gravada no corpo.
    fn app_do_celular(
        svc: Option<TokenService>,
        aparelho: crate::relay_api::AparelhoAtivo,
    ) -> axum::Router {
        async fn eco(
            quem: crate::identidade::Identidade,
            axum::Json(c): axum::Json<serde_json::Value>,
        ) -> axum::Json<serde_json::Value> {
            axum::Json(serde_json::json!({"tenant": quem.tenant, "dono": quem.dono, "corpo": c}))
        }
        axum::Router::new()
            .route("/api/v1/aprovacoes/:id/decidir", post(eco))
            .route("/api/v1/bots/:n/executar", post(eco))
            .layer(axum::middleware::from_fn_with_state(
                ApiAuth::new(svc),
                exigir_auth,
            ))
            .layer(axum::middleware::from_fn(
                move |mut req: Request, next: axum::middleware::Next| {
                    let a = aparelho.clone();
                    async move {
                        req.extensions_mut()
                            .insert(crate::celular::acesso::PelaPortaDoCelular);
                        req.extensions_mut().insert(a);
                        next.run(req).await
                    }
                },
            ))
    }

    fn aparelho(
        tenant: &str,
        dono: &str,
        papeis: &[crate::identidade::Papel],
    ) -> crate::relay_api::AparelhoAtivo {
        crate::relay_api::AparelhoAtivo {
            id: "dev-1".into(),
            nome: "Pixel".into(),
            identidade: crate::identidade::Identidade {
                tenant: tenant.into(),
                dono: dono.into(),
                papeis: papeis.to_vec(),
            },
            travado: false,
            controle_permitido: false,
        }
    }

    async fn decidir_pelo_celular(
        app: &axum::Router,
        uri: &str,
    ) -> (StatusCode, serde_json::Value) {
        let req = axum::http::Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            // O corpo tenta se passar por outra pessoa; o gateway sobrescreve.
            .body(Body::from(
                r#"{"decisao":"aprovar","decidido_por":"outra-pessoa"}"#,
            ))
            .unwrap();
        let r = app.clone().oneshot(req).await.unwrap();
        let st = r.status();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (st, serde_json::from_slice(&b).unwrap_or_default())
    }

    #[tokio::test]
    async fn aparelho_decide_com_a_identidade_de_quem_pareou_nos_3_modos() {
        use crate::identidade::Papel;
        let uri = "/api/v1/aprovacoes/a1/decidir";
        // Modo local (sem segredo) e com ZYLOS_AUTH_SECRET: o aparelho do dono local.
        for svc in [None, Some(svc())] {
            let com_segredo = svc.is_some();
            let app = app_do_celular(svc, aparelho("local", "local:dono", &[Papel::DonoTenant]));
            let (st, v) = decidir_pelo_celular(&app, uri).await;
            assert_eq!(st, StatusCode::OK, "segredo={com_segredo}: {v}");
            assert_eq!(v["dono"], "local:dono");
            assert_eq!(
                v["corpo"]["decidido_por"], "local:dono",
                "a autoria não vem do corpo"
            );
        }
        // Multi-tenant: o aparelho de uma aprovadora de outro tenant fica no tenant dela.
        let app = app_do_celular(
            Some(svc()),
            aparelho("acme", "acme:ana", &[Papel::Aprovador]),
        );
        let (st, v) = decidir_pelo_celular(&app, uri).await;
        assert_eq!(st, StatusCode::OK, "{v}");
        assert_eq!(
            (v["tenant"].as_str(), v["corpo"]["decidido_por"].as_str()),
            (Some("acme"), Some("acme:ana"))
        );
    }

    #[tokio::test]
    async fn aparelho_de_leitor_nao_decide() {
        use crate::identidade::Papel;
        for svc in [None, Some(svc())] {
            let app = app_do_celular(svc, aparelho("acme", "acme:leo", &[Papel::Leitor]));
            let (st, _) = decidir_pelo_celular(&app, "/api/v1/aprovacoes/a1/decidir").await;
            assert_eq!(st, StatusCode::FORBIDDEN);
            // Rota que não é de decisão passa com a identidade do aparelho (o handler decide).
            let (st, v) = decidir_pelo_celular(&app, "/api/v1/bots/calc/executar").await;
            assert_eq!((st, v["dono"].as_str()), (StatusCode::OK, Some("acme:leo")));
        }
    }

    fn svc() -> TokenService {
        TokenService::new(TokenConfig {
            secret: SECRET.into(),
            ..TokenConfig::default()
        })
        .unwrap()
    }

    fn token(s: &TokenService, roles: &[&str]) -> String {
        s.create_token(&CreateTokenRequest {
            user_id: "alice".into(),
            tenant_id: "t1".into(),
            roles: roles.iter().map(|r| r.to_string()).collect(),
            name: None,
        })
        .unwrap()
        .access_token
    }

    fn app(st: ApiAuth) -> Router {
        async fn eco(body: String) -> String {
            body
        }
        Router::new()
            .route("/api/v1/health", axum::routing::get(|| async { "ok" }))
            .route("/api/v1/agents", axum::routing::get(|| async { "agents" }))
            .route("/api/v1/ws", axum::routing::get(|| async { "ws" }))
            .route("/api/v1/approval/resolve", post(eco))
            .route("/api/v1/sentinel/remediations/:id/approve", post(eco))
            .layer(axum::middleware::from_fn_with_state(st, exigir_auth))
    }

    #[tokio::test]
    async fn stream_sse_acaba_quando_o_token_e_revogado() {
        use axum::response::sse::{Event, Sse};
        use futures_util::StreamExt;
        let s = svc();
        let auth =
            ApiAuth::new(Some(s.clone())).com_revalidacao(std::time::Duration::from_millis(50));
        let app = Router::new()
            .route(
                "/api/v1/events",
                axum::routing::get(|| async {
                    let sem_fim = futures_util::stream::repeat_with(|| {
                        Ok::<_, std::convert::Infallible>(Event::default().data("x"))
                    })
                    .then(|e| async move {
                        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                        e
                    });
                    Sse::new(sem_fim)
                }),
            )
            .layer(axum::middleware::from_fn_with_state(auth, exigir_auth));
        let tok = token(&s, &["admin"]);
        let r = app
            .oneshot(get("/api/v1/events", Some(&tok)))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let mut corpo = r.into_body().into_data_stream();
        // Chegam eventos enquanto o token vale.
        assert!(corpo.next().await.is_some());
        // Logout: o stream acaba sozinho logo depois.
        s.revoke_token(&tok).unwrap();
        let fim = tokio::time::timeout(std::time::Duration::from_secs(3), async {
            while let Some(d) = corpo.next().await {
                d.unwrap();
            }
        })
        .await;
        assert!(fim.is_ok(), "o stream seguiu aberto depois do logout");
    }

    async fn call(app: Router, req: Request<Body>) -> (StatusCode, String) {
        let r = app.oneshot(req).await.unwrap();
        let s = r.status();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (s, String::from_utf8_lossy(&b).into_owned())
    }

    fn get(uri: &str, tok: Option<&str>) -> Request<Body> {
        let mut b = Request::get(uri);
        if let Some(t) = tok {
            b = b.header("authorization", format!("Bearer {t}"));
        }
        b.body(Body::empty()).unwrap()
    }

    fn post_json(uri: &str, tok: Option<&str>, body: &str) -> Request<Body> {
        let mut b = Request::post(uri).header("content-type", "application/json");
        if let Some(t) = tok {
            b = b.header("authorization", format!("Bearer {t}"));
        }
        b.body(Body::from(body.to_string())).unwrap()
    }

    #[tokio::test]
    async fn sem_token_recusa_e_health_passa() {
        let a = app(ApiAuth::new(Some(svc())));
        assert_eq!(
            call(a.clone(), get("/api/v1/agents", None)).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            call(a.clone(), get("/api/v1/agents", Some("lixo"))).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(call(a, get("/api/v1/health", None)).await.0, StatusCode::OK);
    }

    #[tokio::test]
    async fn token_valido_passa() {
        let s = svc();
        let t = token(&s, &["viewer"]);
        let a = app(ApiAuth::new(Some(s)));
        assert_eq!(
            call(a, get("/api/v1/agents", Some(&t))).await.0,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn token_revogado_recusa() {
        let s = svc();
        let t = token(&s, &["admin"]);
        s.revoke_token(&t).unwrap();
        let a = app(ApiAuth::new(Some(s)));
        assert_eq!(
            call(a, get("/api/v1/agents", Some(&t))).await.0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn query_token_so_em_ws() {
        let s = svc();
        let t = token(&s, &["viewer"]);
        let a = app(ApiAuth::new(Some(s)));
        let ws = format!("/api/v1/ws?access_token={t}");
        assert_eq!(call(a.clone(), get(&ws, None)).await.0, StatusCode::OK);
        let ag = format!("/api/v1/agents?access_token={t}");
        assert_eq!(call(a, get(&ag, None)).await.0, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn aprovacao_exige_admin_e_sobrescreve_autoria() {
        let s = svc();
        let viewer = token(&s, &["viewer"]);
        let admin = token(&s, &["admin"]);
        let a = app(ApiAuth::new(Some(s)));
        let body = r#"{"approval_id":"x","decision":"approved","resolved_by":"mallory"}"#;
        assert_eq!(
            call(
                a.clone(),
                post_json("/api/v1/approval/resolve", Some(&viewer), body)
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
        let (st, eco) = call(
            a.clone(),
            post_json("/api/v1/approval/resolve", Some(&admin), body),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&eco).unwrap();
        assert_eq!(v["resolved_by"], "alice");
        let (st, eco) = call(
            a,
            post_json(
                "/api/v1/sentinel/remediations/r1/approve",
                Some(&admin),
                r#"{"approver":"mallory"}"#,
            ),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(eco.contains("\"approver\":\"alice\""));
    }

    fn de(req: Request<Body>, ip: &str) -> Request<Body> {
        let mut req = req;
        let ip: std::net::IpAddr = ip.parse().unwrap();
        let addr = SocketAddr::new(ip, 50000);
        req.extensions_mut().insert(ConnectInfo(addr));
        req
    }

    #[tokio::test]
    async fn sem_segredo_rotas_comuns_abertas_e_aprovacao_so_do_loopback() {
        let a = app(ApiAuth::new(None).com_aprovacao_local(true));
        assert_eq!(
            call(a.clone(), get("/api/v1/agents", None)).await.0,
            StatusCode::OK
        );
        // Sem endereço do socket: não dá para saber de onde veio.
        assert_eq!(
            call(a.clone(), post_json("/api/v1/approval/resolve", None, "{}"))
                .await
                .0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        // De fora (gateway exposto sem segredo): fechado, inclusive as rotas comuns (F16,
        // auditoria: o `Host: localhost` qualquer um forja; o socket, não).
        let r = de(
            post_json("/api/v1/approval/resolve", None, "{}"),
            "192.168.0.7",
        );
        assert_eq!(call(a.clone(), r).await.0, StatusCode::UNAUTHORIZED);
        let r = de(get("/api/v1/agents", None), "203.0.113.5");
        assert_eq!(call(a.clone(), r).await.0, StatusCode::UNAUTHORIZED);
        let r = de(get("/api/v1/agents", None), "127.0.0.1");
        assert_eq!(call(a.clone(), r).await.0, StatusCode::OK);
        // Desta máquina: passa, e a autoria fica marcada como local.
        let r = de(
            post_json(
                "/api/v1/approval/resolve",
                None,
                r#"{"resolved_by":"victor","id":"a1"}"#,
            ),
            "127.0.0.1",
        );
        let (s, corpo) = call(a.clone(), r).await;
        assert_eq!(s, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&corpo).unwrap();
        assert_eq!(v["resolved_by"], "local:victor");
        assert_eq!(v["id"], "a1");
        // Sem nome e pelo IPv6: operador.
        let r = de(post_json("/api/v1/approval/resolve", None, "{}"), "::1");
        let (s, corpo) = call(a.clone(), r).await;
        assert_eq!(s, StatusCode::OK);
        assert!(corpo.contains("local:operador"), "{corpo}");
        // Corpo que não é objeto JSON.
        let r = de(
            post_json("/api/v1/approval/resolve", None, "[1]"),
            "127.0.0.1",
        );
        assert_eq!(call(a, r).await.0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn aprovacao_local_desligada_fecha_ate_o_loopback() {
        let a = app(ApiAuth::new(None).com_aprovacao_local(false));
        let r = de(
            post_json("/api/v1/approval/resolve", None, "{}"),
            "127.0.0.1",
        );
        assert_eq!(call(a, r).await.0, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[test]
    fn classifica_rotas_admin() {
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/approval/resolve"),
            Some("resolved_by")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/sentinel/remediations/a/reject"),
            Some("approver")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/aprovacoes/a1/decidir"),
            Some("decidido_por")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/aprovacoes/a/b/decidir"),
            None
        );
        assert_eq!(rota_admin(&Method::GET, "/api/v1/aprovacoes/a1"), None);
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/aprovacoes/a1/link"),
            Some("decidido_por")
        );
        // O link em si é público: a assinatura é a autorização.
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/aprovacoes/link/tk"),
            None
        );
        assert!(rota_publica("/api/v1/aprovacoes/link/abc.def"));
        assert!(!rota_publica("/api/v1/aprovacoes/link/"));
        assert!(!rota_publica("/api/v1/aprovacoes/link/a/b"));
        assert!(rota_publica("/api/v1/gatilhos/github"));
        assert!(!rota_publica("/api/v1/gatilhos/github/segredo"));
        assert!(rota_publica("/api/v1/gatilhos/webhook/alerta/segredo"));
        assert!(!rota_publica("/api/v1/gatilhos/webhook/alerta"));
        assert!(!rota_publica("/api/v1/gatilhos"));
        assert!(!rota_publica("/api/v1/aprovacoes/a1/link"));
        assert!(rota_publica("/api/v1/eventos/abc.def"));
        assert!(!rota_publica("/api/v1/eventos/a/b"));
        assert!(!rota_publica("/api/v1/eventos/"));
        assert!(!rota_publica("/api/v1/eventos/painel"));
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/aprovacoes/regras/r1/revogar"),
            Some("revogada_por")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/aprovacoes/grupos/abc/decidir"),
            Some("decidido_por")
        );
        assert_eq!(rota_admin(&Method::GET, "/api/v1/aprovacoes/grupos"), None);
        // A rota que o cockpit usa para decidir também exige admin (sem isso, em modo local
        // ficaria aberta e, com segredo, aceitaria qualquer papel).
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/approvals/resolve"),
            Some("resolved_by")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/approvals/rules/revoke"),
            Some("revoked_by")
        );
        assert_eq!(rota_admin(&Method::GET, "/api/v1/approval/resolve"), None);
        // O stream do computador do agente (WebSocket) também autentica por ?access_token=.
        assert!(aceita_token_na_query("/api/v1/ws/computer-view/abc"));
        assert!(!aceita_token_na_query("/api/v1/computer-view/sessions"));
        assert!(aceita_token_na_query("/api/v1/execucoes/abc/eventos"));
        assert!(!aceita_token_na_query("/api/v1/execucoes/abc"));
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/execucoes/abc/decidir"),
            Some("quem")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/execucoes/abc/responder"),
            Some("quem")
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/execucoes/abc/cancelar"),
            None
        );
        // O screenshot NÃO aceita token na URL (iria para log e histórico): o cockpit baixa com Authorization.
        assert!(!aceita_token_na_query(
            "/api/v1/computer-view/sessions/abc/screenshot"
        ));
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/sentinel/remediations/a/b/approve"),
            None
        );
    }
    #[test]
    fn assumir_e_liberar_controle_sao_de_admin_e_o_dono_vem_do_token() {
        let c = "/api/v1/computer-view/sessions/abc/control";
        assert_eq!(rota_admin(&Method::POST, c), Some("user_id"));
        assert_eq!(rota_admin(&Method::DELETE, c), Some("user_id"));
        // Só o caminho exato: leitura da sessão, frames, screenshot e outras sessões não pedem admin.
        assert_eq!(rota_admin(&Method::GET, c), None);
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/computer-view/sessions/abc"),
            None
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/computer-view/sessions/abc/frame"),
            None
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/computer-view/sessions//control"),
            None
        );
        assert_eq!(
            rota_admin(&Method::POST, "/api/v1/computer-view/sessions/a/b/control"),
            None
        );
    }
}
