//! zylos-gateway library — exposes AppState and build_router for integration tests.

#![forbid(unsafe_code)]

pub mod a2a_api;
pub mod acordar_api;
pub mod agentes_arquivo;
pub mod agents_api;
pub mod agui_api;
pub mod aiops;
pub mod ajustes;
pub mod ajustes_api;
pub mod ambientes;
pub mod analytics_api;
pub mod api_auth;
pub mod apis_api;
pub mod approvals_api;
pub mod aprendidos_api;
pub mod assimilador_api;
pub mod atalhos_pr;
pub mod auditoria;
pub mod auth_api;
pub mod avaliacao_api;
pub mod avisos;
pub mod axiom_logging;
pub mod backup;
pub mod backup_chave;
pub mod backup_lugares;
pub mod bots_api;
pub mod busca_conversas;
pub mod caderno_api;
pub mod caderno_importar;
pub mod caixa_aprovacoes;
pub mod canais_api;
pub mod canais_nativos;
pub mod catalogo_operacoes;
pub mod celular;
pub(crate) mod cerebro_anotar;
pub(crate) mod cerebro_arrumar;
pub(crate) mod cerebro_busca;
pub(crate) mod cerebro_clientes;
pub mod cerebro_escrita;
pub mod cerebro_esquecer;
pub mod cerebro_ficha;
pub mod cerebro_levar;
pub mod cerebro_provas;
pub mod cerebro_reservados;
pub mod channels_api;
pub mod ci_api;
pub mod ci_repair;
pub mod cockpit_servido;
pub mod cofre_tenant;
pub mod comandos_api;
pub mod composio_api;
pub mod computer_view_api;
pub mod conectores_api;
mod conferir_servicos;
pub mod config;
mod configuracao_api;
pub mod contrato_api;
pub mod coordenador;
pub mod correcao_api;
pub mod correcoes_chat;
pub mod cotas;
pub mod crawl_api;
pub mod crawl_perfis;
pub mod crdt_sync;
pub mod dados;
pub mod decisor_sombra;
pub mod desembaracar;
pub mod desempenho_api;
pub mod documentos_api;
pub mod editor;
pub mod empresas_api;
pub mod encerramento;
pub mod erros_contrato;
pub mod esquecidos;
pub mod eventos_api;
pub mod eventos_painel;
pub mod evidence_api;
pub mod evolucao_api;
pub mod execucoes_api;
pub mod extensao;
pub mod failures_api;
pub mod fala_local;
pub mod federation_api;
pub mod ferramentas_api;
pub mod ferramentas_integracoes;
pub mod files_api;
mod filtro_eventos;
mod fluxo_de_fora;
pub mod fluxos;
pub mod fluxos_api;
pub mod fundo_api;
pub mod furtivo_api;
pub mod ganchos_api;
pub mod gatilhos_api;
pub mod gatilhos_evento;
pub mod goals_api;
pub mod grafos_api;
pub mod hermes_api;
pub mod hermes_desktop_api;
pub mod hermes_employee_api;
pub mod hermes_security_api;
pub mod hermes_skill_evolution_api;
pub mod identidade;
pub mod instantaneos_api;
pub mod integrations_api;
pub mod intencao;
pub mod interruptores;
pub mod julgamento_api;
pub mod limpeza_imagens;
pub mod limpeza_memoria;
pub mod linhagem_nos;
pub mod link_assinado;
pub mod livro;
pub mod local_guard;
pub mod logins_dos_bots;
pub mod manifesto_api;
pub mod mcp_perguntas;
pub mod mcp_projetos;
pub mod mcp_prompts;
pub mod mcp_servidor_api;
pub mod memory_api;
mod mensagens_abertas;
pub mod meu_mes;
pub mod midia_api;
pub mod modelo_local_api;
pub mod modelos_api;
pub mod mods_api;
pub mod moldura_app;
pub mod nao_lidas;
pub mod notification_router;
pub mod oauth_mcp;
pub mod operacoes;
pub mod orchestrate_api;
pub mod otimizacoes_api;
pub mod ouvir_api;
mod padroes;
pub mod painel_dia_api;
pub mod password_masking;
pub mod personalities_api;
pub mod phase2_integration;
pub mod pje_api;
pub mod planilhas_api;
pub mod planos_api;
pub mod podar_testes;
pub mod pontes;
pub mod porta_github;
pub mod precos;
pub mod presenca;
mod proibidos;
pub mod projeto_agenda;
mod projeto_novo;
pub mod projetos_api;
pub mod promocao_nucleo;
pub mod protocolos_api;
pub mod prova;
pub mod prs_api;
pub mod prs_investigador;
pub mod quadros_api;
pub mod rastro_api;
pub mod rate_limit;
pub mod reactions_api;
mod recuperacao_fonte;
pub mod recursos;
pub mod recursos_api;
pub mod regras_api;
mod relatorio_diario;
pub mod relay_api;
pub mod remote_input;
pub mod resumo_manha;
pub mod revisao;
pub mod robos;
pub mod rotas_abas;
pub mod sala_agenda;
/// F49.4: sala de reunião (criar sala, convites, WebSocket de sinalização).
pub mod sala_api;
pub mod sala_ata;
pub mod sala_controle;
pub mod sala_escuta;
pub mod sala_gravacao;
pub mod sala_guarda;
pub mod sala_sfu;
pub mod sala_tela;
pub mod sala_turn;
mod sala_vez;
pub mod sala_voz;
pub mod sandboxes_api;
pub mod saude;
pub mod security_headers;
pub mod segredos_operador;
pub mod sentinel_api;
pub mod sentinel_runtime;
pub mod simplificacao;
pub mod skills_api;
pub mod soar_api;
pub mod spaces_api;
pub mod subagents_api;
pub mod supervisao_api;
mod telas_api;
pub mod telemetria_api;
pub mod tempo_constante;
pub mod terminais_api;
pub mod threads_api;
pub mod token_processo;
pub mod tokens_pessoais;
pub mod trajetorias_api;
pub mod tus_api;
pub mod vinculos;
pub mod visitante_api;
pub mod voz_api;
pub mod vozes;
pub mod webrtc_relay;

use axum::{routing::get, Router};
use std::sync::Arc;
use zylos_live_comm::{
    cockpit::create_cockpit_router,
    routes::create_router as create_sse_router,
    skills_api::{create_skills_router, SkillsApiState},
    EventBus,
};
/// Rotas do `zylos-live-comm` que o gateway monta, com as travas da F16. O barramento do
/// `/events` e do `/ws` é da instalação inteira (aprovações, estados dos bots, alertas) e não tem
/// tenant: só quem administra a instalação assina. O catálogo de skills pede identidade para ler e
/// quem administra a instalação para rodar avaliação.
pub fn rotas_do_barramento(bus: EventBus, skills: SkillsApiState) -> Router {
    create_sse_router(bus)
        .route_layer(axum::middleware::from_fn(
            identidade::so_admin_da_instalacao,
        ))
        .merge(
            create_skills_router(skills).route_layer(axum::middleware::from_fn(
                identidade::admin_da_instalacao_para_mudar,
            )),
        )
}
use zylos_swarm_orchestrator::SwarmOrchestrator;

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    pub event_bus: EventBus,
    pub skills_state: SkillsApiState,
    /// Swarm orchestrator for crew/task scheduling (Phase 2)
    pub swarm: Arc<SwarmOrchestrator>,
    /// Readiness flag — set to true after all subsystems are initialized (Task 7.1.1)
    pub ready: Arc<std::sync::atomic::AtomicBool>,
}

/// Handles for API routers that require Send+Sync wrappers around non-Sync stores.
/// Initialized in main.rs (async context) and passed to build_router.
pub struct ApiHandles {
    pub goals: goals_api::GoalsHandle,
    pub memory: memory_api::MemoryHandle,
    pub personalities: personalities_api::PersonalitiesHandle,
    pub sentinel: sentinel_api::SentinelHandle,
    pub evidence: evidence_api::EvidenceHandle,
}

/// Abre um banco SQLite tentando de novo quando outro processo/teste segura o lock
/// (`database is locked`). Para em erro de outra natureza ou após ~3 s.
async fn retry_locked<T, F, Fut>(what: &str, mut open: F) -> T
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, String>>,
{
    let mut last = String::new();
    for attempt in 0..15 {
        match open().await {
            Ok(v) => return v,
            Err(e) if e.contains("database is locked") => {
                last = e;
                tokio::time::sleep(std::time::Duration::from_millis(50 * (attempt + 1))).await;
            }
            Err(e) => panic!("failed to open {what}: {e}"),
        }
    }
    panic!("failed to open {what}: {last}");
}

/// Cria a pasta de um banco SQLite dado como URL (`sqlite:data/x.db`, `sqlite://data/x.db`)
/// ou caminho. Sem isto, a primeira subida numa pasta vazia caía com "unable to open
/// database file" (o `parent()` da URL crua era `sqlite:data`).
fn criar_pasta_do_banco(url: &str) {
    if let Some(pasta) = std::path::Path::new(arquivo_do_banco(url)).parent() {
        if !pasta.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(pasta);
        }
    }
}

/// O arquivo de um banco dado como URL do sqlx (`sqlite:x.db`, `sqlite://x.db?mode=rwc`) ou
/// caminho. O grafo de memória abre pelo rusqlite, que não entende a URL: com `sqlite:E:/...`
/// o Windows recusava o nome e a memória ficava desligada em toda subida.
fn arquivo_do_banco(url: &str) -> &str {
    let caminho = url
        .strip_prefix("sqlite://")
        .or_else(|| url.strip_prefix("sqlite:"))
        .unwrap_or(url);
    caminho.split('?').next().unwrap_or(caminho)
}

/// Span de cada requisição HTTP para o log: método e CAMINHO, nunca a query string. Nos WebSockets o
/// navegador manda o JWT em `?access_token=`, e o span padrão do `tower-http` gravaria a URL inteira.
pub fn span_sem_query<B>(req: &axum::http::Request<B>) -> tracing::Span {
    tracing::debug_span!("request", method = %req.method(), path = %req.uri().path())
}

type FazSpan = fn(&axum::http::Request<axum::body::Body>) -> tracing::Span;
type CamadaDeLog = tower_http::trace::TraceLayer<
    tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>,
    FazSpan,
>;

/// Camada de log de requisições do gateway (usa [`span_sem_query`]).
pub fn camada_de_log() -> CamadaDeLog {
    tower_http::trace::TraceLayer::new_for_http()
        .make_span_with(span_sem_query::<axum::body::Body> as FazSpan)
}

/// O estado das execuções montado pelo último [`build_router`] deste processo.
pub static ESTADO_EXECUCOES: std::sync::OnceLock<execucoes_api::ExecucoesState> =
    std::sync::OnceLock::new();

/// Build the consolidated API gateway router
pub fn build_router(state: AppState, handles: ApiHandles) -> Router {
    build_roteadores(state, handles).principal
}

/// Os roteadores do gateway, com os mesmos estados por dentro (F29).
pub struct Roteadores {
    /// Porta principal: por fora, `local_guard::so_desta_maquina`.
    pub principal: Router,
    /// Porta do celular: as mesmas rotas, com `celular::acesso::so_celular` por fora.
    pub celular: Router,
    /// Porta da extensão do navegador: as mesmas rotas, com `extensao::acesso::so_extensao`
    /// por fora.
    pub extensao: Router,
    /// O que a pessoa decidiu sobre a extensão (o `main` abre a porta com ele).
    pub extensao_estado: extensao::estado::ExtensaoState,
    /// Pareamento compartilhado (o `main` põe os dados do QR quando liga a porta).
    pub relay: relay_api::RelayState,
}

/// Monta a porta principal, a do celular e a da extensão sobre o mesmo roteador.
pub fn build_roteadores(state: AppState, handles: ApiHandles) -> Roteadores {
    // Sub-routers that consume their own state internally return Router<()>
    let cockpit = create_cockpit_router(state.event_bus.clone());
    // Separate SQLite-backed approval store for the REST API (list/resolve)
    let approval_sqlite_store = std::sync::Arc::new(tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let path = dados::sqlite_ou("ZYLOS_APPROVALS_DB", "aprovacoes.db");
            criar_pasta_do_banco(&path);
            // Vários gateways/testes abrindo o mesmo arquivo juntos disputam o lock da troca para
            // WAL e da migração ("database is locked"): tenta de novo antes de desistir.
            retry_locked("approvals store", || async {
                let store = zylos_approval::ApprovalStore::connect(&path)
                    .await
                    .map_err(|e| e.to_string())?;
                // Banco novo não tem a tabela: sem isto, criar/listar/resolver davam 500.
                store.run_migrations().await.map_err(|e| e.to_string())?;
                Ok(store)
            })
            .await
        })
    }));
    // F21: as remediações do Sentinel viram incidentes do SOAR; o estado das execuções nasce
    // mais abaixo e entra no `OnceLock`.
    let para_soar = soar_api::ParaIncidentes::default();
    // Fase 11.7: runtime do Sentinel (métricas → regras → gate HITL → SOAR/Axiom). As
    // remediações que esperam uma pessoa entram na caixa única de aprovações (F15.4).
    let sentinel_rt = std::sync::Arc::new(
        sentinel_runtime::SentinelRuntime::from_env(Box::new(para_soar.clone()))
            .with_event_bus(state.event_bus.clone())
            .with_aprovacoes(approval_sqlite_store.clone()),
    );
    // Pausas do agente aparecem na caixa de aprovações (e decidir lá destrava a execução).
    let avisos_aprovacoes = caixa_aprovacoes::Avisos::novo(state.event_bus.clone());
    let ponte_aprovacoes = caixa_aprovacoes::Ponte::com_avisos(
        approval_sqlite_store.clone(),
        avisos_aprovacoes.clone(),
    );
    let approval_sqlite_store_skills = approval_sqlite_store.clone();
    // F18.8: saúde detalhada (só quem administra a instalação).
    let saude_detalhada = saude::rotas(approval_sqlite_store.clone());
    let livro_correcao = correcao_api::LivroDaCorrecao::default();
    let approvals_state = approvals_api::ApprovalsState::new(approval_sqlite_store)
        .com_livro_correcao(livro_correcao.clone())
        .with_event_bus(state.event_bus.clone())
        .with_ponte(ponte_aprovacoes.clone())
        .with_sentinela(sentinel_rt.clone());
    // Prazos das aprovações (F15.6): lembrete na metade e expiração. `ZYLOS_APROVACAO_VIGIA_MS`
    // muda o intervalo (padrão 5 s).
    approvals_state.iniciar_vigia(std::time::Duration::from_millis(
        std::env::var("ZYLOS_APROVACAO_VIGIA_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(5_000)
            .max(50),
    ));
    let approvals = approvals_api::create_approvals_router(approvals_state);
    // Spaces: grupos de agentes que filtram Inbox e chat no cockpit (banco próprio, `ZYLOS_SPACES_DB`).
    let spaces_store = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let path = dados::sqlite_ou("ZYLOS_SPACES_DB", "spaces.db");
            if let Some(parent) = std::path::Path::new(path.trim_start_matches("sqlite:")).parent()
            {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            retry_locked("spaces store", || async {
                spaces_api::SpacesStore::connect(&path)
                    .await
                    .map_err(|e| e.to_string())
            })
            .await
        })
    });
    let spaces = spaces_api::create_spaces_router(spaces_store.clone());
    // Falhas de agentes: o gravador assina o barramento e guarda o que virou toast (`ZYLOS_FAILURES_DB`).
    let failures_store = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let path = dados::sqlite_ou("ZYLOS_FAILURES_DB", "falhas.db");
            if let Some(parent) = std::path::Path::new(path.trim_start_matches("sqlite:")).parent()
            {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            retry_locked("failures store", || async {
                failures_api::FailuresStore::connect(&path)
                    .await
                    .map_err(|e| e.to_string())
            })
            .await
        })
    });
    if let Err(e) = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(failures_store.spawn_recorder(&state.event_bus))
    }) {
        tracing::warn!(error = %e, "gravador de falhas não iniciou");
    }
    let failures = failures_api::create_failures_router(failures_store);
    // Registro de contratos de skills: pasta `ZYLOS_SKILLS_DIR` (padrão `data/skills`).
    // F33: o assimilador pede aprovação na mesma caixa para instalar plugins portados.
    let skills_registry = skills_api::create_skills_router(
        skills_api::SkillsState::do_ambiente()
            .com_aprovacoes(approval_sqlite_store_skills)
            .com_avisos(avisos_aprovacoes),
    );
    // Federação: nós de `ZYLOS_FEDERATION_PEERS`, sondados pelo health de cada um.
    let federation =
        federation_api::create_federation_router(federation_api::FederationState::do_ambiente());
    // Arquivos do cockpit: pasta `ZYLOS_FILES_DIR` (padrão `data/files`).
    let files = files_api::create_files_router(files_api::FilesState::do_ambiente());
    let tus = tus_api::create_tus_router(files_api::FilesState::do_ambiente());
    // F16: `/events`, `/ws` e o catálogo de skills do zylos-live-comm, com as travas.
    let sse = rotas_do_barramento(state.event_bus.clone(), state.skills_state.clone());
    let orchestrate = orchestrate_api::create_orchestrate_router().with_state(state.clone());
    let hermes = hermes_api::create_hermes_router(
        std::env::var("ZYLOS_HERMES_TOKEN")
            .ok()
            .filter(|t| t.len() >= 16),
    )
    .with_state(state.clone());
    let hermes_security =
        hermes_security_api::create_hermes_security_router().with_state(state.clone());
    let hermes_desktop =
        hermes_desktop_api::create_hermes_desktop_router().with_state(state.clone());
    let hermes_skill_evolution = hermes_skill_evolution_api::create_hermes_skill_evolution_router()
        .with_state(state.clone());
    let hermes_employee =
        hermes_employee_api::create_hermes_employee_router().with_state(state.clone());
    let bots = bots_api::create_bots_router_with_precos(
        zylos_pensar::Config::do_ambiente(),
        Some(state.event_bus.clone()),
        precos::Precos::do_ambiente(),
    );
    // F87: extensão do navegador, com porta própria.
    let extensao_estado = extensao::estado::ExtensaoState::carregar(dados::caminho("extensao"));
    let logins_dos_bots = logins_dos_bots::rotas(logins_dos_bots::Estado {
        logins: zylos_ferramentas::navegador::logins::Logins::do_ambiente(&bots_api::ambiente),
        pasta_bots: zylos_pensar::Config::do_ambiente().pasta_bots,
        extensao: extensao_estado.clone(),
        copias: Default::default(),
    });
    // F1: o agente com ferramentas (POST /bots/:nome/executar, /execucoes).
    ambientes::preparar();
    let mut registro = zylos_ferramentas::Registro::padrao_do_ambiente(&bots_api::ambiente);
    if let Err(e) = registro.registrar(zylos_rastreador::Rastrear::do_ambiente(&bots_api::ambiente))
    {
        tracing::warn!(erro = %e, "web.rastrear recusada");
    }
    // 75.15: uma página pela API oficial do site.
    if let Err(e) = registro.registrar(zylos_rastreador::ExtrairSite::novo(
        zylos_ferramentas::web::OpcoesWeb::do_ambiente(&bots_api::ambiente),
    )) {
        tracing::warn!(erro = %e, "web.extrair recusada");
    }
    // F34.6: aprender a consultar um site que não tem API.
    for f in zylos_rastreador::ferramenta_aprender::do_ambiente(&bots_api::ambiente) {
        if let Err(e) = registro.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta de aprender sites recusada");
        }
    }
    // F39.98 a F39.103: copiar um site da própria pessoa, com prévia e comparação.
    if let Err(e) = registro.registrar(zylos_rastreador::Clonar::novo(
        zylos_ferramentas::web::OpcoesWeb::do_ambiente(&bots_api::ambiente),
        zylos_ferramentas::navegador::Sessoes::do_ambiente(&bots_api::ambiente),
        zylos_rastreador::clone_cache::pasta_do_ambiente(&bots_api::ambiente),
    )) {
        tracing::warn!(erro = %e, "web.clonar recusada");
    }
    // F83: ler, comparar, marcar e montar contratos em Word.
    for f in zylos_minutas::ferramentas::do_ambiente(&bots_api::ambiente) {
        if let Err(e) = registro.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta de contrato recusada");
        }
    }
    // F82.7: citações, prazo, prescrição, fichas, autos, caso e consultas aos tribunais.
    for f in zylos_juridico_ferramentas::do_ambiente(&bots_api::ambiente) {
        if let Err(e) = registro.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta jurídica recusada");
        }
    }
    // F73: pontes para programas sem API.
    for f in pontes::ferramentas(
        &zylos_pensar::casa_zylos(&bots_api::ambiente),
        bots_api::ambiente("ZYLOS_COFRE_SENHA"),
        handles.evidence.clone(),
    ) {
        if let Err(e) = registro.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta de ponte recusada");
        }
    }
    for f in ferramentas_integracoes::do_ambiente(&bots_api::ambiente) {
        if let Err(e) = registro.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta de integração recusada");
        }
    }
    let estado_execucoes = execucoes_api::ExecucoesState::novo(
        zylos_pensar::Config::do_ambiente(),
        precos::Precos::do_ambiente(),
        registro,
    );
    // F33: a evolução (conhecimento em ~/.zylos/conhecimento, revisor depois de cada execução).
    let evolucao = evolucao_api::do_ambiente(&bots_api::ambiente, Some(handles.evidence.clone()));
    // Injeção de memória/perfil no prompt (`[memoria_prompt]`): recurso opcional. Se o
    // grafo de memória falhar ao abrir (disco cheio, permissão, arquivo corrompido),
    // seguimos sem injeção — o gateway não pode cair por causa de um recurso auxiliar.
    // `ContextGraph::open` é sync e rápido (só abre/cria o SQLite). Em runtime multi-thread
    // usamos `block_in_place` para não segurar o worker; em current_thread (testes padrão do
    // `#[tokio::test]`) `block_in_place` entra em pânico, então abrimos direto.
    let memoria_grafo = {
        let pasta = zylos_ferramentas::memoria::pasta_do_ambiente(&bots_api::ambiente);
        let abrir = || match zylos_ferramentas::memoria::grafo_da_pasta(&pasta) {
            Ok(g) => Some(g),
            Err(e) => {
                tracing::warn!(
                    erro = %e,
                    "memoria_prompt: falha ao abrir grafo; injeção de memória desligada"
                );
                None
            }
        };
        if tokio::runtime::Handle::current().runtime_flavor()
            == tokio::runtime::RuntimeFlavor::CurrentThread
        {
            abrir()
        } else {
            tokio::task::block_in_place(abrir)
        }
    };
    let estado_execucoes = estado_execucoes
        .com_caixa(ponte_aprovacoes)
        .com_livro(handles.evidence.clone())
        .com_evolucao(evolucao.clone())
        // Toda execução (rotas, agendas, gatilhos) publica TaskCompleted no barramento ao fim.
        .com_event_bus(state.event_bus.clone());
    // 72.7: a limpeza diária da memória e as rotas que devolvem o que ela apagou.
    let limpeza_memoria = memoria_grafo.clone().map(|grafo| {
        limpeza_memoria::ligar(grafo.clone());
        limpeza_memoria::rotas(grafo)
    });
    let estado_execucoes = match memoria_grafo {
        Some(grafo) => estado_execucoes.com_memoria_prompt(grafo, handles.personalities.clone()),
        None => estado_execucoes,
    };
    // F4: execuções duráveis (sobrevivem a reiniciar o gateway).
    let estado_execucoes = match execucoes_api::banco_do_ambiente() {
        Some(b) => estado_execucoes.com_banco(b),
        None => estado_execucoes,
    };
    limpeza_imagens::ligar(&estado_execucoes);
    // F33: curador e pesquisador trabalham quando o zylos fica ocioso.
    if let Some(evo) = &estado_execucoes.memoria.evolucao {
        evolucao_api::ligar_laco_ocioso(evo.clone(), estado_execucoes.clone());
    }
    // F37.1: a fila de PRs do próprio zylos (só com <dados>/prs/config.json). O segredo da
    // janela de aprovação já foi lido e apagado do ambiente na primeira linha do main.
    let fila_prs = prs_api::do_ambiente();
    if let Some(g) = &fila_prs {
        prs_api::ligar_laco(g.clone());
    }
    // F21: Sentinel e egress (segredo barrado) mandam incidentes para o SOAR.
    let _ = para_soar.0.set(estado_execucoes.clone());
    soar_api::ligar_egress(&estado_execucoes);
    // F100: o zylos confere a si mesmo, acha a causa do que está errado e avisa.
    aiops::ligar(&estado_execucoes);
    livro_correcao.ligar(&estado_execucoes);
    // Servidores MCP do ~/.zylos/mcp.toml conectam em segundo plano. As execuções
    // interrompidas só voltam DEPOIS: uma execução restaurada antes do MCP conectar não
    // enxergava as ferramentas dele e respondia "ferramenta desconhecida" (achado pelos
    // testes de caos, F13.8).
    // F37.16: perguntas dos servidores MCP vão para a pessoa (antes de conectar, para eles
    // saberem que o zylos pergunta).
    mcp_perguntas::ligar();
    // F28.8: APIs importadas por OpenAPI voltam como ferramentas `api.*`.
    let apis = apis_api::carregar(&estado_execucoes);
    if apis > 0 {
        tracing::info!(apis, "APIs importadas ligadas");
    }
    for aviso in execucoes_api::avisos_dos_ganchos(&estado_execucoes.cfg.pasta_bots) {
        tracing::warn!("{aviso}");
    }
    if let Ok(h) = tokio::runtime::Handle::try_current() {
        let e = estado_execucoes.clone();
        h.spawn(async move {
            match ferramentas_api::recarregar(&e).await {
                Ok(s) if !s.is_empty() => tracing::info!(servidores = s.len(), "MCP conectado"),
                Ok(_) => {}
                Err(err) => tracing::warn!(erro = %err, "mcp.toml com problema"),
            }
            if e.banco.is_some() {
                let n = execucoes_api::restaurar(&e).await;
                if n > 0 {
                    tracing::info!(execucoes = n, "execuções restauradas do banco");
                }
            }
        });
    }
    // F6: o orquestrador de DAG roda nós `agente` e `ferramenta` no mesmo motor.
    let orchestrate = orchestrate.layer(axum::Extension(estado_execucoes.clone()));
    let hermes = hermes.layer(axum::Extension(estado_execucoes.clone()));
    // F33 33.5: o minerador de erros lê as execuções terminadas.
    let evolucao_rotas =
        evolucao_api::router(evolucao.clone()).layer(axum::Extension(estado_execucoes.clone()));
    // F7: rastreamentos que pararam no meio continuam.
    if tokio::runtime::Handle::try_current().is_ok() {
        let n = crawl_api::retomar(&estado_execucoes.areas);
        if n > 0 {
            tracing::info!(rastreamentos = n, "rastreamentos retomados");
        }
        // F8: fluxos com agenda (cron) disparam sozinhos.
        fluxos_api::agendar(estado_execucoes.clone());
        // F34.12: gatilhos do projeto (.zylos/gatilhos.toml nas pastas aprovadas).
        gatilhos_api::ligar(estado_execucoes.clone());
        let execucoes = Arc::downgrade(&estado_execucoes.execucoes);
        desempenho_api::ligar(move |id| {
            execucoes
                .upgrade()
                .and_then(|m| m.get(id).map(|x| x.value().clone()))
                .is_some_and(|x| x.execucao.lock().is_ok_and(|e| !e.estado.terminou()))
        });
        // Gatilhos por eventos internos do barramento (ZylosEvent).
        gatilhos_evento::iniciar(
            estado_execucoes.clone(),
            state.event_bus.clone(),
            gatilhos_evento::GatilhosEvento::novo(),
        );
        // F9: cargos com pulso acordam sozinhos.
        empresas_api::agendar(estado_execucoes.clone());
        // F11: bots respondendo no Telegram.
        canais_api::ligar(&estado_execucoes);
        // F25.1f: sandboxes vencidos e sobras de antes são apagados.
        sandboxes_api::ligar(&estado_execucoes);
        // F34.23: ambientes por conversa: varre os contêineres e limpa as sobras.
        ambientes::vigiar();
        // F79.6: disco e memória do PC.
        zylos_sandbox::recursos::vigiar(|m| {
            use zylos_sandbox::recursos::Mudanca;
            let texto = match m {
                Mudanca::Baixou(faltas) => format!(
                    "O computador está com pouco espaço: {}. Trabalho pesado novo vai esperar \
                     até liberar. Não apaguei nada.",
                    faltas.join("; ")
                ),
                Mudanca::Voltou => {
                    "O computador voltou a ter espaço; o trabalho pesado segue.".to_string()
                }
            };
            tokio::spawn(async move { canais_api::avisar(&texto).await });
        });
        // F77.2: decisor em sombra (só com ZYLOS_DECISOR=sombra).
        decisor_sombra::ligar(&estado_execucoes);
    }
    // `zylos-gateway --mcp-stdio` (F27.2) usa o mesmo estado sem servir HTTP.
    let _ = ESTADO_EXECUCOES.set(estado_execucoes.clone());
    let tokens_pessoais = estado_execucoes.seguranca.tokens.clone();
    let auditoria = estado_execucoes.seguranca.auditoria.clone();
    let a2a = a2a_api::create_a2a_router(estado_execucoes.clone());
    let a2a_raiz = a2a_api::create_a2a_raiz(estado_execucoes.clone());
    // F49.8: a ata da sala usa os mesmos bots.
    let modelo_sala = (
        estado_execucoes.cfg.clone(),
        estado_execucoes.cliente.clone(),
        estado_execucoes.clone(),
    );
    let threads = threads_api::ThreadsStore::from_env().expect("threads store");
    // F79.9: a busca da pessoa em todas as conversas dela.
    let busca = busca_conversas::BuscaConversas::from_env()
        .expect("índice das conversas")
        .com_sentido(zylos_rag::desta_maquina(&bots_api::ambiente));
    let conversas =
        busca_conversas::router(estado_execucoes.clone(), threads.clone(), busca.clone()).merge(
            cerebro_busca::router(estado_execucoes.clone(), threads.clone(), busca.clone()),
        );
    let conversas = conversas.merge(cerebro_ficha::rotas(cerebro_ficha::Fichario {
        execucoes: estado_execucoes.clone(),
        threads: threads.clone(),
        busca: busca.clone(),
        casa: zylos_pensar::casa_zylos(&bots_api::ambiente),
        ambiente: std::sync::Arc::new(bots_api::ambiente),
    }));
    let esquecedor = cerebro_esquecer::Esquecedor {
        st: estado_execucoes.clone(),
        threads: threads.clone(),
        busca,
        dados: zylos_pensar::casa_zylos(&bots_api::ambiente),
        memoria: zylos_ferramentas::memoria::pasta_do_ambiente(&bots_api::ambiente),
    };
    // F110.4: antes de atender, o zylos já sabe que clientes não saem do computador.
    tokio::task::block_in_place(|| {
        cerebro_reservados::valer_todas(&esquecedor.st.areas.cadernos);
    });
    // F110.3: uma cópia antiga foi restaurada. Os nomes esquecidos saem antes de o zylos atender.
    if esquecidos::ha_pendente(&esquecedor.dados) {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(esquecedor.esquecer_de_novo())
        });
    }
    let conversas = conversas.merge(cerebro_esquecer::rotas(esquecedor));
    let conversas = conversas.merge(limpeza_memoria.unwrap_or_default());
    // F89.7: as páginas que se escrevem, quando a pessoa liga.
    let escrita = cerebro_escrita::Escrita::novo(estado_execucoes.clone(), threads.clone());
    tokio::spawn(cerebro_escrita::manter(escrita.clone()));
    let conversas = conversas.merge(cerebro_escrita::rotas(escrita));
    // F110.6: o que o zylos não sabia e a pessoa respondeu é perguntado de novo toda noite.
    tokio::spawn(cerebro_provas::manter(estado_execucoes.clone()));
    let conversas = conversas.merge(cerebro_provas::rotas(estado_execucoes.clone()));
    let importar_espacos = caderno_importar::rotas(caderno_importar::Importacao {
        notas: handles.memory.clone(),
        espacos: spaces_store,
        cadernos: estado_execucoes.areas.cadernos.clone(),
    });
    let execucoes_da_extensao = estado_execucoes.clone();
    let execucoes = execucoes_api::create_execucoes_router(estado_execucoes);

    // Dedicated API routers with Send+Sync handles
    let goals = goals_api::create_goals_router(handles.goals);
    let memory = memory_api::create_memory_router(handles.memory);
    let personalities = personalities_api::create_personalities_router(handles.personalities);
    let sentinel = sentinel_api::create_sentinel_router(handles.sentinel);
    let evidence = evidence_api::create_evidence_router(handles.evidence);
    sentinel_rt.spawn_loop(sentinel_runtime::tick_interval_from_env());
    let sentinel_runtime_routes =
        sentinel_runtime::create_sentinel_runtime_router(sentinel_rt.clone());

    // Phase 2 aggregated status endpoint (used by cockpit components: memory, tasks, personalities, sentinel, swarm, evidence, hitl)
    let phase2_state = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(phase2_integration::Phase2State::init())
    });
    let phase2 = match phase2_state {
        // Contagens da instalação inteira (memória, swarm, livro, takeover): só quem a administra.
        Ok(ps) => phase2_integration::create_phase2_router(ps).route_layer(
            axum::middleware::from_fn(identidade::so_admin_da_instalacao),
        ),
        Err(e) => {
            tracing::warn!(error = %e, "Phase2 subsystems failed to init; /phase2/status will be unavailable");
            Router::new()
        }
    };

    let ready_flag = state.ready.clone();
    let root_health = Router::new()
        .route(
            "/gateway/health",
            get(|| async {
                axum::Json(serde_json::json!({
                    "service": "zylos-gateway",
                    "status": "healthy",
                    "version": env!("CARGO_PKG_VERSION"),
                }))
            }),
        )
        .route(
            "/gateway/ready",
            get(move || {
                let ready = ready_flag.clone();
                async move {
                    use std::sync::atomic::Ordering;
                    if ready.load(Ordering::Relaxed) {
                        axum::Json(serde_json::json!({"status": "ready"}))
                    } else {
                        axum::Json(serde_json::json!({"status": "not_ready"}))
                    }
                }
            }),
        )
        .route(
            "/gateway/live",
            get(|| async { axum::Json(serde_json::json!({"status": "alive"})) }),
        );

    // === Fase 11.4 T11.4.6: Health check endpoints padronizados ===
    // `/api/v1/health` vem do router do cockpit (zylos-live-comm), que devolve
    // status/active_streams/version/service — formato que o cockpit consome.
    // Não registrar `/health` aqui de novo: o axum entra em pânico com rota duplicada.
    let api_health = Router::new().route(
        "/cockpit/health",
        get(|| async {
            axum::Json(serde_json::json!({
            "status": "ok",
            "component": "cockpit",
            "endpoints_available": [
            "/api/v1/channels",
            "/api/v1/computer-view/sessions",
            "/api/v1/hermes/skills",
            "/api/v1/goals",
            "/api/v1/memory",
            "/api/v1/personalities",
            "/api/v1/sentinel",
            "/api/v1/evidence",
            "/api/v1/phase2/status",
            "/api/v1/integrations/status"
            ]
            }))
        }),
    );

    // New Fase 9 routers (channels + computer-view)
    let channels_store = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let path = dados::sqlite_ou("ZYLOS_CHANNELS_DB", "canais.db");
            criar_pasta_do_banco(&path);
            // Testes em paralelo abrem o mesmo arquivo: `database is locked` é passageiro.
            // Migração e semente são idempotentes, então a sequência inteira pode repetir.
            retry_locked("channels store", || async {
                let store = zylos_channels::ChannelsStore::connect(&path)
                    .await
                    .map_err(|e| e.to_string())?;
                store.run_migrations().await.map_err(|e| e.to_string())?;
                store.seed_defaults().await.map_err(|e| e.to_string())?;
                Ok(store)
            })
            .await
        })
    });
    let channels = channels_api::create_channels_router(channels_api::ChannelsHandle::from_store(
        channels_store,
    ));
    // O mesmo relay serve o WebSocket do cockpit e a rota onde o agente empurra frames.
    // Servidores VNC a que o gateway pode se conectar (ZYLOS_VNC_ALLOW_HOSTS; vazia = nenhum).
    let computer_view_base = computer_view_api::ComputerViewHandle::new()
        .with_vnc_permitidos(computer_view_api::vnc_permitidos_do_ambiente());
    let auth_state = auth_api::AuthState::from_env();
    #[cfg_attr(
        not(feature = "input-injection"),
        allow(
            unused_mut,
            reason = "o mut só é preciso com a feature input-injection ligada"
        )
    )]
    let mut relay_state = webrtc_relay::WebRtcRelayState::new()
        // Logout e token vencido derrubam a entrada de uma conexão que já estava aberta.
        .with_verificador(auth_state.token_service());
    // Entrada remota (cliques e teclas): desligada por padrão; ver `remote_input` para as travas.
    // Só vale para a tela DESTE computador: sem a captura local ligada, os quadros vêm de outro lugar
    // (um agente que empurra imagens, outra máquina) e um clique acertaria o computador errado.
    match remote_input::decidir_porta(
        remote_input::ligada_por_env(),
        computer_view_api::captura_local_ligada(),
        cfg!(feature = "input-injection"),
    ) {
        remote_input::Porta::Desligada => {}
        remote_input::Porta::SemCaptura => tracing::error!(
            "{}=1, mas a captura local ({}) está desligada: a entrada remota continua desligada",
            remote_input::ENTRADA_ENV,
            computer_view_api::CAPTURA_LOCAL_ENV
        ),
        remote_input::Porta::SemInjetor => tracing::error!(
            "{}=1, mas este gateway foi compilado sem `--features input-injection`: a entrada remota continua desligada",
            remote_input::ENTRADA_ENV
        ),
        remote_input::Porta::Ligar => {
            #[cfg(feature = "input-injection")]
            match remote_input::InjetorReal::novo() {
                Ok(injetor) => {
                    tracing::warn!(
                        "entrada remota LIGADA ({}=1): quem assume o controle de uma sessão move o mouse e digita neste computador",
                        remote_input::ENTRADA_ENV
                    );
                    relay_state =
                        relay_state.with_entrada(std::sync::Arc::new(remote_input::Entrada::new(
                            std::sync::Arc::new(injetor),
                            computer_view_base.manager.clone(),
                        )));
                }
                Err(e) => {
                    tracing::error!(error = %e, "entrada remota pedida, mas o injetor não subiu")
                }
            }
        }
    }
    let computer_view_handle = computer_view_base.with_relay(relay_state.clone());
    // Opt-in: fotografa o monitor deste computador para quem assiste uma sessão local.
    if computer_view_api::captura_local_ligada() {
        computer_view_api::spawn_captura_local(
            computer_view_handle.clone(),
            computer_view_api::intervalo_captura(),
        );
    }
    let computer_view = computer_view_api::create_computer_view_router(computer_view_handle);
    let webrtc_relay = webrtc_relay::create_webrtc_relay_router(relay_state);
    let api_auth_state =
        api_auth::ApiAuth::new(auth_state.token_service()).com_tokens(tokens_pessoais.clone());
    if !api_auth_state.enforced() {
        tracing::warn!(
            "ZYLOS_AUTH_SECRET ausente: /api/v1 sem login (só local); aprovações só por quem está nesta máquina"
        );
    }
    let auth = auth_api::create_auth_router_with(
        auth_state
            .clone()
            .com_auditoria(auditoria.clone())
            .com_tokens(tokens_pessoais.clone()),
    );
    let integrations = integrations_api::create_integrations_router(
        integrations_api::IntegrationsState::from_env(),
    );
    let analytics =
        analytics_api::create_analytics_router(analytics_api::AnalyticsHandle::from_env());
    // 63.12: as regras com prova juntam as falhas que a evolução gravou das execuções.
    let analytics = match &evolucao {
        Some(evo) => analytics.layer(axum::Extension(evo.clone())),
        None => analytics,
    };
    let crdt_state = crdt_sync::CrdtSyncState::with_store_path(std::path::Path::new(
        &dados::caminho_ou("ZYLOS_CRDT_DB", "crdt.db"),
    ))
    .with_token_service(auth_state.token_service());
    crdt_sync::spawn_gc_task(&crdt_state);
    let crdt = crdt_sync::create_crdt_sync_router(crdt_state);

    // F27.6: OAuth 2.1 dos clientes MCP remotos (fora de /api/v1: sem o middleware de token).
    let oauth = oauth_mcp::rotas(oauth_mcp::OAuth::do_ambiente(
        tokens_pessoais.clone(),
        auth_state.token_service(),
    ));

    // F49.4: as salas ficam em memória; F49.9: as reuniões marcadas ficam em arquivo e as
    // salas delas são refeitas na subida.
    let salas = sala_api::SalasApi::default()
        .com_modelo(modelo_sala.0, modelo_sala.1)
        .com_agenda(sala_agenda::Agendas::do_ambiente(), modelo_sala.2)
        .com_controle(sala_controle::ControleDaSala::do_ambiente());
    sala_agenda::ligar(salas.clone());
    // F49.15: controle remoto da tela do dono (desligado por padrão).
    salas.ligar_controle();
    // F49.13: atas (e gravações) vencidas saem do disco e a exclusão vai para a auditoria.
    sala_guarda::ligar(salas.clone());
    let abas_que_faltam = rotas_abas::Faltam::default();
    let relay = relay_api::RelayState::from_env();
    // As `mobile.*` alcançam os celulares pareados pelos canais abertos aqui.
    zylos_ferramentas::mobile::remoto::instalar(Arc::new(
        crate::celular::aparelhos::PonteCelular {
            canais: relay.canais.clone(),
            store: relay.store.clone(),
        },
    ));
    let rotas = Router::new()
        .merge(root_health)
        .merge(oauth)
        .merge(a2a_raiz)
        .merge(sala_api::rotas_publicas(salas.clone()))
        .nest(
            "/api/v1",
            api_health
                .merge(rotas_abas::rotas(abas_que_faltam.clone()))
                .merge(cockpit)
                .merge(sse)
                .merge(orchestrate)
                .merge(hermes)
                .merge(hermes_security)
                .merge(hermes_desktop)
                .merge(hermes_skill_evolution)
                .merge(hermes_employee)
                .merge(bots.layer(axum::Extension(threads.clone())))
                .merge(execucoes)
                .merge(a2a)
                .merge(goals)
                .merge(memory)
                .merge(importar_espacos)
                .merge(personalities)
                .merge(sentinel)
                .merge(sentinel_runtime_routes)
                .merge(evidence)
                .merge(phase2)
                .merge(channels)
                .merge(computer_view)
                .merge(webrtc_relay)
                .merge(auth)
                .merge(integrations)
                .merge(analytics)
                .merge(crdt)
                .merge(approvals)
                .merge(spaces)
                .merge(failures)
                .merge(evolucao_rotas)
                .merge(prs_api::router(fila_prs))
                .merge(terminais_api::router())
                .merge(skills_registry)
                .merge(federation)
                .merge(files)
                .merge(tus)
                .merge(protocolos_api::rotas())
                .merge(agents_api::create_agents_router(state.swarm.clone()))
                .merge(subagents_api::create_subagents_router(state.swarm.clone()))
                .merge(conversas)
                .merge(threads_api::create_threads_router(threads))
                .merge(extensao::rotas(
                    extensao_estado.clone(),
                    execucoes_da_extensao,
                ))
                // F32.14: os logins que a pessoa dá aos bots no navegador.
                .merge(logins_dos_bots)
                .merge(relay_api::create_relay_router(relay.clone()))
                .merge(reactions_api::create_reactions_router(
                    reactions_api::ReactionsState::from_env(),
                ))
                .merge(saude_detalhada)
                // Desembaraço C3: listas e limites que o cockpit lê em vez de copiar.
                .merge(contrato_api::rotas())
                // F18.7: encerramento limpo pedido pelo desktop ou pelo serviço.
                .merge(encerramento::rotas())
                .merge(sala_api::rotas_api(salas)),
        );
    // F39.76: quais abas do cockpit este gateway não atende (OPTIONS ao roteador interno, sem
    // rodar handler; o cockpit pergunta em GET /api/v1/rotas/abas).
    let faltam = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(rotas_abas::faltam(&rotas))
    });
    if !faltam.is_empty() {
        tracing::warn!(
            ?faltam,
            "abas do cockpit sem rota neste gateway: ficam escondidas"
        );
    }
    let _ = abas_que_faltam.set(faltam);
    let base = rotas
        .merge(moldura_app::rotas())
        // F18.5: o cockpit na própria origem, quando há uma pasta com ele (reserva: só o que
        // nenhuma rota acima atende).
        .merge(
            cockpit_servido::rotas(cockpit_servido::pasta_do_ambiente(&bots_api::ambiente))
                .unwrap_or_default(),
        )
        // F16 16.8: por dentro do exigir_auth, para já ver a identidade.
        .layer(axum::middleware::from_fn_with_state(
            auditoria,
            auditoria::auditar,
        ))
        .layer(axum::middleware::from_fn_with_state(
            api_auth_state,
            api_auth::exigir_auth,
        ))
        // F19 19.D3: com ZYLOS_TOKEN_PROCESSO (gateway embutido no desktop) só o app entra.
        .layer(axum::middleware::from_fn_with_state(
            token_processo::TokenProcesso::do_ambiente(),
            token_processo::exigir_token_processo,
        ))
        .layer(axum::middleware::from_fn_with_state(
            sentinel_rt,
            sentinel_runtime::track_requests,
        ))
        .layer(axum::middleware::from_fn(
            security_headers::security_headers,
        ))
        // F39.50: durante o encerramento, trabalho novo recebe 503 (saúde segue respondendo).
        .layer(axum::middleware::from_fn_with_state(
            encerramento::sinal(),
            encerramento::recusar_durante_encerramento,
        ))
        .layer(camada_de_log())
        // F15: per-IP token-bucket rate limiter (ZYLOS_RATE_LIMIT_RPS, default 100).
        .layer(axum::middleware::from_fn_with_state(
            rate_limit::RateLimiter::from_env(),
            rate_limit::RateLimiter::middleware,
        ))
        // F60.12: código fixo, "tentar de novo" e versão do contrato em toda resposta de erro
        // (por fora do limitador, para o 429 dele também levar a marca).
        .layer(axum::middleware::from_fn(erros_contrato::marcar_erro))
        .layer({
            // F19: CORS com métodos/headers explícitos + origens via ZYLOS_CORS_ORIGINS.
            use axum::http::{HeaderName, Method};
            let mut cors = tower_http::cors::CorsLayer::new()
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::PATCH,
                    Method::DELETE,
                    Method::OPTIONS,
                ])
                .allow_headers([
                    axum::http::header::AUTHORIZATION,
                    axum::http::header::CONTENT_TYPE,
                    HeaderName::from_static("x-requested-with"),
                    // F39.77: o cockpit manda a chave de operação em todo envio do chat;
                    // sem ela aqui, o preflight do app desktop (outra origem) barra o fetch.
                    HeaderName::from_static(operacoes::CABECALHO_CHAVE),
                    // 34.17: o envio que continua de onde parou.
                    HeaderName::from_static("tus-resumable"),
                    HeaderName::from_static("upload-offset"),
                    HeaderName::from_static("upload-length"),
                    HeaderName::from_static("upload-metadata"),
                ])
                .expose_headers([
                    axum::http::header::LOCATION,
                    HeaderName::from_static("upload-offset"),
                ]);
            if let Ok(origins_env) = std::env::var("ZYLOS_CORS_ORIGINS") {
                let origins: Vec<_> = origins_env
                    .split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if origins.is_empty() {
                    tracing::warn!(
                        "ZYLOS_CORS_ORIGINS definido mas vazio — usando apenas origens locais"
                    );
                    cors = cors.allow_origin(tower_http::cors::AllowOrigin::predicate(
                        local_guard::cors_origem_local,
                    ));
                } else {
                    cors = cors.allow_origin(tower_http::cors::AllowOrigin::list(origins));
                }
            } else {
                cors = cors.allow_origin(tower_http::cors::AllowOrigin::predicate(
                    local_guard::cors_origem_local,
                ));
            }
            cors
        });
    Roteadores {
        // Camada mais externa: roda antes de tudo, inclusive da resposta de CORS ao preflight.
        principal: base
            .clone()
            .layer(axum::middleware::from_fn(local_guard::so_desta_maquina)),
        // A do celular troca o `local_guard` pela própria trava (token de aparelho, lista de
        // rotas, sem `Origin`).
        celular: base.clone().layer(axum::middleware::from_fn_with_state(
            relay.clone(),
            celular::acesso::so_celular,
        )),
        extensao: base.layer(axum::middleware::from_fn_with_state(
            extensao_estado.clone(),
            extensao::acesso::so_extensao,
        )),
        extensao_estado,
        relay,
    }
}

#[cfg(test)]
mod testes_de_log {
    use super::camada_de_log;
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    #[derive(Clone, Default)]
    struct Saida(Arc<Mutex<Vec<u8>>>);

    impl Write for Saida {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_url_sqlite_vira_o_caminho_do_arquivo() {
        for url in ["sqlite:/d/memoria.db", "sqlite:///d/memoria.db?mode=rwc"] {
            assert_eq!(super::arquivo_do_banco(url), "/d/memoria.db");
        }
        assert_eq!(super::arquivo_do_banco("data/x.db"), "data/x.db");
    }

    #[tokio::test]
    async fn o_log_da_requisicao_nao_grava_a_query_string_onde_vai_o_jwt() {
        let saida = Saida::default();
        let escritor = saida.clone();
        let sub = tracing_subscriber::fmt()
            .with_writer(move || escritor.clone())
            .with_max_level(tracing::Level::DEBUG)
            .with_ansi(false)
            .finish();
        let _guarda = tracing::subscriber::set_default(sub);
        let app = axum::Router::new()
            .route("/x", axum::routing::get(|| async { "ok" }))
            .layer(camada_de_log());
        let resp = app
            .oneshot(
                axum::http::Request::builder()
                    .uri("/x?access_token=eyJ.SEGREDO.assinatura")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        let texto = String::from_utf8(saida.0.lock().unwrap().clone()).unwrap();
        assert!(
            texto.contains("path=/x"),
            "o log deveria ter o caminho: {texto}"
        );
        assert!(
            !texto.contains("SEGREDO"),
            "o JWT vazou para o log: {texto}"
        );
        assert!(!texto.contains("access_token"), "{texto}");
    }
}
