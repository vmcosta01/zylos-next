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
    Evolucao,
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
    Peticoes,
    Rastreios,
    Fluxos,
    Grafos,
    Empresas,
    Documentos,
    Tokens,
    Preferencias,
    Caderno,
    PainelDia,
}

/// Tudo o que identifica e nomeia uma aba, num lugar só (desembaraço C3): a classe CSS (que
/// também é o id em `abas_rotas.txt` e nos testes de navegador), a chave dos pedidos de abrir
/// tela, o nome na barra e a descrição da paleta de comandos, em português e inglês.
/// Na mesma ordem do `enum Tab` (o teste confere).
struct InfoAba {
    tab: Tab,
    css: &'static str,
    chave: &'static str,
    nome: (&'static str, &'static str),
    descricao: (&'static str, &'static str),
}

#[rustfmt::skip]
const INFO: [InfoAba; 48] = [
    InfoAba { tab: Tab::Agents, css: "tab-agents", chave: "tab.agents", nome: ("Agentes", "Agents"), descricao: ("Agentes", "Agents") },
    InfoAba { tab: Tab::Tasks, css: "tab-tasks", chave: "tab.tasks", nome: ("Tarefas", "Tasks"), descricao: ("Tarefas", "Tasks") },
    InfoAba { tab: Tab::Memory, css: "tab-memory", chave: "tab.memory", nome: ("Memória", "Memory"), descricao: ("Memória", "Memory") },
    InfoAba { tab: Tab::Goals, css: "tab-goals", chave: "tab.goals", nome: ("Metas", "Goals"), descricao: ("Metas", "Goals") },
    InfoAba { tab: Tab::Personalities, css: "tab-personalities", chave: "tab.personalities", nome: ("Personalidades", "Personalities"), descricao: ("Personalidades", "Personalities") },
    InfoAba { tab: Tab::SwarmDag, css: "tab-swarm-dag", chave: "tab.swarm_dag", nome: ("DAG do Swarm", "Swarm DAG"), descricao: ("DAG do Swarm", "Swarm DAG") },
    InfoAba { tab: Tab::Sentinel, css: "tab-sentinel", chave: "tab.sentinel", nome: ("Sentinela", "Sentinel"), descricao: ("Sentinela", "Sentinel") },
    InfoAba { tab: Tab::EvidenceLedger, css: "tab-evidence-ledger", chave: "tab.evidence_ledger", nome: ("Livro de Evidências", "Evidence Ledger"), descricao: ("Registro de evidências", "Evidence ledger") },
    InfoAba { tab: Tab::HitlApproval, css: "tab-hitl", chave: "tab.hitl_approval", nome: ("Aprovações HITL", "HITL Approvals"), descricao: ("Aprovações", "Approvals") },
    InfoAba { tab: Tab::Skills, css: "tab-skills", chave: "tab.skills", nome: ("Skills", "Skills"), descricao: ("Skills instaladas", "Installed skills") },
    InfoAba { tab: Tab::Logs, css: "tab-logs", chave: "tab.logs", nome: ("Logs", "Logs"), descricao: ("Logs (eventos)", "Logs (event feed)") },
    InfoAba { tab: Tab::Soar, css: "tab-soar", chave: "tab.soar", nome: ("SOAR", "SOAR"), descricao: ("Painel SOAR", "SOAR dashboard") },
    InfoAba { tab: Tab::Security, css: "tab-security", chave: "tab.security", nome: ("Segurança", "Security"), descricao: ("Segurança", "Security") },
    InfoAba { tab: Tab::Awareness, css: "tab-awareness", chave: "tab.awareness", nome: ("Consciência", "Awareness"), descricao: ("Consciência dos agentes", "Agent awareness") },
    InfoAba { tab: Tab::SkillEvolution, css: "tab-skill-evolution", chave: "tab.skill_evolution", nome: ("Evolução de Skills", "Skill Evolution"), descricao: ("Evolução de skills", "Skill evolution") },
    InfoAba { tab: Tab::Evolucao, css: "tab-evolucao", chave: "tab.evolucao", nome: ("Evolução", "Evolution"), descricao: ("Evolução: o que o zylos aprendeu", "Evolution: what zylos learned") },
    InfoAba { tab: Tab::EmployeeGovernance, css: "tab-employee-governance", chave: "tab.employee_governance", nome: ("Governança", "Governance"), descricao: ("Governança de funcionários", "Employee governance") },
    InfoAba { tab: Tab::TaskTriage, css: "tab-task-triage", chave: "tab.task_triage", nome: ("Triagem", "Triage"), descricao: ("Triagem de tarefas", "Task triage") },
    InfoAba { tab: Tab::Threads, css: "tab-threads", chave: "tab.threads", nome: ("Threads", "Threads"), descricao: ("Threads", "Threads") },
    InfoAba { tab: Tab::Subagents, css: "tab-subagents", chave: "tab.subagents", nome: ("Subagentes", "Subagents"), descricao: ("Subagentes", "Subagents") },
    InfoAba { tab: Tab::Files, css: "tab-files", chave: "tab.files", nome: ("Arquivos", "Files"), descricao: ("Arquivos", "Files") },
    InfoAba { tab: Tab::Voice, css: "tab-voice", chave: "tab.voice", nome: ("Voz", "Voice"), descricao: ("Voz", "Voice") },
    InfoAba { tab: Tab::Reactions, css: "tab-reactions", chave: "tab.reactions", nome: ("Reações", "Reactions"), descricao: ("Reações", "Reactions") },
    InfoAba { tab: Tab::Avatars, css: "tab-avatars", chave: "tab.avatars", nome: ("Avatares", "Avatars"), descricao: ("Avatares", "Avatars") },
    InfoAba { tab: Tab::Skins, css: "tab-skins", chave: "tab.skins", nome: ("Temas", "Skins"), descricao: ("Temas / Skins", "Themes / Skins") },
    InfoAba { tab: Tab::Fleet, css: "tab-fleet", chave: "tab.fleet", nome: ("Frota", "Fleet"), descricao: ("Auditor da frota", "Fleet auditor") },
    InfoAba { tab: Tab::Federation, css: "tab-federation", chave: "tab.federation", nome: ("Federação", "Federation"), descricao: ("Federação", "Federation") },
    InfoAba { tab: Tab::Chat, css: "tab-chat", chave: "tab.chat", nome: ("Chat", "Chat"), descricao: ("Chat", "Chat") },
    InfoAba { tab: Tab::Channels, css: "tab-channels", chave: "tab.channels", nome: ("Canais", "Channels"), descricao: ("Canais", "Channels") },
    InfoAba { tab: Tab::PhoneRelay, css: "tab-phone-relay", chave: "tab.phone_relay", nome: ("Celular", "Phone"), descricao: ("Parear o celular e aprovar por ele", "Pair your phone and approve from it") },
    InfoAba { tab: Tab::Integrations, css: "tab-integrations", chave: "tab.integrations", nome: ("Integrações", "Integrations"), descricao: ("Integrações", "Integrations") },
    InfoAba { tab: Tab::SwarmTopology, css: "tab-swarm-topology", chave: "tab.swarm_topology", nome: ("Topologia Swarm", "Swarm Topology"), descricao: ("Topologia do Swarm", "Swarm topology") },
    InfoAba { tab: Tab::SkillEditor, css: "tab-skill-editor", chave: "tab.skill_editor", nome: ("Editor de Skills", "Skill Editor"), descricao: ("Editor de Skills", "Skill editor") },
    InfoAba { tab: Tab::Analytics, css: "tab-analytics", chave: "tab.analytics", nome: ("Analytics", "Analytics"), descricao: ("Analytics", "Analytics") },
    InfoAba { tab: Tab::Collab, css: "tab-collab", chave: "tab.collab", nome: ("Colaboração", "Collaboration"), descricao: ("Colaboração", "Collaboration") },
    InfoAba { tab: Tab::Inbox, css: "tab-inbox", chave: "tab.inbox", nome: ("Inbox", "Inbox"), descricao: ("Inbox", "Inbox") },
    InfoAba { tab: Tab::Activity, css: "tab-activity", chave: "tab.activity", nome: ("Activity", "Activity"), descricao: ("Atividade", "Activity") },
    InfoAba { tab: Tab::Execucoes, css: "tab-execucoes", chave: "tab.execucoes", nome: ("Execuções", "Agent runs"), descricao: ("Execuções do agente", "Agent runs") },
    InfoAba { tab: Tab::Avaliacoes, css: "tab-avaliacoes", chave: "tab.avaliacoes", nome: ("Avaliações", "Evaluations"), descricao: ("Avaliações (datasets e experimentos)", "Evaluations (datasets and experiments)") },
    InfoAba { tab: Tab::Peticoes, css: "tab-peticoes", chave: "tab.peticoes", nome: ("Protocolos", "Court filings"), descricao: ("Petições para o PJe: arquivos, conferência, roteiro e recibo", "Petitions for PJe: files, checks, copy script and receipt") },
    InfoAba { tab: Tab::Rastreios, css: "tab-rastreios", chave: "tab.rastreios", nome: ("Rastreamentos", "Crawls"), descricao: ("Rastreamento de sites (crawler)", "Website crawling (crawler)") },
    InfoAba { tab: Tab::Fluxos, css: "tab-fluxos", chave: "tab.fluxos", nome: ("Fluxos", "Flows"), descricao: ("Editor visual de fluxos", "Visual flow editor") },
    InfoAba { tab: Tab::Grafos, css: "tab-grafos", chave: "tab.grafos", nome: ("Grafos", "Graphs"), descricao: ("Grafos com time-travel (voltar a um passo, editar e seguir)", "Graphs with time travel (go back to a step, edit and continue)") },
    InfoAba { tab: Tab::Empresas, css: "tab-empresas", chave: "tab.empresas", nome: ("Projetos", "Projects"), descricao: ("Empresa de agentes: organograma, quadro e orçamento", "Agent company: org chart, board and budget") },
    InfoAba { tab: Tab::Documentos, css: "tab-documentos", chave: "tab.documentos", nome: ("Documentos", "Documents"), descricao: ("Documentos e busca por significado (RAG)", "Documents and search by meaning (RAG)") },
    InfoAba { tab: Tab::Tokens, css: "tab-tokens", chave: "tab.tokens", nome: ("Tokens e cofre", "Tokens and vault"), descricao: ("Tokens pessoais e cofre do tenant", "Personal tokens and tenant vault") },
    InfoAba { tab: Tab::Preferencias, css: "tab-preferencias", chave: "tab.preferencias", nome: ("Preferências", "Preferences"), descricao: ("Provedores, chaves, busca, atalho, notificações e assistente inicial", "Providers, keys, search, shortcut, notifications and setup wizard") },
    InfoAba { tab: Tab::Caderno, css: "tab-caderno", chave: "tab.caderno", nome: ("Caderno", "Notebook"), descricao: ("Suas notas, ligadas umas às outras", "Your notes, linked to each other") },
    InfoAba { tab: Tab::PainelDia, css: "tab-painel-dia", chave: "tab.painel_dia", nome: ("Painel do dia", "Today"), descricao: ("Prazos, publicações novas e processos parados", "Deadlines, new notices and stalled cases") },
];

impl Tab {
    /// Todas as abas, na ordem exibida na barra de navegação (a do `enum` e de `INFO`).
    pub const ALL: [Tab; 48] = {
        let mut todas = [Tab::Agents; 48];
        let mut i = 0;
        while i < todas.len() {
            todas[i] = INFO[i].tab;
            i += 1;
        }
        todas
    };

    fn info(self) -> &'static InfoAba {
        &INFO[self as usize]
    }

    /// Nome da aba na barra de navegação.
    pub fn nome(self) -> &'static str {
        let (pt, en) = self.info().nome;
        if crate::i18n::ingles() {
            en
        } else {
            pt
        }
    }

    /// Descrição mais longa, a que aparece na paleta de comandos.
    pub fn descricao(self) -> &'static str {
        let (pt, en) = self.info().descricao;
        if crate::i18n::ingles() {
            en
        } else {
            pt
        }
    }

    pub fn css_class(&self) -> &'static str {
        self.info().css
    }

    /// A aba cuja [`Tab::chave`] é `chave` (pedidos de abrir tela vindos dos comandos).
    pub fn por_chave(chave: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.chave() == chave)
    }

    /// Identificador da aba nos pedidos de abrir tela. Não é chave de tradução: o texto que
    /// aparece é [`Tab::nome`].
    pub fn chave(&self) -> &'static str {
        self.info().chave
    }
}

/// As 7 áreas da navegação (F23.3): cada aba mora em exatamente uma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Area {
    Conversar,
    Agentes,
    Trabalho,
    Conhecimento,
    Qualidade,
    Governanca,
    Sistema,
}

impl Area {
    pub const ALL: [Area; 7] = [
        Area::Conversar,
        Area::Agentes,
        Area::Trabalho,
        Area::Conhecimento,
        Area::Qualidade,
        Area::Governanca,
        Area::Sistema,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Area::Conversar => "area.conversar",
            Area::Agentes => "area.agentes",
            Area::Trabalho => "area.trabalho",
            Area::Conhecimento => "area.conhecimento",
            Area::Qualidade => "area.qualidade",
            Area::Governanca => "area.governanca",
            Area::Sistema => "area.sistema",
        }
    }

    /// Chave curta (`localStorage` do grupo aberto/fechado).
    pub fn chave(self) -> &'static str {
        match self {
            Area::Conversar => "conversar",
            Area::Agentes => "agentes",
            Area::Trabalho => "trabalho",
            Area::Conhecimento => "conhecimento",
            Area::Qualidade => "qualidade",
            Area::Governanca => "governanca",
            Area::Sistema => "sistema",
        }
    }

    /// As abas da área, na ordem da barra lateral.
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            Area::Conversar => &[
                Tab::Chat,
                Tab::Threads,
                Tab::Inbox,
                Tab::Channels,
                Tab::Reactions,
                Tab::Voice,
            ],
            Area::Agentes => &[
                Tab::Agents,
                Tab::Personalities,
                Tab::Empresas,
                Tab::Subagents,
                Tab::SwarmTopology,
                Tab::Awareness,
                Tab::Avatars,
            ],
            Area::Trabalho => &[
                Tab::PainelDia,
                Tab::Execucoes,
                Tab::HitlApproval,
                Tab::Fluxos,
                Tab::Grafos,
                Tab::Tasks,
                Tab::SwarmDag,
                Tab::Goals,
                Tab::TaskTriage,
                Tab::Soar,
                Tab::Activity,
            ],
            Area::Conhecimento => &[
                Tab::Caderno,
                Tab::Documentos,
                Tab::Memory,
                Tab::Peticoes,
                Tab::Rastreios,
                Tab::Files,
                Tab::Skills,
                Tab::SkillEditor,
                Tab::SkillEvolution,
                Tab::Evolucao,
                Tab::Collab,
            ],
            Area::Qualidade => &[Tab::Avaliacoes, Tab::Analytics, Tab::Fleet, Tab::Logs],
            Area::Governanca => &[
                Tab::EvidenceLedger,
                Tab::Sentinel,
                Tab::Security,
                Tab::EmployeeGovernance,
                Tab::Tokens,
            ],
            Area::Sistema => &[
                Tab::Preferencias,
                Tab::Integrations,
                Tab::PhoneRelay,
                Tab::Federation,
                Tab::Skins,
            ],
        }
    }
}

impl Tab {
    /// A área da aba.
    pub fn area(self) -> Area {
        Area::ALL
            .into_iter()
            .find(|a| a.tabs().contains(&self))
            .unwrap_or(Area::Sistema)
    }

    /// Abas experimentais: só aparecem na barra com o "Modo avançado" ligado (F23.3).
    pub fn experimental(self) -> bool {
        matches!(
            self,
            Tab::Avatars | Tab::Skins | Tab::Reactions | Tab::Voice | Tab::Collab | Tab::Federation
        )
    }

    /// Rota GET principal que a aba chama ao abrir (F39.76), lida de `abas_rotas.txt`, o
    /// mesmo arquivo que o gateway confere. `None` para aba que não depende do gateway.
    pub fn rota(self) -> Option<&'static str> {
        ABAS_ROTAS
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .filter_map(|l| {
                let mut p = l.split_whitespace();
                Some((p.next()?, p.next()?))
            })
            .find(|(aba, _)| *aba == self.css_class())
            .map(|(_, r)| r)
            .filter(|r| *r != "-")
    }

    /// Como [`Tab::visiveis`], tirando as abas cuja rota o gateway disse que não tem
    /// (`GET /api/v1/rotas/abas`): o que o servidor não atende não aparece (F39.76).
    pub fn visiveis_no_gateway(area: Area, avancado: bool, faltam: &[String]) -> Vec<Tab> {
        Self::visiveis(area, avancado)
            .into_iter()
            .filter(|t| !faltam.iter().any(|f| f == t.css_class()))
            .collect()
    }

    /// O que a porta do celular atende (29.E3, `rota_do_celular` no gateway): no app do
    /// celular, as outras telas só mostrariam erro.
    pub fn no_celular(self) -> bool {
        matches!(
            self,
            Tab::Chat
                | Tab::Threads
                | Tab::Inbox
                | Tab::Activity
                | Tab::Execucoes
                | Tab::HitlApproval
                | Tab::PhoneRelay
                | Tab::Caderno
        )
    }

    /// Dá para abrir esta tela onde o cockpit está rodando?
    pub fn cabe_aqui(self) -> bool {
        !crate::nativo::no_celular() || self.no_celular()
    }

    /// Abas visíveis de uma área, conforme o modo avançado.
    pub fn visiveis(area: Area, avancado: bool) -> Vec<Tab> {
        area.tabs()
            .iter()
            .copied()
            .filter(|t| (avancado || !t.experimental()) && t.cabe_aqui())
            .collect()
    }
}

/// Aba → rota principal no gateway; o gateway lê o mesmo arquivo (F39.76).
pub const ABAS_ROTAS: &str = include_str!("../abas_rotas.txt");

/// Chave do `localStorage` do "Modo avançado".
pub const CHAVE_MODO_AVANCADO: &str = "zylos-modo-avancado";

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
    /// Ctrl/Cmd+/ — painel com todos os atalhos e comandos.
    Atalhos,
}

/// Interpreta um keydown só com os atalhos de fábrica (ver [`crate::atalhos`] para os da
/// pessoa). `in_editable` = foco em input/textarea/contenteditable: aí Ctrl+K e Ctrl+1…9
/// ficam com a digitação.
pub fn shortcut_for(
    ctrl_or_meta: bool,
    alt: bool,
    shift: bool,
    key: &str,
    in_editable: bool,
) -> Option<Shortcut> {
    use crate::atalhos::{de_fabrica, pilha, resolver, Tecla};
    let tecla = Tecla::do_evento(ctrl_or_meta, alt, shift, key);
    resolver(pilha(in_editable), &tecla, &[], &de_fabrica())
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;

    #[test]
    fn info_na_ordem_do_enum_e_com_nomes() {
        for (i, t) in Tab::ALL.into_iter().enumerate() {
            assert_eq!(t as usize, i, "{t:?}");
            assert_eq!(t.info().tab, t);
            assert!(!t.nome().is_empty() && !t.descricao().is_empty());
        }
        assert_eq!(Tab::Chat.nome(), "Chat");
        assert_eq!(Tab::HitlApproval.css_class(), "tab-hitl");
    }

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
    fn ctrl_barra_abre_os_atalhos() {
        assert_eq!(
            shortcut_for(true, false, false, "/", true),
            Some(Shortcut::Atalhos)
        );
        // Em teclados onde "/" pede Shift (ABNT2 numérico, US com "?").
        assert_eq!(
            shortcut_for(true, false, true, "?", false),
            Some(Shortcut::Atalhos)
        );
        assert_eq!(shortcut_for(false, false, false, "/", false), None);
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
    fn toda_aba_esta_na_lista_de_rotas() {
        for t in Tab::ALL {
            assert!(
                ABAS_ROTAS
                    .lines()
                    .any(|l| l.split_once(' ').is_some_and(|(a, _)| a == t.css_class())),
                "{} sem linha em abas_rotas.txt",
                t.css_class()
            );
        }
        assert_eq!(Tab::Goals.rota(), Some("/api/v1/goals"));
        // A conferência do gateway pede a rota literal: parâmetro (`:id`) daria 404.
        for t in Tab::ALL {
            assert!(!t.rota().unwrap_or("").contains(':'), "{:?}", t);
        }
        assert_eq!(Tab::Skins.rota(), None);
    }

    #[test]
    fn aba_sem_rota_no_gateway_some() {
        let faltam = vec!["tab-goals".to_string()];
        let area = Tab::Goals.area();
        assert!(Tab::visiveis(area, true).contains(&Tab::Goals));
        assert!(!Tab::visiveis_no_gateway(area, true, &faltam).contains(&Tab::Goals));
        assert_eq!(
            Tab::visiveis_no_gateway(area, true, &[]),
            Tab::visiveis(area, true)
        );
    }

    #[test]
    fn all_tem_todas_as_abas_sem_repeticao() {
        let mut keys: Vec<_> = Tab::ALL.iter().map(|t| t.chave()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), Tab::ALL.len());
        let mut css: Vec<_> = Tab::ALL.iter().map(|t| t.css_class()).collect();
        css.sort();
        css.dedup();
        assert_eq!(css.len(), Tab::ALL.len());
    }

    #[test]
    fn por_chave_volta_a_mesma_aba() {
        for t in Tab::ALL {
            assert_eq!(Tab::por_chave(t.chave()), Some(t));
        }
        assert_eq!(Tab::por_chave("tab.nao_existe"), None);
    }

    #[test]
    fn cada_aba_mora_em_uma_area_so() {
        for tab in Tab::ALL {
            let n = Area::ALL.iter().filter(|a| a.tabs().contains(&tab)).count();
            assert_eq!(n, 1, "{tab:?} está em {n} áreas");
        }
        let total: usize = Area::ALL.iter().map(|a| a.tabs().len()).sum();
        assert_eq!(total, Tab::ALL.len());
    }

    #[test]
    fn modo_avancado_mostra_as_experimentais() {
        let normal: usize = Area::ALL
            .iter()
            .map(|a| Tab::visiveis(*a, false).len())
            .sum();
        let avancado: usize = Area::ALL
            .iter()
            .map(|a| Tab::visiveis(*a, true).len())
            .sum();
        assert_eq!(avancado, Tab::ALL.len());
        assert_eq!(normal, Tab::ALL.len() - 6);
        assert!(!Tab::visiveis(Area::Sistema, false).contains(&Tab::Skins));
        assert_eq!(Tab::Chat.area(), Area::Conversar);
    }
}
