//! O registro de cada PR (`docs/trackrecord.d/<PR>.md`) diz quem escreveu, quem revisou e como
//! se viu o teste falhar antes do conserto. Roda dentro de `cargo xtask trackrecord` e, por
//! enquanto, só avisa: reprovar PR por isso depende do sim do Victor.
//!
//! As três linhas, uma vez por arquivo:
//!
//! ```text
//! - escrito por: GPT-6.3 Astra
//! - revisado por: Opus 5.6 (3 achados, 2 consertados)
//! - mordida: `teste_x` falhou antes do conserto com "esperava 2, veio 3"
//! ```

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

const PASTA: &str = "docs/trackrecord.d";
const FAMILIAS: [&str; 9] = [
    "opus", "sonnet", "fable", "haiku", "astra", "glm", "mimo", "deepseek", "qwen",
];

/// O que vem depois de `rotulo:` em todas as linhas que começam com ele (com ou sem marcador de
/// lista e negrito). `None`: nenhuma linha assim.
fn valor(texto: &str, rotulo: &str) -> Option<String> {
    let valores: Vec<String> = texto
        .lines()
        .filter_map(|l| {
            let l = l.replace("**", "").to_lowercase();
            let l = l.trim().trim_start_matches(['-', '*', ' ']);
            let resto = l.strip_prefix(rotulo)?.trim_start().strip_prefix(':')?;
            Some(resto.trim().to_string())
        })
        .collect();
    (!valores.is_empty()).then(|| valores.join(" "))
}

fn modelos(texto: &str) -> BTreeSet<&'static str> {
    FAMILIAS.into_iter().filter(|f| texto.contains(f)).collect()
}

/// O que falta no registro de um PR.
fn faltas(texto: &str) -> Vec<&'static str> {
    let mut f = Vec::new();
    let escreveu = modelos(&valor(texto, "escrito por").unwrap_or_default());
    let revisou = modelos(&valor(texto, "revisado por").unwrap_or_default());
    if escreveu.is_empty() {
        f.push("falta `escrito por:` com o modelo");
    }
    if revisou.is_empty() {
        f.push("falta `revisado por:` com o modelo");
    } else if revisou.is_subset(&escreveu) {
        f.push("quem revisou é quem escreveu: a revisão é de outro modelo");
    }
    if valor(texto, "mordida").is_none_or(|v| v.is_empty()) {
        f.push("falta `mordida:`, como se viu o teste falhar antes (ou por que não se aplica)");
    }
    f
}

/// Um aviso por falta, em todos os registros à espera do lote.
pub(crate) fn avisos(raiz: &Path) -> Result<Vec<String>> {
    let pasta = raiz.join(PASTA);
    let mut nomes = Vec::new();
    for e in fs::read_dir(&pasta).with_context(|| format!("lendo {PASTA}"))? {
        let nome = e?.file_name().to_string_lossy().into_owned();
        if nome.ends_with(".md") && nome != "README.md" {
            nomes.push(nome);
        }
    }
    nomes.sort();
    let mut avisos = Vec::new();
    for nome in nomes {
        let texto =
            fs::read_to_string(pasta.join(&nome)).with_context(|| format!("lendo {nome}"))?;
        avisos.extend(
            faltas(&texto)
                .into_iter()
                .map(|f| format!("{PASTA}/{nome}: {f}")),
        );
    }
    Ok(avisos)
}

#[cfg(test)]
mod testes {
    use super::*;

    const COMPLETO: &str = "### 2027-01-01 — conserto\n\n- escrito por: GPT-6.3 Astra\n\
        - **Revisado por:** Opus 5.6 (2 achados)\n- mordida: `x` falhou com \"veio 3\"\n";

    #[test]
    fn registro_completo_nao_tem_aviso() {
        assert!(faltas(COMPLETO).is_empty(), "{:?}", faltas(COMPLETO));
    }

    #[test]
    fn cada_linha_que_falta_e_apontada() {
        assert_eq!(faltas("### conserto\n\n- feito\n").len(), 3);
        for (rotulo, aviso) in [
            ("- escrito por", "escrito por"),
            ("- **Revisado por", "revisado por"),
            ("- mordida", "mordida"),
        ] {
            let sem: Vec<&str> = COMPLETO
                .lines()
                .filter(|l| !l.starts_with(rotulo))
                .collect();
            let f = faltas(&sem.join("\n"));
            assert!(f.len() == 1 && f[0].contains(aviso), "{rotulo}: {f:?}");
        }
    }

    #[test]
    fn linha_vazia_ou_sem_modelo_nao_vale() {
        let t = "- escrito por: eu\n- revisado por: pendente\n- mordida:\n";
        assert_eq!(faltas(t).len(), 3);
    }

    #[test]
    fn o_mesmo_modelo_nao_revisa_o_que_escreveu() {
        let t = |revisor: &str| {
            format!("- escrito por: Opus 5.6\n- revisado por: {revisor}\n- mordida: não se aplica, só texto\n")
        };
        assert!(faltas(&t("Opus 5.6"))[0].contains("outro modelo"));
        assert!(faltas(&t("Opus 5.6 e Fable 5.2")).is_empty());
    }

    #[test]
    fn le_a_pasta_e_pula_o_leia_me() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join(PASTA);
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("README.md"), "regras").unwrap();
        fs::write(pasta.join("7.md"), COMPLETO).unwrap();
        assert!(avisos(d.path()).unwrap().is_empty());
        fs::write(pasta.join("8.md"), "- escrito por: Astra\n- mordida: x\n").unwrap();
        let a = avisos(d.path()).unwrap();
        assert!(a.len() == 1 && a[0].contains("8.md"), "{a:?}");
    }
}
