//! Abas do cockpit: enum, ordem de navegação, chaves i18n e mapeamento de atalhos.
//!
//! Módulo puro (sem Leptos) para ser testável em `cargo test --lib`.

use serde::{Deserialize, Serialize};

/// Aba ativa do dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    Agents,
    Tasks,
    Memory,
    Goals,
    Personalities,
    SwarmDag,
    Sentinel,
    EvidenceLedger,
    HitlApproval,
    Skills,
    Logs,
    Soar,
    Security,
    Awareness,
    SkillEvolution,
    EmployeeGovernance,
    TaskTriage,
    Threads,
    Subagents,
    Files,
    Voice,
    Reactions,
    Avatars,
    Skins,
    Fleet,
    Federation,
    Chat,
    Channels,
    PhoneRelay,
    Integrations,
    SwarmTopology,
    SkillEditor,
    Analytics,
    Collab,
    Inbox,
    Activity,
    Execucoes,
    Avaliacoes,
    Rastreios,
    Fluxos,
    Grafos,
    Empresas,
    Documentos,
    Tokens,
    Preferencias,
}

impl Tab {
    /// Todas as abas, na ordem exibida na barra de navegação.
    pub const ALL: [Tab; 45] = [
        Tab::Agents,
        Tab::Tasks,
        Tab::Memory,
        Tab::Goals,
        Tab::Personalities,
        Tab::SwarmDag,
        Tab::Sentinel,
        Tab::EvidenceLedger,
        Tab::HitlApproval,
        Tab::Skills,
        Tab::Logs,
        Tab::Soar,
        Tab::Security,
        Tab::Awareness,
        Tab::SkillEvolution,
        Tab::EmployeeGovernance,
        Tab::TaskTriage,
        Tab::Threads,
        Tab::Subagents,
        Tab::Files,
        Tab::Voice,
        Tab::Reactions,
        Tab::Avatars,
        Tab::Skins,
        Tab::Fleet,
        Tab::Federation,
        Tab::Chat,
        Tab::Channels,
        Tab::PhoneRelay,
        Tab::Integrations,
        Tab::SwarmTopology,
        Tab::SkillEditor,
        Tab::Analytics,
        Tab::Collab,
        Tab::Inbox,
        Tab::Activity,
        Tab::Execucoes,
        Tab::Avaliacoes,
        Tab::Rastreios,
        Tab::Fluxos,
        Tab::Grafos,
        Tab::Empresas,
        Tab::Documentos,
        Tab::Tokens,
        Tab::Preferencias,
    ];

    pub fn css_class(&self) -> &'static str {
        match self {
            Tab::Agents => "tab-agents",
            Tab::Tasks => "tab-tasks",
            Tab::Memory => "tab-memory",
            Tab::Goals => "tab-goals",
            Tab::Personalities => "tab-personalities",
            Tab::SwarmDag => "tab-swarm-dag",
            Tab::Sentinel => "tab-sentinel",
            Tab::EvidenceLedger => "tab-evidence-ledger",
            Tab::HitlApproval => "tab-hitl",
            Tab::Skills => "tab-skills",
            Tab::Logs => "tab-logs",
            Tab::Soar => "tab-soar",
            Tab::Security => "tab-security",
            Tab::Awareness => "tab-awareness",
            Tab::SkillEvolution => "tab-skill-evolution",
            Tab::EmployeeGovernance => "tab-employee-governance",
            Tab::TaskTriage => "tab-task-triage",
            Tab::Threads => "tab-threads",
            Tab::Subagents => "tab-subagents",
            Tab::Files => "tab-files",
            Tab::Voice => "tab-voice",
            Tab::Reactions => "tab-reactions",
            Tab::Avatars => "tab-avatars",
            Tab::Skins => "tab-skins",
            Tab::Fleet => "tab-fleet",
            Tab::Federation => "tab-federation",
            Tab::Chat => "tab-chat",
            Tab::Channels => "tab-channels",
            Tab::PhoneRelay => "tab-phone-relay",
            Tab::Integrations => "tab-integrations",
            Tab::SwarmTopology => "tab-swarm-topology",
            Tab::SkillEditor => "tab-skill-editor",
            Tab::Analytics => "tab-analytics",
            Tab::Collab => "tab-collab",
            Tab::Inbox => "tab-inbox",
            Tab::Activity => "tab-activity",
            Tab::Execucoes => "tab-execucoes",
            Tab::Avaliacoes => "tab-avaliacoes",
            Tab::Rastreios => "tab-rastreios",
            Tab::Fluxos => "tab-fluxos",
            Tab::Grafos => "tab-grafos",
            Tab::Empresas => "tab-empresas",
            Tab::Documentos => "tab-documentos",
            Tab::Tokens => "tab-tokens",
            Tab::Preferencias => "tab-preferencias",
        }
    }

    pub fn i18n_key(&self) -> &'static str {
        match self {
            Tab::Agents => "tab.agents",
            Tab::Tasks => "tab.tasks",
            Tab::Memory => "tab.memory",
            Tab::Goals => "tab.goals",
            Tab::Personalities => "tab.personalities",
            Tab::SwarmDag => "tab.swarm_dag",
            Tab::Sentinel => "tab.sentinel",
            Tab::EvidenceLedger => "tab.evidence_ledger",
            Tab::HitlApproval => "tab.hitl_approval",
            Tab::Skills => "tab.skills",
            Tab::Logs => "tab.logs",
            Tab::Soar => "tab.soar",
            Tab::Security => "tab.security",
            Tab::Awareness => "tab.awareness",
            Tab::SkillEvolution => "tab.skill_evolution",
            Tab::EmployeeGovernance => "tab.employee_governance",
            Tab::TaskTriage => "tab.task_triage",
            Tab::Threads => "tab.threads",
            Tab::Subagents => "tab.subagents",
            Tab::Files => "tab.files",
            Tab::Voice => "tab.voice",
            Tab::Reactions => "tab.reactions",
            Tab::Avatars => "tab.avatars",
            Tab::Skins => "tab.skins",
            Tab::Fleet => "tab.fleet",
            Tab::Federation => "tab.federation",
            Tab::Chat => "tab.chat",
            Tab::Channels => "tab.channels",
            Tab::PhoneRelay => "tab.phone_relay",
            Tab::Integrations => "tab.integrations",
            Tab::SwarmTopology => "tab.swarm_topology",
            Tab::SkillEditor => "tab.skill_editor",
            Tab::Analytics => "tab.analytics",
            Tab::Collab => "tab.collab",
            Tab::Inbox => "tab.inbox",
            Tab::Activity => "tab.activity",
            Tab::Execucoes => "tab.execucoes",
            Tab::Avaliacoes => "tab.avaliacoes",
            Tab::Rastreios => "tab.rastreios",
            Tab::Fluxos => "tab.fluxos",
            Tab::Grafos => "tab.grafos",
            Tab::Empresas => "tab.empresas",
            Tab::Documentos => "tab.documentos",
            Tab::Tokens => "tab.tokens",
            Tab::Preferencias => "tab.preferencias",
        }
    }
}

/// Ação disparada por um atalho global de teclado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    /// Ctrl/Cmd+K — abre a paleta de abas.
    OpenPalette,
    /// Ctrl/Cmd+1..9 — troca para a aba N (índice 0-based em [`Tab::ALL`]).
    SwitchTab(usize),
    /// Ctrl/Cmd+N — vai para o chat com o campo de mensagem em foco (só no desktop: no
    /// navegador o Ctrl+N abre outra janela e não dá para impedir).
    NovaConversa,
    /// Ctrl/Cmd+Shift+A — painel de aprovações.
    Aprovacoes,
    /// F5 — recarrega a interface (o WebView do desktop não faz isso sozinho).
    Recarregar,
    /// Ctrl/Cmd+, — preferências.
    Preferencias,
}

/// Interpreta um keydown. `in_editable` = foco em input/textarea/contenteditable
/// (nesse caso nenhum atalho é disparado, para não roubar a digitação).
pub fn shortcut_for(
    ctrl_or_meta: bool,
    alt: bool,
    shift: bool,
    key: &str,
    in_editable: bool,
) -> Option<Shortcut> {
    if key == "F5" && !ctrl_or_meta && !alt {
        return Some(Shortcut::Recarregar);
    }
    if !ctrl_or_meta || alt {
        return None;
    }
    // Estes valem mesmo com o foco num campo de texto.
    match (shift, key) {
        (true, "a" | "A") => return Some(Shortcut::Aprovacoes),
        (false, "n" | "N") => return Some(Shortcut::NovaConversa),
        (false, ",") => return Some(Shortcut::Preferencias),
        _ => {}
    }
    if shift || in_editable {
        return None;
    }
    match key {
        "k" | "K" => Some(Shortcut::OpenPalette),
        _ => {
            let mut chars = key.chars();
            match (chars.next(), chars.next()) {
                (Some(c @ '1'..='9'), None) => {
                    let idx = c as usize - '1' as usize;
                    (idx < Tab::ALL.len()).then_some(Shortcut::SwitchTab(idx))
                }
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;

    #[test]
    fn ctrl_k_abre_paleta() {
        assert_eq!(
            shortcut_for(true, false, false, "k", false),
            Some(Shortcut::OpenPalette)
        );
        assert_eq!(
            shortcut_for(true, false, false, "K", false),
            Some(Shortcut::OpenPalette)
        );
        assert_eq!(shortcut_for(false, false, false, "k", false), None);
    }

    #[test]
    fn ctrl_digito_troca_aba() {
        assert_eq!(
            shortcut_for(true, false, false, "1", false),
            Some(Shortcut::SwitchTab(0))
        );
        assert_eq!(
            shortcut_for(true, false, false, "9", false),
            Some(Shortcut::SwitchTab(8))
        );
        assert_eq!(shortcut_for(true, false, false, "0", false), None);
        assert_eq!(shortcut_for(true, true, false, "1", false), None);
        assert_eq!(Tab::ALL[0], Tab::Agents);
    }

    #[test]
    fn atalhos_do_desktop() {
        use Shortcut::*;
        assert_eq!(
            shortcut_for(true, false, true, "A", false),
            Some(Aprovacoes)
        );
        assert_eq!(shortcut_for(true, false, true, "a", true), Some(Aprovacoes));
        assert_eq!(
            shortcut_for(true, false, false, "n", true),
            Some(NovaConversa)
        );
        assert_eq!(
            shortcut_for(false, false, false, "F5", true),
            Some(Recarregar)
        );
        assert_eq!(shortcut_for(false, false, false, "n", false), None);
        assert_eq!(
            shortcut_for(true, false, false, ",", true),
            Some(Preferencias)
        );
        assert_eq!(shortcut_for(false, false, false, ",", false), None);
        assert_eq!(shortcut_for(true, false, true, "k", false), None);
        assert_eq!(shortcut_for(false, false, true, "A", false), None);
    }

    #[test]
    fn ignora_quando_digitando() {
        assert_eq!(shortcut_for(true, false, false, "k", true), None);
        assert_eq!(shortcut_for(true, false, false, "3", true), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_tem_todas_as_abas_sem_repeticao() {
        let mut keys: Vec<_> = Tab::ALL.iter().map(|t| t.i18n_key()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), Tab::ALL.len());
        let mut css: Vec<_> = Tab::ALL.iter().map(|t| t.css_class()).collect();
        css.sort();
        css.dedup();
        assert_eq!(css.len(), Tab::ALL.len());
    }
}
