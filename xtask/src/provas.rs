//! `cargo xtask provas`: portão "a garantia não piora" das provas formais (F58.14).
//!
//! As provas do anneal de `crates/zylos-provado/provas/` só valem o que a especificação diz.
//! Afrouxar a especificação (tirar um caso, trocar um valor esperado, enfraquecer `safety` ou
//! `property`) deixaria a prova verde provando menos. Este comando compara com a base
//! (`git show BASE:...`) e falha quando:
//! - uma linha de `Spec.lean` da base some ou muda (comentários e linhas vazias não contam);
//! - entra uma linha nova que não é comentário nem um caso `devolve ...` simples;
//! - `request.json` perde uma função de `scope.roots` ou muda qualquer outro campo.
//!
//! Acrescentar casos e funções pode. O job noturno `anneal` confere a prova de verdade.

use std::collections::BTreeSet;

use anyhow::{bail, Context, Result};
use serde_json::Value;

const PASTA: &str = "crates/zylos-provado/provas";

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let base = crate::opcao(&mut args, "--base")?.context("falta --base REF")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let mut problemas = Vec::new();
    for (nome, conferir) in [
        ("Spec.lean", conferir_spec as fn(&str, &str) -> Vec<String>),
        ("request.json", conferir_pedido),
    ] {
        let caminho = format!("{PASTA}/{nome}");
        let Some(antes) = na_base(&raiz, &base, &caminho)? else {
            continue;
        };
        let depois = std::fs::read_to_string(raiz.join(&caminho)).unwrap_or_default();
        problemas.extend(
            conferir(&antes, &depois)
                .into_iter()
                .map(|p| format!("{caminho}: {p}")),
        );
    }
    if problemas.is_empty() {
        println!("provas: ok (a especificação não ficou mais fraca que a de {base})");
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    bail!(
        "{} problema(s): a especificação formal ficou mais fraca (F58.14)",
        problemas.len()
    )
}

/// Conteúdo do arquivo em `base`, ou `None` se ele ainda não existia lá.
fn na_base(raiz: &std::path::Path, base: &str, caminho: &str) -> Result<Option<String>> {
    let saida = std::process::Command::new("git")
        .args(["show", &format!("{base}:{caminho}")])
        .current_dir(raiz)
        .output()
        .context("rodar git show")?;
    if saida.status.success() {
        return Ok(Some(
            String::from_utf8(saida.stdout).context("arquivo da base não é UTF-8")?,
        ));
    }
    let erro = String::from_utf8_lossy(&saida.stderr);
    if erro.contains("does not exist") || erro.contains("exists on disk, but not in") {
        return Ok(None);
    }
    bail!("git show {base}:{caminho} falhou:\n{erro}")
}

/// Linha sem espaços repetidos nem o `∧` do fim (a última linha de uma tabela não tem `∧`;
/// acrescentar um caso depois dela só põe o `∧`).
fn normalizar(linha: &str) -> String {
    let junta = linha.split_whitespace().collect::<Vec<_>>().join(" ");
    junta.strip_suffix(" ∧").unwrap_or(&junta).to_string()
}

fn conta(linha: &str) -> bool {
    !linha.is_empty() && !linha.starts_with("--")
}

fn linhas(texto: &str) -> Vec<String> {
    texto.lines().map(normalizar).filter(|l| conta(l)).collect()
}

/// Caso novo aceito: só o formato exato de uma linha de tabela, como
/// `devolve p 2 PASSOS [u32 8, u32 10] sim` (revisão do gpt-6-astra: uma lista de palavras
/// proibidas deixava passar `λ`, `Or`, `Not` e redefinições).
fn caso_simples(linha: &str) -> bool {
    static CASO: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    CASO.get_or_init(|| {
        let valor = r"(?:u(?:8|32|64) [0-9]+|[a-z][a-z_]*)";
        regex::Regex::new(&format!(
            r"^devolve p [0-9]+ [A-Z][A-Z_]* \[{valor}(?:, {valor})*\] {valor}$"
        ))
        .expect("regex fixa")
    })
    .is_match(linha)
}

pub(crate) fn conferir_spec(antes: &str, depois: &str) -> Vec<String> {
    let base = linhas(antes);
    let novas = linhas(depois);
    let conjunto_novo: BTreeSet<&str> = novas.iter().map(String::as_str).collect();
    let conjunto_base: BTreeSet<&str> = base.iter().map(String::as_str).collect();
    let mut problemas: Vec<String> = base
        .iter()
        .filter(|l| !conjunto_novo.contains(l.as_str()))
        .map(|l| format!("linha da base sumiu ou mudou: `{l}`"))
        .collect();
    problemas.extend(
        novas
            .iter()
            .filter(|l| !conjunto_base.contains(l.as_str()) && !caso_simples(l))
            .map(|l| format!("linha nova que não é um caso `devolve` simples: `{l}`")),
    );
    problemas
}

pub(crate) fn conferir_pedido(antes: &str, depois: &str) -> Vec<String> {
    let (Ok(mut a), Ok(mut d)) = (
        serde_json::from_str::<Value>(antes),
        serde_json::from_str::<Value>(depois),
    ) else {
        return vec!["JSON inválido".into()];
    };
    let raizes = |v: &mut Value| -> BTreeSet<String> {
        v.pointer_mut("/scope/roots")
            .map(Value::take)
            .and_then(|r| serde_json::from_value::<Vec<String>>(r).ok())
            .unwrap_or_default()
            .into_iter()
            .collect()
    };
    let (ra, rd) = (raizes(&mut a), raizes(&mut d));
    let mut problemas: Vec<String> = ra
        .difference(&rd)
        .map(|f| format!("a função `{f}` saiu de scope.roots"))
        .collect();
    if a != d {
        problemas.push("campos fora de scope.roots mudaram".into());
    }
    problemas
}

#[cfg(test)]
mod testes {
    use super::*;

    const BASE: &str = "\
-- comentário
def u32 (n : Nat) : Val := .scalar ⟨.i32, false, BitVec.ofNat 128 n⟩

def passos (p : Program) : Prop :=
    devolve p 2 PASSOS [u32 2, u32 10] nao ∧
    devolve p 2 PASSOS [u32 8, u32 10] sim

def specs : Specs :=
  { safety := fun _ _ => True
    property := fun p => passos p }
";

    #[test]
    fn mesma_spec_e_comentarios_passam() {
        let depois = BASE.replace("-- comentário", "-- outro comentário\n\n");
        assert!(conferir_spec(BASE, &depois).is_empty());
    }

    #[test]
    fn caso_novo_no_fim_passa() {
        let depois = BASE.replace(
            "[u32 8, u32 10] sim\n",
            "[u32 8, u32 10] sim ∧\n    devolve p 2 PASSOS [u32 9, u32 10] sim\n",
        );
        assert_eq!(conferir_spec(BASE, &depois), Vec::<String>::new());
    }

    #[test]
    fn afrouxar_fica_vermelho() {
        // Tirar um caso.
        let sem_caso = BASE.replace("    devolve p 2 PASSOS [u32 2, u32 10] nao ∧\n", "");
        assert_eq!(conferir_spec(BASE, &sem_caso).len(), 1);
        // Trocar o valor esperado.
        let trocado = BASE.replace("[u32 2, u32 10] nao", "[u32 2, u32 10] sim");
        assert!(!conferir_spec(BASE, &trocado).is_empty());
        // Enfraquecer property sem mexer nas linhas antigas: linha nova que não é caso.
        let ou = BASE.replace("[u32 8, u32 10] sim\n", "[u32 8, u32 10] sim\n    ∨ True\n");
        assert_eq!(conferir_spec(BASE, &ou).len(), 1);
        // Caso novo com conectivo.
        let truque = BASE.replace(
            "[u32 8, u32 10] sim\n",
            "[u32 8, u32 10] sim ∧\n    devolve p 2 PASSOS [u32 9, u32 10] sim ∨ True\n",
        );
        assert_eq!(conferir_spec(BASE, &truque).len(), 1);
        // Formas sem os símbolos de antes: lambda, Or, redefinição.
        for linha in [
            "devolve p 2 PASSOS [u32 9, u32 10] sim ∧ Or True",
            "devolve classe := λ p => True",
            "devolve p 2 PASSOS [u32 9, u32 10] (Or sim nao)",
        ] {
            let novo = BASE.replace(
                "[u32 8, u32 10] sim\n",
                &format!("[u32 8, u32 10] sim ∧\n    {linha}\n"),
            );
            assert_eq!(conferir_spec(BASE, &novo).len(), 1, "{linha}");
        }
        // Mudar um auxiliar.
        let aux = BASE.replace("BitVec.ofNat 128 n", "BitVec.ofNat 128 0");
        assert!(!conferir_spec(BASE, &aux).is_empty());
    }

    #[test]
    fn pedido_aceita_funcao_nova_e_recusa_tirar() {
        let a = r#"{"schema_version":1,"scope":{"kind":"selected_unit","roots":["a","b"]}}"#;
        let mais = r#"{"schema_version":1,"scope":{"kind":"selected_unit","roots":["b","a","c"]}}"#;
        assert!(conferir_pedido(a, mais).is_empty());
        let menos = r#"{"schema_version":1,"scope":{"kind":"selected_unit","roots":["a"]}}"#;
        assert_eq!(conferir_pedido(a, menos).len(), 1);
        let outro = r#"{"schema_version":1,"scope":{"kind":"crate","roots":["a","b"]}}"#;
        assert_eq!(conferir_pedido(a, outro).len(), 1);
        assert_eq!(conferir_pedido(a, "{").len(), 1);
    }
}
