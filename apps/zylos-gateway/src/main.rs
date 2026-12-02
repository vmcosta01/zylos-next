//! zylos-gateway — API Gateway Consolidada (Task 6.1.1 + Task 7.1.1)
//!
//! Binary entry point. All shared types and router construction live in lib.rs
//! so integration tests can import them via `use zylos_gateway::{AppState, build_router}`.

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use zylos_gateway::config::GatewayConfig;
use zylos_gateway::{build_router, AppState};
use zylos_live_comm::skills_api::SkillsApiState;
use zylos_live_comm::EventBus;
use zylos_skills::{EvalFlywheel, SkillRegistry, SkillValidator};
use zylos_soar::{
    audit::AuditTrail,
    executor::ExecutorConfig,
    loader::{load_all_playbooks, load_all_runbook_specs},
    orchestrator::{OrchestratorState, SoarOrchestrator},
    registry::RunbookRegistry,
    router::EventRouter,
    yaml_runbook::YamlRunbook,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // F18.4: `zylos-gateway dados backup|restaurar` roda e sai, sem subir o servidor.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(codigo) = zylos_gateway::backup::linha_de_comando(&args) {
        std::process::exit(codigo);
    }

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    // F18.1: bancos de versões antigas (`./data/<nome antigo>`) vêm para a pasta de dados.
    zylos_gateway::dados::migrar_legado_do_ambiente();

    // === Fase 11.4 T11.4.4: Sentry error tracking ===
    let _sentry_guard = std::env::var("SENTRY_DSN")
        .ok()
        .filter(|dsn| !dsn.is_empty())
        .map(|dsn| {
            sentry::init((
                dsn,
                sentry::ClientOptions {
                    release: sentry::release_name!(),
                    traces_sample_rate: 0.1,
                    ..Default::default()
                },
            ))
        });
    if _sentry_guard.is_some() {
        info!("Sentry initialized for error tracking");
    } else {
        info!("Sentry disabled (SENTRY_DSN not set)");
    }

    // --- Task 7.1.1: Configuration via TOML + env vars ---
    let config_path = std::env::var("ZYLOS_CONFIG")
        .map(std::path::PathBuf::from)
        .ok();
    let cfg = GatewayConfig::load(config_path.as_deref())?;

    info!(
        listen = %cfg.server.listen_addr,
        shutdown_timeout_secs = cfg.server.shutdown_timeout_secs,
        event_bus_capacity = cfg.soar.event_bus_capacity,
        "Gateway configuration loaded"
    );

    // --- Startup order: EventBus → Skills → SOAR → Router ---
    let event_bus = EventBus::new(cfg.soar.event_bus_capacity, None);
    info!(
        "EventBus initialized (capacity={})",
        cfg.soar.event_bus_capacity
    );

    let registry = SkillRegistry::empty(&cfg.skills.index_path);
    let validator = SkillValidator::default_schema().expect("Failed to load default skill schema");
    let eval_flywheel = EvalFlywheel::empty();

    let skills_state = SkillsApiState {
        registry: Arc::new(RwLock::new(registry)),
        validator: Arc::new(validator),
        eval_flywheel: Arc::new(RwLock::new(eval_flywheel)),
    };
    info!("Skills registry initialized");

    let mut soar_router = EventRouter::new();
    let mut soar_registry = RunbookRegistry::new();

    // --- Auto-load runbooks and playbooks from filesystem ---
    let runbook_specs = load_all_runbook_specs();
    info!("Discovered {} runbook specs on disk", runbook_specs.len());

    for spec in runbook_specs {
        let name = spec.metadata.name.clone();
        let yaml_runbook = Box::new(YamlRunbook::new(spec));
        soar_registry.register(yaml_runbook);
        info!("Registered YAML runbook: {}", name);
    }

    let playbooks = load_all_playbooks();
    info!("Discovered {} playbooks on disk", playbooks.len());

    for playbook in playbooks {
        let name = playbook.name.clone();
        soar_router.register_playbook(playbook);
        info!("Registered playbook: {}", name);
    }

    let soar_audit = AuditTrail::new(cfg.soar.audit_key.as_bytes());
    let soar_executor_config = ExecutorConfig::default();
    let soar_state =
        OrchestratorState::new(soar_router, soar_registry, soar_audit, soar_executor_config)
            .with_event_bus(event_bus.clone());
    let soar_orchestrator = Arc::new(SoarOrchestrator::new(Arc::new(RwLock::new(soar_state))));
    info!("SOAR orchestrator initialized with EventBus and auto-loaded runbooks/playbooks");

    // F18.1/18.2: bancos na pasta de dados (`ZYLOS_DADOS`, senão ~/.zylos).
    let (swarm, api_handles) = zylos_gateway::dados::abrir_bancos().await?;

    // Readiness flag — set after all subsystems are up
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));

    let state = AppState {
        event_bus,
        skills_state,
        soar_orchestrator,
        swarm: Arc::new(swarm),
        ready: ready.clone(),
    };

    let app = build_router(state, api_handles);

    // --- F18.7: encerramento limpo ---
    // Ctrl+C, SIGTERM ou POST /api/v1/sistema/encerrar disparam o mesmo sinal. O axum para de
    // aceitar conexões e espera as abertas; conexões SSE (cockpit, desktop) nunca terminam
    // sozinhas, então depois do prazo o processo sai mesmo assim, sempre com o checkpoint
    // dos bancos feito.
    let shutdown_token = zylos_gateway::encerramento::sinal();
    let prazo_encerrar = cfg.server.shutdown_timeout_secs;
    {
        let t = shutdown_token.clone();
        tokio::spawn(async move {
            #[cfg(unix)]
            let termo = async {
                match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                    Ok(mut s) => {
                        s.recv().await;
                    }
                    Err(_) => std::future::pending::<()>().await,
                }
            };
            #[cfg(not(unix))]
            let termo = std::future::pending::<()>();
            tokio::select! {
                _ = tokio::signal::ctrl_c() => info!("Ctrl+C recebido"),
                _ = termo => info!("SIGTERM recebido"),
                _ = t.cancelled() => {}
            }
            t.cancel();
        });
    }
    {
        let t = shutdown_token.clone();
        tokio::spawn(async move {
            t.cancelled().await;
            tokio::time::sleep(std::time::Duration::from_secs(prazo_encerrar)).await;
            warn!("conexões abertas depois do prazo de encerramento; saindo mesmo assim");
            tokio::task::spawn_blocking(zylos_gateway::encerramento::checkpoint_da_pasta_de_dados)
                .await
                .ok();
            std::process::exit(0);
        });
    }

    // N1: runtimes WASM (Python 26 MB, JavaScript) baixados e compilados agora, em segundo
    // plano, em vez de na primeira execução. `ZYLOS_RUNTIMES_DOWNLOAD=0` só compila o que já
    // está no disco.
    zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok())
        .preparar_runtimes_em_segundo_plano();

    // F22: sem modelo de embeddings local, baixa em segundo plano (hash fixo) para a
    // próxima subida usar busca por significado de verdade. `ZYLOS_MODELOS_BAIXAR=0` desliga.
    {
        let amb = |k: &str| std::env::var(k).ok();
        let sem_escolha = amb("ZYLOS_EMBEDDINGS")
            .is_none_or(|v| v.trim().is_empty() || v == "auto")
            && amb("ZYLOS_EMBEDDINGS_URL").is_none();
        let (local, reord) = zylos_rag::modelos_locais(&amb);
        let falta = !local.presente() || reord.as_ref().is_some_and(|r| !r.presente());
        if sem_escolha && falta && amb("ZYLOS_MODELOS_BAIXAR").as_deref() != Some("0") {
            tokio::spawn(async move {
                let amb = |k: &str| std::env::var(k).ok();
                match zylos_rag::baixar_modelo_local(&amb).await {
                    Ok(p) => {
                        info!(pastas = ?p, "modelos de busca baixados; valem a partir da próxima subida")
                    }
                    Err(e) => {
                        tracing::warn!(erro = %e, "não deu para baixar o modelo de embeddings; a busca segue por hashing")
                    }
                }
            });
        }
    }

    let listener = TcpListener::bind(&cfg.server.listen_addr).await?;
    info!("zylos-gateway listening on {}", cfg.server.listen_addr);

    // Mark as ready after bind succeeds
    ready.store(true, std::sync::atomic::Ordering::Relaxed);
    info!("Gateway marked as READY");

    // ConnectInfo: o rate limiter (F15) precisa do IP real do cliente.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    // Sem Nagle: cada evento do SSE sai na hora (com Nagle, o segundo evento esperava o ACK
    // atrasado do cliente, cerca de 40 ms por evento).
    .tcp_nodelay(true)
    .with_graceful_shutdown(async move {
        shutdown_token.cancelled().await;
        info!("encerrando: sem conexões novas, esperando as abertas");
    })
    .await?;

    tokio::task::spawn_blocking(zylos_gateway::encerramento::checkpoint_da_pasta_de_dados)
        .await
        .ok();
    info!("zylos-gateway stopped cleanly");
    Ok(())
}
