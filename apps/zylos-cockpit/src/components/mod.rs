//! Zylos Cockpit — Components Module

pub mod agent_awareness_panel;
pub mod agent_card;
pub mod agents_panel;
pub mod anexos;
pub mod app_artefato;
pub mod assistente_inicial;
pub mod avaliacoes_panel;
pub mod barra_status;
pub mod cartoes_chat;
pub mod celular_controle;
pub mod celular_primeira;
pub mod chat_panel;
pub mod configuracao;
pub mod documentos_panel;
pub mod economia;
pub mod employee_governance_panel;
pub mod empresas_panel;
#[cfg(any(target_arch = "wasm32", test))]
pub mod envio_retomavel;
pub mod evidence_ledger_panel;
pub mod execucao_ao_vivo;
pub mod extra_host;
pub mod f52_painel;
pub mod fila_revisao;
pub mod fluxos_panel;
pub mod furtivo_painel;
pub mod goals_panel;
pub mod grafos_panel;
pub mod hitl_approval_panel;
pub mod inbox_panel;
pub mod inline_computer;
pub mod interface_gerada;
pub mod linha_do_tempo;
pub mod logs_do_app;
pub mod medidas_ganchos;
pub mod meu_mes;
pub mod painel_dia;
pub mod pergunta_rapida;
pub mod perguntas_mcp;
pub mod pje_cartao;
pub mod planilha_grade;
pub mod preferencias;
pub mod previa_app;
pub mod processos_fundo;
pub mod projeto_agendadas;
pub mod projeto_biblioteca;
pub mod projeto_novo;
pub mod projetos_panel;
pub mod prs_sim;
pub mod quadros;
pub mod rastreios_panel;
pub mod rastro_visual;
pub mod resposta_pendente;
pub(crate) mod rolagem_chat;
pub mod sala;
pub mod sala_cifra;
pub mod spaces_rail;
pub mod terminais;
pub mod tokens_panel;
pub mod versoes;
pub mod visao_diff;
pub mod visitante;
pub use agents_panel::AgentsPanel;
pub mod assimilador_panel;
pub mod comandos_contexto;
pub mod evolucao_panel;
pub mod ganchos_painel;
pub mod lazy_roster;
pub mod memoria_bots;
pub mod memory_timeline;
pub mod mods_painel;
pub mod mods_telas;
pub mod personalities_panel;
pub mod security_panel;
pub mod seletor_fluxo;
pub mod seletor_modelo;
pub mod seletor_modo;
pub mod sentinel_panel;
pub mod skill_evolution_panel;
pub mod skill_importar;
pub mod skills_panel;
pub mod soar_dashboard;
pub mod swarm_dag_panel;
pub mod task_triage_panel;
pub mod vivo;
pub use task_triage_panel::TaskTriagePanel;
pub mod thread_manager;
pub use thread_manager::ThreadManager;
pub mod subagent_status_cards;
pub use subagent_status_cards::SubagentStatusCards;
pub mod file_manager;
pub use file_manager::FileManager;
pub mod ditado;
pub mod revisao_diff;
pub mod voice_panel;
pub use voice_panel::VoicePanel;
pub mod emoji_reactions;
pub use emoji_reactions::EmojiReactions;
pub mod agent_avatars;
pub mod analytics_charts;
pub mod analytics_panel;
pub use agent_avatars::AgentAvatarsGrid;
pub use analytics_panel::AnalyticsPanel;
pub mod skin_themes;
pub use skin_themes::SkinThemesPanel;
pub mod fleet_auditor;
pub use fleet_auditor::FleetAuditorPanel;
pub mod federation_dashboard;
pub use federation_dashboard::FederationDashboard;
pub mod swarm_topology_panel;
pub use swarm_topology_panel::SwarmTopologyPanel;
pub mod skill_editor_panel;
pub use skill_editor_panel::SkillEditorPanel;
pub mod channel_panel;
pub mod tasks_dag;
pub use channel_panel::ChannelPanel;
pub mod phone_relay_panel;
pub use phone_relay_panel::PhoneRelayPanel;
pub mod vnc_canvas;
pub use vnc_canvas::VncStream;
pub mod integrations_panel;
pub mod metodos_que_faltam;
pub use integrations_panel::IntegrationsPanel;
pub mod openapi_panel;
pub use openapi_panel::ApisOpenApiPanel;
pub mod auth_login;
pub use auth_login::AuthHeaderButton;
pub mod collab_panel;
pub mod collapsible_sidebar;
pub mod command_palette;
pub mod painel_atalhos;
pub mod theme_toggle;
pub mod translucent_header;
pub use collab_panel::CollabPanel;
pub use collapsible_sidebar::CollapsibleSidebar;
pub use command_palette::CommandPalette;
pub use painel_atalhos::PainelAtalhos;
pub use translucent_header::{GatewayStatus, TranslucentHeader};

pub use agent_awareness_panel::AgentAwarenessPanel;
#[allow(
    unused_imports,
    reason = "reexporta a superfície pública do cockpit para quem usa de fora"
)]
pub use agent_card::{AgentCard, AgentInfo, AgentStatus};
pub use chat_panel::{provide_chat, ChatPanel};
pub use employee_governance_panel::EmployeeGovernancePanel;
pub use evidence_ledger_panel::EvidenceLedgerPanel;
pub use extra_host::{ExtraHost, SpaceScopedHost};
pub use goals_panel::GoalsPanel;
pub use hitl_approval_panel::{
    approve_all_pending, fetch_handled, pending_approvals_count, pending_approvals_count_where,
    HandledRow, HitlApprovalPanel, InlineApprovals,
};
pub use inbox_panel::{ActivityPanel, InboxPanel};
pub use inline_computer::InlineComputers;
pub use lazy_roster::LazyRoster;
pub use memoria_bots::MemoriaBots;
pub use memory_timeline::MemoryTimeline;
pub use personalities_panel::PersonalitiesPanel;
pub use security_panel::SecurityPanel;
pub use sentinel_panel::SentinelPanel;
pub use skill_evolution_panel::SkillEvolutionPanel;
pub use soar_dashboard::SoarDashboard;
pub use spaces_rail::SpacesRail;
pub use swarm_dag_panel::SwarmDagPanel;
pub use tasks_dag::TasksDag;
pub use theme_toggle::{provide_theme, ThemeToggle};
#[allow(
    unused_imports,
    reason = "reexporta a superfície pública do cockpit para quem usa de fora"
)]
pub use theme_toggle::{use_theme, Theme, ThemeContext};
pub mod toast_container;
pub use toast_container::{
    provide_toast_store, toast_error, toast_info, toast_success, toast_warning, use_toast_store,
    ToastContainer, ToastStore, ToastVariant,
};
pub mod empty_state;
pub use empty_state::EmptyState;
pub mod error_boundary;
pub use error_boundary::ErrorBoundary;
