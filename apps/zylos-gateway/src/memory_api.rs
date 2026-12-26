//! Memory API — expõe o MemoryStore via HTTP para o cockpit.
//!
//! Rotas (montadas sob `/api/v1`):
//! - `GET /memory/stats` — resumo agregado (total_entries, pending_ops, namespaces)
//! - `GET /memory/entries?space=<id>` — notas do Space (Geral ou sem `space` = todas)
//! - `POST /memory/entries` — cria uma nota `{space?, content, title?}`
//! - `DELETE /memory/entries/:key?space=<id>` — remove uma nota
//!
//! Escopo por Space: a nota vive no namespace `space:<id>`; o Space "geral" enxerga tudo.
//!
//! Escopo por tenant (F16): no tenant local os namespaces ficam como sempre foram; nos outros
//! ganham o prefixo `t:<pasta do tenant>/`. O "geral" de um tenant enxerga só os namespaces
//! dele, e o do tenant local deixa de fora os `t:`. Criar e apagar pedem papel que executa.
//!
//! O MemoryStore usa rusqlite::Connection (não Send+Sync), então usamos
//! wrapper (Send+Sync pelos próprios tipos, sem `unsafe`; F58.12) + spawn_blocking.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use zylos_memory_sync::{MemoryEntry, MemoryQuery, MemoryStore};

use crate::identidade::{pasta_do_tenant, Identidade};

/// Handle do MemoryStore; já é Send+Sync pelos tipos (o store guarda a Connection atrás de lock).
pub struct MemoryHandleInner {
    pub store: MemoryStore,
}

pub type MemoryHandle = Arc<MemoryHandleInner>;

#[derive(Debug, Serialize)]
pub struct MemoryStats {
    pub total_entries: u64,
    pub pending_sync_ops: u64,
    pub namespaces: usize,
}

/// Cria o router de memory com seu próprio handle.
pub fn create_memory_router(handle: MemoryHandle) -> Router {
    Router::new()
        .route("/memory/stats", get(memory_stats))
        .route("/memory/entries", get(list_entries).post(create_entry))
        .route("/memory/entries/:key", delete(delete_entry))
        .with_state(handle)
}

/// Space que enxerga todas as notas (espelha `spaces_api::GENERAL_ID`).
const GERAL: &str = "geral";
/// Prefixo do namespace das notas por Space.
const NS_PREFIX: &str = "space:";
const MAX_CONTENT: usize = 8_000;
const MAX_TITLE: usize = 120;

/// Prefixo dos namespaces de todos os tenants que não são o local.
const NS_TENANTS: &str = "t:";

/// Prefixo dos namespaces do tenant (vazio no tenant local).
fn prefixo_do_tenant(tenant: &str) -> String {
    if tenant == zylos_agente::TENANT_LOCAL {
        String::new()
    } else {
        format!("{NS_TENANTS}{}/", pasta_do_tenant(tenant))
    }
}

fn namespace_do_space(tenant: &str, space: &str) -> String {
    format!("{}{NS_PREFIX}{space}", prefixo_do_tenant(tenant))
}

/// Os namespaces que o tenant enxerga: os com o prefixo dele, ou (no local) os sem `t:`.
fn do_tenant(tenant: &str, ns: &str) -> bool {
    let p = prefixo_do_tenant(tenant);
    if p.is_empty() {
        !ns.starts_with(NS_TENANTS)
    } else {
        ns.starts_with(&p)
    }
}

/// Space de um namespace (`[t:x/]space:y` → `y`; qualquer outro namespace aparece no Geral).
fn space_do_namespace(ns: &str) -> &str {
    let ns = if ns.starts_with(NS_TENANTS) {
        ns.split_once('/').map(|(_, r)| r).unwrap_or(ns)
    } else {
        ns
    };
    ns.strip_prefix(NS_PREFIX).unwrap_or(GERAL)
}

fn space_valido(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn erro(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

/// Nota como devolvida pela API.
#[derive(Debug, Serialize)]
pub struct EntryView {
    pub key: String,
    pub space_id: String,
    pub title: String,
    pub content: String,
    pub updated_at: String,
}

fn to_view(e: MemoryEntry) -> EntryView {
    EntryView {
        space_id: space_do_namespace(&e.namespace).to_string(),
        title: e.tags.first().cloned().unwrap_or_default(),
        key: e.key,
        content: e.content,
        updated_at: e.updated_at.to_rfc3339(),
    }
}

/// Todas as notas dos Espaços do tenant, sem o limite da listagem.
pub(crate) async fn notas_dos_espacos(
    h: &MemoryHandle,
    tenant: &str,
) -> Result<Vec<EntryView>, zylos_memory_sync::MemorySyncError> {
    let query = MemoryQuery {
        namespace_prefix: Some(namespace_do_space(tenant, "")),
        ..Default::default()
    };
    Ok(h.store
        .query(&query)
        .await?
        .into_iter()
        .map(to_view)
        .collect())
}

#[derive(Debug, Deserialize)]
pub struct SpaceQuery {
    #[serde(default)]
    pub space: Option<String>,
}

async fn list_entries(
    State(h): State<MemoryHandle>,
    quem: Identidade,
    Query(q): Query<SpaceQuery>,
) -> Response {
    let space = q.space.unwrap_or_default();
    let filtro = if space.is_empty() || space == GERAL {
        None
    } else if space_valido(&space) {
        Some(namespace_do_space(&quem.tenant, &space))
    } else {
        return erro(StatusCode::BAD_REQUEST, "space inválido");
    };
    let prefixo = prefixo_do_tenant(&quem.tenant);
    let (namespace_prefix, sem_namespace_prefix) = if prefixo.is_empty() {
        (None, Some(NS_TENANTS.to_string()))
    } else {
        (Some(prefixo), None)
    };
    let query = MemoryQuery {
        namespace: filtro,
        namespace_prefix,
        sem_namespace_prefix,
        limit: Some(200),
        ..Default::default()
    };
    match h.store.query(&query).await {
        Ok(v) => Json(json!({ "entries": v.into_iter().map(to_view).collect::<Vec<_>>() }))
            .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateEntry {
    #[serde(default)]
    pub space: Option<String>,
    pub content: String,
    #[serde(default)]
    pub title: Option<String>,
}

async fn create_entry(
    State(h): State<MemoryHandle>,
    quem: Identidade,
    Json(req): Json<CreateEntry>,
) -> Response {
    if !quem.pode_executar() {
        return erro(
            StatusCode::FORBIDDEN,
            "seu papel não pode escrever na memória",
        );
    }
    let space = req.space.unwrap_or_else(|| GERAL.to_string());
    if !space_valido(&space) {
        return erro(StatusCode::BAD_REQUEST, "space inválido");
    }
    let content = req.content.trim().to_string();
    if content.is_empty() || content.chars().count() > MAX_CONTENT {
        return erro(
            StatusCode::BAD_REQUEST,
            format!("conteúdo obrigatório (até {MAX_CONTENT} caracteres)"),
        );
    }
    let title = req.title.unwrap_or_default().trim().to_string();
    if title.chars().count() > MAX_TITLE {
        return erro(
            StatusCode::BAD_REQUEST,
            format!("título com até {MAX_TITLE} caracteres"),
        );
    }
    let mut entry = MemoryEntry::new(
        namespace_do_space(&quem.tenant, &space),
        uuid::Uuid::new_v4().to_string(),
        content,
        "cockpit",
    );
    if !title.is_empty() {
        entry.tags = vec![title];
    }
    match h.store.upsert(&entry).await {
        Ok(_) => (StatusCode::CREATED, Json(to_view(entry))).into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn delete_entry(
    State(h): State<MemoryHandle>,
    quem: Identidade,
    Path(key): Path<String>,
    Query(q): Query<SpaceQuery>,
) -> Response {
    if !quem.pode_executar() {
        return erro(
            StatusCode::FORBIDDEN,
            "seu papel não pode apagar da memória",
        );
    }
    let space = q.space.unwrap_or_else(|| GERAL.to_string());
    if !space_valido(&space) {
        return erro(StatusCode::BAD_REQUEST, "space inválido");
    }
    match h
        .store
        .delete(&namespace_do_space(&quem.tenant, &space), &key)
        .await
    {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => erro(StatusCode::NOT_FOUND, "nota não encontrada"),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn memory_stats(State(handle): State<MemoryHandle>, quem: Identidade) -> Response {
    let rt = tokio::runtime::Handle::current();
    let result = tokio::task::spawn_blocking(move || rt.block_on(handle.store.stats())).await;

    match result {
        Ok(Ok(stats)) => {
            // Só os namespaces do tenant; a fila de sincronização é da máquina (tenant local).
            let meus: Vec<usize> = stats
                .namespace_counts
                .iter()
                .filter(|(ns, _)| do_tenant(&quem.tenant, ns))
                .map(|(_, n)| *n)
                .collect();
            let local = quem.tenant == zylos_agente::TENANT_LOCAL;
            Json(MemoryStats {
                total_entries: meus.iter().sum::<usize>() as u64,
                pending_sync_ops: if local {
                    stats.pending_sync_ops as u64
                } else {
                    0
                },
                namespaces: meus.len(),
            })
            .into_response()
        }
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("spawn_blocking failed: {}", e) })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn app() -> Router {
        let store = MemoryStore::open(":memory:").await.unwrap();
        create_memory_router(Arc::new(MemoryHandleInner { store }))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local))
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
        let v = if bytes.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, v)
    }

    fn como(app: Router, tenant: &str, papel: crate::identidade::Papel) -> Router {
        let i = Identidade {
            tenant: tenant.into(),
            dono: format!("{tenant}:x"),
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
    async fn cada_tenant_ve_so_as_suas_notas() {
        use crate::identidade::Papel;
        let store = MemoryStore::open(":memory:").await.unwrap();
        let base = create_memory_router(Arc::new(MemoryHandleInner { store }));
        let local = base
            .clone()
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let acme = como(base.clone(), "acme", Papel::Operador);
        let outra = como(base.clone(), "outra_x", Papel::Admin);
        let leitor = como(base, "acme", Papel::Leitor);

        let nota = |space: &str| format!(r#"{{"space":"{space}","content":"c-{space}"}}"#);
        let (st, a) = call(&acme, "POST", "/memory/entries", Some(&nota("juridico"))).await;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(a["space_id"], "juridico");
        call(&local, "POST", "/memory/entries", Some(&nota("juridico"))).await;
        let (st, _) = call(&leitor, "POST", "/memory/entries", Some(&nota("x"))).await;
        assert_eq!(st, StatusCode::FORBIDDEN);

        for (app, n) in [(&acme, 1), (&local, 1), (&outra, 0), (&leitor, 1)] {
            let (_, v) = call(app, "GET", "/memory/entries", None).await;
            assert_eq!(v["entries"].as_array().unwrap().len(), n, "{v}");
            let (_, v) = call(app, "GET", "/memory/entries?space=juridico", None).await;
            assert_eq!(v["entries"].as_array().unwrap().len(), n, "{v}");
            let (_, v) = call(app, "GET", "/memory/stats", None).await;
            assert_eq!(v["total_entries"], n, "{v}");
        }
        let (_, v) = call(&acme, "GET", "/memory/entries", None).await;
        assert_eq!(v["entries"][0]["content"], "c-juridico");

        // Outro tenant não apaga a nota do acme, mesmo sabendo a chave.
        let key = a["key"].as_str().unwrap();
        let uri = format!("/memory/entries/{key}?space=juridico");
        let (st, _) = call(&outra, "DELETE", &uri, None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _) = call(&acme, "DELETE", &uri, None).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn notas_ficam_no_space_e_geral_ve_tudo() {
        let app = app().await;
        let (st, a) = call(
            &app,
            "POST",
            "/memory/entries",
            Some(r#"{"space":"juridico","content":"prazo 15 dias","title":"Prazo"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(a["space_id"], "juridico");
        assert_eq!(a["title"], "Prazo");
        call(
            &app,
            "POST",
            "/memory/entries",
            Some(r#"{"space":"ops","content":"deploy sexta"}"#),
        )
        .await;

        let (_, j) = call(&app, "GET", "/memory/entries?space=juridico", None).await;
        assert_eq!(j["entries"].as_array().unwrap().len(), 1);
        assert_eq!(j["entries"][0]["content"], "prazo 15 dias");
        let (_, g) = call(&app, "GET", "/memory/entries?space=geral", None).await;
        assert_eq!(g["entries"].as_array().unwrap().len(), 2);
        let (_, t) = call(&app, "GET", "/memory/entries", None).await;
        assert_eq!(t["entries"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn remove_so_no_space_certo() {
        let app = app().await;
        let (_, a) = call(
            &app,
            "POST",
            "/memory/entries",
            Some(r#"{"space":"ops","content":"x"}"#),
        )
        .await;
        let key = a["key"].as_str().unwrap().to_string();
        let (st, _) = call(
            &app,
            "DELETE",
            &format!("/memory/entries/{key}?space=juridico"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _) = call(
            &app,
            "DELETE",
            &format!("/memory/entries/{key}?space=ops"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn valida_entrada() {
        let app = app().await;
        let (st, _) = call(
            &app,
            "POST",
            "/memory/entries",
            Some(r#"{"content":"   "}"#),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        let (st, _) = call(
            &app,
            "POST",
            "/memory/entries",
            Some(r#"{"space":"a b","content":"x"}"#),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        let (st, _) = call(&app, "GET", "/memory/entries?space=../x", None).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
}
