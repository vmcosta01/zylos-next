//! 44.9: as skills do repositório passam pelo lint de escrita ou entram na lista do que falta
//! (`docs/skills-lint.md`). Para regenerar: `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-skills
//! --test escrita_skills`.

use std::path::Path;

use zylos_skills::escrita::lint;

fn relatorio(raiz: &Path) -> String {
    let mut nomes: Vec<String> = std::fs::read_dir(raiz.join("skills"))
        .expect("pasta skills")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("SKILL.md").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    nomes.sort();
    let mut passam = Vec::new();
    let mut faltas = String::new();
    for n in &nomes {
        let md = std::fs::read_to_string(raiz.join("skills").join(n).join("SKILL.md"))
            .expect("SKILL.md");
        let achados = lint(&md);
        if achados.is_empty() {
            passam.push(n.as_str());
            continue;
        }
        faltas.push_str(&format!("\n### {n}\n\n"));
        for a in achados {
            let tipo = if a.bloqueia { "recusa" } else { "aviso" };
            faltas.push_str(&format!("- `{}` ({tipo}): {}\n", a.regra, a.detalhe));
        }
    }
    format!(
        "# Lint de escrita das skills (F44.9)\n\nGerado pelo teste `crates/zylos-skills/tests/escrita_skills.rs`. \
         Regras em `crates/zylos-skills/src/escrita.rs`.\n\n\
         {} de {} skills passam sem achados: {}.\n\n## O que falta nas outras\n{faltas}",
        passam.len(),
        nomes.len(),
        if passam.is_empty() { "nenhuma".to_string() } else { passam.join(", ") }
    )
}

#[test]
fn relatorio_das_skills_esta_em_dia() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let novo = relatorio(&raiz);
    let caminho = raiz.join("docs/skills-lint.md");
    if std::env::var("ZYLOS_ATUALIZAR_DOCS").is_ok() {
        std::fs::write(&caminho, &novo).expect("gravar");
    }
    let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
    assert!(
        atual == novo,
        "docs/skills-lint.md desatualizado; rode com ZYLOS_ATUALIZAR_DOCS=1"
    );
}

/// Nenhuma skill do repositório tem achado que recusa (só avisos podem ficar).
#[test]
fn nenhuma_skill_do_repositorio_e_recusada() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let mut recusadas = Vec::new();
    for e in std::fs::read_dir(&raiz).expect("pasta skills").flatten() {
        let Ok(md) = std::fs::read_to_string(e.path().join("SKILL.md")) else {
            continue;
        };
        if !zylos_skills::escrita::aprovada(&md) {
            recusadas.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    assert!(
        recusadas.is_empty(),
        "skills recusadas pelo lint: {recusadas:?}"
    );
}
