//! Módulo wasm "extras": os painéis secundários do cockpit, carregados sob demanda.
//!
//! O app principal (`zylos-cockpit`) só traz o shell, o chat, o Inbox, a Activity e as aprovações.
//! Ao abrir uma aba secundária, `ExtraHost` carrega `extras.js` + `extras_bg.wasm` (uma vez) e chama
//! `mount_extra`, que monta o painel num elemento da página com um runtime Leptos próprio.
//! Contextos (tema, toast, i18n) são recriados aqui; o estilo é o mesmo CSS global da página.
#![recursion_limit = "256"]
#![forbid(unsafe_code)]

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use zylos_cockpit::components::analytics_panel::AnalyticsPanel;
use zylos_cockpit::components::telas_do_chat;
use zylos_cockpit::components::{
    provide_theme, provide_toast_store, AgentAvatarsGrid, AgentAwarenessPanel, AgentsPanel,
    ApisOpenApiPanel, ChannelPanel, CollabPanel, EmployeeGovernancePanel, EvidenceLedgerPanel,
    FederationDashboard, FileManager, FleetAuditorPanel, GoalsPanel, IntegrationsPanel,
    MemoriaBots, MemoryTimeline, PersonalitiesPanel, PhoneRelayPanel, SecurityPanel, SentinelPanel,
    SkillEditorPanel, SkillEvolutionPanel, SkinThemesPanel, SoarDashboard, SubagentStatusCards,
    SwarmDagPanel, SwarmTopologyPanel, TaskTriagePanel, TasksDag, ThreadManager, ToastContainer,
    VoicePanel,
};
use zylos_cockpit::i18n::{provide_i18n, Locale};

/// Painel de uma aba secundária (a chave é `Tab::css_class()`).
fn panel_for(key: &str) -> AnyView {
    // Quadros de uma execução (F25.1m), montados pela linha do tempo do app principal.
    if let Some(id) = key.strip_prefix("quadros:") {
        let id = id.to_string();
        return view! { <zylos_cockpit::components::quadros::Quadros execucao_id=id /> }.into_any();
    }
    // 44.7: economia por ferramenta da execução, montada pela linha do tempo. F61.14: o link
    // de visitante vem junto, para não somar nada ao módulo principal.
    if let Some(id) = key.strip_prefix("economia:") {
        let id = id.to_string();
        // 63.6: junto, o tempo de cada gancho na mesma execução.
        let vid = id.clone();
        let id2 = id.clone();
        return view! {
            <zylos_cockpit::components::economia::Economia execucao_id=id />
            <zylos_cockpit::components::visitante::Visitante execucao_id=vid />
            <zylos_cockpit::components::medidas_ganchos::MedidasGanchos execucao_id=id2 />
        }
        .into_any();
    }
    // F47.11: planilhas do projeto, montadas pela aba Projetos (fora do módulo principal
    // pelo limite de 1 MB).
    if let Some(projeto) = key.strip_prefix("planilhas:") {
        let projeto = projeto.to_string();
        return view! { <zylos_cockpit::components::planilha_grade::PlanilhasDoProjeto projeto=projeto /> }
            .into_any();
    }
    // 31.10 e 31.11: as outras abas do projeto aberto.
    if let Some(projeto) = key.strip_prefix("biblioteca:") {
        let projeto = projeto.to_string();
        return view! { <zylos_cockpit::components::projeto_biblioteca::BibliotecaDoProjeto projeto=projeto /> }
            .into_any();
    }
    if let Some(projeto) = key.strip_prefix("agendadas:") {
        let projeto = projeto.to_string();
        return view! { <zylos_cockpit::components::projeto_agendadas::AgendadasDoProjeto projeto=projeto /> }
            .into_any();
    }
    match key {
        // 31.13: o formulário de projeto novo, montado pela aba Projetos.
        "projeto-novo" => view! { <zylos_cockpit::components::projeto_novo::NovoProjeto /> }.into_any(),
        // F47.7 e F47.2: "Meu mês" e o mapa do que automatizar, montados pela aba Análises.
        // F47.9: artefato instalado como app, montado pelo `main` do cockpit.
        "app-artefato" => view! { <zylos_cockpit::components::app_artefato::AppArtefato /> }.into_any(),
        "meu-mes" => view! {
            <zylos_cockpit::components::meu_mes::MeuMes />
            <zylos_cockpit::components::meu_mes::MapaAutomacao />
        }
        .into_any(),
        // Cartões do chat (F37.16, F37.22): montados pelo `CartoesChat` do app principal.
        "chat-cartoes" => view! {
            <zylos_cockpit::components::previa_app::PreviaApp />
            <zylos_cockpit::components::perguntas_mcp::PerguntasMcp />
            <zylos_cockpit::components::perguntas_mcp::ProjetosMcp />
        }
        .into_any(),
        // Empresas dentro da aba Projetos (F62.6): fora do módulo principal pelo limite de 1 MB.
        "empresas" => view! { <zylos_cockpit::components::empresas_panel::PainelEmpresas /> }.into_any(),
        // Seção Mods das preferências (F41): fica fora do módulo principal pelo limite de 1 MB.
        // Página da sala (F49), montada pelo app principal quando o caminho é `/sala/<id>`.
        "sala" => view! { <zylos_cockpit::components::sala::PaginaSala /> }.into_any(),
        // Modelo padrão das preferências, com a carta de despedida (F47.4): fora do módulo
        // principal pelo limite de 1 MB.
        "modelo-padrao" => view! { <zylos_cockpit::components::configuracao::ModeloPadrao /> }.into_any(),
        // Ajustes automáticos e limites de uso das preferências (F45.13, F16).
        "config-ajustes" => view! { <zylos_cockpit::components::ajustes_automaticos::AjustesAutomaticos /> }.into_any(),
        "config-recursos" => view! { <zylos_cockpit::components::recursos_desligados::RecursosDesligados /> }.into_any(),
        "config-supervisao" => view! { <zylos_cockpit::components::supervisao_painel::SupervisaoHumana /> }.into_any(),
        // F87: a seção da extensão nas Preferências (fora do módulo principal pelo limite de 1 MB).
        "config-extensao" => view! { <zylos_cockpit::components::extensao_painel::ExtensaoDoNavegador /> }.into_any(),
        // F32.14: o login de um site que a pessoa dá a um bot.
        "config-logins" => view! { <zylos_cockpit::components::logins_painel::LoginsDosBots /> }.into_any(),
        "config-cotas" => view! { <zylos_cockpit::components::cotas_painel::PainelCotas /> }.into_any(),
        // F49.20: escolher a forma e a cor do robô de cada bot.
        // Logs do desktop da aba Logs: fora do módulo principal pelo limite de 1 MB (lote 81).
        "logs-do-app" => view! { <zylos_cockpit::components::logs_do_app::LogsDoApp /> }.into_any(),
        "config-robos" => view! { <zylos_cockpit::components::robos_painel::RobosDosBots /> }.into_any(),
        "config-mods" => view! { <zylos_cockpit::components::mods_painel::ConfigMods /> }.into_any(),
        // Busca na web e execução de código das preferências: fora do módulo principal pelo
        // limite de 1 MB (lotes 68 e 69).
        "config-busca" => view! { <zylos_cockpit::components::configuracao::ConfigBusca /> }.into_any(),
        "config-executores" => view! { <zylos_cockpit::components::configuracao::ConfigExecutores /> }.into_any(),
        // Preferências que só existem no programa instalado: fora do principal pelo limite de 1 MB.
        "config-celular" => view! { <zylos_cockpit::components::phone_relay_panel::ChaveDoCelular /> }.into_any(),
        "config-desktop" => view! { <zylos_cockpit::components::preferencias::PreferenciasDoDesktop /> }.into_any(),
        // Fora do módulo principal pelo limite de 1 MB (lote 48).
        "config-sobre" => view! { <zylos_cockpit::components::preferencias::Sobre /> }.into_any(),
        "config-ganchos" => view! { <zylos_cockpit::components::ganchos_painel::ConfigGanchos /> }.into_any(),
        // F85.6: prazos, publicações novas e processos parados.
        "tab-painel-dia" => view! {
            <div class="tab-panel tab-panel-dia">
                <zylos_cockpit::components::painel_dia::PainelDia />
            </div>
        }
        .into_any(),
        "config-gatilhos" => view! { <zylos_cockpit::components::gatilhos_painel::ConfigGatilhos /> }.into_any(),
        "config-desempenho" => view! { <zylos_cockpit::components::desempenho_painel::ConfigDesempenho /> }.into_any(),
        // O passo "neste computador" do assistente inicial (lote 83).
        "assistente-computador" => {
            view! { <zylos_cockpit::components::assistente_inicial::NesteComputador /> }.into_any()
        }
        "tab-agents" => view! {
            <div class="tab-panel tab-panel-agents">
                <AgentsPanel />
            </div>
        }
        .into_any(),
        "tab-tasks" => view! {
            <div class="tab-panel tab-panel-tasks">
                <TasksDag />
            </div>
        }
        .into_any(),
        // Saíram do módulo principal para ele caber em 1 MB gzip na abertura (F37.26).
        "tab-fluxos" => view! {
            <div class="tab-panel tab-panel-fluxos">
                <zylos_cockpit::components::fluxos_panel::PainelFluxos />
            </div>
        }
        .into_any(),
        "tab-grafos" => view! {
            <div class="tab-panel tab-panel-grafos">
                <zylos_cockpit::components::grafos_panel::PainelGrafos />
            </div>
        }
        .into_any(),
        "tab-tokens" => view! {
            <div class="tab-panel tab-panel-tokens">
                <zylos_cockpit::components::tokens_panel::PainelTokens />
                // F52: economia líquida e fatos aprendidos por bot.
                <zylos_cockpit::components::f52_painel::PainelF52 />
            </div>
        }
        .into_any(),
        "tab-caderno" if zylos_cockpit::nativo::no_celular() => view! {
            <div class="tab-panel tab-panel-caderno">
                <zylos_cockpit::components::caderno_panel::CadernoNoCelular />
            </div>
        }
        .into_any(),
        "tab-caderno" => view! {
            <div class="tab-panel tab-panel-caderno">
                <zylos_cockpit::components::caderno_panel::PainelCaderno />
            </div>
        }
        .into_any(),
        "tab-documentos" => view! {
            <div class="tab-panel tab-panel-documentos">
                <zylos_cockpit::components::documentos_panel::PainelDocumentos />
                <zylos_cockpit::components::gravador::GravadorDeTela />
            </div>
        }
        .into_any(),
        "tab-avaliacoes" => view! {
            <div class="tab-panel tab-panel-avaliacoes">
                <zylos_cockpit::components::avaliacoes_panel::PainelAvaliacoes />
            </div>
        }
        .into_any(),
        // Montado pelo app principal, em qualquer aba, enquanto houver petição sem confirmação.
        "aviso-peticoes" => {
            view! { <zylos_cockpit::components::protocolos_aviso::AvisoNaoConfirmado /> }.into_any()
        }
        "tab-peticoes" => view! {
            <div class="tab-panel tab-panel-peticoes">
                <zylos_cockpit::components::protocolos_panel::PainelProtocolos />
            </div>
        }
        .into_any(),
        "tab-rastreios" => view! {
            <div class="tab-panel tab-panel-rastreios">
                <zylos_cockpit::components::rastreios_panel::PainelRastreios />
            </div>
        }
        .into_any(),
        "tab-memory" => view! {
            <div class="tab-panel tab-panel-memory">
                <MemoryTimeline />
                <MemoriaBots />
            </div>
        }
        .into_any(),
        "tab-goals" => view! {
            <div class="tab-panel tab-panel-goals">
                <GoalsPanel />
                // F34.22 e F34.11: plano forte com execução barata, e o conselho de modelos.
                <zylos_cockpit::components::plano_forte::PlanoForte />
                <zylos_cockpit::components::conselho::Conselho />
            </div>
        }
        .into_any(),
        "tab-personalities" => view! {
            <div class="tab-panel tab-panel-personalities">
                <PersonalitiesPanel />
            </div>
        }
        .into_any(),
        "tab-swarm-dag" => view! {
            <div class="tab-panel tab-panel-swarm-dag">
                <SwarmDagPanel />
            </div>
        }
        .into_any(),
        "tab-sentinel" => view! {
            <div class="tab-panel tab-panel-sentinel">
                <SentinelPanel />
                <zylos_cockpit::components::fila_rastro::FilaRastro />
            </div>
        }
        .into_any(),
        "tab-evidence-ledger" => view! {
            <div class="tab-panel tab-panel-evidence-ledger">
                <EvidenceLedgerPanel />
            </div>
        }
        .into_any(),
        "tab-soar" => view! {
            <div class="tab-panel tab-panel-soar">
                <SoarDashboard />
            </div>
        }
        .into_any(),
        "tab-security" => view! {
            <div class="tab-panel tab-panel-security">
                <SecurityPanel />
            </div>
        }
        .into_any(),
        "tab-awareness" => view! {
            <div class="tab-panel tab-panel-awareness">
                <AgentAwarenessPanel />
            </div>
        }
        .into_any(),
        "tab-skill-evolution" => view! {
            <div class="tab-panel tab-panel-skill-evolution">
                <SkillEvolutionPanel />
            </div>
        }
        .into_any(),
        "tab-employee-governance" => view! {
        <div class="tab-panel tab-panel-employee-governance">
        <EmployeeGovernancePanel />
        </div>
        }
        .into_any(),
        "tab-task-triage" => view! {
        <div class="tab-panel tab-panel-task-triage">
        <TaskTriagePanel />
        </div>
        }
        .into_any(),
        "tab-threads" => view! {
        <div class="tab-panel tab-panel-threads">
        <ThreadManager />
        </div>
        }
        .into_any(),
        "tab-subagents" => view! {
        <div class="tab-panel tab-panel-subagents">
        <SubagentStatusCards />
        // 32.13: terminais ao vivo (claude, codex...) abertos pelo serviço de fundo.
        <zylos_cockpit::components::terminais::Terminais />
        </div>
        }
        .into_any(),
        "tab-files" => view! {
        <div class="tab-panel tab-panel-files">
        <FileManager />
        </div>
        }
        .into_any(),
        "tab-voice" => view! {
        <div class="tab-panel tab-panel-voice">
        <VoicePanel />
        </div>
        }
        .into_any(),
        "tab-reactions" => view! {
        <div class="tab-panel tab-panel-reactions">
        <p class="panel-subtitle">{zylos_cockpit::t!("Reaja às mensagens reais dos canais (persistidas no gateway).", "React to the real channel messages (stored on the gateway).")}</p>
        <ChannelPanel />
        </div>
        }
        .into_any(),
        "tab-avatars" => view! {
        <div class="tab-panel tab-panel-avatars">
        <AgentAvatarsGrid />
        </div>
        }
        .into_any(),
        "tab-skins" => view! {
        <div class="tab-panel tab-panel-skins">
        <SkinThemesPanel />
        </div>
        }
        .into_any(),
        "tab-fleet" => view! {
        <div class="tab-panel tab-panel-fleet">
        <FleetAuditorPanel />
        </div>
        }
        .into_any(),
        "tab-federation" => view! {
        <div class="tab-panel tab-panel-federation">
        <FederationDashboard />
        </div>
        }
        .into_any(),
        "tab-channels" => view! {
        <div class="tab-panel tab-panel-channels h-full">
        <ChannelPanel />
        </div>
        }
        .into_any(),
        // Primeira abertura no celular e a folha do PIN, montadas por `PartidaCelular`.
        "celular-primeira" => {
            view! { <zylos_cockpit::components::celular_primeira::PrimeiraTela /> }.into_any()
        }
        "celular-confirmar" => {
            view! { <zylos_cockpit::components::celular_primeira::FolhaConfirmar /> }.into_any()
        }
        "celular-controle" => view! {
        <div class="tab-panel tab-panel-celular">
        <zylos_cockpit::components::pc_tela::PcTela />
        <zylos_cockpit::components::pc_arquivos::PcArquivos />
        <zylos_cockpit::components::celular_controle::CelularControle />
        </div>
        }
        .into_any(),
        "tab-phone-relay" => view! {
        <div class="tab-panel tab-panel-phone-relay">
        <PhoneRelayPanel />
        </div>
        }
        .into_any(),
        "tab-integrations" => view! {
        <div class="tab-panel tab-panel-integrations">
        <zylos_cockpit::components::conectores_painel::PainelConectores />
        <IntegrationsPanel />
        <zylos_cockpit::components::composio_painel::PainelComposio />
        <ApisOpenApiPanel />
        </div>
        }
        .into_any(),
        "tab-swarm-topology" => view! {
        <div class="tab-panel tab-panel-swarm-topology">
        <SwarmTopologyPanel />
        </div>
        }
        .into_any(),
        "tab-skill-editor" => view! {
        <div class="tab-panel tab-panel-skill-editor">
        <SkillEditorPanel />
        </div>
        }
        .into_any(),
        "tab-analytics" => view! {
        <div class="tab-panel tab-panel-analytics">
        <AnalyticsPanel />
        </div>
        }
        .into_any(),
        "tab-collab" => view! {
        <div class="tab-panel tab-panel-collab">
        <CollabPanel />
        </div>
        }
        .into_any(),
        "tab-skills" => view! {
            <div class="tab-panel tab-panel-skills">
                <zylos_cockpit::components::skills_panel::PainelSkills />
            </div>
        }
        .into_any(),
        "tab-evolucao" => view! {
            <div class="tab-panel tab-panel-evolucao">
                <zylos_cockpit::components::evolucao_panel::PainelEvolucao />
                <zylos_cockpit::components::fila_revisao::FilaRevisao />
            </div>
        }
        .into_any(),
        other => view! { <p class="muted">{zylos_cockpit::tf!("Aba desconhecida: {other}", "Unknown tab: {other}")}</p> }.into_any(),
    }
}

/// Instância montada; `free()` no JS desmonta o painel.
#[wasm_bindgen]
pub struct ExtraHandle {
    _mounted: Box<dyn std::any::Any>,
}

/// Monta o painel da aba `key` dentro de `parent`.
#[wasm_bindgen]
pub fn mount_extra(key: &str, parent: web_sys::HtmlElement) -> ExtraHandle {
    console_error_panic_hook::set_once();
    let key = key.to_string();
    // F85.8: a tela ao vivo lê o programa no elemento que a conversa guarda para ela.
    let lugar = (key == telas_do_chat::CHAVE)
        .then(|| parent.closest("[data-bot]").ok().flatten())
        .flatten()
        .and_then(|l| l.dyn_into::<web_sys::HtmlElement>().ok());
    let handle = leptos::mount::mount_to(parent, move || {
        let _ = provide_theme();
        let _ = provide_toast_store();
        let _ = provide_i18n(Locale::salvo());
        view! {
            {match lugar {
                Some(l) => zylos_cockpit::components::tela_viva::tela_do_lugar(l),
                None => panel_for(&key),
            }}
            <ToastContainer />
        }
    });
    ExtraHandle {
        _mounted: Box::new(handle),
    }
}

fn main() {}
