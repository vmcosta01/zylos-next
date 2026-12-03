//! zylos-daemon — Background service for Zylos-Next agent lifecycle management.
//!
//! Runs as a system service (systemd/launchd/Windows Service) and manages:
//! - Agent process spawning and supervision
//! - Health monitoring and auto-restart
//! - Log aggregation and rotation
//! - Graceful shutdown coordination
//!
//! # Architecture
//!
//! ```text
//! zylos-daemon
//!   +-- supervisor       # Process tree management
//!   +-- health_monitor   # Periodic health checks
//!   +-- log_aggregator   # Structured log collection
//!   +-- shutdown_coord   # SIGTERM/SIGINT handling
//! ```

mod local_guard;

use anyhow::{Context, Result};
use axum::{extract::State, response::Json};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::signal;
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

/// Zylos-Next Daemon — background agent lifecycle manager.
#[derive(Parser)]
#[command(name = "zylos-daemon", version, about = "Zylos-Next Daemon")]
struct Args {
    /// Path to daemon configuration (TOML)
    #[arg(
        long,
        env = "ZYLOS_DAEMON_CONFIG",
        default_value = "/etc/zylos/daemon.toml"
    )]
    config: PathBuf,

    /// Run in foreground (don't daemonize)
    #[arg(long)]
    foreground: bool,

    /// Override listen address for health endpoint
    #[arg(long, env = "ZYLOS_DAEMON_HEALTH_ADDR")]
    health_addr: Option<String>,
}

/// Daemon configuration loaded from TOML.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DaemonConfig {
    /// Address for the internal health/metrics HTTP server
    #[serde(default = "default_health_addr")]
    health_addr: String,

    /// How often to check agent health (seconds)
    #[serde(default = "default_health_interval")]
    health_interval_secs: u64,

    /// Maximum restart attempts before marking agent as failed
    #[serde(default = "default_max_restarts")]
    max_restarts: u32,

    /// Directory containing agent specifications
    #[serde(default = "default_agents_dir")]
    agents_dir: PathBuf,

    /// Directory for daemon state persistence
    #[serde(default = "default_state_dir")]
    state_dir: PathBuf,
}

fn default_health_addr() -> String {
    "127.0.0.1:9090".into()
}
fn default_health_interval() -> u64 {
    30
}
fn default_max_restarts() -> u32 {
    5
}
fn default_agents_dir() -> PathBuf {
    PathBuf::from("/var/lib/zylos/agents")
}
fn default_state_dir() -> PathBuf {
    PathBuf::from("/var/lib/zylos/daemon")
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            health_addr: default_health_addr(),
            health_interval_secs: default_health_interval(),
            max_restarts: default_max_restarts(),
            agents_dir: default_agents_dir(),
            state_dir: default_state_dir(),
        }
    }
}

/// Runtime state of a managed agent process.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AgentState {
    id: String,
    pid: Option<u32>,
    status: AgentStatus,
    restart_count: u32,
    last_health_check_ms: u64,
    spec_path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum AgentStatus {
    Stopped,
    Starting,
    Running,
    Unhealthy,
    Failed,
    ShuttingDown,
}

/// Shared daemon state protected by RwLock.
type SharedState = Arc<RwLock<HashMap<String, AgentState>>>;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .json()
        .init();

    let args = Args::parse();

    let config = load_config(&args.config).unwrap_or_else(|e| {
        warn!(
            "Failed to load config from {:?}: {}. Using defaults.",
            args.config, e
        );
        DaemonConfig::default()
    });

    let health_addr = args.health_addr.as_deref().unwrap_or(&config.health_addr);

    info!("zylos-daemon starting");
    info!("health endpoint: {}", health_addr);
    info!("agents dir: {:?}", config.agents_dir);
    info!("state dir: {:?}", config.state_dir);

    let state: SharedState = Arc::new(RwLock::new(HashMap::new()));

    // Spawn health monitor
    let health_state = state.clone();
    let health_interval = config.health_interval_secs;
    let max_restarts = config.max_restarts;
    let health_handle = tokio::spawn(async move {
        health_monitor_loop(health_state, health_interval, max_restarts).await;
    });

    // Spawn metrics/health HTTP server
    let metrics_state = state.clone();
    let addr = health_addr.to_string();
    let http_handle = tokio::spawn(async move {
        if let Err(e) = run_health_server(&addr, metrics_state).await {
            error!("Health server failed: {}", e);
        }
    });

    // Wait for shutdown signal
    shutdown_signal().await;
    info!("Shutdown signal received, draining...");

    // Cancel background tasks
    health_handle.abort();
    http_handle.abort();

    // Graceful shutdown of managed agents
    graceful_shutdown(state).await;

    info!("zylos-daemon stopped");
    Ok(())
}

fn load_config(path: &PathBuf) -> Result<DaemonConfig> {
    let content =
        std::fs::read_to_string(path).with_context(|| format!("Cannot read config: {:?}", path))?;
    let config: DaemonConfig = toml::from_str(&content).context("Invalid TOML in daemon config")?;
    Ok(config)
}

async fn health_monitor_loop(state: SharedState, interval_secs: u64, max_restarts: u32) {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(interval_secs));

    loop {
        interval.tick().await;

        let agents = state.read().await;
        for (id, agent) in agents.iter() {
            if agent.status == AgentStatus::Running {
                info!(agent_id = %id, pid = ?agent.pid, "health check OK");
            } else if agent.status == AgentStatus::Unhealthy {
                if agent.restart_count < max_restarts {
                    warn!(agent_id = %id, restart = agent.restart_count + 1, "restarting unhealthy agent");
                } else {
                    error!(agent_id = %id, "agent exceeded max restarts, marking failed");
                }
            }
        }
    }
}

/// As rotas do servidor de saúde, SEM a trava. Rota nova entra aqui: `app()` embrulha
/// tudo isto na trava, então nenhuma rota acrescentada escapa dela.
fn rotas(state: SharedState) -> axum::Router {
    use axum::routing::{get, post};
    use axum::Router;

    Router::new()
        .route("/health", get(health_handler))
        .route("/agents", get(agents_handler))
        .route("/soar/playbooks", get(soar_list_playbooks))
        .route("/soar/events", post(soar_submit_event))
        .with_state(state)
}

/// O roteador que roda em produção: `rotas()` dentro da trava "só desta máquina".
/// Os testes usam esta mesma função.
fn app(state: SharedState) -> axum::Router {
    rotas(state).layer(axum::middleware::from_fn(local_guard::so_desta_maquina))
}

async fn run_health_server(addr: &str, state: SharedState) -> Result<()> {
    let app = app(state);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("Cannot bind health server to {}", addr))?;

    info!("Health server listening on {}", addr);
    axum::serve(listener, app)
        .await
        .context("Health server error")?;
    Ok(())
}

async fn health_handler() -> &'static str {
    "OK"
}

async fn agents_handler(State(state): State<SharedState>) -> Json<HashMap<String, AgentState>> {
    let agents = state.read().await;
    Json(agents.clone())
}

/// List available SOAR playbooks (delegates to gateway or local registry)
async fn soar_list_playbooks() -> Json<serde_json::Value> {
    // In production, this would query the local RunbookRegistry
    // For now, return a placeholder indicating the endpoint is active
    Json(serde_json::json!({
        "playbooks": [],
        "note": "SOAR integration active — playbooks loaded via zylos-gateway"
    }))
}

/// Accept a SOAR event for processing
/// Variável com o token que `POST /soar/events` exige (16 caracteres ou mais). Sem ela, a rota
/// fica desligada: a trava "só desta máquina" protege do navegador, não de outro processo local.
const TOKEN_ENV: &str = "ZYLOS_DAEMON_TOKEN";

/// O pedido traz `Authorization: Bearer <ZYLOS_DAEMON_TOKEN>`? Comparação em tempo constante.
fn token_confere(
    headers: &axum::http::HeaderMap,
) -> Result<(), (axum::http::StatusCode, &'static str)> {
    use axum::http::StatusCode;
    let Some(esperado) = std::env::var(TOKEN_ENV).ok().filter(|t| t.len() >= 16) else {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "defina ZYLOS_DAEMON_TOKEN (16 caracteres ou mais) para ligar esta rota",
        ));
    };
    let veio = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    let (a, b) = (veio.as_bytes(), esperado.as_bytes());
    let mut dif = (a.len() ^ b.len()) as u8;
    for (i, x) in b.iter().enumerate() {
        dif |= x ^ a.get(i).copied().unwrap_or(0);
    }
    if dif == 0 && a.len() == b.len() {
        Ok(())
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            "token do daemon ausente ou errado",
        ))
    }
}

async fn soar_submit_event(
    headers: axum::http::HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if let Err(e) = token_confere(&headers) {
        return e.into_response();
    }
    // Só o tamanho no log: o corpo vem de fora e não deve forjar linhas de log.
    info!(
        bytes = payload.to_string().len(),
        "SOAR event received by daemon"
    );
    Json(serde_json::json!({
        "status": "accepted",
        "event": payload
    }))
    .into_response()
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

async fn graceful_shutdown(state: SharedState) {
    let mut agents = state.write().await;
    for (id, agent) in agents.iter_mut() {
        if agent.status == AgentStatus::Running {
            info!(agent_id = %id, "sending shutdown signal");
            agent.status = AgentStatus::ShuttingDown;
        }
    }

    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    info!("All agents shut down");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_values() {
        let config = DaemonConfig::default();
        assert_eq!(config.health_addr, "127.0.0.1:9090");
        assert_eq!(config.health_interval_secs, 30);
        assert_eq!(config.max_restarts, 5);
    }

    #[test]
    fn agent_status_serialization() {
        let status = AgentStatus::Running;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"Running\"");
    }

    #[test]
    fn agent_state_roundtrip() {
        let state = AgentState {
            id: "test-agent".into(),
            pid: Some(12345),
            status: AgentStatus::Running,
            restart_count: 0,
            last_health_check_ms: 1700000000000,
            spec_path: PathBuf::from("/etc/zylos/agents/test.yaml"),
        };
        let json = serde_json::to_string(&state).unwrap();
        let deserialized: AgentState = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "test-agent");
        assert_eq!(deserialized.pid, Some(12345));
        assert_eq!(deserialized.status, AgentStatus::Running);
    }

    #[test]
    fn parse_cli_defaults() {
        let args = Args::try_parse_from(["zylos-daemon"]).unwrap();
        assert!(!args.foreground);
        assert!(args.health_addr.is_none());
    }

    #[test]
    fn parse_cli_foreground() {
        let args = Args::try_parse_from(["zylos-daemon", "--foreground"]).unwrap();
        assert!(args.foreground);
    }

    #[test]
    fn parse_cli_health_override() {
        let args = Args::try_parse_from(["zylos-daemon", "--health-addr", "0.0.0.0:8080"]).unwrap();
        assert_eq!(args.health_addr.as_deref(), Some("0.0.0.0:8080"));
    }

    // --- trava "só desta máquina": o servidor de saúde recebe pedidos de navegador ---

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    /// Manda um pedido ao roteador real e devolve só o status.
    async fn status(metodo: &str, caminho: &str, cabecalhos: &[(&str, &str)]) -> StatusCode {
        let state: SharedState = Arc::new(RwLock::new(HashMap::new()));
        let mut req = Request::builder().method(metodo).uri(caminho);
        for (k, v) in cabecalhos {
            req = req.header(*k, *v);
        }
        let corpo = if metodo == "POST" {
            Body::from(r#"{"tipo":"teste"}"#)
        } else {
            Body::empty()
        };
        app(state)
            .oneshot(req.body(corpo).unwrap())
            .await
            .unwrap()
            .status()
    }

    const JSON: (&str, &str) = ("content-type", "application/json");

    #[tokio::test]
    async fn post_de_site_de_fora_e_recusado() {
        let s = status(
            "POST",
            "/soar/events",
            &[
                ("host", "127.0.0.1:9090"),
                ("origin", "https://evil.example"),
                JSON,
            ],
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn post_com_origin_null_e_recusado() {
        let s = status(
            "POST",
            "/soar/events",
            &[("host", "127.0.0.1:9090"), ("origin", "null"), JSON],
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn dns_rebinding_e_recusado_em_post_e_em_get() {
        let post = status(
            "POST",
            "/soar/events",
            &[("host", "evil.example:9090"), JSON],
        )
        .await;
        assert_eq!(post, StatusCode::FORBIDDEN);
        let get = status("GET", "/agents", &[("host", "evil.example:9090")]).await;
        assert_eq!(get, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn toda_rota_atual_recusa_host_de_fora() {
        // Rota nova entra em `rotas()` e `app()` a embrulha, então não escapa; este
        // laço confere as rotas de hoje, inclusive o 404 de rota que não existe.
        for (metodo, caminho) in [
            ("GET", "/health"),
            ("GET", "/agents"),
            ("GET", "/soar/playbooks"),
            ("POST", "/soar/events"),
            ("GET", "/nao-existe"),
        ] {
            let s = status(metodo, caminho, &[("host", "evil.example"), JSON]).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{metodo} {caminho} passou");
        }
    }

    #[tokio::test]
    async fn uri_absoluta_de_fora_sem_host_e_recusada() {
        // sem cabeçalho Host, a autoridade da URI decide
        let state: SharedState = Arc::new(RwLock::new(HashMap::new()));
        let req = Request::builder()
            .method("GET")
            .uri("http://evil.example:9090/agents")
            .body(Body::empty())
            .unwrap();
        let s = app(state).oneshot(req).await.unwrap().status();
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn cabecalho_que_nao_e_texto_e_recusado() {
        // bytes fora do ASCII visível: `to_str()` falha e a guarda tem de recusar, não deixar passar
        use axum::http::HeaderValue;
        for (nome, valor) in [
            ("host", &b"localhost\xff"[..]),
            ("origin", &b"http://localhost\xff"[..]),
        ] {
            let state: SharedState = Arc::new(RwLock::new(HashMap::new()));
            let mut req = Request::builder().method("GET").uri("/agents");
            if nome == "origin" {
                req = req.header("host", "127.0.0.1:9090");
            }
            let req = req
                .header(nome, HeaderValue::from_bytes(valor).unwrap())
                .body(Body::empty())
                .unwrap();
            let s = app(state).oneshot(req).await.unwrap().status();
            assert_eq!(s, StatusCode::FORBIDDEN, "{nome} não-UTF8 passou");
        }
    }

    #[tokio::test]
    async fn sem_host_nem_autoridade_nao_e_navegador_e_passa() {
        // HTTP/1.0 sem Host e URI só com caminho: navegador não faz isso; a guarda deixa passar.
        let state: SharedState = Arc::new(RwLock::new(HashMap::new()));
        let req = Request::builder()
            .method("GET")
            .uri("/health")
            .body(Body::empty())
            .unwrap();
        let s = app(state).oneshot(req).await.unwrap().status();
        assert_eq!(s, StatusCode::OK);
    }

    #[tokio::test]
    async fn get_com_origin_de_fora_e_recusado() {
        let s = status(
            "GET",
            "/agents",
            &[
                ("host", "127.0.0.1:9090"),
                ("origin", "https://evil.example"),
            ],
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn cliente_local_sem_origin_continua_passando() {
        // curl, zylos-cli, healthcheck de systemd/Docker: sem Origin, Host local.
        let h = status("GET", "/health", &[("host", "127.0.0.1:9090")]).await;
        assert_eq!(h, StatusCode::OK);
        let p = status(
            "POST",
            "/soar/events",
            &[("host", "localhost:9090"), JSON, com_token()],
        )
        .await;
        assert_eq!(p, StatusCode::OK);
    }

    const TOKEN_TESTE: &str = "token-do-daemon-de-teste";

    /// Liga a rota com um token de teste (mesmo valor em todos os testes) e devolve o cabeçalho.
    fn com_token() -> (&'static str, &'static str) {
        std::env::set_var(TOKEN_ENV, TOKEN_TESTE);
        ("authorization", "Bearer token-do-daemon-de-teste")
    }

    #[tokio::test]
    async fn post_local_sem_token_ou_com_token_errado_e_recusado() {
        let _ = com_token();
        let sem = status("POST", "/soar/events", &[("host", "localhost:9090"), JSON]).await;
        assert_eq!(sem, StatusCode::UNAUTHORIZED);
        let errado = status(
            "POST",
            "/soar/events",
            &[
                ("host", "localhost:9090"),
                JSON,
                ("authorization", "Bearer token-do-daemon-de-testX"),
            ],
        )
        .await;
        assert_eq!(errado, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn origem_local_passa() {
        // testa o predicado da trava; hoje nenhum navegador consegue um POST JSON local
        // até o daemon (sem CORS, o preflight falha), então não é um cliente real.
        let s = status(
            "POST",
            "/soar/events",
            &[
                ("host", "127.0.0.1:9090"),
                ("origin", "http://localhost:3001"),
                JSON,
                com_token(),
            ],
        )
        .await;
        assert_eq!(s, StatusCode::OK);
    }
}
