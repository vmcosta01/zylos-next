//! Provedores de busca de verdade: SearXNG (padrão, auto-hospedado, sem chave), Brave,
//! Tavily e Exa.
//!
//! Escolha por ambiente ([`provedores_do_ambiente`]):
//! - `ZYLOS_BUSCA_PROVEDORES`: lista separada por vírgula (`searxng,brave`). Sem ela, usa
//!   SearXNG e mais os que tiverem chave.
//! - `ZYLOS_SEARXNG_URL` (padrão `http://127.0.0.1:8888`). O SearXNG precisa ter `json` em
//!   `search.formats` no `settings.yml`.
//! - `BRAVE_API_KEY`, `TAVILY_API_KEY`, `EXA_API_KEY`.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::error::{Result, SearchError};
use crate::provider::{SearchProvider, SearchResult};

pub const SEARXNG_PADRAO: &str = "http://127.0.0.1:8888";

fn cliente() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("zylos/", env!("CARGO_PKG_VERSION")))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

fn falha(nome: &str, m: impl std::fmt::Display) -> SearchError {
    SearchError::ProviderFailed(nome.to_string(), m.to_string())
}

/// Tira a chave de uma mensagem de erro antes de ela sair.
fn sem_chave(texto: &str, chave: &str) -> String {
    if chave.is_empty() {
        texto.to_string()
    } else {
        texto.replace(chave, "***")
    }
}

async fn ler_json(nome: &str, chave: &str, r: reqwest::Response) -> Result<Value> {
    let status = r.status();
    let corpo = r
        .text()
        .await
        .map_err(|e| falha(nome, sem_chave(&e.to_string(), chave)))?;
    if !status.is_success() {
        let trecho: String = sem_chave(&corpo, chave).chars().take(200).collect();
        return Err(falha(nome, format!("HTTP {status}: {trecho}")));
    }
    serde_json::from_str(&corpo).map_err(|_| falha(nome, "resposta não é JSON"))
}

fn pontuacao(v: &Value, posicao: usize) -> f64 {
    v.get("score")
        .and_then(Value::as_f64)
        .filter(|s| s.is_finite())
        .map(|s| s.clamp(0.0, 1.0))
        .unwrap_or_else(|| (1.0 - posicao as f64 * 0.05).max(0.05))
}

fn texto(v: &Value, campos: &[&str]) -> String {
    campos
        .iter()
        .find_map(|c| v.get(*c).and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_string()
}

fn montar(nome: &str, itens: &[Value], max: usize, trecho: &[&str]) -> Vec<SearchResult> {
    itens
        .iter()
        .filter(|v| v.get("url").and_then(Value::as_str).is_some())
        .take(max)
        .enumerate()
        .map(|(i, v)| SearchResult {
            title: texto(v, &["title"]),
            url: texto(v, &["url"]),
            snippet: texto(v, trecho).chars().take(500).collect(),
            provider: nome.to_string(),
            score: pontuacao(v, i),
        })
        .collect()
}

use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};

/// Grava o recibo de saída antes do envio. Retorna erro formatado se bloqueado.
fn recibo_saida(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
    let destino = Destino::de_url(TipoDestino::Web, url);
    let consentimento = Consentimento::Configuracao {
        chave: chave.into(),
    };
    recibo::registrar(&destino, corpo, consentimento)
        .map(|_| ())
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))
}

/// SearXNG auto-hospedado.
pub struct Searxng {
    base: String,
    cliente: reqwest::Client,
}

impl Searxng {
    pub fn novo(base: impl Into<String>) -> Self {
        Searxng {
            base: base.into().trim_end_matches('/').to_string(),
            cliente: cliente(),
        }
    }
}

#[async_trait]
impl SearchProvider for Searxng {
    fn name(&self) -> &str {
        "searxng"
    }
    async fn search(&self, query: &str, max: usize) -> Result<Vec<SearchResult>> {
        let req = self
            .cliente
            .get(format!("{}/search", self.base))
            .query(&[("q", query), ("format", "json")])
            .build()
            .map_err(|e| falha("searxng", e.to_string()))?;
        let url_completa = req.url().to_string();
        recibo_saida(&url_completa, url_completa.as_bytes(), "provedor:searxng")
            .map_err(|e| falha("searxng", e))?;
        let r = self.cliente.execute(req).await.map_err(|e| {
            falha(
                "searxng",
                format!("{e} (o SearXNG está rodando em {}?)", self.base),
            )
        })?;
        let v = ler_json("searxng", "", r).await?;
        let itens = v["results"].as_array().cloned().unwrap_or_default();
        Ok(montar("searxng", &itens, max, &["content"]))
    }
}

/// Brave Search API.
pub struct Brave {
    chave: String,
    base: String,
    cliente: reqwest::Client,
}

impl Brave {
    pub fn novo(chave: impl Into<String>) -> Self {
        Self::com_base(chave, "https://api.search.brave.com")
    }
    pub fn com_base(chave: impl Into<String>, base: impl Into<String>) -> Self {
        Brave {
            chave: chave.into(),
            base: base.into().trim_end_matches('/').to_string(),
            cliente: cliente(),
        }
    }
}

#[async_trait]
impl SearchProvider for Brave {
    fn name(&self) -> &str {
        "brave"
    }
    async fn search(&self, query: &str, max: usize) -> Result<Vec<SearchResult>> {
        let n = max.clamp(1, 20).to_string();
        let req = self
            .cliente
            .get(format!("{}/res/v1/web/search", self.base))
            .query(&[("q", query), ("count", n.as_str())])
            .header("X-Subscription-Token", &self.chave)
            .header("Accept", "application/json")
            .build()
            .map_err(|e| falha("brave", sem_chave(&e.to_string(), &self.chave)))?;
        let url_completa = req.url().to_string();
        recibo_saida(&url_completa, url_completa.as_bytes(), "provedor:brave")
            .map_err(|e| falha("brave", sem_chave(&e, &self.chave)))?;
        let r = self
            .cliente
            .execute(req)
            .await
            .map_err(|e| falha("brave", sem_chave(&e.to_string(), &self.chave)))?;
        let v = ler_json("brave", &self.chave, r).await?;
        let itens = v["web"]["results"].as_array().cloned().unwrap_or_default();
        Ok(montar("brave", &itens, max, &["description"]))
    }
}

/// Tavily.
pub struct Tavily {
    chave: String,
    base: String,
    cliente: reqwest::Client,
}

impl Tavily {
    pub fn novo(chave: impl Into<String>) -> Self {
        Self::com_base(chave, "https://api.tavily.com")
    }
    pub fn com_base(chave: impl Into<String>, base: impl Into<String>) -> Self {
        Tavily {
            chave: chave.into(),
            base: base.into().trim_end_matches('/').to_string(),
            cliente: cliente(),
        }
    }
}

#[async_trait]
impl SearchProvider for Tavily {
    fn name(&self) -> &str {
        "tavily"
    }
    async fn search(&self, query: &str, max: usize) -> Result<Vec<SearchResult>> {
        let corpo_json = json!({"query": query, "max_results": max.clamp(1, 20)});
        let corpo_bytes =
            serde_json::to_vec(&corpo_json).map_err(|e| falha("tavily", e.to_string()))?;
        let url = format!("{}/search", self.base);
        recibo_saida(&url, &corpo_bytes, "provedor:tavily")
            .map_err(|e| falha("tavily", sem_chave(&e, &self.chave)))?;
        let r = self
            .cliente
            .post(&url)
            .bearer_auth(&self.chave)
            .header("content-type", "application/json")
            .body(corpo_bytes)
            .send()
            .await
            .map_err(|e| falha("tavily", sem_chave(&e.to_string(), &self.chave)))?;
        let v = ler_json("tavily", &self.chave, r).await?;
        let itens = v["results"].as_array().cloned().unwrap_or_default();
        Ok(montar("tavily", &itens, max, &["content"]))
    }
}

/// Exa.
pub struct Exa {
    chave: String,
    base: String,
    cliente: reqwest::Client,
}

impl Exa {
    pub fn novo(chave: impl Into<String>) -> Self {
        Self::com_base(chave, "https://api.exa.ai")
    }
    pub fn com_base(chave: impl Into<String>, base: impl Into<String>) -> Self {
        Exa {
            chave: chave.into(),
            base: base.into().trim_end_matches('/').to_string(),
            cliente: cliente(),
        }
    }
}

#[async_trait]
impl SearchProvider for Exa {
    fn name(&self) -> &str {
        "exa"
    }
    async fn search(&self, query: &str, max: usize) -> Result<Vec<SearchResult>> {
        let corpo_json = json!({
            "query": query,
            "numResults": max.clamp(1, 20),
            "contents": {"text": {"maxCharacters": 500}}
        });
        let corpo_bytes =
            serde_json::to_vec(&corpo_json).map_err(|e| falha("exa", e.to_string()))?;
        let url = format!("{}/search", self.base);
        recibo_saida(&url, &corpo_bytes, "provedor:exa")
            .map_err(|e| falha("exa", sem_chave(&e, &self.chave)))?;
        let r = self
            .cliente
            .post(&url)
            .header("x-api-key", &self.chave)
            .header("content-type", "application/json")
            .body(corpo_bytes)
            .send()
            .await
            .map_err(|e| falha("exa", sem_chave(&e.to_string(), &self.chave)))?;
        let v = ler_json("exa", &self.chave, r).await?;
        let itens = v["results"].as_array().cloned().unwrap_or_default();
        Ok(montar("exa", &itens, max, &["text", "summary"]))
    }
}

/// Monta os provedores a partir do ambiente. Nunca vazio: sem nada, fica o SearXNG padrão.
pub fn provedores_do_ambiente(
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Vec<Arc<dyn SearchProvider>> {
    let var = |n: &str| {
        ambiente(n)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    let escolhidos: Option<Vec<String>> = var("ZYLOS_BUSCA_PROVEDORES").map(|l| {
        l.split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    });
    let quer = |n: &str| escolhidos.as_ref().is_none_or(|l| l.iter().any(|x| x == n));
    let mut v: Vec<Arc<dyn SearchProvider>> = Vec::new();
    if quer("searxng") {
        let base = var("ZYLOS_SEARXNG_URL").unwrap_or_else(|| SEARXNG_PADRAO.to_string());
        v.push(Arc::new(Searxng::novo(base)));
    }
    if quer("brave") {
        if let Some(k) = var("BRAVE_API_KEY") {
            v.push(Arc::new(Brave::novo(k)));
        }
    }
    if quer("tavily") {
        if let Some(k) = var("TAVILY_API_KEY") {
            v.push(Arc::new(Tavily::novo(k)));
        }
    }
    if quer("exa") {
        if let Some(k) = var("EXA_API_KEY") {
            v.push(Arc::new(Exa::novo(k)));
        }
    }
    if v.is_empty() {
        v.push(Arc::new(Searxng::novo(SEARXNG_PADRAO)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::{get, post};
    use axum::{Json, Router};

    async fn subir(app: Router) -> String {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        end
    }

    #[tokio::test]
    async fn searxng_le_resultados() {
        let end = subir(Router::new().route(
            "/search",
            get(|q: axum::extract::Query<std::collections::HashMap<String, String>>| async move {
                assert_eq!(q.0.get("format").map(String::as_str), Some("json"));
                Json(json!({"results": [
                    {"title": "Tokio", "url": "https://tokio.rs", "content": "runtime", "score": 3.2},
                    {"title": "sem url"},
                    {"title": "Docs", "url": "https://docs.rs/tokio", "content": "docs"}
                ]}))
            }),
        ))
        .await;
        let r = Searxng::novo(end).search("tokio", 5).await.unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].url, "https://tokio.rs");
        assert_eq!(r[0].score, 1.0);
        assert_eq!(r[1].snippet, "docs");
    }

    #[tokio::test]
    async fn brave_tavily_exa() {
        let end = subir(
            Router::new()
                .route(
                    "/res/v1/web/search",
                    get(|h: axum::http::HeaderMap| async move {
                        assert_eq!(h["x-subscription-token"], "kb");
                        Json(json!({"web": {"results": [{"title": "B", "url": "https://b", "description": "d"}]}}))
                    }),
                )
                .route(
                    "/search",
                    post(|h: axum::http::HeaderMap, Json(c): Json<Value>| async move {
                        if h.contains_key("x-api-key") {
                            assert!(c["numResults"].is_number());
                            Json(json!({"results": [{"title": "E", "url": "https://e", "text": "t"}]}))
                        } else {
                            assert_eq!(h["authorization"], "Bearer kt");
                            Json(json!({"results": [{"title": "T", "url": "https://t", "content": "c", "score": 0.7}]}))
                        }
                    }),
                ),
        )
        .await;
        assert_eq!(
            Brave::com_base("kb", &end).search("x", 3).await.unwrap()[0].snippet,
            "d"
        );
        assert_eq!(
            Tavily::com_base("kt", &end).search("x", 3).await.unwrap()[0].score,
            0.7
        );
        assert_eq!(
            Exa::com_base("ke", &end).search("x", 3).await.unwrap()[0].snippet,
            "t"
        );
    }

    #[tokio::test]
    async fn erro_nao_vaza_a_chave() {
        let end = subir(Router::new().route(
            "/search",
            post(|h: axum::http::HeaderMap| async move {
                let k = h["authorization"].to_str().unwrap().to_string();
                (axum::http::StatusCode::UNAUTHORIZED, format!("ruim: {k}"))
            }),
        ))
        .await;
        let e = Tavily::com_base("segredo-123", &end)
            .search("x", 3)
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("401"));
        assert!(!e.contains("segredo-123"), "{e}");
    }

    #[test]
    fn escolha_por_ambiente() {
        let amb = |n: &str| match n {
            "BRAVE_API_KEY" => Some("k".to_string()),
            _ => None,
        };
        let nomes: Vec<String> = provedores_do_ambiente(&amb)
            .iter()
            .map(|p| p.name().to_string())
            .collect();
        assert_eq!(nomes, vec!["searxng", "brave"]);
        let so = |n: &str| match n {
            "ZYLOS_BUSCA_PROVEDORES" => Some("brave".to_string()),
            "BRAVE_API_KEY" => Some("k".to_string()),
            _ => None,
        };
        let nomes: Vec<String> = provedores_do_ambiente(&so)
            .iter()
            .map(|p| p.name().to_string())
            .collect();
        assert_eq!(nomes, vec!["brave"]);
    }
}
