//! Composio/App Marketplace integration (feature-flagged).
//!
//! Provides a unified adapter layer for 2000+ SaaS apps via the Composio API.
//! When the `composio` feature is disabled, all public functions return
//! `ComposioError::Disabled` so callers can fall back to direct integrations.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::RwLock;
use tracing::{info, warn};

// ---------------------------------------------------------------------------
// Error types
// ---------------------------------------------------------------------------

#[derive(Debug, Error)]
pub enum ComposioError {
    #[error("composio integration is disabled (enable via config)")]
    Disabled,

    #[error("HTTP error: {0}")]
    Http(String),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("app not found: {0}")]
    AppNotFound(String),

    #[error("authentication required for app: {0}")]
    AuthRequired(String),

    #[error("rate limited: retry after {0}s")]
    RateLimited(u64),

    #[error("cache expired")]
    CacheExpired,
}

pub type Result<T> = std::result::Result<T, ComposioError>;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// A Composio app descriptor from the catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposioApp {
    pub id: String,
    pub name: String,
    pub description: String,
    pub logo_url: Option<String>,
    pub categories: Vec<String>,
    pub auth_required: bool,
    pub actions_count: usize,
}

/// An action that can be executed on a Composio app.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposioAction {
    pub app_id: String,
    pub action_id: String,
    pub display_name: String,
    pub description: String,
    pub parameters_schema: serde_json::Value,
}

/// Configuration for the Composio adapter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposioConfig {
    /// Whether the Composio integration is enabled.
    pub enabled: bool,
    /// Composio API base URL.
    pub api_base: String,
    /// API key for authentication.
    pub api_key: Option<String>,
    /// Catalog cache TTL in seconds (default: 86400 = 24h).
    pub cache_ttl_secs: u64,
}

impl Default for ComposioConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            api_base: "https://api.composio.dev/v1".to_string(),
            api_key: None,
            cache_ttl_secs: 86400,
        }
    }
}

// ---------------------------------------------------------------------------
// Cached catalog
// ---------------------------------------------------------------------------

struct CachedCatalog {
    apps: HashMap<String, ComposioApp>,
    fetched_at: Instant,
}

// ---------------------------------------------------------------------------
// ComposioAdapter
// ---------------------------------------------------------------------------

/// Adapter for the Composio app marketplace.
///
/// All methods check `config.enabled` first and return `ComposioError::Disabled`
/// when the feature is off, allowing callers to fall back gracefully.
pub struct ComposioAdapter {
    config: ComposioConfig,
    catalog: Arc<RwLock<Option<CachedCatalog>>>,
    http: reqwest::Client,
}

impl ComposioAdapter {
    /// Create a new Composio adapter with the given configuration.
    pub fn new(config: ComposioConfig) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("valid HTTP client");

        Self {
            config,
            catalog: Arc::new(RwLock::new(None)),
            http,
        }
    }

    fn ensure_enabled(&self) -> Result<()> {
        if !self.config.enabled {
            Err(ComposioError::Disabled)
        } else {
            Ok(())
        }
    }

    /// List all available apps from the Composio catalog.
    /// Uses local cache if within TTL; otherwise fetches from API.
    pub async fn list_apps(&self) -> Result<Vec<ComposioApp>> {
        self.ensure_enabled()?;

        // Check cache
        {
            let cache = self.catalog.read().await;
            if let Some(cached) = cache.as_ref() {
                let age = cached.fetched_at.elapsed();
                if age < Duration::from_secs(self.config.cache_ttl_secs) {
                    return Ok(cached.apps.values().cloned().collect());
                }
            }
        }

        // Fetch fresh catalog
        self.refresh_catalog().await
    }

    /// Get details for a specific app.
    pub async fn get_app(&self, app_id: &str) -> Result<ComposioApp> {
        self.ensure_enabled()?;

        let apps = self.list_apps().await?;
        apps.into_iter()
            .find(|a| a.id == app_id)
            .ok_or_else(|| ComposioError::AppNotFound(app_id.to_string()))
    }

    /// Search apps by keyword (name or description match).
    pub async fn search_apps(&self, query: &str) -> Result<Vec<ComposioApp>> {
        self.ensure_enabled()?;

        let apps = self.list_apps().await?;
        let query_lower = query.to_lowercase();

        Ok(apps
            .into_iter()
            .filter(|a| {
                a.name.to_lowercase().contains(&query_lower)
                    || a.description.to_lowercase().contains(&query_lower)
                    || a.categories
                        .iter()
                        .any(|c| c.to_lowercase().contains(&query_lower))
            })
            .collect())
    }

    /// List available actions for an app.
    pub async fn list_actions(&self, app_id: &str) -> Result<Vec<ComposioAction>> {
        self.ensure_enabled()?;

        // Verify app exists
        let _app = self.get_app(app_id).await?;

        let url = format!("{}/apps/{}/actions", self.config.api_base, app_id);
        let mut req = self.http.get(&url);
        if let Some(key) = &self.config.api_key {
            req = req.header("x-api-key", key);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| ComposioError::Http(e.to_string()))?;

        if resp.status().as_u16() == 429 {
            let retry = resp
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(60);
            return Err(ComposioError::RateLimited(retry));
        }

        if !resp.status().is_success() {
            return Err(ComposioError::Http(format!(
                "status {}: {}",
                resp.status(),
                resp.text().await.unwrap_or_default()
            )));
        }

        let actions: Vec<ComposioAction> = resp
            .json()
            .await
            .map_err(|e| ComposioError::Serialization(e.to_string()))?;

        Ok(actions)
    }

    /// Grava o recibo de saída antes do envio; bloqueia se não houver consentimento.
    pub(crate) fn recibo_saida(
        url: &str,
        corpo: &[u8],
        chave: &str,
    ) -> std::result::Result<(), String> {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let destino = Destino::de_url(TipoDestino::Conector, url);
        let consentimento = Consentimento::Configuracao {
            chave: chave.into(),
        };
        recibo::registrar(&destino, corpo, consentimento)
            .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
        Ok(())
    }

    /// Execute an action on a Composio app.
    ///
    /// Returns the raw JSON response from Composio. The caller is responsible
    /// for interpreting the result. Token management is delegated to zylos-vault.
    pub async fn execute_action(
        &self,
        app_id: &str,
        action_id: &str,
        params: serde_json::Value,
        connected_account_id: &str,
    ) -> Result<serde_json::Value> {
        self.ensure_enabled()?;

        let url = format!(
            "{}/apps/{}/actions/{}/execute",
            self.config.api_base, app_id, action_id
        );

        let body = serde_json::json!({
            "connected_account_id": connected_account_id,
            "input": params,
        });

        let body_bytes =
            serde_json::to_vec(&body).map_err(|e| ComposioError::Serialization(e.to_string()))?;
        Self::recibo_saida(&url, &body_bytes, &format!("provedor:composio:{app_id}"))
            .map_err(ComposioError::Http)?;

        let mut req = self
            .http
            .post(&url)
            .header("content-type", "application/json")
            .body(body_bytes);
        if let Some(key) = &self.config.api_key {
            req = req.header("x-api-key", key);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| ComposioError::Http(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ComposioError::Http(format!(
                "execute failed: status {}: {}",
                resp.status(),
                resp.text().await.unwrap_or_default()
            )));
        }

        let result: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ComposioError::Serialization(e.to_string()))?;

        info!(app = %app_id, action = %action_id, "Composio action executed");
        Ok(result)
    }

    /// Initiate OAuth flow for a Composio app.
    /// Returns the authorization URL the user should visit.
    pub async fn initiate_oauth(&self, app_id: &str, redirect_uri: &str) -> Result<String> {
        self.ensure_enabled()?;

        let url = format!("{}/apps/{}/auth/initiate", self.config.api_base, app_id);

        let body = serde_json::json!({
            "redirect_uri": redirect_uri,
        });

        let mut req = self.http.post(&url).json(&body);
        if let Some(key) = &self.config.api_key {
            req = req.header("x-api-key", key);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| ComposioError::Http(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ComposioError::Http(format!(
                "oauth initiate failed: {}",
                resp.text().await.unwrap_or_default()
            )));
        }

        let result: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ComposioError::Serialization(e.to_string()))?;

        result["auth_url"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| ComposioError::Serialization("missing auth_url in response".into()))
    }

    /// Check whether the adapter is enabled and configured.
    pub fn is_configured(&self) -> bool {
        self.config.enabled && self.config.api_key.is_some()
    }

    /// Force-refresh the app catalog cache.
    pub async fn refresh_catalog(&self) -> Result<Vec<ComposioApp>> {
        self.ensure_enabled()?;

        let url = format!("{}/apps", self.config.api_base);
        let mut req = self.http.get(&url);
        if let Some(key) = &self.config.api_key {
            req = req.header("x-api-key", key);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| ComposioError::Http(e.to_string()))?;

        if !resp.status().is_success() {
            warn!(status = %resp.status(), "Failed to fetch Composio catalog");
            return Err(ComposioError::Http(format!(
                "catalog fetch failed: status {}",
                resp.status()
            )));
        }

        let apps: Vec<ComposioApp> = resp
            .json()
            .await
            .map_err(|e| ComposioError::Serialization(e.to_string()))?;

        let map: HashMap<String, ComposioApp> =
            apps.iter().map(|a| (a.id.clone(), a.clone())).collect();
        let count = map.len();

        let mut cache = self.catalog.write().await;
        *cache = Some(CachedCatalog {
            apps: map,
            fetched_at: Instant::now(),
        });

        info!(count, "Composio catalog refreshed");
        Ok(apps)
    }
}

// ---------------------------------------------------------------------------
// API v3.1 de verdade (F28.9)
// ---------------------------------------------------------------------------

/// Endereço da API do Composio.
pub const BASE_COMPOSIO: &str = "https://backend.composio.dev";

/// Uma conta conectada no Composio (o OAuth de cada app fica lá).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContaConectada {
    pub id: String,
    pub toolkit: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Uma ferramenta (ação) do Composio, com o esquema de entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FerramentaComposio {
    pub slug: String,
    pub nome: String,
    pub descricao: String,
    pub toolkit: String,
    pub esquema: serde_json::Value,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Cliente da API v3.1 (`x-api-key`). A chave fica aqui dentro; nada dela sai em erro.
#[derive(Clone)]
pub struct ClienteComposio {
    base: String,
    chave: String,
    http: reqwest::Client,
}

impl std::fmt::Debug for ClienteComposio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClienteComposio")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

fn texto_de(v: &serde_json::Value, campos: &[&str]) -> String {
    for c in campos {
        if let Some(s) = v.pointer(c).and_then(|x| x.as_str()) {
            return s.to_string();
        }
    }
    String::new()
}

impl ClienteComposio {
    pub fn novo(chave: impl Into<String>, base: Option<String>) -> Self {
        ClienteComposio {
            base: base
                .filter(|b| !b.trim().is_empty())
                .unwrap_or_else(|| BASE_COMPOSIO.to_string())
                .trim_end_matches('/')
                .to_string(),
            chave: chave.into(),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(60))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    fn esconder(&self, t: &str) -> String {
        if self.chave.len() >= 4 {
            t.replace(&self.chave, "••••")
        } else {
            t.to_string()
        }
    }

    async fn pedir(
        &self,
        metodo: reqwest::Method,
        caminho: &str,
        consulta: &[(&str, String)],
        corpo: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let url_completa = format!("{}{caminho}", self.base);
        let mut r = self
            .http
            .request(metodo.clone(), &url_completa)
            .header("x-api-key", &self.chave)
            .query(consulta);

        // Grava recibo apenas quando há dados da pessoa no corpo ou na URL (GET com consulta)
        if let Some(ref c) = corpo {
            let body_bytes =
                serde_json::to_vec(c).map_err(|e| ComposioError::Serialization(e.to_string()))?;
            ComposioAdapter::recibo_saida(&url_completa, &body_bytes, "integracao:composio")
                .map_err(|e| ComposioError::Http(self.esconder(&e)))?;
            r = r
                .header("content-type", "application/json")
                .body(body_bytes);
        } else if metodo == reqwest::Method::GET && !consulta.is_empty() {
            // Para GET, os bytes gravados são os da URL inteira já montada com a consulta
            let req_build = r
                .build()
                .map_err(|e| ComposioError::Http(self.esconder(&e.to_string())))?;
            let url_final = req_build.url().to_string();
            ComposioAdapter::recibo_saida(&url_final, url_final.as_bytes(), "integracao:composio")
                .map_err(|e| ComposioError::Http(self.esconder(&e)))?;
            // Reconstrói o builder pois `build()` consumiu o anterior
            r = self
                .http
                .request(metodo, &url_completa)
                .header("x-api-key", &self.chave)
                .query(consulta);
        }

        let resp = r
            .send()
            .await
            .map_err(|e| ComposioError::Http(self.esconder(&e.to_string())))?;
        let status = resp.status().as_u16();
        if status == 429 {
            let retry = resp
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(60);
            return Err(ComposioError::RateLimited(retry));
        }
        let texto = resp.text().await.unwrap_or_default();
        if status == 401 || status == 403 {
            return Err(ComposioError::AuthRequired(format!(
                "o Composio recusou a chave (HTTP {status})"
            )));
        }
        if !(200..300).contains(&status) {
            let msg: String = self.esconder(&texto).chars().take(1000).collect();
            return Err(ComposioError::Http(format!("HTTP {status}: {msg}")));
        }
        serde_json::from_str(&texto).map_err(|e| ComposioError::Serialization(e.to_string()))
    }

    fn itens(v: &serde_json::Value) -> Vec<serde_json::Value> {
        v.get("items")
            .or_else(|| v.get("data"))
            .and_then(|x| x.as_array())
            .cloned()
            .or_else(|| v.as_array().cloned())
            .unwrap_or_default()
    }

    /// As contas conectadas (todas as páginas, até 1.000).
    pub async fn contas(&self) -> Result<Vec<ContaConectada>> {
        let mut v = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..10 {
            let mut q = vec![("limit", "100".to_string())];
            if let Some(c) = &cursor {
                q.push(("cursor", c.clone()));
            }
            let r = self
                .pedir(
                    reqwest::Method::GET,
                    "/api/v3.1/connected_accounts",
                    &q,
                    None,
                )
                .await?;
            for i in Self::itens(&r) {
                v.push(ContaConectada {
                    id: texto_de(&i, &["/id", "/nanoid"]),
                    toolkit: texto_de(&i, &["/toolkit/slug", "/toolkit", "/appName"])
                        .to_ascii_lowercase(),
                    status: texto_de(&i, &["/status"]),
                    user_id: Some(texto_de(&i, &["/user_id", "/clientUniqueUserId"]))
                        .filter(|s| !s.is_empty()),
                });
            }
            cursor = r
                .get("next_cursor")
                .and_then(|x| x.as_str())
                .map(str::to_string)
                .filter(|c| !c.is_empty());
            if cursor.is_none() {
                break;
            }
        }
        Ok(v)
    }

    fn ferramenta_de(i: &serde_json::Value) -> FerramentaComposio {
        FerramentaComposio {
            slug: texto_de(i, &["/slug", "/enum"]),
            nome: texto_de(i, &["/name", "/display_name"]),
            descricao: texto_de(i, &["/description"]),
            toolkit: texto_de(i, &["/toolkit/slug", "/toolkit", "/appName"]).to_ascii_lowercase(),
            esquema: i
                .get("input_parameters")
                .or_else(|| i.get("parameters"))
                .cloned()
                .unwrap_or_else(|| serde_json::json!({"type": "object"})),
            tags: i
                .get("tags")
                .and_then(|t| t.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// As ferramentas de um toolkit (`github`, `gmail`...), até `limite`.
    pub async fn ferramentas(
        &self,
        toolkit: &str,
        limite: usize,
    ) -> Result<Vec<FerramentaComposio>> {
        let r = self
            .pedir(
                reqwest::Method::GET,
                "/api/v3.1/tools",
                &[
                    ("toolkit_slug", toolkit.to_string()),
                    ("limit", limite.min(1000).to_string()),
                ],
                None,
            )
            .await?;
        Ok(Self::itens(&r).iter().map(Self::ferramenta_de).collect())
    }

    /// Uma ferramenta pelo slug.
    pub async fn ferramenta(&self, slug: &str) -> Result<FerramentaComposio> {
        if !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(ComposioError::AppNotFound(slug.to_string()));
        }
        let r = self
            .pedir(
                reqwest::Method::GET,
                &format!("/api/v3.1/tools/{slug}"),
                &[],
                None,
            )
            .await?;
        let f = Self::ferramenta_de(&r);
        if f.slug.is_empty() {
            return Err(ComposioError::AppNotFound(slug.to_string()));
        }
        Ok(f)
    }

    /// Executa. `Ok(data)` só quando o Composio diz `successful`.
    pub async fn executar(
        &self,
        slug: &str,
        argumentos: serde_json::Value,
        conta: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<serde_json::Value> {
        let mut corpo = serde_json::json!({"arguments": argumentos});
        if let Some(c) = conta {
            corpo["connected_account_id"] = c.into();
        }
        if let Some(u) = user_id {
            corpo["user_id"] = u.into();
        }
        let r = self
            .pedir(
                reqwest::Method::POST,
                &format!("/api/v3.1/tools/execute/{slug}"),
                &[],
                Some(corpo),
            )
            .await?;
        if r.get("successful").and_then(|x| x.as_bool()) == Some(false) {
            let e = r
                .get("error")
                .and_then(|x| x.as_str())
                .unwrap_or("a ação falhou");
            return Err(ComposioError::Http(self.esconder(e)));
        }
        info!(slug, "ação do Composio executada");
        Ok(r.get("data").cloned().unwrap_or(serde_json::Value::Null))
    }
}

#[cfg(test)]
mod testes_v3 {
    use super::*;
    use axum::extract::{Path, Query};
    use axum::http::HeaderMap;
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use serde_json::{json, Value};

    async fn subir() -> String {
        fn ok(cab: &HeaderMap) -> bool {
            cab.get("x-api-key").and_then(|v| v.to_str().ok()) == Some("chave-composio")
        }
        let app = Router::new()
            .route(
                "/api/v3.1/connected_accounts",
                get(|cab: HeaderMap| async move {
                    if !ok(&cab) {
                        return (axum::http::StatusCode::UNAUTHORIZED, Json(json!({})));
                    }
                    (axum::http::StatusCode::OK, Json(json!({"items": [
                        {"id": "ca_1", "status": "ACTIVE", "toolkit": {"slug": "github"}, "user_id": "u1"}
                    ], "next_cursor": null})))
                }),
            )
            .route(
                "/api/v3.1/tools",
                get(|Query(q): Query<std::collections::HashMap<String, String>>| async move {
                    Json(json!({"items": [{"slug": "GITHUB_LIST_ISSUES", "name": "Lista", "toolkit": {"slug": q.get("toolkit_slug")}, "input_parameters": {"type": "object"}}]}))
                }),
            )
            .route(
                "/api/v3.1/tools/:slug",
                get(|Path(s): Path<String>| async move {
                    Json(json!({"slug": s, "name": "Cria issue", "description": "d", "toolkit": {"slug": "github"},
                        "input_parameters": {"type": "object", "properties": {"title": {"type": "string"}}, "required": ["title"]},
                        "tags": ["important"]}))
                }),
            )
            .route(
                "/api/v3.1/tools/execute/:slug",
                post(|Path(s): Path<String>, Json(c): Json<Value>| async move {
                    if c["arguments"]["title"] == "falha" {
                        return Json(json!({"successful": false, "error": "repo sem permissão", "data": {}}));
                    }
                    Json(json!({"successful": true, "error": null, "data": {"slug": s, "conta": c["connected_account_id"], "recebido": c["arguments"]}}))
                }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        end
    }

    #[tokio::test]
    async fn contas_ferramentas_e_execucao() {
        let end = subir().await;
        let c = ClienteComposio::novo("chave-composio", Some(end.clone()));
        let contas = c.contas().await.unwrap();
        assert_eq!(contas[0].id, "ca_1");
        assert_eq!(contas[0].toolkit, "github");
        let fs = c.ferramentas("github", 50).await.unwrap();
        assert_eq!(fs[0].slug, "GITHUB_LIST_ISSUES");
        let f = c.ferramenta("GITHUB_CREATE_ISSUE").await.unwrap();
        assert_eq!(f.esquema["required"], json!(["title"]));
        let r = c
            .executar(
                "GITHUB_CREATE_ISSUE",
                json!({"title": "oi"}),
                Some("ca_1"),
                None,
            )
            .await
            .unwrap();
        assert_eq!(r["conta"], "ca_1");
        let e = c
            .executar("GITHUB_CREATE_ISSUE", json!({"title": "falha"}), None, None)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("sem permissão"));
        let ruim = ClienteComposio::novo("outra", Some(end));
        assert!(matches!(
            ruim.contas().await,
            Err(ComposioError::AuthRequired(_))
        ));
        assert!(c.ferramenta("../x").await.is_err());
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn disabled_adapter() -> ComposioAdapter {
        ComposioAdapter::new(ComposioConfig::default())
    }

    fn enabled_adapter() -> ComposioAdapter {
        ComposioAdapter::new(ComposioConfig {
            enabled: true,
            api_key: Some("test-key".into()),
            ..Default::default()
        })
    }

    #[test]
    fn test_disabled_by_default() {
        let adapter = disabled_adapter();
        assert!(!adapter.is_configured());
    }

    #[test]
    fn test_enabled_with_key() {
        let adapter = enabled_adapter();
        assert!(adapter.is_configured());
    }

    #[tokio::test]
    async fn test_list_apps_when_disabled() {
        let adapter = disabled_adapter();
        let result = adapter.list_apps().await;
        assert!(matches!(result, Err(ComposioError::Disabled)));
    }

    #[tokio::test]
    async fn test_get_app_when_disabled() {
        let adapter = disabled_adapter();
        let result = adapter.get_app("slack").await;
        assert!(matches!(result, Err(ComposioError::Disabled)));
    }

    #[tokio::test]
    async fn test_search_apps_when_disabled() {
        let adapter = disabled_adapter();
        let result = adapter.search_apps("slack").await;
        assert!(matches!(result, Err(ComposioError::Disabled)));
    }

    #[tokio::test]
    async fn test_execute_action_when_disabled() {
        let adapter = disabled_adapter();
        let result = adapter
            .execute_action("slack", "send_message", serde_json::json!({}), "acct-1")
            .await;
        assert!(matches!(result, Err(ComposioError::Disabled)));
    }

    #[tokio::test]
    async fn test_initiate_oauth_when_disabled() {
        let adapter = disabled_adapter();
        let result = adapter
            .initiate_oauth("slack", "http://localhost/callback")
            .await;
        assert!(matches!(result, Err(ComposioError::Disabled)));
    }

    #[test]
    fn test_default_config_values() {
        let config = ComposioConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.api_base, "https://api.composio.dev/v1");
        assert!(config.api_key.is_none());
        assert_eq!(config.cache_ttl_secs, 86400);
    }

    #[test]
    fn test_composio_app_serialization() {
        let app = ComposioApp {
            id: "slack".into(),
            name: "Slack".into(),
            description: "Team messaging".into(),
            logo_url: Some("https://example.com/slack.png".into()),
            categories: vec!["messaging".into(), "collaboration".into()],
            auth_required: true,
            actions_count: 42,
        };

        let json = serde_json::to_string(&app).unwrap();
        let deserialized: ComposioApp = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "slack");
        assert_eq!(deserialized.actions_count, 42);
    }

    #[test]
    fn test_composio_action_serialization() {
        let action = ComposioAction {
            app_id: "slack".into(),
            action_id: "send_message".into(),
            display_name: "Send Message".into(),
            description: "Send a message to a channel".into(),
            parameters_schema: serde_json::json!({"type": "object"}),
        };

        let json = serde_json::to_string(&action).unwrap();
        let deserialized: ComposioAction = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.action_id, "send_message");
    }
}
