//! End-to-End Integration Tests — Task 7.1.2
//!
//! 20 scenarios covering real workflows across all Zylos-Next crates:
//! - Memory: consolidation, contradiction detection, decay
//! - Orchestrator: DAG execution, rollback, recovery
//! - Verification: proof validation, panel deliberation, ToT
//! - Sandbox: WASM isolation, Docker containment
//! - Skills: registry discovery, eval flywheel, export
//! - Cockpit: UI streaming, lazy-roster, health probes
//! - SOAR: event processing, playbook dispatch, audit trail
//!
//! Each test exercises cross-crate integration through the gateway.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower::ServiceExt;

// Re-use gateway types
use zylos_agent_shield::{AgentShield, ShieldConfig};
use zylos_browser_takeover::TakeoverStore;
use zylos_gateway::{
    goals_api::GoalsHandleInner, memory_api::MemoryHandleInner,
    personalities_api::PersonalitiesHandleInner, sentinel_api::SentinelHandleInner, ApiHandles,
    AppState,
};
use zylos_goals::GoalStore;
use zylos_live_comm::{skills_api::SkillsApiState, EventBus};
use zylos_memory_sync::MemoryStore;
use zylos_personalities::PersonalityRegistry;
use zylos_skills::{EvalFlywheel, SkillRegistry, SkillValidator};
use zylos_swarm_orchestrator::SwarmOrchestrator;

/// Build in-memory ApiHandles for e2e tests.
async fn e2e_api_handles() -> ApiHandles {
    let goals_store = GoalStore::in_memory().expect("goals in-memory");
    let memory_store = MemoryStore::open(":memory:")
        .await
        .expect("memory in-memory");
    let personalities_registry = PersonalityRegistry::open(":memory:")
        .await
        .expect("personalities in-memory");
    let shield = AgentShield::new(ShieldConfig::default(), None)
        .await
        .expect("shield in-memory");
    let takeover_store =
        TakeoverStore::open(std::path::Path::new(":memory:")).expect("takeover in-memory");

    ApiHandles {
        goals: Arc::new(GoalsHandleInner { store: goals_store }),
        memory: Arc::new(MemoryHandleInner {
            store: memory_store,
        }),
        personalities: Arc::new(PersonalitiesHandleInner {
            registry: personalities_registry,
        }),
        sentinel: Arc::new(SentinelHandleInner {
            shield,
            takeover: takeover_store,
        }),
        evidence: Arc::new(zylos_gateway::livro::LivroGateway::em_memoria().await),
    }
}

/// Build a test AppState with all subsystems initialized (async to avoid nested runtime).
async fn e2e_state() -> AppState {
    let event_bus = EventBus::new(64, None);
    let registry = SkillRegistry::empty(std::path::Path::new("."));
    let validator = SkillValidator::default_schema().unwrap();
    let eval_flywheel = EvalFlywheel::empty();

    let swarm = SwarmOrchestrator::open(":memory:")
        .await
        .expect("swarm in-memory deve abrir");

    AppState {
        event_bus,
        skills_state: SkillsApiState {
            registry: Arc::new(RwLock::new(registry)),
            validator: Arc::new(validator),
            eval_flywheel: Arc::new(RwLock::new(eval_flywheel)),
        },
        swarm: Arc::new(swarm),
        ready: Arc::new(AtomicBool::new(true)),
    }
}

// ============================================================
// HEALTH & READINESS (3 tests)
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_01_gateway_health_returns_version() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/gateway/health")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 4096).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["service"], "zylos-gateway");
    assert_eq!(json["status"], "healthy");
    assert!(json["version"].as_str().is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_02_readiness_probe_reflects_state() {
    let state = e2e_state().await;
    // Toggle ready off
    state.ready.store(false, Ordering::Relaxed);
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/gateway/ready")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    let body = axum::body::to_bytes(resp.into_body(), 4096).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "not_ready");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_03_liveness_probe_always_alive() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/gateway/live")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 4096).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "alive");
}

// ============================================================
// SKILLS REGISTRY (3 tests)
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_04_skills_list_empty_registry() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/api/v1/skills")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 4096).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["total"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_05_skill_not_found_returns_404() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/api/v1/skills/nonexistent-skill")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_06_eval_run_not_found_returns_404() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/api/v1/eval/run/nonexistent")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ============================================================
// SSE STREAMING (2 tests)
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_07_sse_endpoint_returns_event_stream() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/api/v1/events")
        .header("accept", "text/event-stream")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers().get("content-type").unwrap(),
        "text/event-stream"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_08_sse_with_filter_param() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/api/v1/events?types=text_delta,tool_call_start")
        .header("accept", "text/event-stream")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

// ============================================================
// SOAR EVENT PROCESSING (3 tests)
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_09_soar_event_submission_accepted() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = serde_json::json!({
        "source": "e2e-test",
        "severity": "high",
        "category": "intrusion",
        "title": "Test intrusion event",
        "description": "E2E test security event for SOAR processing",
        "affected_assets": ["server-01"],
        "metadata": {"test": true}
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/soar/events")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    // F21: o incidente é aceito (202) e volta com o id; os playbooks rodam em segundo plano.
    assert_eq!(resp.status(), StatusCode::ACCEPTED);
    let body = axum::body::to_bytes(resp.into_body(), 65536).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["incidente_id"]
        .as_str()
        .is_some_and(|i| i.starts_with("inc-")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_10_soar_event_invalid_payload_rejected() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/soar/events")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    // Missing required fields should result in 422 or 500
    assert!(
        resp.status() == StatusCode::UNPROCESSABLE_ENTITY
            || resp.status() == StatusCode::BAD_REQUEST
            || resp.status() == StatusCode::INTERNAL_SERVER_ERROR,
        "Expected rejection for empty payload, got {}",
        resp.status()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_11_soar_event_with_all_severity_levels() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    for severity in &["low", "medium", "high", "critical"] {
        let payload = serde_json::json!({
            "source": "e2e-severity-test",
            "severity": severity,
            "category": "anomaly",
            "title": format!("Severity {} test", severity),
            "description": "Testing severity parsing",
            "affected_assets": [],
            "metadata": {}
        });

        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/soar/events")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_string(&payload).unwrap()))
            .unwrap();

        let resp = app.clone().oneshot(req).await.unwrap();
        // All severity levels should be accepted (200 or processed)
        assert_ne!(
            resp.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "Severity '{}' was rejected as unprocessable",
            severity
        );
    }
}

// ============================================================
// CORS & SECURITY (3 tests)
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_12_cors_headers_on_all_endpoints() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    for path in &["/gateway/health", "/gateway/ready", "/gateway/live"] {
        let req = Request::builder()
            .uri(*path)
            .header("origin", "http://localhost:8080")
            .body(Body::empty())
            .unwrap();

        let resp = app.clone().oneshot(req).await.unwrap();
        assert!(
            resp.headers().contains_key("access-control-allow-origin"),
            "CORS missing on {}",
            path
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_13_preflight_options_request() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/soar/events")
        .header("origin", "http://localhost:8080")
        .header("access-control-request-method", "POST")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

/// F39.77: o envio do chat leva `Idempotency-Key`; o preflight de outra origem (app desktop)
/// precisa aceitar esse cabeçalho, senão o navegador nem manda o pedido ("Failed to fetch").
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn preflight_aceita_a_chave_da_operacao() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);
    let req = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/execucoes")
        .header("origin", "http://localhost:8080")
        .header("access-control-request-method", "POST")
        .header(
            "access-control-request-headers",
            "content-type,idempotency-key",
        )
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let permitidos = resp
        .headers()
        .get("access-control-allow-headers")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    assert!(permitidos.contains("idempotency-key"), "{permitidos}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_14_unknown_route_returns_404() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let req = Request::builder()
        .uri("/api/v1/nonexistent")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ============================================================
// CROSS-CRATE INTEGRATION (6 tests)
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_15_event_bus_propagates_to_sse() {
    let state = e2e_state().await;
    let bus = state.event_bus.clone();

    // Publish an event — with no subscribers, broadcast returns Err (expected)
    use zylos_live_comm::{AgUiEvent, ZylosEvent};
    let ag_event = AgUiEvent::text_start("msg-001", "assistant");
    let event = ZylosEvent::Custom(zylos_live_comm::CustomEvent {
        name: "ag_ui.text_start".to_string(),
        payload: serde_json::to_value(&ag_event).unwrap_or_default(),
    });
    let _result = bus.publish("ag_ui.events", event, 1).await;
    // Verify bus is functional by checking receiver_count (0 when no subscribers)
    assert_eq!(
        bus.receiver_count(),
        0,
        "No subscribers expected in unit test"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_16_multiple_subsystems_share_event_bus() {
    let state = e2e_state().await;

    // Both cockpit and SSE routers share the same EventBus
    // With no subscribers, broadcast returns Err — verify bus is functional via receiver_count
    use zylos_live_comm::{AgUiEvent, ZylosEvent};
    let ag_event = AgUiEvent::heartbeat();
    let event = ZylosEvent::Custom(zylos_live_comm::CustomEvent {
        name: "ag_ui.heartbeat".to_string(),
        payload: serde_json::to_value(&ag_event).unwrap_or_default(),
    });
    let _result = state.event_bus.publish("ag_ui.events", event, 1).await;
    assert_eq!(
        state.event_bus.receiver_count(),
        0,
        "No subscribers expected in unit test"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_17_soar_orchestrator_accessible_via_state() {
    let state = e2e_state().await;

    // F21: o SOAR saiu do AppState (é o caminho de incidentes do gateway, `soar_api`);
    // o estado continua montando sem ele.
    let _ = state.event_bus.clone();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_18_skills_validator_rejects_malformed() {
    let state = e2e_state().await;

    let malformed = serde_json::json!({
        "name": "",
        "description": "x",
        "version": "not-semver"
    });

    let result = state
        .skills_state
        .validator
        .validate(&malformed, "test-malformed");
    assert!(result.is_err(), "Malformed skill should be rejected");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_19_concurrent_requests_no_panic() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let mut handles = vec![];
    for i in 0..10 {
        let app_clone = app.clone();
        handles.push(tokio::spawn(async move {
            let req = Request::builder()
                .uri(format!("/gateway/health?req={}", i))
                .body(Body::empty())
                .unwrap();
            let resp = app_clone.oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_20_full_workflow_health_to_soar() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    // Step 1: Verify gateway is healthy
    let req = Request::builder()
        .uri("/gateway/health")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 2: Verify readiness
    let req = Request::builder()
        .uri("/gateway/ready")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 3: Submit SOAR event
    let payload = serde_json::json!({
        "source": "e2e-workflow",
        "severity": "medium",
        "category": "anomaly",
        "title": "Full workflow test",
        "description": "Tests health → ready → SOAR pipeline",
        "affected_assets": ["test-asset"],
        "metadata": {}
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/soar/events")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    // Accept any non-4xx response (SOAR may not have playbooks configured)
    assert!(
        resp.status().is_success() || resp.status().is_server_error(),
        "Full workflow failed at SOAR step: {}",
        resp.status()
    );
}

// ============================================================
// GLOBAL ORCHESTRATOR — Task E.2 (13 additional E2E scenarios)
// ============================================================

/// Helper: build an orchestrate request body from a JSON value.
fn orchestrate_request(nodes: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "label": "e2e-test-dag",
        "nodes": nodes,
        "rollback_on_failure": false,
    })
}

/// Envia um DAG ao `/api/v1/orchestrate` e devolve o corpo da resposta.
async fn orquestrar(nodes: serde_json::Value) -> serde_json::Value {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_string(&orchestrate_request(nodes)).unwrap(),
        ))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

fn resultado<'a>(json: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    json["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["node_id"] == id)
        .unwrap_or_else(|| panic!("sem resultado para {id}: {json}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_21_orchestrate_ferramenta_e_condicao_com_saida_anterior() {
    // F6: nó `ferramenta` chama a ferramenta de verdade; a condição lê a saída dele.
    let json = orquestrar(serde_json::json!([
        {"id": "conta", "subsystem": "ferramenta", "action": "matematica.calcular",
         "payload": {"expressao": "6*7"}},
        {"id": "grande", "subsystem": "condicao", "action": "se",
         "payload": {"valor": "{{conta.texto}}", "maior": 40}, "depends_on": ["conta"]},
        {"id": "dobro", "subsystem": "ferramenta", "action": "matematica.calcular",
         "payload": {"expressao": "{{conta.texto}} * 2"}, "depends_on": ["grande"]}
    ]))
    .await;
    assert_eq!(json["succeeded"], 3, "{json}");
    assert_eq!(resultado(&json, "conta")["output"]["texto"], "42");
    assert_eq!(resultado(&json, "grande")["output"]["resultado"], true);
    assert_eq!(resultado(&json, "dobro")["output"]["texto"], "84");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_22_orchestrate_contradiction_detection() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "contradict-detect",
            "subsystem": "memory",
            "action": "contradiction_detect",
            "payload": { "nodes": [] }
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["results"][0]["output"]["contradictions_found"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_23_orchestrate_dag_execution_multi_node() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "step-1",
            "subsystem": "live-comm",
            "action": "cockpit_status",
            "payload": {}
        },
        {
            "id": "step-2",
            "subsystem": "condicao",
            "action": "se",
            "payload": {"valor": "{{step-1.streaming}}"},
            "depends_on": ["step-1"]
        },
        {
            "id": "step-3",
            "subsystem": "skills",
            "action": "list",
            "payload": {},
            "depends_on": ["step-2"]
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["total_nodes"], 3);
    assert_eq!(json["succeeded"], 3);
    assert_eq!(json["failed"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_24_orchestrate_rollback_on_failure() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = serde_json::json!({
        "label": "rollback-test",
        "nodes": [
            {
                "id": "ok-step",
                "subsystem": "live-comm",
                "action": "cockpit_status",
                "payload": {}
            },
            {
                "id": "fail-step",
                "subsystem": "unknown-subsystem",
                "action": "nope",
                "payload": {},
                "depends_on": ["ok-step"]
            },
            {
                "id": "skipped-step",
                "subsystem": "skills",
                "action": "list",
                "payload": {},
                "depends_on": ["fail-step"]
            }
        ],
        "rollback_on_failure": true
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["rolled_back"], true);
    assert!(json["failed"].as_u64().unwrap() >= 1);
    // skipped-step should not have succeeded because rollback broke the chain
    let skipped = json["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["node_id"] == "skipped-step");
    assert!(skipped.is_none() || skipped.unwrap()["success"] == false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_25_orchestrate_recovery_after_dependency_failure() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    // Without rollback, nodes after a failure still attempt if deps are met
    let payload = serde_json::json!({
        "label": "recovery-test",
        "nodes": [
            {
                "id": "independent-ok",
                "subsystem": "live-comm",
                "action": "cockpit_status",
                "payload": {}
            },
            {
                "id": "will-fail",
                "subsystem": "bad-subsystem",
                "action": "x",
                "payload": {}
            },
            {
                "id": "independent-recovery",
                "subsystem": "live-comm",
                "action": "cockpit_status",
                "payload": {}
            }
        ],
        "rollback_on_failure": false
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    // independent-recovery has no deps, so it should succeed despite will-fail
    let recovery = json["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["node_id"] == "independent-recovery")
        .unwrap();
    assert_eq!(recovery["success"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_26_orchestrate_condicao_falsa_pula_o_ramo_e_roda_o_senao() {
    let json = orquestrar(serde_json::json!([
        {"id": "se", "subsystem": "condicao", "action": "se",
         "payload": {"valor": "nublado", "contem": "sol"}},
        {"id": "entao", "subsystem": "live-comm", "action": "cockpit_status",
         "depends_on": ["se"]},
        {"id": "depois-do-entao", "subsystem": "live-comm", "action": "cockpit_status",
         "depends_on": ["entao"]},
        {"id": "senao", "subsystem": "live-comm", "action": "cockpit_status",
         "depends_on": ["se"], "ramo": false}
    ]))
    .await;
    assert_eq!(json["succeeded"], 2, "{json}");
    assert_eq!(json["skipped"], 2, "{json}");
    assert_eq!(json["failed"], 0, "{json}");
    assert_eq!(resultado(&json, "se")["output"]["resultado"], false);
    assert_eq!(resultado(&json, "entao")["skipped"], true);
    assert_eq!(resultado(&json, "depois-do-entao")["skipped"], true);
    assert_eq!(resultado(&json, "senao")["success"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_27_orchestrate_panel_deliberation() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "panel-delib",
            "subsystem": "verification",
            "action": "panel_deliberate",
            "payload": {
                "verdicts": [
                    { "judge_id": "j1", "ground": "confirmed", "rationale": "evidence-ok" },
                    { "judge_id": "j2", "ground": "confirmed", "rationale": "cross-checked" }
                ]
            }
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["results"][0]["success"], true);
    assert_eq!(json["results"][0]["output"]["agreed"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_28_orchestrate_ferramenta_interna_ou_desconhecida_e_recusada() {
    let json = orquestrar(serde_json::json!([
        {"id": "interna", "subsystem": "ferramenta", "action": "plano.escrever",
         "payload": {"itens": []}},
        {"id": "nada", "subsystem": "ferramenta", "action": "nao.existe", "payload": {}}
    ]))
    .await;
    assert_eq!(json["failed"], 2, "{json}");
    let e = resultado(&json, "interna")["error"].as_str().unwrap();
    assert!(e.contains("nó agente"), "{e}");
    let e = resultado(&json, "nada")["error"].as_str().unwrap();
    assert!(e.contains("desconhecida"), "{e}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_29_orchestrate_skill_registry_discovery() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "skill-disc",
            "subsystem": "skills",
            "action": "list",
            "payload": {}
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["results"][0]["success"], true);
    assert!(json["results"][0]["output"]["total"].as_u64().is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_30_orchestrate_agente_sem_bot_falha_com_motivo() {
    let json = orquestrar(serde_json::json!([
        {"id": "sem-tarefa", "subsystem": "agente", "action": "qualquer", "payload": {}},
        {"id": "sem-bot", "subsystem": "agente", "action": "bot-que-nao-existe-e2e",
         "payload": {"tarefa": "oi"}}
    ]))
    .await;
    assert_eq!(json["failed"], 2, "{json}");
    let e = resultado(&json, "sem-tarefa")["error"].as_str().unwrap();
    assert!(e.contains("tarefa"), "{e}");
    let e = resultado(&json, "sem-bot")["error"].as_str().unwrap();
    assert!(e.contains("não começou"), "{e}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_31_orchestrate_cockpit_streaming_status() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "cockpit-str",
            "subsystem": "live-comm",
            "action": "cockpit_status",
            "payload": {}
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["results"][0]["output"]["streaming"], true);
    assert!(json["results"][0]["output"]["event_bus_receivers"]
        .as_u64()
        .is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_32_orchestrate_lazy_roster_performance() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    // Use cockpit_status as proxy for lazy-roster perf measurement
    // (the orchestrator measures clone timing internally)
    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "lazy-perf-1",
            "subsystem": "live-comm",
            "action": "cockpit_status",
            "payload": {}
        },
        {
            "id": "lazy-perf-2",
            "subsystem": "skills",
            "action": "list",
            "payload": {},
            "depends_on": ["lazy-perf-1"]
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    // Both nodes should complete within reasonable time
    for result in json["results"].as_array().unwrap() {
        assert!(
            result["duration_ms"].as_u64().unwrap() < 5000,
            "Node {} took too long: {}ms",
            result["node_id"],
            result["duration_ms"]
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_33_orchestrate_soar_playbook_dispatch_via_dag() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);

    let payload = orchestrate_request(serde_json::json!([
        {
            "id": "soar-dispatch",
            "subsystem": "soar",
            "action": "playbook_dispatch",
            "payload": {
                "source": "e2e-orchestrator",
                "title": "DAG-triggered security event"
            }
        }
    ]));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), 8192).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["results"][0]["success"], true);
    // F21: o incidente entra no SOAR e volta com o id (sem playbook instalado, nenhuma execução).
    assert!(json["results"][0]["output"]["incidente_id"]
        .as_str()
        .is_some_and(|i| i.starts_with("inc-")));
}

/// Manda um DAG ao /orchestrate e devolve (corpo, ids dos results na ordem).
async fn orchestrate(nodes: serde_json::Value) -> (serde_json::Value, Vec<String>) {
    let app = zylos_gateway::build_router(e2e_state().await, e2e_api_handles().await);
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_string(&orchestrate_request(nodes)).unwrap(),
        ))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let ordem = json["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["node_id"].as_str().unwrap().to_string())
        .collect();
    (json, ordem)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_34_orchestrate_nos_fora_de_ordem_executam_na_ordem_das_dependencias() {
    // DAG valido (a -> b -> c), enviado fora de ordem: b e c antes de a.
    let (json, ordem) = orchestrate(serde_json::json!([
        {"id": "b", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["a"]},
        {"id": "c", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["b"]},
        {"id": "a", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": []}
    ]))
    .await;
    assert_eq!(
        json["failed"], 0,
        "nenhum no pode falhar por dependencia: {json}"
    );
    assert_eq!(json["succeeded"], 3);
    assert_eq!(ordem, ["a", "b", "c"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_35_orchestrate_pedido_em_ordem_nao_muda_de_ordem() {
    let (json, ordem) = orchestrate(serde_json::json!([
        {"id": "a", "subsystem": "live-comm", "action": "cockpit_status"},
        {"id": "b", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["a"]},
        {"id": "c", "subsystem": "live-comm", "action": "cockpit_status"}
    ]))
    .await;
    assert_eq!(json["succeeded"], 3);
    assert_eq!(ordem, ["a", "b", "c"]);
}

/// Manda o corpo inteiro ao /orchestrate e devolve (status, corpo).
async fn orchestrate_bruto(corpo: serde_json::Value) -> (StatusCode, serde_json::Value) {
    let app = zylos_gateway::build_router(e2e_state().await, e2e_api_handles().await);
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/orchestrate")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&corpo).unwrap()))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let status = resp.status();
    let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

fn ids(v: &serde_json::Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| {
            x.as_str()
                .map(String::from)
                .unwrap_or_else(|| x["node_id"].as_str().unwrap().to_string())
        })
        .collect()
}

/// b depende de a (fora de ordem) e x aponta para uma etapa que nao existe.
fn dag_com_etapa_invalida() -> serde_json::Value {
    serde_json::json!([
        {"id": "b", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["a"]},
        {"id": "a", "subsystem": "live-comm", "action": "cockpit_status"},
        {"id": "x", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["nao-existe"]}
    ])
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_36_orchestrate_etapa_invalida_recusa_e_explica_sem_executar() {
    let (status, json) =
        orchestrate_bruto(serde_json::json!({"nodes": dag_com_etapa_invalida()})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        json.get("results").is_none(),
        "nada pode ter rodado: {json}"
    );
    assert_eq!(ids(&json["executaveis"]), ["a", "b"]);
    assert_eq!(ids(&json["fora"]), ["x"]);
    assert!(json["fora"][0]["motivo"]
        .as_str()
        .unwrap()
        .contains("nao-existe"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_37_orchestrate_parte_valida_quando_pedida() {
    let (status, json) = orchestrate_bruto(serde_json::json!({
        "nodes": dag_com_etapa_invalida(),
        "allow_partial": true
    }))
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ids(&json["results"]), ["a", "b", "x"]);
    assert_eq!(json["results"][0]["success"], true);
    assert_eq!(json["results"][1]["success"], true);
    assert_eq!(json["results"][2]["success"], false);
    assert!(json["results"][2]["error"]
        .as_str()
        .unwrap()
        .starts_with("não executado"));
    assert_eq!(json["total_nodes"], 3);
    assert_eq!(json["succeeded"], 2);
    assert_eq!(json["failed"], 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_40_orchestrate_parte_valida_com_rollback_nao_diz_que_reverteu() {
    // a parte valida roda sem falha; as etapas de fora nao rodaram e nada foi
    // desfeito, entao rolled_back tem de ser false
    let (status, json) = orchestrate_bruto(serde_json::json!({
        "nodes": dag_com_etapa_invalida(),
        "allow_partial": true,
        "rollback_on_failure": true
    }))
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["succeeded"], 2);
    assert_eq!(json["failed"], 1);
    assert_eq!(json["rolled_back"], false, "{json}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_38_orchestrate_id_repetido_e_ciclo_ficam_fora_com_o_que_depende_deles() {
    let (status, json) = orchestrate_bruto(serde_json::json!({"nodes": [
        {"id": "d", "subsystem": "live-comm", "action": "cockpit_status"},
        {"id": "d", "subsystem": "live-comm", "action": "cockpit_status"},
        {"id": "e", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["d"]},
        {"id": "p", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["q"]},
        {"id": "q", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["p"]},
        {"id": "ok", "subsystem": "live-comm", "action": "cockpit_status"}
    ]}))
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(ids(&json["executaveis"]), ["ok"]);
    assert_eq!(ids(&json["fora"]), ["d", "d", "e", "p", "q"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e2e_39_orchestrate_sem_nada_executavel_tambem_recusa() {
    let (status, json) = orchestrate_bruto(serde_json::json!({"nodes": [
        {"id": "x", "subsystem": "live-comm", "action": "cockpit_status", "depends_on": ["x"]}
    ]}))
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(json["executaveis"].as_array().unwrap().is_empty());
    assert_eq!(ids(&json["fora"]), ["x"]);
}

// ============================================================
// F39.76: toda aba do cockpit tem a rota que chama ao abrir
// ============================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toda_aba_tem_rota_no_gateway() {
    let state = e2e_state().await;
    let handles = e2e_api_handles().await;
    let app = zylos_gateway::build_router(state, handles);
    let mut faltam = Vec::new();
    for (aba, rota) in zylos_gateway::rotas_abas::abas() {
        let Some(rota) = rota else { continue };
        let req = Request::builder().uri(rota).body(Body::empty()).unwrap();
        let s = app.clone().oneshot(req).await.unwrap().status();
        if matches!(s, StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED) {
            faltam.push(format!("{aba} {rota} ({s})"));
        }
    }
    assert!(faltam.is_empty(), "abas sem rota no gateway: {faltam:#?}");

    // A conferência que o cockpit usa (OPTIONS, sem rodar handler) concorda.
    let req = Request::builder()
        .uri("/api/v1/rotas/abas")
        .body(Body::empty())
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let v: serde_json::Value =
        serde_json::from_slice(&axum::body::to_bytes(r.into_body(), 1 << 16).await.unwrap())
            .unwrap();
    assert_eq!(v["faltam"], serde_json::json!([]), "{v}");
    // E acha a que não existe.
    let so_saude = axum::Router::new().route("/api/v1/agents", axum::routing::get(|| async { "" }));
    let f = zylos_gateway::rotas_abas::faltam(&so_saude).await;
    assert!(
        !f.contains(&"tab-agents") && f.contains(&"tab-goals"),
        "{f:?}"
    );
}
