//! Personalities API — expõe o PersonalityRegistry via HTTP para o cockpit.
//!
//! Rotas (montadas sob `/api/v1`):
//! - `GET /personalities` — lista com filtros (`divisao`, `busca`, `limite`), para o cockpit
//! - `POST /personalities` — cria uma personalidade (quem administra a instalação)
//! - `GET /personalities/:slug` — uma personalidade
//! - `DELETE /personalities/:slug` — apaga (quem administra a instalação)
//! - `GET /personalities/stats` — resumo agregado (total_profiles, divisions)
//! - `GET /personalities/divisions` — contagem por divisão
//!
//! O PersonalityRegistry usa rusqlite::Connection (não Send+Sync), então usamos
//! wrapper com unsafe impl Send+Sync + spawn_blocking para acesso thread-safe.

use crate::execucoes_api::problema_simples;
use crate::identidade::{Identidade, IdentidadeAdmin};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use zylos_personalities::{Division, PersonalityProfile, PersonalityQuery, PersonalityRegistry};

/// Wrapper Send+Sync para PersonalityRegistry.
pub struct PersonalitiesHandleInner {
    pub registry: PersonalityRegistry,
}
unsafe impl Send for PersonalitiesHandleInner {}
unsafe impl Sync for PersonalitiesHandleInner {}

pub type PersonalitiesHandle = Arc<PersonalitiesHandleInner>;

#[derive(Debug, Serialize)]
pub struct PersonalityStats {
    pub total_profiles: usize,
    pub divisions: usize,
}

/// Cria o router de personalities com seu próprio handle.
pub fn create_personalities_router(handle: PersonalitiesHandle) -> Router {
    Router::new()
        .route("/personalities", get(listar).post(criar))
        .route("/personalities/stats", get(personalities_stats))
        .route("/personalities/divisions", get(personalities_divisions))
        .route("/personalities/:slug", get(uma).delete(apagar))
        .with_state(handle)
}

async fn personalities_stats(
    State(handle): State<PersonalitiesHandle>,
    _quem: Identidade,
) -> Response {
    let rt = tokio::runtime::Handle::current();
    let result = tokio::task::spawn_blocking(move || rt.block_on(handle.registry.stats())).await;

    match result {
        Ok(Ok(stats)) => Json(PersonalityStats {
            total_profiles: stats.total_profiles,
            divisions: stats.division_counts.len(),
        })
        .into_response(),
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

async fn personalities_divisions(
    State(handle): State<PersonalitiesHandle>,
    _quem: Identidade,
) -> Response {
    let rt = tokio::runtime::Handle::current();
    let result =
        tokio::task::spawn_blocking(move || rt.block_on(handle.registry.list_divisions())).await;

    match result {
        Ok(Ok(divisions)) => Json(json!({ "divisions": divisions })).into_response(),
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

#[derive(Debug, Deserialize, Default)]
struct FiltroLista {
    divisao: Option<String>,
    busca: Option<String>,
    limite: Option<usize>,
}

fn erro_interno(e: impl std::fmt::Display) -> Response {
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "personalidades",
        "Erro no registro de personalidades",
        e.to_string(),
    )
}

fn divisao_invalida(d: &str) -> Response {
    problema_simples(
        StatusCode::BAD_REQUEST,
        "divisao-invalida",
        "Divisão desconhecida",
        format!(
            "\"{d}\" não é uma divisão; use engineering, research, operations, creative, security, management, support ou custom"
        ),
    )
}

/// `GET /personalities` — as personalidades do registro, por nome.
async fn listar(
    State(handle): State<PersonalitiesHandle>,
    _quem: Identidade,
    Query(f): Query<FiltroLista>,
) -> Response {
    let division = match f
        .divisao
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
    {
        Some(d) => match Division::parse(d) {
            Ok(v) => Some(v),
            Err(_) => return divisao_invalida(d),
        },
        None => None,
    };
    let q = PersonalityQuery {
        division,
        search: f
            .busca
            .map(|b| b.trim().to_string())
            .filter(|b| !b.is_empty()),
        limit: Some(f.limite.unwrap_or(500).min(2000)),
        ..Default::default()
    };
    match handle.registry.query(&q).await {
        Ok(lista) => Json(json!({ "personalidades": lista })).into_response(),
        Err(e) => erro_interno(e),
    }
}

/// `GET /personalities/:slug`.
async fn uma(
    State(handle): State<PersonalitiesHandle>,
    _quem: Identidade,
    Path(slug): Path<String>,
) -> Response {
    match handle.registry.get_by_slug(&slug).await {
        Ok(Some(p)) => Json(p).into_response(),
        Ok(None) => nao_existe(&slug),
        Err(e) => erro_interno(e),
    }
}

fn nao_existe(slug: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "personalidade-inexistente",
        "Personalidade não encontrada",
        format!("não há a personalidade {slug}"),
    )
}

#[derive(Debug, Deserialize)]
struct NovaPersonalidade {
    slug: String,
    nome: String,
    divisao: String,
    #[serde(default)]
    descricao: String,
    #[serde(default)]
    prompt: String,
    #[serde(default)]
    tags: Vec<String>,
}

/// Slug aceito: minúsculas, dígitos e `-`, de 2 a 64 caracteres.
fn slug_valido(s: &str) -> bool {
    (2..=64).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}

/// `POST /personalities` — cria; 409 se o slug já existe.
async fn criar(
    State(handle): State<PersonalitiesHandle>,
    _quem: IdentidadeAdmin,
    Json(n): Json<NovaPersonalidade>,
) -> Response {
    let slug = n.slug.trim().to_string();
    if !slug_valido(&slug) {
        return problema_simples(
            StatusCode::BAD_REQUEST,
            "slug-invalido",
            "Identificador inválido",
            "use de 2 a 64 letras minúsculas, dígitos e hífens (ex.: revisora-de-contratos)".into(),
        );
    }
    let nome = n.nome.trim();
    if nome.is_empty() {
        return problema_simples(
            StatusCode::BAD_REQUEST,
            "nome-vazio",
            "Nome obrigatório",
            "dê um nome à personalidade".into(),
        );
    }
    let division = match Division::parse(n.divisao.trim()) {
        Ok(d) => d,
        Err(_) => return divisao_invalida(&n.divisao),
    };
    match handle.registry.get_by_slug(&slug).await {
        Ok(Some(_)) => {
            return problema_simples(
                StatusCode::CONFLICT,
                "personalidade-existe",
                "Já existe",
                format!("já há uma personalidade {slug}"),
            )
        }
        Ok(None) => {}
        Err(e) => return erro_interno(e),
    }
    let mut p = PersonalityProfile::new(slug, nome, division);
    p.description = n.descricao.trim().to_string();
    p.system_prompt_fragment = n.prompt.trim().to_string();
    p.tags = n
        .tags
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    match handle.registry.create(&p).await {
        Ok(()) => (StatusCode::CREATED, Json(p)).into_response(),
        Err(e) => erro_interno(e),
    }
}

/// `DELETE /personalities/:slug`.
async fn apagar(
    State(handle): State<PersonalitiesHandle>,
    _quem: IdentidadeAdmin,
    Path(slug): Path<String>,
) -> Response {
    match handle.registry.delete(&slug).await {
        Ok(true) => Json(json!({ "apagada": slug })).into_response(),
        Ok(false) => nao_existe(&slug),
        Err(e) => erro_interno(e),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn app() -> Router {
        let registry = PersonalityRegistry::open(":memory:").await.unwrap();
        registry.seed_defaults().await.unwrap();
        let h: PersonalitiesHandle = Arc::new(PersonalitiesHandleInner { registry });
        create_personalities_router(h).layer(axum::middleware::from_fn(
            |mut req: Request<Body>, next: axum::middleware::Next| async move {
                req.extensions_mut().insert(Identidade::local());
                next.run(req).await
            },
        ))
    }

    async fn pedir(
        app: &Router,
        metodo: &str,
        uri: &str,
        corpo: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let mut b = Request::builder().method(metodo).uri(uri);
        let body = match corpo {
            Some(c) => {
                b = b.header("content-type", "application/json");
                Body::from(c.to_string())
            }
            None => Body::empty(),
        };
        let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
        let st = r.status();
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (
            st,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    #[tokio::test]
    async fn lista_cria_busca_e_apaga() {
        let app = app().await;
        let (st, v) = pedir(&app, "GET", "/personalities", None).await;
        assert_eq!(st, StatusCode::OK);
        let semeadas = v["personalidades"].as_array().unwrap().len();
        assert!(semeadas > 0, "o registro vem com as personalidades padrão");

        let nova = json!({"slug": "revisora-de-contratos", "nome": "Revisora de contratos",
            "divisao": "research", "descricao": "Lê contratos", "tags": ["juridico"]});
        let (st, v) = pedir(&app, "POST", "/personalities", Some(nova.clone())).await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
        assert_eq!(v["division"], "research");
        let (st, _) = pedir(&app, "POST", "/personalities", Some(nova)).await;
        assert_eq!(st, StatusCode::CONFLICT);

        let (_, v) = pedir(&app, "GET", "/personalities?busca=contratos", None).await;
        assert_eq!(v["personalidades"].as_array().unwrap().len(), 1);
        let (_, v) = pedir(&app, "GET", "/personalities?divisao=research", None).await;
        assert!(v["personalidades"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["division"] == "research"));
        let (st, _) = pedir(&app, "GET", "/personalities?divisao=xyz", None).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);

        let (st, v) = pedir(&app, "GET", "/personalities/revisora-de-contratos", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["display_name"], "Revisora de contratos");
        let (st, v) = pedir(&app, "DELETE", "/personalities/revisora-de-contratos", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["apagada"], "revisora-de-contratos");
        let (st, _) = pedir(&app, "GET", "/personalities/revisora-de-contratos", None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (_, v) = pedir(&app, "GET", "/personalities", None).await;
        assert_eq!(v["personalidades"].as_array().unwrap().len(), semeadas);
    }

    #[tokio::test]
    async fn recusa_dados_ruins() {
        let app = app().await;
        for corpo in [
            json!({"slug": "A B", "nome": "x", "divisao": "custom"}),
            json!({"slug": "ok-slug", "nome": "  ", "divisao": "custom"}),
            json!({"slug": "ok-slug", "nome": "x", "divisao": "marketing"}),
        ] {
            let (st, _) = pedir(&app, "POST", "/personalities", Some(corpo)).await;
            assert_eq!(st, StatusCode::BAD_REQUEST);
        }
    }

    #[test]
    fn slugs() {
        assert!(slug_valido("revisora-2"));
        assert!(!slug_valido("-x"));
        assert!(!slug_valido("a"));
        assert!(!slug_valido("Maiuscula"));
        assert!(!slug_valido("com/barra"));
    }
}
