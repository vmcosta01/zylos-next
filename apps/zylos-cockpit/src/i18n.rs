//! Zylos Cockpit — i18n (pt-BR / en-US)
//!
//! Lazy-loaded translation bundles per DESIGN_SYSTEM.md and Master Plan Task 6.2.1.
//! Defaults to pt-BR; switches at runtime without reload.

use leptos::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Locale {
    PtBr,
    EnUs,
}

impl Locale {
    #[allow(dead_code)]
    pub fn code(&self) -> &'static str {
        match self {
            Locale::PtBr => "pt-BR",
            Locale::EnUs => "en-US",
        }
    }
}

/// Translation key → localized string map
type Bundle = HashMap<&'static str, &'static str>;

fn pt_br_bundle() -> Bundle {
    let mut m = HashMap::new();
    m.insert("app.title", "Zylos Cockpit");
    m.insert("tab.agents", "Agentes");
    m.insert("tab.tasks", "Tarefas");
    m.insert("tab.memory", "Memória");
    m.insert("tab.skills", "Skills");
    m.insert("tab.goals", "Metas");
    m.insert("tab.personalities", "Personalidades");
    m.insert("tab.swarm_dag", "DAG do Swarm");
    m.insert("tab.sentinel", "Sentinela");
    m.insert("tab.evidence_ledger", "Livro de Evidências");
    m.insert("tab.execucoes", "Execuções");
    m.insert("tab.avaliacoes", "Avaliações");
    m.insert("tab.rastreios", "Rastreamentos");
    m.insert("tab.fluxos", "Fluxos");
    m.insert("tab.empresas", "Empresas");
    m.insert("tab.documentos", "Documentos");
    m.insert("tab.tokens", "Tokens e cofre");
    m.insert("tab.preferencias", "Preferências");
    m.insert("tab.hitl_approval", "Aprovações HITL");
    m.insert("tab.logs", "Logs");
    m.insert("tab.soar", "SOAR");
    m.insert("tab.security", "Segurança");
    m.insert("tab.awareness", "Consciência");
    m.insert("tab.skill_evolution", "Evolução de Skills");
    m.insert("tab.employee_governance", "Governança");
    m.insert("tab.task_triage", "Triagem");
    m.insert("tab.threads", "Threads");
    m.insert("tab.subagents", "Subagentes");
    m.insert("tab.files", "Arquivos");
    m.insert("tab.voice", "Voz");
    m.insert("tab.reactions", "Reações");
    m.insert("tab.avatars", "Avatares");
    m.insert("tab.skins", "Temas");
    m.insert("tab.fleet", "Frota");
    m.insert("tab.federation", "Federação");
    m.insert("tab.chat", "Chat");
    m.insert("tab.inbox", "Inbox");
    m.insert("tab.activity", "Activity");
    m.insert("tab.channels", "Canais");
    m.insert("area.conversar", "Conversar");
    m.insert("area.agentes", "Agentes");
    m.insert("area.trabalho", "Trabalho");
    m.insert("area.conhecimento", "Conhecimento");
    m.insert("area.qualidade", "Qualidade");
    m.insert("area.governanca", "Governança");
    m.insert("area.sistema", "Sistema");
    m.insert("nav.modo_avancado", "Modo avançado");
    m.insert("tab.phone_relay", "Phone Relay");
    m.insert("tab.integrations", "Integrações");
    m.insert("tab.swarm_topology", "Topologia Swarm");
    m.insert("tab.skill_editor", "Editor de Skills");
    m.insert("tab.analytics", "Analytics");
    m.insert("tab.collab", "Colaboração");
    m.insert("health.status", "Status");
    m.insert("health.streams", "Streams Ativos");
    m.insert("health.version", "Versão");
    m.insert("error.connection", "Conexão perdida");
    m.insert("error.retry", "Tentar novamente");
    m.insert("empty.agents", "Nenhum agente configurado");
    m.insert("empty.cta", "Criar Primeiro Agente");
    m.insert("theme.dark", "Escuro");
    m.insert("theme.light", "Claro");
    m.insert("agent.status.idle", "Ocioso");
    m.insert("agent.status.running", "Executando");
    m.insert("agent.status.blocked", "Bloqueado");
    m
}

fn en_us_bundle() -> Bundle {
    let mut m = HashMap::new();
    m.insert("app.title", "Zylos Cockpit");
    m.insert("tab.agents", "Agents");
    m.insert("tab.tasks", "Tasks");
    m.insert("tab.memory", "Memory");
    m.insert("tab.skills", "Skills");
    m.insert("tab.goals", "Goals");
    m.insert("tab.personalities", "Personalities");
    m.insert("tab.swarm_dag", "Swarm DAG");
    m.insert("tab.sentinel", "Sentinel");
    m.insert("tab.evidence_ledger", "Evidence Ledger");
    m.insert("tab.execucoes", "Agent runs");
    m.insert("tab.avaliacoes", "Evaluations");
    m.insert("tab.rastreios", "Crawls");
    m.insert("tab.fluxos", "Flows");
    m.insert("tab.empresas", "Companies");
    m.insert("tab.documentos", "Documents");
    m.insert("tab.tokens", "Tokens and vault");
    m.insert("tab.preferencias", "Preferences");
    m.insert("tab.hitl_approval", "HITL Approvals");
    m.insert("tab.logs", "Logs");
    m.insert("tab.soar", "SOAR");
    m.insert("tab.security", "Security");
    m.insert("tab.awareness", "Awareness");
    m.insert("tab.skill_evolution", "Skill Evolution");
    m.insert("tab.employee_governance", "Governance");
    m.insert("tab.task_triage", "Triage");
    m.insert("tab.threads", "Threads");
    m.insert("tab.subagents", "Subagents");
    m.insert("tab.files", "Files");
    m.insert("tab.voice", "Voice");
    m.insert("tab.reactions", "Reactions");
    m.insert("tab.avatars", "Avatars");
    m.insert("tab.skins", "Skins");
    m.insert("tab.fleet", "Fleet");
    m.insert("tab.federation", "Federation");
    m.insert("tab.chat", "Chat");
    m.insert("tab.inbox", "Inbox");
    m.insert("tab.activity", "Activity");
    m.insert("tab.channels", "Channels");
    m.insert("area.conversar", "Talk");
    m.insert("area.agentes", "Agents");
    m.insert("area.trabalho", "Work");
    m.insert("area.conhecimento", "Knowledge");
    m.insert("area.qualidade", "Quality");
    m.insert("area.governanca", "Governance");
    m.insert("area.sistema", "System");
    m.insert("nav.modo_avancado", "Advanced mode");
    m.insert("tab.phone_relay", "Phone Relay");
    m.insert("tab.integrations", "Integrations");
    m.insert("tab.swarm_topology", "Swarm Topology");
    m.insert("tab.skill_editor", "Skill Editor");
    m.insert("tab.analytics", "Analytics");
    m.insert("tab.collab", "Collaboration");
    m.insert("health.status", "Status");
    m.insert("health.streams", "Active Streams");
    m.insert("health.version", "Version");
    m.insert("error.connection", "Connection lost");
    m.insert("error.retry", "Retry");
    m.insert("empty.agents", "No agents configured");
    m.insert("empty.cta", "Create First Agent");
    m.insert("theme.dark", "Dark");
    m.insert("theme.light", "Light");
    m.insert("agent.status.idle", "Idle");
    m.insert("agent.status.running", "Running");
    m.insert("agent.status.blocked", "Blocked");
    m
}

/// Global i18n context
#[derive(Clone, Copy)]
pub struct I18n {
    locale: RwSignal<Locale>,
}

impl I18n {
    pub fn new(locale: Locale) -> Self {
        Self {
            locale: RwSignal::new(locale),
        }
    }

    #[allow(dead_code)]
    pub fn locale(&self) -> RwSignal<Locale> {
        self.locale
    }

    pub fn t(&self, key: &'static str) -> String {
        let locale = self.locale.get();
        let bundle = match locale {
            Locale::PtBr => pt_br_bundle(),
            Locale::EnUs => en_us_bundle(),
        };
        bundle.get(key).copied().unwrap_or(key).to_string()
    }

    #[allow(dead_code)]
    pub fn set_locale(&self, locale: Locale) {
        self.locale.set(locale);
    }
}

/// Provide i18n context to component tree
pub fn provide_i18n(locale: Locale) -> I18n {
    let i18n = I18n::new(locale);
    provide_context(i18n);
    i18n
}

/// Access i18n from any component
pub fn use_i18n() -> I18n {
    expect_context::<I18n>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pt_br_translations() {
        let bundle = pt_br_bundle();
        assert_eq!(bundle.get("tab.agents"), Some(&"Agentes"));
        assert_eq!(bundle.get("error.retry"), Some(&"Tentar novamente"));
    }

    #[test]
    fn test_en_us_translations() {
        let bundle = en_us_bundle();
        assert_eq!(bundle.get("tab.agents"), Some(&"Agents"));
        assert_eq!(bundle.get("error.retry"), Some(&"Retry"));
    }

    #[test]
    fn test_locale_codes() {
        assert_eq!(Locale::PtBr.code(), "pt-BR");
        assert_eq!(Locale::EnUs.code(), "en-US");
    }

    #[test]
    fn test_all_keys_present_in_both_bundles() {
        let pt = pt_br_bundle();
        let en = en_us_bundle();
        for key in pt.keys() {
            assert!(en.contains_key(key), "Missing key {} in en-US bundle", key);
        }
        for key in en.keys() {
            assert!(pt.contains_key(key), "Missing key {} in pt-BR bundle", key);
        }
    }

    /// Extrai as chaves literais usadas em `.t("...")` num fonte.
    fn keys_in_source(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = src;
        while let Some(pos) = rest.find(".t(\"") {
            rest = &rest[pos + 4..];
            if let Some(end) = rest.find('"') {
                out.push(rest[..end].to_string());
                rest = &rest[end..];
            }
        }
        out
    }

    #[test]
    fn todas_as_abas_tem_traducao() {
        let pt = pt_br_bundle();
        let en = en_us_bundle();
        for tab in crate::tabs::Tab::ALL {
            let key = tab.i18n_key();
            assert!(pt.contains_key(key), "pt-BR sem tradução para {key}");
            assert!(en.contains_key(key), "en-US sem tradução para {key}");
        }
    }

    #[test]
    fn todas_as_chaves_usadas_no_codigo_tem_traducao() {
        let sources = [
            include_str!("app.rs"),
            include_str!("streaming.rs"),
            include_str!("components/theme_toggle.rs"),
            include_str!("components/agent_card.rs"),
            include_str!("components/auth_login.rs"),
            include_str!("components/collapsible_sidebar.rs"),
        ];
        let pt = pt_br_bundle();
        let en = en_us_bundle();
        let mut n = 0;
        for src in sources {
            for key in keys_in_source(src) {
                n += 1;
                assert!(
                    pt.contains_key(key.as_str()),
                    "pt-BR sem tradução para {key}"
                );
                assert!(
                    en.contains_key(key.as_str()),
                    "en-US sem tradução para {key}"
                );
            }
        }
        assert!(n > 0, "nenhuma chave encontrada — o extrator quebrou?");
    }
}
