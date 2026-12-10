//! As skills documentais (portadas do Hermes Agent) estão na pasta `skills/` do repositório e
//! são vistas pelos bots do jeito que `skills.listar` as vê.
//!
//! A lista de referência é a tabela de gatilhos do `AGENTS.md`: toda skill citada lá na coluna
//! "Skill Auto-Carregada" precisa existir e ter descrição, senão o agente recebe a ordem de
//! carregar uma skill que não acha.

use std::path::PathBuf;

use zylos_ferramentas::skills::descobrir;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do repositório")
}

/// Nomes entre crases da segunda coluna da tabela de gatilhos do `AGENTS.md`.
fn skills_do_agents_md() -> Vec<String> {
    let md = std::fs::read_to_string(raiz().join("AGENTS.md")).expect("AGENTS.md");
    let mut dentro = false;
    let mut nomes = Vec::new();
    for l in md.lines() {
        if l.starts_with("| Gatilho Detectado") {
            dentro = true;
            continue;
        }
        if dentro && !l.starts_with('|') {
            break;
        }
        if !dentro || l.starts_with("|---") {
            continue;
        }
        let colunas: Vec<&str> = l.split('|').collect();
        if let Some(c) = colunas.get(2) {
            nomes.extend(
                c.split('`')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_string)
                    .filter(|n| !n.is_empty()),
            );
        }
    }
    nomes.sort();
    nomes.dedup();
    nomes
}

#[test]
fn toda_skill_citada_no_agents_md_existe_com_descricao() {
    let nomes = skills_do_agents_md();
    assert!(
        nomes.len() >= 28,
        "a tabela de gatilhos do AGENTS.md mudou de formato: achei só {nomes:?}"
    );
    let achadas = descobrir(&[raiz().join("skills")], None);
    let faltando: Vec<&String> = nomes
        .iter()
        .filter(|n| !achadas.iter().any(|s| &s.nome == *n))
        .collect();
    assert!(
        faltando.is_empty(),
        "skills sem pasta em skills/: {faltando:?}"
    );
    for s in achadas.iter().filter(|s| nomes.contains(&s.nome)) {
        assert!(!s.descricao.is_empty(), "{} sem description", s.nome);
        assert!(s.arquivo.ends_with("SKILL.md"), "{} sem SKILL.md", s.nome);
    }
}

#[test]
fn skills_portadas_dizem_onde_o_documento_mora_no_zylos() {
    for nome in skills_do_agents_md() {
        let md = std::fs::read_to_string(raiz().join("skills").join(&nome).join("SKILL.md"))
            .unwrap_or_else(|e| panic!("{nome}: {e}"));
        assert!(
            md.contains("## No zylos"),
            "{nome} sem a seção que liga a skill ao zylos"
        );
    }
}
