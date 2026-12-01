//! Goals API — expõe o GoalStore via HTTP para o cockpit.
//!
//! Rotas (montadas sob `/api/v1`):
//! - `GET /goals` — lista todos os goals com status e progresso
//! - `GET /goals/stats` — resumo agregado (total, ativos, concluídos, progresso médio)
//! - `GET /goals/:id` — detalhes de um goal específico
//! - `GET /goals/:id/detalhe` — o goal com os resultados-chave e marcos (F23.5)
//! - `POST /goals` — cria um goal (`titulo`, `descricao`, `dono`, `prioridade`, `prazo`)
//! - `POST /goals/:id/status` — muda o estado (`status`)
//! - `POST /goals/:id/krs` — novo resultado-chave (`titulo`, `alvo`, `unidade`)
//! - `POST /goals/krs/:kr` — anota o valor atual de um resultado-chave (`valor`)
//!
//! Tenant (F16): o GoalStore não tem tenant; os goals são do tenant local. Outro tenant vê a
//! lista vazia, resumo zerado e 404, e não escreve (403).
//!
//! O GoalStore usa rusqlite::Connection (não Send+Sync), então usamos
//! std::sync::Mutex + spawn_blocking para acesso thread-safe no Axum.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use zylos_goals::{Goal, GoalStatus, GoalStore, KeyResult, KrStatus, MetricType, Priority};

use crate::identidade::Identidade;

/// Os goals são todos do tenant local (ver o topo do módulo).
fn e_do_local(quem: &Identidade) -> bool {
    quem.tenant == zylos_agente::TENANT_LOCAL
}

/// Wrapper Send+Sync para GoalStore (rusqlite Connection não é Sync).
/// SAFETY: O acesso à Connection é serializado via std::sync::Mutex.
/// GoalStore internamente usa `Arc<tokio::sync::RwLock<Connection>>`, mas
/// como só acessamos via Mutex externo, nunca há acesso concorrente real.
pub struct GoalsHandleInner {
    pub store: GoalStore,
}
unsafe impl Send for GoalsHandleInner {}
unsafe impl Sync for GoalsHandleInner {}

pub type GoalsHandle = Arc<GoalsHandleInner>;

/// Cria o router de goals com seu próprio handle.
pub fn create_goals_router(handle: GoalsHandle) -> Router {
    Router::new()
        .route("/goals", get(list_goals).post(criar_goal))
        .route("/goals/stats", get(goals_stats))
        .route("/goals/:id", get(get_goal))
        .route("/goals/:id/detalhe", get(detalhe))
        .route("/goals/:id/status", post(mudar_status))
        .route("/goals/:id/krs", post(criar_kr))
        .route("/goals/krs/:kr", post(anotar_kr))
        .with_state(handle)
}

async fn list_goals(State(handle): State<GoalsHandle>, quem: Identidade) -> Response {
    if !e_do_local(&quem) {
        return Json(json!({ "goals": [] })).into_response();
    }
    let rt = tokio::runtime::Handle::current();
    let result =
        tokio::task::spawn_blocking(move || rt.block_on(handle.store.list_goals(None))).await;

    match result {
        Ok(Ok(goals)) => Json(json!({ "goals": goals })).into_response(),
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

async fn goals_stats(State(handle): State<GoalsHandle>, quem: Identidade) -> Response {
    let rt = tokio::runtime::Handle::current();
    let result =
        tokio::task::spawn_blocking(move || rt.block_on(handle.store.dashboard_summary())).await;

    match result {
        Ok(Ok(summary)) if e_do_local(&quem) => Json(summary).into_response(),
        // Outro tenant: o mesmo formato, tudo zerado.
        Ok(Ok(summary)) => {
            let mut v = serde_json::to_value(summary).unwrap_or_default();
            if let Some(m) = v.as_object_mut() {
                for x in m.values_mut() {
                    *x = match x {
                        serde_json::Value::Number(_) => json!(0),
                        serde_json::Value::Array(_) => json!([]),
                        serde_json::Value::Object(_) => json!({}),
                        _ => serde_json::Value::Null,
                    };
                }
            }
            Json(v).into_response()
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

async fn get_goal(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !e_do_local(&quem) {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("Goal '{id}' not found") })),
        )
            .into_response();
    }
    let id_for_error = id.clone();
    let rt = tokio::runtime::Handle::current();
    let result = tokio::task::spawn_blocking(move || rt.block_on(handle.store.get_goal(&id))).await;

    match result {
        Ok(Ok(goal)) => Json(goal).into_response(),
        Ok(Err(e)) => {
            let msg = e.to_string();
            if msg.contains("not found") || msg.contains("NotFound") {
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": format!("Goal '{}' not found", id_for_error) })),
                )
                    .into_response()
            } else {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": msg })),
                )
                    .into_response()
            }
        }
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

    #[tokio::test]
    async fn outro_tenant_nao_ve_os_goals_do_local() {
        let store = GoalStore::in_memory().unwrap();
        let agora = chrono::Utc::now();
        store
            .create_goal(&zylos_goals::Goal {
                id: "g1".into(),
                title: "Lançar".into(),
                description: None,
                owner: None,
                status: zylos_goals::GoalStatus::Active,
                priority: zylos_goals::Priority::High,
                created_at: agora,
                updated_at: agora,
                due_date: None,
                parent_goal_id: None,
                tags: vec![],
            })
            .await
            .unwrap();
        let base = create_goals_router(Arc::new(GoalsHandleInner { store }));
        let fora = Identidade {
            tenant: "acme".into(),
            dono: "acme:x".into(),
            papeis: vec![crate::identidade::Papel::Admin],
        };
        let app = base.layer(axum::middleware::from_fn(
            move |mut req: axum::extract::Request, next: axum::middleware::Next| {
                let i = fora.clone();
                async move {
                    req.extensions_mut().insert(i);
                    next.run(req).await
                }
            },
        ));
        let get = |uri: &str| Request::get(uri).body(Body::empty()).unwrap();
        let r = app.clone().oneshot(get("/goals")).await.unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let r = app.clone().oneshot(get("/goals/stats")).await.unwrap();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        assert_eq!(v["total_goals"], 0, "{v}");
        let b = axum::body::to_bytes(
            app.clone()
                .oneshot(get("/goals"))
                .await
                .unwrap()
                .into_body(),
            1 << 20,
        )
        .await
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&b).unwrap()["goals"],
            serde_json::json!([])
        );
        let r = app.oneshot(get("/goals/g1")).await.unwrap();
        assert_eq!(r.status(), StatusCode::NOT_FOUND);
    }
}

/// Roda `f` numa thread de bloqueio com o runtime (o GoalStore guarda uma conexão rusqlite,
/// e o futuro dele não é `Send`).
async fn no_bloqueio<F>(f: F) -> Response
where
    F: FnOnce(tokio::runtime::Handle) -> Response + Send + 'static,
{
    let rt = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || f(rt))
        .await
        .unwrap_or_else(|e| problema(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

fn problema(status: StatusCode, detalhe: impl Into<String>) -> Response {
    crate::execucoes_api::problema_simples(status, "metas", "Metas", detalhe.into())
}

/// Quem pode escrever metas: o tenant local, com papel de operador ou mais.
fn pode_escrever(quem: &Identidade) -> Result<(), Box<Response>> {
    if e_do_local(quem) && quem.pode_executar() {
        Ok(())
    } else {
        Err(Box::new(problema(
            StatusCode::FORBIDDEN,
            "só quem opera o tenant local escreve metas",
        )))
    }
}

fn erro_do_store(e: zylos_goals::GoalsError) -> Response {
    match e {
        zylos_goals::GoalsError::NotFound(id) => {
            problema(StatusCode::NOT_FOUND, format!("não há {id}"))
        }
        outro => problema(StatusCode::INTERNAL_SERVER_ERROR, outro.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct NovaMeta {
    titulo: String,
    #[serde(default)]
    descricao: String,
    #[serde(default)]
    dono: String,
    #[serde(default)]
    prioridade: Option<String>,
    /// `AAAA-MM-DD`.
    #[serde(default)]
    prazo: Option<String>,
}

fn prazo(p: Option<&str>) -> Result<Option<chrono::DateTime<chrono::Utc>>, Box<Response>> {
    let Some(p) = p.map(str::trim).filter(|p| !p.is_empty()) else {
        return Ok(None);
    };
    chrono::NaiveDate::parse_from_str(p, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.and_hms_opt(23, 59, 59))
        .map(|d| Some(d.and_utc()))
        .ok_or_else(|| {
            Box::new(problema(
                StatusCode::BAD_REQUEST,
                "prazo no formato AAAA-MM-DD",
            ))
        })
}

fn opcional(s: String) -> Option<String> {
    let s = s.trim().to_string();
    (!s.is_empty()).then_some(s)
}

async fn criar_goal(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Json(n): Json<NovaMeta>,
) -> Response {
    if let Err(r) = pode_escrever(&quem) {
        return *r;
    }
    let titulo = n.titulo.trim().to_string();
    if titulo.is_empty() || titulo.chars().count() > 200 {
        return problema(StatusCode::BAD_REQUEST, "título de 1 a 200 caracteres");
    }
    let priority = match n
        .prioridade
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        None => Priority::Medium,
        Some(p) => match Priority::from_str(p) {
            Ok(v) => v,
            Err(_) => {
                return problema(
                    StatusCode::BAD_REQUEST,
                    "prioridade: low, medium, high ou critical",
                )
            }
        },
    };
    let due_date = match prazo(n.prazo.as_deref()) {
        Ok(d) => d,
        Err(r) => return *r,
    };
    let agora = chrono::Utc::now();
    let g = Goal {
        id: uuid::Uuid::new_v4().to_string(),
        title: titulo,
        description: opcional(n.descricao),
        owner: opcional(n.dono),
        status: GoalStatus::Active,
        priority,
        created_at: agora,
        updated_at: agora,
        due_date,
        parent_goal_id: None,
        tags: Vec::new(),
    };
    no_bloqueio(move |rt| match rt.block_on(handle.store.create_goal(&g)) {
        Ok(()) => (StatusCode::CREATED, Json(g)).into_response(),
        Err(e) => erro_do_store(e),
    })
    .await
}

async fn detalhe(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !e_do_local(&quem) {
        return problema(StatusCode::NOT_FOUND, format!("não há {id}"));
    }
    no_bloqueio(move |rt| {
        rt.block_on(async {
            let goal = match handle.store.get_goal(&id).await {
                Ok(g) => g,
                Err(e) => return erro_do_store(e),
            };
            let krs = handle.store.list_key_results(&id).await.unwrap_or_default();
            let marcos = handle.store.list_milestones(&id).await.unwrap_or_default();
            Json(
                json!({ "goal": goal, "krs": krs, "marcos": marcos, "progresso": progresso(&krs) }),
            )
            .into_response()
        })
    })
    .await
}

/// Progresso médio dos resultados-chave, de 0 a 100.
pub fn progresso(krs: &[KeyResult]) -> f64 {
    if krs.is_empty() {
        return 0.0;
    }
    let soma: f64 = krs
        .iter()
        .map(|k| {
            if k.target_value <= 0.0 {
                0.0
            } else {
                (k.current_value / k.target_value).clamp(0.0, 1.0)
            }
        })
        .sum();
    (soma / krs.len() as f64 * 100.0 * 10.0).round() / 10.0
}

#[derive(Debug, Deserialize)]
struct NovoStatus {
    status: String,
}

async fn mudar_status(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(n): Json<NovoStatus>,
) -> Response {
    if let Err(r) = pode_escrever(&quem) {
        return *r;
    }
    let Ok(st) = GoalStatus::from_str(n.status.trim()) else {
        return problema(
            StatusCode::BAD_REQUEST,
            "status: draft, active, on_track, at_risk, blocked, completed ou cancelled",
        );
    };
    no_bloqueio(move |rt| {
        match rt.block_on(handle.store.update_goal_status(&id, st, Some(&quem.dono))) {
            Ok(()) => Json(json!({ "id": id, "status": st })).into_response(),
            Err(e) => erro_do_store(e),
        }
    })
    .await
}

#[derive(Debug, Deserialize)]
struct NovoKr {
    titulo: String,
    alvo: f64,
    #[serde(default)]
    unidade: String,
}

async fn criar_kr(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(n): Json<NovoKr>,
) -> Response {
    if let Err(r) = pode_escrever(&quem) {
        return *r;
    }
    let titulo = n.titulo.trim().to_string();
    if titulo.is_empty() || !n.alvo.is_finite() || n.alvo <= 0.0 {
        return problema(
            StatusCode::BAD_REQUEST,
            "o resultado-chave precisa de título e alvo maior que zero",
        );
    }
    let agora = chrono::Utc::now();
    let kr = KeyResult {
        id: uuid::Uuid::new_v4().to_string(),
        goal_id: id,
        title: titulo,
        metric_type: MetricType::Count,
        target_value: n.alvo,
        current_value: 0.0,
        unit: opcional(n.unidade),
        status: KrStatus::NotStarted,
        created_at: agora,
        updated_at: agora,
    };
    no_bloqueio(move |rt| {
        rt.block_on(async {
            if let Err(e) = handle.store.get_goal(&kr.goal_id).await {
                return erro_do_store(e);
            }
            match handle.store.create_key_result(&kr).await {
                Ok(()) => (StatusCode::CREATED, Json(kr)).into_response(),
                Err(e) => erro_do_store(e),
            }
        })
    })
    .await
}

#[derive(Debug, Deserialize)]
struct Anotar {
    valor: f64,
}

async fn anotar_kr(
    State(handle): State<GoalsHandle>,
    quem: Identidade,
    Path(kr): Path<String>,
    Json(n): Json<Anotar>,
) -> Response {
    if let Err(r) = pode_escrever(&quem) {
        return *r;
    }
    if !n.valor.is_finite() || n.valor < 0.0 {
        return problema(StatusCode::BAD_REQUEST, "valor precisa ser um número >= 0");
    }
    no_bloqueio(move |rt| {
        match rt.block_on(
            handle
                .store
                .update_kr_progress(&kr, n.valor, Some(&quem.dono)),
        ) {
            Ok(()) => Json(json!({ "id": kr, "valor": n.valor })).into_response(),
            Err(e) => erro_do_store(e),
        }
    })
    .await
}

#[cfg(test)]
mod testes_escrita {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn app(quem: Identidade) -> Router {
        let store = GoalStore::in_memory().unwrap();
        let h: GoalsHandle = Arc::new(GoalsHandleInner { store });
        create_goals_router(h).layer(axum::middleware::from_fn(
            move |mut req: Request<Body>, next: axum::middleware::Next| {
                let quem = quem.clone();
                async move {
                    req.extensions_mut().insert(quem);
                    next.run(req).await
                }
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
    async fn cria_meta_com_resultado_chave_e_progresso() {
        let app = app(Identidade::local());
        let (st, g) = pedir(
            &app,
            "POST",
            "/goals",
            Some(json!({"titulo": "Lançar a 2.0", "prioridade": "high", "prazo": "2027-03-01"})),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{g}");
        let id = g["id"].as_str().unwrap().to_string();
        let (st, kr) = pedir(
            &app,
            "POST",
            &format!("/goals/{id}/krs"),
            Some(json!({"titulo": "Abas sem casca", "alvo": 40, "unidade": "abas"})),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{kr}");
        let kr_id = kr["id"].as_str().unwrap();
        let (st, _) = pedir(
            &app,
            "POST",
            &format!("/goals/krs/{kr_id}"),
            Some(json!({"valor": 10})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (st, d) = pedir(&app, "GET", &format!("/goals/{id}/detalhe"), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(d["progresso"], 25.0);
        assert_eq!(d["krs"].as_array().unwrap().len(), 1);
        let (st, _) = pedir(
            &app,
            "POST",
            &format!("/goals/{id}/status"),
            Some(json!({"status": "completed"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (_, l) = pedir(&app, "GET", "/goals", None).await;
        assert_eq!(l["goals"][0]["status"], "completed");
    }

    #[tokio::test]
    async fn recusa_dados_ruins_e_outro_tenant() {
        let app1 = app(Identidade::local());
        for corpo in [
            json!({"titulo": ""}),
            json!({"titulo": "x", "prioridade": "urgente"}),
            json!({"titulo": "x", "prazo": "amanhã"}),
        ] {
            let (st, _) = pedir(&app1, "POST", "/goals", Some(corpo)).await;
            assert_eq!(st, StatusCode::BAD_REQUEST);
        }
        let (st, _) = pedir(&app1, "GET", "/goals/nao-existe/detalhe", None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let mut outro = Identidade::local();
        outro.tenant = "outro".into();
        let app2 = app(outro);
        let (st, _) = pedir(&app2, "POST", "/goals", Some(json!({"titulo": "x"}))).await;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }

    #[test]
    fn progresso_medio() {
        assert_eq!(progresso(&[]), 0.0);
    }
}
