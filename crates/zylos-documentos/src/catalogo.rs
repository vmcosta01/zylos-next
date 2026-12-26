//! Catálogo dos arquivos de documentação do repositório: quais entram, em que seção do
//! `docs/INDICE.md` e com que título. Veio do `xtask/src/docs.rs` (PR #97) para que o índice,
//! o gateway e o auditor de deriva usem a mesma regra.

use std::path::Path;

/// Pastas que não entram nem na checagem nem no índice.
pub const IGNORADAS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    ".worktrees",
    "dist",
    // Dados locais de quem desenvolve (fora do git): sem isto, o índice gerado numa máquina
    // aponta para um arquivo que só existe nela.
    ".dados-dev",
    // Cópia de documentos usada como corpus da avaliação de RAG: os links dela apontam para
    // onde os originais moravam, e mudar o corpus muda o resultado da avaliação.
    "evals/rag/corpus",
];

/// Arquivos da raiz com `ext` (ex.: `.md`), caminho relativo com `/`, em ordem.
fn arquivos_com(raiz: &Path, quer: &dyn Fn(&str) -> bool) -> Vec<String> {
    fn andar(raiz: &Path, pasta: &Path, quer: &dyn Fn(&str) -> bool, saida: &mut Vec<String>) {
        let Ok(it) = std::fs::read_dir(pasta) else {
            return;
        };
        for e in it.flatten() {
            let p = e.path();
            let rel = relativo(raiz, &p);
            if IGNORADAS
                .iter()
                .any(|i| rel == *i || e.file_name().to_string_lossy() == *i)
            {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() => andar(raiz, &p, quer, saida),
                Ok(t) if t.is_file() && quer(&rel) => saida.push(rel),
                _ => {}
            }
        }
    }
    let mut v = Vec::new();
    andar(raiz, raiz, quer, &mut v);
    v.sort();
    v
}

/// Todos os `.md` do repositório, caminho relativo com `/`, em ordem.
pub fn arquivos_md(raiz: &Path) -> Vec<String> {
    arquivos_com(raiz, &|r| r.ends_with(".md"))
}

/// Os documentos executáveis que andam junto dos `.md`: runbooks em YAML do SOAR
/// (`*.runbook.yaml`) e playbooks do SOAR como fluxo (`playbooks/soar/*.json`).
pub fn arquivos_executaveis(raiz: &Path) -> Vec<String> {
    arquivos_com(raiz, &|r| {
        r.ends_with(".runbook.yaml") || (r.starts_with("playbooks/soar/") && r.ends_with(".json"))
    })
}

/// Caminho relativo à raiz, com `/`.
pub fn relativo(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Título de um markdown: o primeiro `# ` fora de bloco de código, ou o nome do arquivo.
pub fn titulo(md: &str, rel: &str) -> String {
    let texto = sem_blocos_de_codigo(md);
    for l in texto.lines() {
        if let Some(t) = l.strip_prefix("# ") {
            let t = t.trim().replace(['[', ']'], "");
            if !t.is_empty() {
                return t;
            }
        }
    }
    rel.rsplit('/').next().unwrap_or(rel).to_string()
}

/// O texto sem os blocos cercados por ``` ou ~~~ (código inline fica).
pub fn sem_blocos_de_codigo(md: &str) -> String {
    let mut saida = String::new();
    let mut dentro = false;
    for l in md.lines() {
        let t = l.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            dentro = !dentro;
            continue;
        }
        if !dentro {
            saida.push_str(l);
            saida.push('\n');
        }
    }
    saida
}

/// Seções do índice, na ordem em que aparecem.
pub const SECOES: &[(&str, &str)] = &[
    (
        "Manifesto e regras do agente",
        "Como a IA e as pessoas trabalham neste projeto. Leia antes de qualquer mudança.",
    ),
    (
        "Produto: o quê e por quê",
        "Visão, usuários, jornada e guias de uso.",
    ),
    (
        "Arquitetura, estrutura e design",
        "Como os sistemas se conectam, decisões (ADR) e contrato visual.",
    ),
    (
        "Segurança e contratos",
        "Regras de segurança camada zero e contratos tipados das specs.",
    ),
    (
        "Testes, avaliação e benchmarks",
        "Checklist de testes, métricas de agentes e resultados medidos.",
    ),
    (
        "Planos, tarefas, memória e trackrecord",
        "O plano em vigor (fases F1 a F32), o board de tarefas e o histórico de entregas.",
    ),
    (
        "Handoffs e auditorias",
        "Handoff de cada fase e as auditorias (juiz diferente do gerador).",
    ),
    (
        "Operação: runbooks",
        "Procedimentos técnicos passo a passo para operar e recuperar o sistema.",
    ),
    (
        "Operação: playbooks e SOPs",
        "Respostas estratégicas a incidentes e procedimentos operacionais padrão.",
    ),
    (
        "Operação: POPs e POTs",
        "POP (Procedimento Operacional Padrão) por componente e POT (Procedimento Operacional Técnico) de tuning e benchmark.",
    ),
    (
        "Operação: SOAR",
        "Orquestração de resposta a incidentes: arquitetura, fluxos e runbooks em YAML.",
    ),
    (
        "Guias por tema",
        "Documentação de referência de cada área do produto.",
    ),
    (
        "Skills documentais",
        "As skills que os bots carregam antes de escrever cada tipo de documento.",
    ),
    (
        "Crates, apps e exemplos",
        "README de cada pacote do workspace.",
    ),
    (
        "Pesquisa de concorrentes",
        "Engenharia reversa e comparação com os concorrentes.",
    ),
    (
        "Cockpit v2 (redesenho)",
        "Estudos e especificações do redesenho do cockpit.",
    ),
    (
        "Histórico (arquivado)",
        "Documentos de fases antigas, mantidos para consulta.",
    ),
    (
        "Outros documentos",
        "Arquivos que ainda não têm seção própria.",
    ),
];

fn em(rel: &str, lista: &[&str]) -> bool {
    lista.contains(&rel)
}

fn comeca(rel: &str, prefixos: &[&str]) -> bool {
    prefixos.iter().any(|p| rel.starts_with(p))
}

/// Em qual seção de [`SECOES`] o arquivo entra.
pub fn secao(rel: &str) -> usize {
    let nome = rel.rsplit('/').next().unwrap_or(rel);
    if em(
        rel,
        &[
            "AGENTS.md",
            "RULES.md",
            "docs/CONCEITOS-DESENVOLVIMENTO-IA.md",
            "docs/CONTRIBUTING.md",
            "docs/DEVELOPMENT.md",
        ],
    ) {
        0
    } else if em(
        rel,
        &[
            "README.md",
            "PRD.md",
            "APP_FLOW.md",
            "CHANGELOG.md",
            "docs/README.md",
            "docs/USER_GUIDE.md",
            "docs/FAQ.md",
            "docs/primeiro-agente.md",
            "docs/TUTORIAL_VIDEO.md",
            "docs/MIGRATION.md",
        ],
    ) || comeca(rel, &["docs/ONBOARDING_"])
    {
        1
    } else if em(
        rel,
        &[
            "ARCHITECTURE.md",
            "docs/ARCHITECTURE.md",
            "PROJECT_STRUCTURE.md",
            "DESIGN_SYSTEM.md",
            "docs/DESIGN_SYSTEM.md",
            "DECISIONS.md",
        ],
    ) || comeca(rel, &["docs/ADR-", "docs/DECISIONS_"])
    {
        2
    } else if em(rel, &["SECURITY.md", "docs/seguranca.md"]) || comeca(rel, &["specs/"]) {
        3
    } else if em(rel, &["TESTING.md", "EVALUATION.md"])
        || comeca(
            rel,
            &[
                "docs/BENCHMARK",
                "docs/benchmarks/",
                "evals/benchmarks/",
                "evals/judges/",
                "evals/rag/",
                "evals/otimizador/",
                "tests/",
            ],
        )
    {
        4
    } else if em(rel, &["TASKS.md", "MEMORY.md"])
        || comeca(
            rel,
            &[
                "docs/PLANO",
                "docs/IMPLEMENTATION_PLAN",
                "docs/TRACKRECORD",
                "docs/ROADMAP",
                "docs/estado",
                "docs/RETROSPECTIVE",
                "docs/MODULE_DOCUMENTATION_STATUS",
                "docs/DOCUMENT_COMPLIANCE",
            ],
        )
    {
        5
    } else if comeca(
        rel,
        &[
            "docs/handoffs/",
            "docs/audits/",
            "evals/audits/",
            "evals/",
            "reports/",
        ],
    ) {
        6
    } else if nome.starts_with("pot-") {
        9
    } else if comeca(rel, &["runbooks/", "docs/runbooks/"]) {
        7
    } else if rel == "PLAYBOOK.md" || comeca(rel, &["playbooks/", "docs/playbooks/"]) {
        if nome.starts_with("pop-") {
            9
        } else if comeca(rel, &["playbooks/soar/"]) {
            10
        } else {
            8
        }
    } else if comeca(rel, &["docs/pops/", "docs/pop-", "docs/pot-"]) {
        9
    } else if comeca(rel, &["docs/soar/"]) {
        10
    } else if comeca(rel, &["skills/"]) {
        12
    } else if comeca(rel, &["crates/", "apps/", "examples/", "sdk/", "xtask/"]) {
        13
    } else if comeca(
        rel,
        &[
            "docs/reverse-engineering/",
            "docs/COMPETITIVE",
            "docs/MORPHIC",
            "docs/GAPS_ANALYSIS",
            "docs/SUPPLEMENTAL_GAP",
        ],
    ) {
        14
    } else if comeca(rel, &["docs/cockpit-v2-redesign/"]) {
        15
    } else if comeca(
        rel,
        &[
            "docs/historico/",
            "docs/fase11-reports/",
            "docs/release-notes/",
            "docs/training/",
            "docs/exemplos/",
            "arquivo/",
        ],
    ) {
        16
    } else if rel.starts_with("docs/") && rel.matches('/').count() == 1 {
        11
    } else {
        17
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_documento_tem_secao_e_titulo() {
        assert_eq!(secao("PRD.md"), 1);
        assert_eq!(secao("runbooks/x.md"), 7);
        assert_eq!(secao("playbooks/pop-y.md"), 9);
        assert_eq!(secao("docs/canais.md"), 11);
        assert_eq!(secao("skills/prd-author/SKILL.md"), 12);
        assert_eq!(titulo("```\n# não\n```\n# Sim\n", "a.md"), "Sim");
        assert_eq!(secao("runbooks/pot-x.md"), 9);
    }

    #[test]
    fn dados_locais_ficam_fora_do_catalogo() {
        let raiz = tempfile::tempdir().unwrap();
        let local = raiz.path().join(".dados-dev/conhecimento");
        std::fs::create_dir_all(&local).unwrap();
        std::fs::write(local.join("LEIA-ME.md"), "# Local\n").unwrap();
        std::fs::write(raiz.path().join("README.md"), "# Raiz\n").unwrap();
        assert_eq!(arquivos_md(raiz.path()), ["README.md"]);
    }
}
