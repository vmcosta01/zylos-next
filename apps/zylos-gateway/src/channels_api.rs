//! Channels API — endpoints HTTP para sistema de canais/mensagens multi-usuário.
//!
//! Backend persistente via SQLite (zylos-channels crate) com sqlx.
//! Substitui o antigo backend em memória (DashMap).
//!
//! ## Endpoints
//! - `GET /channels` — lista todos os canais
//! - `GET /channels/:id` — detalhes de um canal
//! - `POST /channels` — cria novo canal
//! - `GET /channels/:id/messages` — lista mensagens de um canal
//! - `POST /channels/:id/messages` — envia mensagem para um canal
//! - `POST /channels/:id/join` — adiciona membro ao canal
//! - `POST /channels/:id/leave` — remove membro do canal
//!
//! ## Related Documents
//! - Crate: `crates/zylos-channels/`
//! - Componente: `apps/zylos-cockpit/src/components/channel_panel.rs`
//! - Playbook: `playbooks/pb-channels-migration.md`

use crate::identidade::Identidade;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use zylos_channels::models::ChannelResponse;
use zylos_channels::store::ChannelsError;
use zylos_channels::ChannelsStore;

/// Handle Send+Sync-safe para o store de canais.
#[derive(Clone)]
pub struct ChannelsHandle {
    pub store: Arc<ChannelsStore>,
}

unsafe impl Send for ChannelsHandle {}
unsafe impl Sync for ChannelsHandle {}

impl ChannelsHandle {
    /// Cria handle a partir de um store existente.
    pub fn from_store(store: ChannelsStore) -> Self {
        Self {
            store: Arc::new(store),
        }
    }

    /// Cria handle com store em memória (para testes).
    pub async fn new_in_memory() -> Self {
        let store = ChannelsStore::in_memory()
            .await
            .expect("failed to create in-memory store");
        store.run_migrations().await.expect("migrations failed");
        store.seed_defaults().await.expect("seed failed");
        Self {
            store: Arc::new(store),
        }
    }
}

/// Prefixo do nome dos canais de um tenant (vazio no local). Em hexadecimal para que dois
/// tenants nunca colidam, nem com a troca de maiúsculas que o id do canal faz.
fn prefixo(quem: &Identidade) -> String {
    if quem.tenant == zylos_agente::TENANT_LOCAL {
        String::new()
    } else {
        let hex: String = quem.tenant.bytes().map(|b| format!("{b:02x}")).collect();
        format!("t:{hex}:")
    }
}

/// O nome que o tenant vê, se o canal é dele.
fn nome_visivel<'a>(quem: &Identidade, nome: &'a str) -> Option<&'a str> {
    let p = prefixo(quem);
    if p.is_empty() {
        (!nome.starts_with("t:")).then_some(nome)
    } else {
        nome.strip_prefix(p.as_str())
    }
}

/// O canal como o tenant o vê (sem o prefixo no nome), se for dele.
fn canal_visivel(quem: &Identidade, c: ChannelResponse) -> Option<ChannelResponse> {
    let nome = nome_visivel(quem, &c.name)?.to_string();
    Some(ChannelResponse { name: nome, ..c })
}

fn erro(status: StatusCode, e: &str) -> axum::response::Response {
    (status, Json(serde_json::json!({ "error": e }))).into_response()
}

fn interno(e: impl std::fmt::Display) -> axum::response::Response {
    erro(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string())
}

/// O canal, se existir e for do tenant de quem pede (senão 404, como se não existisse).
#[allow(clippy::result_large_err)]
async fn do_tenant(
    h: &ChannelsHandle,
    quem: &Identidade,
    id: &str,
) -> Result<ChannelResponse, axum::response::Response> {
    match h.store.get_channel(id).await {
        Ok(c) => {
            canal_visivel(quem, c).ok_or_else(|| erro(StatusCode::NOT_FOUND, "channel_not_found"))
        }
        Err(ChannelsError::NotFound(_)) => Err(erro(StatusCode::NOT_FOUND, "channel_not_found")),
        Err(e) => Err(interno(e)),
    }
}

/// Fora do tenant local, quem fala e quem entra é sempre o dono do token.
fn autor(quem: &Identidade, do_corpo: &str) -> String {
    if quem.tenant == zylos_agente::TENANT_LOCAL {
        do_corpo.to_string()
    } else {
        quem.dono.clone()
    }
}

/// `GET /channels` — os canais do tenant.
async fn list_channels(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
) -> impl IntoResponse {
    match handle.store.list_channels().await {
        Ok(channels) => {
            let channels: Vec<ChannelResponse> = channels
                .into_iter()
                .filter_map(|c| canal_visivel(&quem, c))
                .collect();
            Json(serde_json::json!({
                "channels": channels,
                "total": channels.len(),
            }))
            .into_response()
        }
        Err(e) => interno(e),
    }
}

/// `GET /channels/:id` — detalhes de um canal.
async fn get_channel(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match do_tenant(&handle, &quem, &id).await {
        Ok(channel) => Json(serde_json::json!({ "channel": channel })).into_response(),
        Err(r) => r,
    }
}

/// Body para criar canal.
#[derive(Deserialize)]
struct CreateChannelRequest {
    name: String,
    description: Option<String>,
    is_private: Option<bool>,
}

/// `POST /channels` — cria novo canal no tenant.
async fn create_channel(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
    Json(req): Json<CreateChannelRequest>,
) -> impl IntoResponse {
    if !quem.pode_executar() {
        return erro(StatusCode::FORBIDDEN, "sem_permissao");
    }
    // `T:` também: o id do canal é o nome em minúsculas (F16, auditoria).
    if req.name.to_lowercase().starts_with("t:") {
        return erro(StatusCode::UNPROCESSABLE_ENTITY, "nome_invalido");
    }
    let nome = format!("{}{}", prefixo(&quem), req.name);
    match handle
        .store
        .create_channel(
            &nome,
            req.description.as_deref().unwrap_or(""),
            req.is_private.unwrap_or(false),
        )
        .await
    {
        Ok(channel) => (
            StatusCode::CREATED,
            Json(serde_json::json!({ "channel": canal_visivel(&quem, channel) })),
        )
            .into_response(),
        Err(ChannelsError::AlreadyExists(_)) => {
            erro(StatusCode::CONFLICT, "channel_already_exists")
        }
        Err(e) => interno(e),
    }
}

/// `GET /channels/:id/messages` — lista mensagens de um canal.
async fn list_messages(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Err(r) = do_tenant(&handle, &quem, &id).await {
        return r;
    }
    match handle.store.list_messages(&id).await {
        Ok(messages) => Json(serde_json::json!({
            "messages": messages,
            "total": messages.len(),
        }))
        .into_response(),
        Err(ChannelsError::NotFound(_)) => erro(StatusCode::NOT_FOUND, "channel_not_found"),
        Err(e) => interno(e),
    }
}

/// Body para enviar mensagem.
#[derive(Deserialize)]
struct SendMessageRequest {
    author: String,
    content: String,
}

/// `POST /channels/:id/messages` — envia mensagem para um canal (leitor não escreve).
async fn send_message(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(req): Json<SendMessageRequest>,
) -> impl IntoResponse {
    if let Err(r) = do_tenant(&handle, &quem, &id).await {
        return r;
    }
    if !quem.pode_aprovar() {
        return erro(StatusCode::FORBIDDEN, "sem_permissao");
    }
    match handle
        .store
        .send_message(&id, &autor(&quem, &req.author), &req.content)
        .await
    {
        Ok(msg) => (
            StatusCode::CREATED,
            Json(serde_json::json!({ "message": msg })),
        )
            .into_response(),
        Err(ChannelsError::NotFound(_)) => erro(StatusCode::NOT_FOUND, "channel_not_found"),
        Err(e) => interno(e),
    }
}

/// Body para join/leave.
#[derive(Deserialize)]
struct MemberRequest {
    user_id: String,
}

/// `POST /channels/:id/join` — adiciona membro ao canal.
async fn join_channel(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(req): Json<MemberRequest>,
) -> impl IntoResponse {
    if let Err(r) = do_tenant(&handle, &quem, &id).await {
        return r;
    }
    match handle
        .store
        .join_channel(&id, &autor(&quem, &req.user_id))
        .await
    {
        Ok(member) => (
            StatusCode::OK,
            Json(serde_json::json!({ "member": member })),
        )
            .into_response(),
        Err(ChannelsError::NotFound(_)) => erro(StatusCode::NOT_FOUND, "channel_not_found"),
        Err(ChannelsError::MemberAlreadyExists) => erro(StatusCode::CONFLICT, "already_member"),
        Err(e) => interno(e),
    }
}

/// `POST /channels/:id/leave` — remove membro do canal.
async fn leave_channel(
    State(handle): State<ChannelsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(req): Json<MemberRequest>,
) -> impl IntoResponse {
    if let Err(r) = do_tenant(&handle, &quem, &id).await {
        return r;
    }
    match handle
        .store
        .leave_channel(&id, &autor(&quem, &req.user_id))
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "left" })),
        )
            .into_response(),
        Err(ChannelsError::NotFound(_)) => erro(StatusCode::NOT_FOUND, "member_not_found"),
        Err(e) => interno(e),
    }
}

/// Cria o router de channels com seu próprio handle.
pub fn create_channels_router(handle: ChannelsHandle) -> Router {
    Router::new()
        .route("/channels", get(list_channels).post(create_channel))
        .route("/channels/:id", get(get_channel))
        .route(
            "/channels/:id/messages",
            get(list_messages).post(send_message),
        )
        .route("/channels/:id/join", post(join_channel))
        .route("/channels/:id/leave", post(leave_channel))
        .with_state(handle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn test_app() -> Router {
        let handle = ChannelsHandle::new_in_memory().await;
        create_channels_router(handle)
            .layer(axum::middleware::from_fn(crate::identidade::modo_local))
    }

    fn como(app: Router, tenant: &str, sub: &str, papel: crate::identidade::Papel) -> Router {
        let i = Identidade {
            tenant: tenant.into(),
            dono: format!("{tenant}:{sub}"),
            papeis: vec![papel],
        };
        app.layer(axum::middleware::from_fn(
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
    async fn cada_tenant_tem_os_seus_canais() {
        use crate::identidade::Papel;
        let local = test_app().await;
        let acme = como(local.clone(), "acme", "ana", Papel::Operador);
        let leitor = como(local.clone(), "acme", "leo", Papel::Leitor);
        let fora = como(local.clone(), "Acme", "ze", Papel::Admin);

        let (_, v) = call(&acme, "GET", "/channels", None).await;
        assert_eq!(v["total"], 0, "os canais padrão são do tenant local: {v}");
        let (st, v) = call(&acme, "POST", "/channels", Some(r#"{"name":"geral"}"#)).await;
        assert_eq!(
            st,
            StatusCode::CREATED,
            "o mesmo nome do canal local não colide"
        );
        assert_eq!(v["channel"]["name"], "geral");
        let id = v["channel"]["id"].as_str().unwrap().to_string();
        // Outro tenant (até com o nome só mudando maiúsculas) não colide nem vê.
        let (st, _) = call(&fora, "POST", "/channels", Some(r#"{"name":"geral"}"#)).await;
        assert_eq!(st, StatusCode::CREATED);
        let (st, _) = call(&leitor, "POST", "/channels", Some(r#"{"name":"x"}"#)).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        let (st, _) = call(&acme, "POST", "/channels", Some(r#"{"name":"t:x"}"#)).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

        let (_, v) = call(&local, "GET", "/channels", None).await;
        assert!(v["channels"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["name"].as_str().unwrap().starts_with("t:")));
        for uri in [
            format!("/channels/{id}"),
            format!("/channels/{id}/messages"),
        ] {
            let (st, _) = call(&fora, "GET", &uri, None).await;
            assert_eq!(st, StatusCode::NOT_FOUND, "{uri}");
            let (st, _) = call(&local, "GET", &uri, None).await;
            assert_eq!(st, StatusCode::NOT_FOUND, "{uri}");
        }
        let msgs = format!("/channels/{id}/messages");
        let (st, _) = call(
            &fora,
            "POST",
            &msgs,
            Some(r#"{"author":"x","content":"oi"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _) = call(
            &leitor,
            "POST",
            &msgs,
            Some(r#"{"author":"x","content":"oi"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        // O autor é o dono do token, não o do corpo.
        let (st, v) = call(
            &acme,
            "POST",
            &msgs,
            Some(r#"{"author":"local:dono","content":"oi"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(v["message"]["author"], "acme:ana");
        let (_, v) = call(&leitor, "GET", &msgs, None).await;
        assert_eq!(v["total"], 1);
        let (st, v) = call(
            &leitor,
            "POST",
            &format!("/channels/{id}/join"),
            Some(r#"{"user_id":"outro"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["member"]["user_id"], "acme:leo");
    }

    #[tokio::test]
    async fn test_list_channels_seeded() {
        let app = test_app().await;
        let req = Request::builder()
            .uri("/channels")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_channel_not_found() {
        let app = test_app().await;
        let req = Request::builder()
            .uri("/channels/nonexistent")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_list_messages_nonexistent_channel() {
        let app = test_app().await;
        // Listing messages for a channel that doesn't exist should return 404
        let req = Request::builder()
            .uri("/channels/nonexistent-channel/messages")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    async fn call(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
    ) -> (StatusCode, serde_json::Value) {
        let mut b = Request::builder().method(method).uri(uri);
        if body.is_some() {
            b = b.header("content-type", "application/json");
        }
        let req = b
            .body(
                body.map(|s| Body::from(s.to_string()))
                    .unwrap_or_else(Body::empty),
            )
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    /// Fluxo completo usado pelo cockpit: criar canal → enviar → listar → join/leave.
    /// Garante que as rotas com parâmetro (`:id`, sintaxe do axum 0.7) casam.
    #[tokio::test]
    async fn test_create_send_list_join_leave() {
        let app = test_app().await;
        let (st, v) = call(&app, "POST", "/channels", Some(r#"{"name":"rota-teste"}"#)).await;
        assert_eq!(st, StatusCode::CREATED);
        let id = v["channel"]["id"].as_str().unwrap().to_string();

        let (st, _) = call(&app, "POST", "/channels", Some(r#"{"name":"rota-teste"}"#)).await;
        assert_eq!(st, StatusCode::CONFLICT);

        let (st, v) = call(&app, "GET", &format!("/channels/{id}"), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["channel"]["name"], "rota-teste");

        let uri = format!("/channels/{id}/messages");
        let (st, v) = call(
            &app,
            "POST",
            &uri,
            Some(r#"{"author":"ana","content":"oi"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(v["message"]["content"], "oi");

        let (st, v) = call(&app, "GET", &uri, None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["total"], 1);
        assert_eq!(v["messages"][0]["author"], "ana");

        let join = format!("/channels/{id}/join");
        let (st, _) = call(&app, "POST", &join, Some(r#"{"user_id":"ana"}"#)).await;
        assert_eq!(st, StatusCode::OK);
        let (st, _) = call(&app, "POST", &join, Some(r#"{"user_id":"ana"}"#)).await;
        assert_eq!(st, StatusCode::CONFLICT);
        let leave = format!("/channels/{id}/leave");
        let (st, _) = call(&app, "POST", &leave, Some(r#"{"user_id":"ana"}"#)).await;
        assert_eq!(st, StatusCode::OK);
    }
}
