//! zylos-gateway — API Gateway Consolidada (Task 6.1.1 + Task 7.1.1)
//!
//! Binary entry point. All shared types and router construction live in lib.rs
//! so integration tests can import them via `use zylos_gateway::{AppState, build_router}`.

#![forbid(unsafe_code)]

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Layer};

use zylos_gateway::config::GatewayConfig;
use zylos_gateway::{build_roteadores, AppState};
use zylos_live_comm::skills_api::SkillsApiState;
use zylos_live_comm::EventBus;
use zylos_skills::{EvalFlywheel, SkillRegistry, SkillValidator};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // F37.1: primeira coisa da subida. O segredo da janela de aprovação do desktop sai do
    // ambiente antes de qualquer tarefa, agente ou processo filho existir.
    zylos_gateway::prs_api::ler_segredo_janela();
    zylos_gateway::prs_api::ler_acesso_ao_github();
    zylos_gateway::recursos::aplicar();
    // F18.4: `zylos-gateway dados backup|restaurar` roda e sai, sem subir o servidor.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(codigo) = zylos_gateway::backup::linha_de_comando(&args) {
        std::process::exit(codigo);
    }

    // F39.95: o diário de recusas do provedor fica na pasta de dados.
    zylos_agente::diario_recusas::usar_arquivo(
        zylos_pensar::casa_zylos(&zylos_gateway::bots_api::ambiente).join("recusas.jsonl"),
    );
    // `--mcp-stdio` (F27.2): servidor MCP por stdin/stdout, sem porta. A saída padrão é só
    // do protocolo, então o log vai para o stderr.
    let mcp_stdio = mcp_stdio_dos_args(args.clone());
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
        .with(zylos_gateway::avisos::Camada(
            zylos_gateway::avisos::globais(),
        ))
        .init();

    // 133: no Windows, sem console próprio, cada programa aberto daqui deixaria o dele para trás.
    if let Err(e) = zylos_processos::console::garantir_invisivel() {
        warn!("sem console invisível, os programas abertos podem deixar janelas ocultas na memória: {e}");
    }

    // F62.4: vigia de travamento do laço (aparece em /api/v1/health/detalhada).
    zylos_gateway::saude::iniciar_vigia();
    zylos_agente::degradacao::limpar(&zylos_pensar::casa_zylos(&|n| std::env::var(n).ok()));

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
    let cfg = match GatewayConfig::load(config_path.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            return sem_motor(
                mcp_stdio.is_some(),
                format!("a configuração do gateway não abriu ({e})"),
                "corrija o arquivo apontado por ZYLOS_CONFIG ou apague a variável",
                e,
            )
            .await
        }
    };

    info!(
        listen = %cfg.server.listen_addr,
        shutdown_timeout_secs = cfg.server.shutdown_timeout_secs,
        event_bus_capacity = cfg.soar.event_bus_capacity,
        "Gateway configuration loaded"
    );

    // --- Startup order: EventBus → Skills → Router ---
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

    // F21: o SOAR é o caminho de incidentes do gateway (`soar_api`): playbook = fluxo com
    // gatilho de incidente, evidência no livro (chave no cofre). Não há motor separado.

    // F18.1/18.2: bancos na pasta de dados (`ZYLOS_DADOS`, senão ~/.zylos).
    let (swarm, api_handles) =
        match zylos_gateway::dados::abrir_bancos().await {
            Ok(b) => b,
            Err(e) => return sem_motor(
                mcp_stdio.is_some(),
                format!("os bancos de dados não abriram ({e})"),
                "feche outro zylos aberto e confira a permissão da pasta de dados (ZYLOS_DADOS)",
                e,
            )
            .await,
        };
    // F54.3: recibo de cada envio para fora, gravado antes do envio e encadeado.
    match zylos_egress::recibo::LivroArquivo::abrir(zylos_gateway::dados::caminho(
        zylos_gateway::livro::RECIBOS_SAIDA,
    )) {
        Ok(livro) => {
            zylos_egress::recibo::instalar(Box::new(livro));
        }
        Err(e) => {
            // Falha fechada: sem livro, nada sensível sai (provedor de IA, conector).
            tracing::error!(
                "livro de recibos de saída não abriu ({e}); envios sensíveis bloqueados"
            );
            zylos_egress::recibo::instalar(Box::new(zylos_egress::recibo::LivroIndisponivel(e)));
        }
    }
    // F37.5: checkpoints dos arquivos que os bots mudam (`ZYLOS_PONTOS=desligado` desliga).
    if std::env::var("ZYLOS_PONTOS").ok().as_deref() != Some("desligado") {
        zylos_ferramentas::pontos::configurar(Some(zylos_gateway::dados::caminho("pontos")));
    }

    // Readiness flag — set after all subsystems are up
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));

    let state = AppState {
        event_bus,
        skills_state,
        swarm: Arc::new(swarm),
        ready: ready.clone(),
    };

    let roteadores = build_roteadores(state, api_handles);
    let app = roteadores.principal;

    if let Some(opcoes) = mcp_stdio {
        let Some(st) = zylos_gateway::ESTADO_EXECUCOES.get().cloned() else {
            return sem_motor(
                true,
                "o motor das execuções não montou".into(),
                "veja o log do gateway (stderr) e reinicie",
                anyhow::anyhow!("estado das execuções não montado"),
            )
            .await;
        };
        drop(app);
        ready.store(true, std::sync::atomic::Ordering::Relaxed);
        zylos_gateway::mcp_servidor_api::servir_stdio(st, opcoes).await?;
        return Ok(());
    }

    // --- F18.7: encerramento limpo ---
    // Ctrl+C, SIGTERM ou POST /api/v1/sistema/encerrar disparam o mesmo sinal. O axum para de
    // aceitar conexões e espera as abertas; conexões SSE (cockpit, desktop) nunca terminam
    // sozinhas, então depois do prazo o processo sai mesmo assim, sempre com o checkpoint
    // dos bancos feito.
    let shutdown_token = zylos_gateway::encerramento::sinal();

    // F87: porta da extensão do navegador, só nesta máquina. Falhar aqui não derruba o gateway: o
    // painel da extensão mostra "desligado".
    {
        let parar = shutdown_token.clone();
        tokio::spawn(async move {
            use zylos_gateway::extensao::{instalacao::atualizar, porta::abrir};
            if let Err(e) = atualizar(roteadores.extensao_estado.clone()).await {
                warn!("a extensão do navegador ficou na versão anterior: {e}");
            }
            if let Err(e) = abrir(roteadores.extensao, roteadores.extensao_estado, parar).await {
                warn!("porta da extensão do navegador fechada: {e}");
            }
        });
    }

    // F29: porta do celular (desligada por padrão). Falhar aqui não derruba o gateway: o
    // desktop lê o motivo no log e mostra ("A porta 3918 está em uso por outro programa").
    if zylos_gateway::celular::porta::ligada() {
        use zylos_gateway::celular::{fora, porta, tls};
        let endereco = porta::endereco();
        let nome = tls::nome_do_pc();
        let pronto = tls::IdentidadeTls::carregar_ou_criar(&tls::pasta_padrao(), &nome)
            .and_then(|id| Ok((id.config_servidor()?, id.impressao)));
        let anotar = |msg: String| {
            tracing::error!("celular: {msg}");
            *roteadores
                .relay
                .erro_porta
                .write()
                .unwrap_or_else(|p| p.into_inner()) = Some(msg);
        };
        match pronto {
            Err(e) => anotar(format!("sem certificado ({e}); porta do celular desligada")),
            Ok((cfg_tls, impressao)) => {
                // 32.12: pelo mesmo caminho cifrado, sem porta aberta no roteador.
                if fora::ligada() {
                    fora::ligar(
                        &tls::pasta_padrao(),
                        cfg_tls.clone(),
                        roteadores.celular.clone(),
                        &roteadores.relay,
                        shutdown_token.clone(),
                    )
                    .await;
                }
                match TcpListener::bind(endereco).await {
                    Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => anotar(format!(
                        "a porta {} está em uso por outro programa",
                        endereco.port()
                    )),
                    Err(e) => anotar(format!("não deu para abrir {endereco}: {e}")),
                    Ok(l) => {
                        let enderecos = tls::enderecos_para_qr(endereco.port());
                        info!(%endereco, ?enderecos, %impressao, "porta do celular ligada (TLS)");
                        *roteadores
                            .relay
                            .qr
                            .write()
                            .unwrap_or_else(|p| p.into_inner()) =
                            Some(zylos_gateway::relay_api::DadosQr {
                                enderecos,
                                impressao,
                                nome_pc: nome,
                            });
                        tokio::spawn(porta::servir(
                            l,
                            cfg_tls,
                            roteadores.celular,
                            shutdown_token.clone(),
                        ));
                    }
                }
            }
        }
    }
    let prazo_encerrar = cfg.server.shutdown_timeout_secs;
    {
        let t = shutdown_token.clone();
        tokio::spawn(async move {
            let mut termo = Termo::novo();
            tokio::select! {
                qual = termo.proximo() => info!("{qual} recebido"),
                _ = t.cancelled() => {}
            }
            t.cancel();
            // F39.50: segundo pedido durante a drenagem sai na hora, com checkpoint, código 4.
            let qual = termo.proximo().await;
            warn!("{qual} de novo; saindo sem esperar as conexões abertas");
            tokio::task::spawn_blocking(zylos_gateway::encerramento::checkpoint_da_pasta_de_dados)
                .await
                .ok();
            std::process::exit(zylos_contrato::gateway::saida::INTERROMPIDA);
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
            std::process::exit(zylos_gateway::encerramento::codigo_de_saida(
                zylos_contrato::gateway::saida::PRAZO,
            ));
        });
    }

    // N1: runtimes WASM (Python 26 MB, JavaScript) baixados e compilados agora, em segundo
    // plano, em vez de na primeira execução. `ZYLOS_RUNTIMES_DOWNLOAD=0` só compila o que já
    // está no disco.
    zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok())
        .preparar_runtimes_em_segundo_plano();

    // F56.14: tabela de preços dos modelos, baixada de novo quando passa de 7 dias.
    tokio::spawn(zylos_gateway::precos::manter_tabela_semanal(
        shutdown_token.clone(),
    ));

    // 63.11: backup agendado e espelho que se recusa a encolher (desligado sem
    // ZYLOS_BACKUP_A_CADA_HORAS).
    tokio::spawn(zylos_gateway::backup::manter_agendado(
        shutdown_token.clone(),
    ));

    // Gateway embutido do `zylos-cli mcp` (F27.2): sai quando a entrada padrão fecha, ou seja,
    // quando a CLI que o subiu morre por qualquer motivo (o sistema fecha o cano). Sem isso,
    // cada cliente MCP que matasse a CLI deixava um gateway órfão para trás.
    if std::env::var("ZYLOS_SAIR_COM_ENTRADA").as_deref() == Ok("1") {
        let t = shutdown_token.clone();
        tokio::spawn(async move {
            let mut e = tokio::io::stdin();
            let mut buf = [0u8; 256];
            loop {
                match tokio::io::AsyncReadExt::read(&mut e, &mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
            }
            info!("a entrada padrão fechou (quem subiu o gateway saiu)");
            t.cancel();
        });
    }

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

    zylos_gateway::ambientes::encerrar().await;
    tokio::task::spawn_blocking(zylos_gateway::encerramento::checkpoint_da_pasta_de_dados)
        .await
        .ok();
    info!("zylos-gateway stopped cleanly");
    match zylos_gateway::encerramento::codigo_de_saida(0) {
        0 => Ok(()),
        codigo => std::process::exit(codigo),
    }
}

/// F61.16: com `--mcp-stdio`, a falha na subida não derruba a conexão do cliente: o servidor
/// MCP sobe assim mesmo e cada chamada responde o motivo e o que fazer. Sem MCP, é erro comum.
async fn sem_motor(
    mcp: bool,
    motivo: String,
    como_resolver: &str,
    erro: anyhow::Error,
) -> anyhow::Result<()> {
    if !mcp {
        return Err(erro);
    }
    tracing::error!(erro = %erro, "zylos indisponível; servidor MCP só explica o motivo");
    let b = Arc::new(zylos_mcp_servidor::indisponivel::Indisponivel {
        motivo,
        como_resolver: como_resolver.into(),
    });
    zylos_mcp_servidor::stdio::servir(b, tokio::io::stdin(), tokio::io::stdout()).await?;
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

/// Pedido de parada: SIGINT (Ctrl+C) ou SIGTERM. Os fluxos de sinal guardam o que chega
/// entre uma espera e outra, então o segundo pedido não se perde. No Windows, só Ctrl+C.
struct Termo {
    #[cfg(unix)]
    sinais: Option<(tokio::signal::unix::Signal, tokio::signal::unix::Signal)>,
}

impl Termo {
    fn novo() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, SignalKind};
            let sinais = match (
                signal(SignalKind::interrupt()),
                signal(SignalKind::terminate()),
            ) {
                (Ok(i), Ok(t)) => Some((i, t)),
                (Err(e), _) | (_, Err(e)) => {
                    warn!(erro = %e, "não deu para ouvir SIGINT/SIGTERM; o gateway só para pela rota de encerramento");
                    None
                }
            };
            Termo { sinais }
        }
        #[cfg(not(unix))]
        Termo {}
    }

    /// Espera o próximo pedido e diz qual foi.
    async fn proximo(&mut self) -> &'static str {
        #[cfg(unix)]
        {
            let Some((int, term)) = self.sinais.as_mut() else {
                return std::future::pending().await;
            };
            tokio::select! {
                _ = int.recv() => "Ctrl+C",
                _ = term.recv() => "SIGTERM",
            }
        }
        #[cfg(not(unix))]
        {
            match tokio::signal::ctrl_c().await {
                Ok(()) => "Ctrl+C",
                Err(_) => std::future::pending().await,
            }
        }
    }
}
