//! Documentação navegável: `cargo xtask links` (links quebrados) e `cargo xtask indice`
//! (gera `docs/INDICE.md`).
//!
//! A checagem de links também roda como teste (`cargo test -p xtask`), então o CI que já roda
//! `cargo test --workspace` falha quando um link relativo de um `.md` aponta para um arquivo
//! que não existe. Links externos (`http`, `mailto`) e âncoras puras (`#seção`) ficam de fora:
//! o primeiro depende de rede e a segunda do renderizador.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

/// Pastas que não entram nem na checagem nem no índice.
const IGNORADAS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    ".worktrees",
    "dist",
    // Cópia de documentos usada como corpus da avaliação de RAG: os links dela apontam para
    // onde os originais moravam, e mudar o corpus muda o resultado da avaliação.
    "evals/rag/corpus",
];

const INDICE: &str = "docs/INDICE.md";

/// Todos os `.md` do repositório, caminho relativo com `/`, em ordem.
pub(crate) fn arquivos_md(raiz: &Path) -> Vec<String> {
    fn andar(raiz: &Path, pasta: &Path, saida: &mut Vec<String>) {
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
                Ok(t) if t.is_dir() => andar(raiz, &p, saida),
                Ok(t) if t.is_file() && rel.ends_with(".md") => saida.push(rel),
                _ => {}
            }
        }
    }
    let mut v = Vec::new();
    andar(raiz, raiz, &mut v);
    v.sort();
    v
}

fn relativo(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Tira blocos de código (``` e ~~~) e código inline: link dentro de exemplo não é link.
fn sem_codigo(md: &str) -> String {
    let mut saida = String::with_capacity(md.len());
    // Cerca aberta: o caractere e o tamanho. Fecha com uma linha só da mesma cerca, de
    // tamanho igual ou maior (CommonMark), então ```` aceita ``` dentro.
    let mut cerca: Option<(char, usize)> = None;
    for linha in md.lines() {
        let t = linha.trim_start();
        let corrida = |c: char| t.chars().take_while(|&x| x == c).count();
        if let Some((c, n)) = cerca {
            if corrida(c) >= n && t.trim_start_matches(c).trim().is_empty() {
                cerca = None;
            }
            saida.push('\n');
            continue;
        }
        if let Some(c) = ['`', '~'].into_iter().find(|&c| corrida(c) >= 3) {
            cerca = Some((c, corrida(c)));
            saida.push('\n');
            continue;
        }
        let mut dentro = false;
        for ch in linha.chars() {
            if ch == '`' {
                dentro = !dentro;
            } else if !dentro {
                saida.push(ch);
            }
        }
        saida.push('\n');
    }
    saida
}

/// Destinos dos links `[texto](destino)` e `[ref]: destino` de um markdown.
pub(crate) fn destinos(md: &str) -> Vec<String> {
    let texto = sem_codigo(md);
    let mut v = Vec::new();
    let b = texto.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b']' && b[i + 1] == b'(' {
            let ini = i + 2;
            let mut fim = ini;
            let mut nivel = 0usize;
            while fim < b.len() && b[fim] != b'\n' {
                match b[fim] {
                    b'(' => nivel += 1,
                    b')' if nivel == 0 => break,
                    b')' => nivel -= 1,
                    _ => {}
                }
                fim += 1;
            }
            if fim < b.len() && b[fim] == b')' {
                let bruto = texto[ini..fim].trim();
                // `[x](destino "título")`
                let dest = bruto.split_whitespace().next().unwrap_or("");
                let dest = dest.trim_start_matches('<').trim_end_matches('>');
                if !dest.is_empty() {
                    v.push(dest.to_string());
                }
            }
            i = fim.max(i + 1);
            continue;
        }
        i += 1;
    }
    for linha in texto.lines() {
        let t = linha.trim_start();
        if let Some(resto) = t.strip_prefix('[') {
            if let Some((rotulo, depois)) = resto.split_once("]:") {
                if !rotulo.is_empty() && !rotulo.starts_with('^') {
                    if let Some(d) = depois.split_whitespace().next() {
                        v.push(d.trim_start_matches('<').trim_end_matches('>').to_string());
                    }
                }
            }
        }
    }
    v
}

fn externo(d: &str) -> bool {
    let d = d.to_ascii_lowercase();
    d.starts_with('#')
        || d.contains("://")
        || d.starts_with("mailto:")
        || d.starts_with("tel:")
        || d.starts_with("data:")
}

/// Decodifica `%XX` (espaços e acentos em nomes de arquivo).
fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Um link relativo que não leva a lugar nenhum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Quebrado {
    pub arquivo: String,
    pub destino: String,
}

/// Links relativos quebrados em todos os `.md` do repositório.
pub(crate) fn quebrados(raiz: &Path) -> Vec<Quebrado> {
    let mut v = Vec::new();
    for rel in arquivos_md(raiz) {
        let caminho = raiz.join(&rel);
        let Ok(md) = std::fs::read_to_string(&caminho) else {
            continue;
        };
        let pasta = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
        for d in destinos(&md) {
            if externo(&d) {
                continue;
            }
            let sem_ancora = d.split(['#', '?']).next().unwrap_or("");
            if sem_ancora.is_empty() {
                continue;
            }
            let alvo = decodificar(sem_ancora);
            let alvo = if let Some(abs) = alvo.strip_prefix('/') {
                raiz.join(abs)
            } else {
                pasta.join(alvo)
            };
            if !alvo.exists() {
                v.push(Quebrado {
                    arquivo: rel.clone(),
                    destino: d,
                });
            }
        }
    }
    v
}

pub fn rodar_links(_args: Vec<String>) -> Result<()> {
    let raiz = crate::raiz();
    let q = quebrados(&raiz);
    if q.is_empty() {
        println!(
            "links ok: nenhum link relativo quebrado em {} arquivos .md",
            arquivos_md(&raiz).len()
        );
        return Ok(());
    }
    for x in &q {
        eprintln!("{} -> {}", x.arquivo, x.destino);
    }
    bail!("{} link(s) quebrado(s)", q.len())
}

/// Seções do índice, na ordem em que aparecem.
const SECOES: &[(&str, &str)] = &[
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
pub(crate) fn secao(rel: &str) -> usize {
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

/// Título de um markdown: o primeiro `# ` fora de bloco de código, ou o nome do arquivo.
fn titulo(md: &str, rel: &str) -> String {
    let texto = sem_codigo_mantendo_inline(md);
    for l in texto.lines() {
        if let Some(t) = l.strip_prefix("# ") {
            let t = t.trim().replace(['[', ']'], "");
            if !t.is_empty() {
                return t;
            }
        }
    }
    // Skill sem título: usa o `name:` do cabeçalho.
    rel.rsplit('/').next().unwrap_or(rel).to_string()
}

fn sem_codigo_mantendo_inline(md: &str) -> String {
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

/// Caminho de `docs/` até o arquivo, com `%20` no lugar de espaço.
fn link_a_partir_de_docs(rel: &str) -> String {
    let c = match rel.strip_prefix("docs/") {
        Some(r) => r.to_string(),
        None => format!("../{rel}"),
    };
    c.replace(' ', "%20")
}

/// O conteúdo de `docs/INDICE.md`.
pub(crate) fn gerar_indice(raiz: &Path) -> String {
    let mut grupos: BTreeMap<usize, Vec<(String, String)>> = BTreeMap::new();
    for rel in arquivos_md(raiz) {
        if rel == INDICE {
            continue;
        }
        let md = std::fs::read_to_string(raiz.join(&rel)).unwrap_or_default();
        grupos
            .entry(secao(&rel))
            .or_default()
            .push((rel.clone(), titulo(&md, &rel)));
    }
    let total: usize = grupos.values().map(Vec::len).sum();
    let mut s = String::new();
    s.push_str("# Índice da documentação do zylos-next\n\n");
    s.push_str(
        "Gerado por `cargo xtask indice` a partir de todos os `.md` do repositório. Não edite à \
         mão: rode o comando de novo depois de criar, mover ou renomear um documento. A checagem \
         de links (`cargo xtask links`, também rodada por `cargo test -p xtask` no CI) falha \
         quando um link relativo aponta para um arquivo que não existe.\n\n",
    );
    s.push_str(&format!(
        "{total} documentos. Por onde começar: [README](../README.md), [PRD](../PRD.md), \
         [Arquitetura](../ARCHITECTURE.md), [Plano em vigor](PLANO-100.md), \
         [Trackrecord](TRACKRECORD.md) e o [manifesto](CONCEITOS-DESENVOLVIMENTO-IA.md).\n\n"
    ));
    s.push_str("## Seções\n\n");
    for (i, itens) in &grupos {
        let (nome, _) = SECOES[*i];
        s.push_str(&format!(
            "- [{nome}](#{}) ({})\n",
            ancora(nome),
            itens.len()
        ));
    }
    for (i, itens) in &grupos {
        let (nome, desc) = SECOES[*i];
        s.push_str(&format!("\n## {nome}\n\n{desc}\n\n"));
        for (rel, t) in itens {
            s.push_str(&format!(
                "- [{t}]({}) · `{rel}`\n",
                link_a_partir_de_docs(rel)
            ));
        }
    }
    s
}

/// Âncora no estilo do GitHub: minúsculas, sem pontuação, espaços viram hífen.
fn ancora(titulo: &str) -> String {
    titulo
        .to_lowercase()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                Some(c)
            } else if c == ' ' {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

pub fn rodar_indice(mut args: Vec<String>) -> Result<()> {
    let conferir = crate::chave(&mut args, "--conferir");
    let raiz = crate::raiz();
    let novo = gerar_indice(&raiz);
    let caminho: PathBuf = raiz.join(INDICE);
    if conferir {
        let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
        if atual.replace("\r\n", "\n") != novo {
            bail!("{INDICE} está desatualizado: rode `cargo xtask indice`");
        }
        println!("{INDICE} em dia");
        return Ok(());
    }
    std::fs::write(&caminho, &novo).with_context(|| format!("gravar {INDICE}"))?;
    println!("{INDICE} gravado");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_links_inline_e_de_referencia() {
        let md = "Veja [a](PRD.md) e [b](docs/x.md#sec \"t\").\n\n[ref]: ../y.md\n";
        assert_eq!(destinos(md), vec!["PRD.md", "docs/x.md#sec", "../y.md"]);
    }

    #[test]
    fn ignora_codigo() {
        let md = "```\n[a](nao.md)\n```\nTexto `[b](nem.md)` e [c](sim.md)\n";
        assert_eq!(destinos(md), vec!["sim.md"]);
    }

    #[test]
    fn cerca_com_linguagem_e_cerca_longa() {
        let md = "```rust\n[a](nao.md)\n```\n````md\n```\n[b](nem.md)\n```\n````\n[c](sim.md)\n";
        assert_eq!(destinos(md), vec!["sim.md"]);
    }

    #[test]
    fn parenteses_no_destino() {
        assert_eq!(destinos("[a](x_(1).md)"), vec!["x_(1).md"]);
    }

    #[test]
    fn externos_ficam_de_fora() {
        assert!(externo("https://x.y"));
        assert!(externo("#sec"));
        assert!(externo("mailto:a@b"));
        assert!(!externo("docs/a.md"));
    }

    #[test]
    fn detecta_link_quebrado() {
        let d = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            d.path().join("a.md"),
            "[ok](b.md) [ruim](nada.md) [x](b.md#s)",
        )
        .expect("a");
        std::fs::write(d.path().join("b.md"), "# B").expect("b");
        let q = quebrados(d.path());
        assert_eq!(
            q,
            vec![Quebrado {
                arquivo: "a.md".into(),
                destino: "nada.md".into()
            }]
        );
    }

    #[test]
    fn todo_documento_tem_secao_e_titulo() {
        assert_eq!(secao("PRD.md"), 1);
        assert_eq!(secao("runbooks/x.md"), 7);
        assert_eq!(secao("playbooks/pop-y.md"), 9);
        assert_eq!(secao("docs/canais.md"), 11);
        assert_eq!(secao("skills/prd-author/SKILL.md"), 12);
        assert_eq!(titulo("```\n# não\n```\n# Sim\n", "a.md"), "Sim");
        assert_eq!(secao("runbooks/pot-x.md"), 9);
        assert_eq!(ancora("Operação: POPs e POTs"), "operação-pops-e-pots");
    }

    /// O repositório inteiro, sem link relativo quebrado. É este teste que põe a checagem no CI.
    #[test]
    fn repositorio_sem_links_quebrados() {
        let q = quebrados(&crate::raiz());
        let lista: Vec<String> = q
            .iter()
            .map(|x| format!("{} -> {}", x.arquivo, x.destino))
            .collect();
        assert!(
            lista.is_empty(),
            "links quebrados (conserte ou rode `cargo xtask links`):\n{}",
            lista.join("\n")
        );
    }
}
