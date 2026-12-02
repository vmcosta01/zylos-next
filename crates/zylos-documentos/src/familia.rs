//! As 5 famílias de documentos do manifesto (`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`, camadas
//! 1, 5 e 9) e o tipo de cada documento. A família decide quem pode mudar o documento sozinho:
//! operacionais e memória do projeto mudam no nível 1 de autonomia (faz e conta no resumo);
//! contratos (PRD, arquitetura, segurança, design, specs), plano e prova e o manifesto só mudam
//! com aprovação da pessoa (nível 2). Decisão do Victor (02/12/2026): mudança em PRD,
//! arquitetura ou segurança sempre pede a aprovação dele.

use serde::{Deserialize, Serialize};

/// Família do manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Familia {
    /// Runbooks, playbooks, SOPs, POPs, POTs e SOAR: o que se executa num incidente.
    Operacionais,
    /// Conceito #7 e #8: TASKS, DECISIONS, MEMORY, CHANGELOG, handoffs.
    MemoriaDoProjeto,
    /// Conceitos #1, #2, #3, #5, #12, #18, #21: o que o código tem de cumprir.
    Contratos,
    /// Conceitos #6, #19, #22: plano, trackrecord, testes, avaliação e auditorias.
    PlanoEProva,
    /// O manifesto, as regras do agente e as skills documentais (camada 9).
    Manifesto,
}

impl Familia {
    pub const TODAS: [Familia; 5] = [
        Familia::Operacionais,
        Familia::MemoriaDoProjeto,
        Familia::Contratos,
        Familia::PlanoEProva,
        Familia::Manifesto,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Familia::Operacionais => "Operacionais",
            Familia::MemoriaDoProjeto => "Memória do projeto",
            Familia::Contratos => "Contratos",
            Familia::PlanoEProva => "Plano e prova",
            Familia::Manifesto => "Manifesto",
        }
    }

    pub fn descricao(self) -> &'static str {
        match self {
            Familia::Operacionais => {
                "Runbooks, playbooks, SOPs, POPs, POTs e SOAR: o que se executa num incidente."
            }
            Familia::MemoriaDoProjeto => {
                "Tarefas, decisões (ADR), memória, changelog e handoffs entre fases."
            }
            Familia::Contratos => {
                "PRD, arquitetura, design system, jornada, segurança, specs e estrutura."
            }
            Familia::PlanoEProva => {
                "Plano em vigor, trackrecord, testes, avaliação, benchmarks e auditorias."
            }
            Familia::Manifesto => "O manifesto, as regras do agente e as skills documentais.",
        }
    }
}

/// Tipo do documento dentro da família.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    // Operacionais
    Runbook,
    /// Runbook executável do SOAR (`*.runbook.yaml`).
    RunbookYaml,
    Playbook,
    /// Playbook do SOAR como fluxo (`playbooks/soar/*.json`).
    PlaybookSoar,
    Sop,
    Pop,
    Pot,
    Soar,
    // Memória do projeto
    Tarefas,
    Decisoes,
    Memoria,
    Changelog,
    Handoff,
    // Contratos
    Prd,
    Arquitetura,
    DesignSystem,
    Jornada,
    Seguranca,
    Spec,
    Estrutura,
    // Plano e prova
    Plano,
    Trackrecord,
    Testes,
    Avaliacao,
    Benchmark,
    Auditoria,
    // Manifesto
    Manifesto,
    RegrasDoAgente,
    Skill,
    // Fora das famílias
    Guia,
    Pacote,
    Pesquisa,
    Historico,
    Outro,
}

/// Quem pode mudar o documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autonomia {
    /// Nível 1: o zylos corrige sozinho (depois do portão) e conta no resumo diário.
    Sozinho,
    /// Nível 2: o zylos propõe e a pessoa aprova.
    PedeAprovacao,
    /// Fora do ciclo de correção (pesquisa, histórico, README de pacote).
    NaoCorrige,
}

fn nome_arquivo(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// Tipo e família de um documento pelo caminho relativo.
pub fn classificar(rel: &str) -> (Tipo, Option<Familia>) {
    let tipo = tipo(rel);
    (tipo, familia_do_tipo(tipo))
}

/// Família de um tipo (`None` para documentos de referência fora das 5 famílias).
pub fn familia_do_tipo(t: Tipo) -> Option<Familia> {
    use Tipo::*;
    Some(match t {
        Runbook | RunbookYaml | Playbook | PlaybookSoar | Sop | Pop | Pot | Soar => {
            Familia::Operacionais
        }
        Tarefas | Decisoes | Memoria | Changelog | Handoff => Familia::MemoriaDoProjeto,
        Prd | Arquitetura | DesignSystem | Jornada | Seguranca | Spec | Estrutura => {
            Familia::Contratos
        }
        Plano | Trackrecord | Testes | Avaliacao | Benchmark | Auditoria => Familia::PlanoEProva,
        Manifesto | RegrasDoAgente | Skill => Familia::Manifesto,
        Guia | Pacote | Pesquisa | Historico | Outro => return None,
    })
}

/// Autonomia para corrigir um documento deste tipo.
pub fn autonomia(t: Tipo) -> Autonomia {
    match familia_do_tipo(t) {
        Some(Familia::Operacionais) | Some(Familia::MemoriaDoProjeto) => Autonomia::Sozinho,
        Some(_) => Autonomia::PedeAprovacao,
        None => Autonomia::NaoCorrige,
    }
}

/// Tipo pelo caminho. A ordem importa: o nome do arquivo (`pop-`, `pot-`, `sop-`) vence a
/// pasta, como no índice.
pub fn tipo(rel: &str) -> Tipo {
    use Tipo::*;
    let nome = nome_arquivo(rel);
    let baixo = nome.to_lowercase();
    let comeca = |ps: &[&str]| ps.iter().any(|p| rel.starts_with(p));
    let historico = comeca(&[
        "docs/historico/",
        "docs/fase11-reports/",
        "docs/release-notes/",
        "docs/training/",
        "docs/exemplos/",
        "arquivo/",
    ]);
    if historico {
        return Historico;
    }
    if rel.ends_with(".runbook.yaml") {
        return RunbookYaml;
    }
    if rel.starts_with("playbooks/soar/") && rel.ends_with(".json") {
        return PlaybookSoar;
    }
    match rel {
        "docs/CONCEITOS-DESENVOLVIMENTO-IA.md" => return Manifesto,
        "AGENTS.md" | "RULES.md" | "CLAUDE.md" => return RegrasDoAgente,
        "PRD.md" | "docs/PRD.md" => return Prd,
        "ARCHITECTURE.md" | "docs/ARCHITECTURE.md" => return Arquitetura,
        "DESIGN_SYSTEM.md" | "docs/DESIGN_SYSTEM.md" => return DesignSystem,
        "APP_FLOW.md" | "docs/APP_FLOW.md" => return Jornada,
        "SECURITY.md" | "docs/seguranca.md" | "docs/SECURITY.md" => return Seguranca,
        "PROJECT_STRUCTURE.md" => return Estrutura,
        "TASKS.md" => return Tarefas,
        "DECISIONS.md" => return Decisoes,
        "MEMORY.md" => return Memoria,
        "CHANGELOG.md" => return Changelog,
        "TESTING.md" => return Testes,
        "EVALUATION.md" => return Avaliacao,
        _ => {}
    }
    if baixo.starts_with("pop-") {
        return Pop;
    }
    if baixo.starts_with("pot-") {
        return Pot;
    }
    if baixo.starts_with("sop-") || baixo.starts_with("sop_") {
        return Sop;
    }
    if comeca(&["docs/soar/"]) || baixo.starts_with("soar-") {
        return Soar;
    }
    if comeca(&["runbooks/", "docs/runbooks/"]) {
        return Runbook;
    }
    if rel == "PLAYBOOK.md" || comeca(&["playbooks/", "docs/playbooks/"]) {
        return Playbook;
    }
    if comeca(&["docs/pops/"]) {
        return Pop;
    }
    if comeca(&["specs/"]) {
        return Spec;
    }
    if comeca(&["docs/ADR-", "docs/DECISIONS_", "docs/adr/"]) {
        return Decisoes;
    }
    if comeca(&["docs/pos-incidentes/"]) {
        return Memoria;
    }
    if comeca(&["docs/handoffs/"]) || (baixo.starts_with("handoff") && !rel.contains("skills/")) {
        return Handoff;
    }
    if comeca(&["docs/PLANO", "docs/IMPLEMENTATION_PLAN", "docs/ROADMAP"])
        || (!rel.contains('/') && nome.starts_with("IMPLEMENTATION_PLAN"))
    {
        return Plano;
    }
    if comeca(&[
        "docs/TRACKRECORD",
        "docs/estado",
        "docs/RETROSPECTIVE",
        "docs/MODULE_DOCUMENTATION_STATUS",
        "docs/DOCUMENT_COMPLIANCE",
    ]) {
        return Trackrecord;
    }
    if comeca(&["docs/BENCHMARK", "docs/benchmarks/", "evals/benchmarks/"]) {
        return Benchmark;
    }
    if comeca(&["docs/audits/", "evals/audits/", "auditorias/"]) {
        return Auditoria;
    }
    if comeca(&["evals/", "tests/"]) {
        return Avaliacao;
    }
    if comeca(&["skills/"]) {
        return Skill;
    }
    if comeca(&["crates/", "apps/", "examples/", "sdk/", "xtask/"]) {
        return Pacote;
    }
    if comeca(&[
        "docs/reverse-engineering/",
        "docs/COMPETITIVE",
        "docs/MORPHIC",
        "docs/GAPS_ANALYSIS",
        "docs/SUPPLEMENTAL_GAP",
        "docs/cockpit-v2-redesign/",
    ]) {
        return Pesquisa;
    }
    if rel.starts_with("docs/") {
        return Guia;
    }
    Outro
}

/// Um arquivo obrigatório da camada 5 do manifesto.
#[derive(Debug, Clone, Serialize)]
pub struct Obrigatorio {
    pub arquivo: &'static str,
    /// Conceito canônico (#1 a #22) que pede o arquivo.
    pub conceito: u8,
    /// Caminhos aceitos (o primeiro é o canônico).
    pub aceitos: &'static [&'static str],
}

/// Camada 5: os 15 arquivos que todo projeto deve ter.
pub const OBRIGATORIOS: &[Obrigatorio] = &[
    Obrigatorio {
        arquivo: "PRD.md",
        conceito: 1,
        aceitos: &["PRD.md", "docs/PRD.md"],
    },
    Obrigatorio {
        arquivo: "ARCHITECTURE.md",
        conceito: 2,
        aceitos: &["ARCHITECTURE.md", "docs/ARCHITECTURE.md"],
    },
    Obrigatorio {
        arquivo: "DESIGN_SYSTEM.md",
        conceito: 3,
        aceitos: &["DESIGN_SYSTEM.md", "docs/DESIGN_SYSTEM.md"],
    },
    Obrigatorio {
        arquivo: "AGENTS.md",
        conceito: 4,
        aceitos: &["AGENTS.md", "RULES.md"],
    },
    Obrigatorio {
        arquivo: "APP_FLOW.md",
        conceito: 18,
        aceitos: &["APP_FLOW.md", "docs/APP_FLOW.md"],
    },
    Obrigatorio {
        arquivo: "IMPLEMENTATION_PLAN.md",
        conceito: 19,
        aceitos: &[
            "IMPLEMENTATION_PLAN.md",
            "docs/IMPLEMENTATION_PLAN.md",
            "docs/PLANO-100.md",
        ],
    },
    Obrigatorio {
        arquivo: "TASKS.md",
        conceito: 7,
        aceitos: &["TASKS.md"],
    },
    Obrigatorio {
        arquivo: "DECISIONS.md",
        conceito: 7,
        aceitos: &["DECISIONS.md"],
    },
    Obrigatorio {
        arquivo: "MEMORY.md",
        conceito: 7,
        aceitos: &["MEMORY.md"],
    },
    Obrigatorio {
        arquivo: "TESTING.md",
        conceito: 6,
        aceitos: &["TESTING.md"],
    },
    Obrigatorio {
        arquivo: "SECURITY.md",
        conceito: 12,
        aceitos: &["SECURITY.md"],
    },
    Obrigatorio {
        arquivo: ".env.example",
        conceito: 12,
        aceitos: &[".env.example"],
    },
    Obrigatorio {
        arquivo: "EVALUATION.md",
        conceito: 22,
        aceitos: &["EVALUATION.md"],
    },
    Obrigatorio {
        arquivo: "HANDOFF_[fase].md",
        conceito: 8,
        aceitos: &["docs/handoffs/"],
    },
    Obrigatorio {
        arquivo: "PROJECT_STRUCTURE.md",
        conceito: 21,
        aceitos: &["PROJECT_STRUCTURE.md"],
    },
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn familias_do_manifesto() {
        assert_eq!(
            classificar("runbooks/rb-zylos-soar.md"),
            (Tipo::Runbook, Some(Familia::Operacionais))
        );
        assert_eq!(
            classificar("playbooks/pop-soar-ligar-origem.md").0,
            Tipo::Pop
        );
        assert_eq!(classificar("runbooks/pot-crdt-sync-tuning.md").0, Tipo::Pot);
        assert_eq!(
            classificar("docs/soar/runbooks/zylos-cli.runbook.yaml").0,
            Tipo::RunbookYaml
        );
        assert_eq!(
            classificar("playbooks/soar/ci-falhou.json").0,
            Tipo::PlaybookSoar
        );
        assert_eq!(classificar("docs/soar/soar-auth-breach.md").0, Tipo::Soar);
        assert_eq!(classificar("PRD.md"), (Tipo::Prd, Some(Familia::Contratos)));
        assert_eq!(
            classificar("specs/SECURITY-MODEL.md").1,
            Some(Familia::Contratos)
        );
        assert_eq!(
            classificar("docs/TRACKRECORD.md").1,
            Some(Familia::PlanoEProva)
        );
        assert_eq!(
            classificar("docs/handoffs/HANDOFF_F21.md").1,
            Some(Familia::MemoriaDoProjeto)
        );
        assert_eq!(
            classificar("docs/CONCEITOS-DESENVOLVIMENTO-IA.md").1,
            Some(Familia::Manifesto)
        );
        assert_eq!(
            classificar("skills/pop-author/SKILL.md").1,
            Some(Familia::Manifesto)
        );
        assert_eq!(classificar("docs/reverse-engineering/x.md").1, None);
        assert_eq!(
            classificar("docs/historico/pop-velho.md").0,
            Tipo::Historico
        );
    }

    #[test]
    fn contratos_e_manifesto_pedem_aprovacao() {
        assert_eq!(autonomia(Tipo::Prd), Autonomia::PedeAprovacao);
        assert_eq!(autonomia(Tipo::Arquitetura), Autonomia::PedeAprovacao);
        assert_eq!(autonomia(Tipo::Seguranca), Autonomia::PedeAprovacao);
        assert_eq!(autonomia(Tipo::Manifesto), Autonomia::PedeAprovacao);
        assert_eq!(autonomia(Tipo::Trackrecord), Autonomia::PedeAprovacao);
        assert_eq!(autonomia(Tipo::Runbook), Autonomia::Sozinho);
        assert_eq!(autonomia(Tipo::RunbookYaml), Autonomia::Sozinho);
        assert_eq!(autonomia(Tipo::Pesquisa), Autonomia::NaoCorrige);
    }
}
