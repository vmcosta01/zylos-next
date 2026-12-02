//! zylos-gateway — API Gateway Consolidada (Task 6.1.1 + Task 7.1.1)
//!
//! Binary entry point. All shared types and router construction live in lib.rs
//! so integration tests can import them via `use zylos_gateway::{AppState, build_router}`.

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Layer};

use zylos_agent_shield::{AgentShield, ShieldConfig};
use zylos_browser_takeover::TakeoverStore;
use zylos_gateway::config::GatewayConfig;
use zylos_gateway::{build_router, ApiHandles, AppState};
use zylos_goals::GoalStore;
use zylos_live_comm::skills_api::SkillsApiState;
use zylos_live_comm::EventBus;
use zylos_memory_sync::MemoryStore;
use zylos_personalities::PersonalityRegistry;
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
use zylos_swarm_orchestrator::SwarmOrchestrator;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `--mcp-stdio` (F27.2): servidor MCP por stdin/stdout, sem porta. A saída padrão é só
    // do protocolo, então o log vai para o stderr.
    let mcp_stdio = mcp_stdio_dos_args(std::env::args().skip(1).collect());
    let camada = tracing_subscriber::fmt::layer().json();
    let camada = if mcp_stdio.is_some() {
        camada.with_writer(std::io::stderr).boxed()
    } else {
        camada.boxed()
    };
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                if mcp_stdio.is_some() {
                    "warn".into()
                } else {
                    "info,tower_http=debug".into()
                }
            }),
        )
        .with(camada)
        .init();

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

    // Swarm Orchestrator — task/crew scheduling (Phase 2, in-memory)
    let swarm = SwarmOrchestrator::open(":memory:")
        .await
        .map_err(|e| anyhow::anyhow!("swarm init: {}", e))?;
    info!("Swarm orchestrator initialized (in-memory)");

    // --- Initialize dedicated API stores (async, Send+Sync wrappers) ---
    // Metas em disco (F23.5): as criadas no cockpit sobrevivem ao reinício.
    let goals_db = std::env::var("ZYLOS_GOALS_DB").unwrap_or_else(|_| "data/goals.db".to_string());
    if let Some(pasta) = std::path::Path::new(&goals_db).parent() {
        let _ = std::fs::create_dir_all(pasta);
    }
    let goals_store = GoalStore::open(std::path::Path::new(&goals_db))
        .map_err(|e| anyhow::anyhow!("goals init: {}", e))?;
    info!(db = %goals_db, "Goals store initialized");

    // Notas por Space precisam sobreviver a reinício: arquivo próprio (`ZYLOS_MEMORY_DB`).
    let memory_path =
        std::env::var("ZYLOS_MEMORY_DB").unwrap_or_else(|_| "sqlite:data/memory.db".to_string());
    if let Some(dir) = std::path::Path::new(memory_path.trim_start_matches("sqlite:")).parent() {
        if !dir.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(dir);
        }
    }
    let memory_store = MemoryStore::open(&memory_path)
        .await
        .map_err(|e| anyhow::anyhow!("memory init: {}", e))?;
    info!("Memory store initialized ({})", memory_path);

    // Personalidades em disco (F23.2): as criadas no cockpit sobrevivem ao reinício; na
    // primeira vez o registro recebe as personalidades padrão.
    let personalities_db = std::env::var("ZYLOS_PERSONALITIES_DB")
        .unwrap_or_else(|_| "sqlite:data/personalities.db".to_string());
    let personalities_registry = PersonalityRegistry::open(&personalities_db)
        .await
        .map_err(|e| anyhow::anyhow!("personalities init: {}", e))?;
    match personalities_registry.seed_defaults().await {
        Ok(n) if n > 0 => info!(semeadas = n, "Personalidades padrão gravadas"),
        Ok(_) => {}
        Err(e) => tracing::warn!(erro = %e, "não deu para gravar as personalidades padrão"),
    }
    info!(db = %personalities_db, "Personalities registry initialized");

    let shield = AgentShield::new(ShieldConfig::default(), Some(":memory:"))
        .await
        .map_err(|e| anyhow::anyhow!("shield init: {}", e))?;
    let takeover_store =
        TakeoverStore::in_memory().map_err(|e| anyhow::anyhow!("takeover store init: {}", e))?;
    info!("Sentinel subsystems initialized (in-memory)");

    // F14.4: livro de evidências persistente, com a chave de assinatura no cofre.
    let livro = zylos_gateway::livro::LivroGateway::do_ambiente(&zylos_gateway::bots_api::ambiente)
        .await
        .map_err(|e| anyhow::anyhow!("livro de evidências: {}", e))?;
    info!(chave = %livro.chave_publica(), "livro de evidências aberto");

    let api_handles = ApiHandles {
        goals: Arc::new(zylos_gateway::goals_api::GoalsHandleInner { store: goals_store }),
        memory: Arc::new(zylos_gateway::memory_api::MemoryHandleInner {
            store: memory_store,
        }),
        personalities: Arc::new(zylos_gateway::personalities_api::PersonalitiesHandleInner {
            registry: personalities_registry,
        }),
        sentinel: Arc::new(zylos_gateway::sentinel_api::SentinelHandleInner {
            shield,
            takeover: takeover_store,
        }),
        evidence: Arc::new(livro),
    };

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

    if let Some(opcoes) = mcp_stdio {
        let st = zylos_gateway::ESTADO_EXECUCOES
            .get()
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("estado das execuções não montado"))?;
        drop(app);
        ready.store(true, std::sync::atomic::Ordering::Relaxed);
        zylos_gateway::mcp_servidor_api::servir_stdio(st, opcoes).await?;
        return Ok(());
    }

    // --- Graceful shutdown via CancellationToken ---
    let shutdown_token = CancellationToken::new();
    let shutdown_clone = shutdown_token.clone();
    let prazo_encerrar = cfg.server.shutdown_timeout_secs;

    // Gateway embutido do `zylos-cli mcp` (F27.2): sai quando a entrada padrão fecha, ou seja,
    // quando a CLI que o subiu morre por qualquer motivo (o sistema fecha o cano). Sem isso,
    // cada cliente MCP que matasse a CLI deixava um gateway órfão para trás.
    let sair_com_entrada = std::env::var("ZYLOS_SAIR_COM_ENTRADA").as_deref() == Ok("1");
    tokio::spawn(async move {
        let entrada_fechou = async {
            if !sair_com_entrada {
                return std::future::pending::<()>().await;
            }
            let mut e = tokio::io::stdin();
            let mut buf = [0u8; 256];
            loop {
                match tokio::io::AsyncReadExt::read(&mut e, &mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
            }
        };
        tokio::select! {
            r = tokio::signal::ctrl_c() => r.expect("Failed to install Ctrl+C handler"),
            _ = entrada_fechou => info!("a entrada padrão fechou (quem subiu o gateway saiu)"),
        }
        info!("Shutdown signal received, initiating graceful shutdown");
        shutdown_clone.cancel();
        // Conexões SSE (cockpit, desktop) nunca terminam sozinhas e o axum espera todas antes
        // de sair: sem este teto o gateway ficava preso no Ctrl+C até ser morto.
        tokio::time::sleep(std::time::Duration::from_secs(prazo_encerrar + 2)).await;
        warn!("conexões abertas depois do prazo de encerramento; saindo mesmo assim");
        std::process::exit(0);
    });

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
        info!("Graceful shutdown initiated, draining requests...");
        tokio::time::sleep(std::time::Duration::from_secs(
            cfg.server.shutdown_timeout_secs,
        ))
        .await;
        info!("Shutdown timeout reached, forcing stop");
    })
    .await?;

    info!("zylos-gateway stopped cleanly");
    Ok(())
}

/// `--mcp-stdio [--bot X] [--ferramentas a,b] [--perfil hermes]`, se veio.
fn mcp_stdio_dos_args(args: Vec<String>) -> Option<zylos_gateway::mcp_servidor_api::Opcoes> {
    if !args.iter().any(|a| a == "--mcp-stdio") {
        return None;
    }
    let valor = |nome: &str| {
        args.iter()
            .position(|a| a == nome)
            .and_then(|i| args.get(i + 1).cloned())
    };
    Some(zylos_gateway::mcp_servidor_api::Opcoes {
        bot: valor("--bot"),
        ferramentas: valor("--ferramentas"),
        perfil: valor("--perfil"),
    })
}
