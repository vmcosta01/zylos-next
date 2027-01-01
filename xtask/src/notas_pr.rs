//! O registro de cada PR (`docs/trackrecord.d/<PR>.md`) diz quem escreveu, quem revisou e como
//! se viu o teste falhar antes do conserto. Roda dentro de `cargo xtask trackrecord` e, por
//! enquanto, só avisa: reprovar PR por isso depende do sim do Victor.
//!
//! As três linhas (com partes de autores diferentes, um par escrito/revisado por parte):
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

/// O que vem depois de `rotulo:` em cada linha que começa com ele (com ou sem marcador de
/// lista e negrito).
fn valores(texto: &str, rotulo: &str) -> Vec<String> {
    texto
        .lines()
        .filter_map(|l| {
            let l = l.replace("**", "").to_lowercase();
            let l = l.trim().trim_start_matches(['-', '*', ' ']);
            let resto = l.strip_prefix(rotulo)?.trim_start().strip_prefix(':')?;
            Some(resto.trim().to_string())
        })
        .collect()
}

/// Os modelos citados em cada linha do rótulo; a linha sem modelo não conta.
fn modelos(texto: &str, rotulo: &str) -> Vec<BTreeSet<&'static str>> {
    valores(texto, rotulo)
        .iter()
        .map(|v| FAMILIAS.into_iter().filter(|f| v.contains(f)).collect())
        .filter(|m: &BTreeSet<_>| !m.is_empty())
        .collect()
}

/// O que falta no registro de um PR.
fn faltas(texto: &str) -> Vec<&'static str> {
    let mut f = Vec::new();
    let escreveu = modelos(texto, "escrito por");
    let revisou = modelos(texto, "revisado por");
    if escreveu.is_empty() {
        f.push("falta `escrito por:` com o modelo");
    }
    // Cada parte com a revisão dela, na ordem; uma revisão só vale para todas.
    let revisores = revisou.iter().chain(revisou.last().into_iter().cycle());
    if revisou.is_empty() {
        f.push("falta `revisado por:` com o modelo");
    } else if escreveu.iter().zip(revisores).any(|(e, r)| r.is_subset(e)) {
        f.push("quem revisou é quem escreveu: a revisão é de outro modelo");
    }
    if valores(texto, "mordida").iter().all(String::is_empty) {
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
    fn cada_parte_e_comparada_com_a_sua_revisao() {
        let t = |r1: &str, r2: &str| {
            format!(
                "- escrito por: Opus\n- revisado por: {r1}\n- escrito por: Astra\n\
                 - revisado por: {r2}\n- mordida: não se aplica, só texto\n"
            )
        };
        assert!(faltas(&t("Astra", "Opus")).is_empty());
        assert!(faltas(&t("Opus", "Astra"))[0].contains("outro modelo"));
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
