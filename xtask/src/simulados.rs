//! `cargo xtask simulados [--abertas ARQ]` (CÓRTEX C9): todo `// SIMULADO:` no código de
//! produção (`apps/*/src`, `crates/*/src`) cita a issue que vai tirar a simulação (`#N`).
//!
//! Sem `--abertas`, confere só que cada marcador cita uma issue (rápido, sem rede). Com
//! `--abertas ARQ` (um número de issue aberta por linha, gerado no noturno com `gh api`),
//! confere também que a issue citada continua aberta: issue fechada com a simulação ainda no
//! código falha. Simulação que só existe em teste usa `SIMULADO(teste):` e fica de fora.

use std::collections::BTreeSet;

use anyhow::{bail, Context, Result};

/// Devolve, para cada linha de `texto` que contém o marcador
/// `// SIMULADO:`, um par `(linha, issue)`, contando as linhas a partir de 1.
///
/// A issue é o primeiro `#` seguido de dígitos que aparece depois do marcador,
/// na mesma linha; sem isso, o par traz `None`. Um `#` antes do marcador é
/// ignorado.
pub fn marcadores_simulado(texto: &str) -> Vec<(usize, Option<u64>)> {
    const MARCADOR: &str = "// SIMULADO:";
    let mut saida = Vec::new();

    for (indice, linha) in texto.lines().enumerate() {
        let Some(posicao) = linha.find(MARCADOR) else {
            continue;
        };
        let bytes = &linha.as_bytes()[posicao + MARCADOR.len()..];

        let mut issue = None;
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'#' {
                let mut j = i + 1;
                let mut valor = 0u64;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    valor = valor
                        .saturating_mul(10)
                        .saturating_add(u64::from(bytes[j] - b'0'));
                    j += 1;
                }
                if j > i + 1 {
                    issue = Some(valor);
                    break;
                }
            }
            i += 1;
        }

        saida.push((indice + 1, issue));
    }

    saida
}

/// Confere os marcadores `// SIMULADO:` de `texto` contra as issues abertas.
///
/// Devolve uma mensagem por problema, sempre prefixada com `arquivo:linha:`:
/// uma quando o marcador não cita nenhuma issue e outra quando a issue
/// citada não está em `abertas`. Sem problemas, devolve um `Vec` vazio.
pub fn conferir_simulados(arquivo: &str, texto: &str, abertas: &BTreeSet<u64>) -> Vec<String> {
    let mut problemas = Vec::new();

    for (linha, issue) in marcadores_simulado(texto) {
        match issue {
            None => problemas.push(format!(
                "{arquivo}:{linha}: // SIMULADO: sem issue (#número)"
            )),
            Some(numero) => {
                if !abertas.contains(&numero) {
                    problemas.push(format!(
                        "{arquivo}:{linha}: // SIMULADO: issue #{numero} não está aberta"
                    ));
                }
            }
        }
    }

    problemas
}

/// O caminho é código de produção que a regra olha: `.rs` dentro de `src/` de `apps/` ou `crates/`.
fn olhado(nome: &str) -> bool {
    (nome.starts_with("apps/") || nome.starts_with("crates/"))
        && nome.ends_with(".rs")
        && nome.contains("/src/")
}

fn ler_abertas(arquivo: &str) -> Result<BTreeSet<u64>> {
    let texto = std::fs::read_to_string(arquivo).with_context(|| format!("ler {arquivo}"))?;
    let mut abertas = BTreeSet::new();
    for l in texto.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let n = l.trim_start_matches('#');
        abertas.insert(
            n.parse()
                .with_context(|| format!("{arquivo}: número de issue inválido: {l}"))?,
        );
    }
    Ok(abertas)
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let abertas = crate::opcao(&mut args, "--abertas")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let saida = std::process::Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "apps",
            "crates",
        ])
        .current_dir(&raiz)
        .output()
        .context("rodar git ls-files")?;
    if !saida.status.success() {
        bail!(
            "git ls-files falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let abertas = match &abertas {
        Some(a) => Some(ler_abertas(a)?),
        None => None,
    };
    let mut problemas = Vec::new();
    let mut total = 0;
    for nome in saida.stdout.split(|b| *b == 0).filter(|c| !c.is_empty()) {
        let nome = String::from_utf8_lossy(nome).into_owned();
        if !olhado(&nome) {
            continue;
        }
        let texto = match std::fs::read_to_string(raiz.join(&nome)) {
            Ok(t) => t,
            Err(e) => {
                problemas.push(format!("{nome}: não deu para ler: {e}"));
                continue;
            }
        };
        let marcas = marcadores_simulado(&texto);
        total += marcas.len();
        match &abertas {
            Some(a) => problemas.extend(conferir_simulados(&nome, &texto, a)),
            None => problemas.extend(
                marcas
                    .iter()
                    .filter(|(_, issue)| issue.is_none())
                    .map(|(linha, _)| format!("{nome}:{linha}: // SIMULADO: sem issue (#número)")),
            ),
        }
    }
    if problemas.is_empty() {
        println!("simulados: ok ({total} marcador(es))");
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    bail!(
        "{} marcador(es) `// SIMULADO:` sem issue aberta; cite a issue (#N) que tira a \
         simulação ou use `SIMULADO(teste):` se ela só existe em teste",
        problemas.len()
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_marcador() {
        assert!(marcadores_simulado("fn main() {}\n// TODO: depois").is_empty());
        assert!(conferir_simulados("a.rs", "limpo", &BTreeSet::new()).is_empty());
    }

    #[test]
    fn marcador_com_issue_aberta() {
        let texto = "fn f() {\n // SIMULADO: falta API real, ver #412\n}";
        assert_eq!(marcadores_simulado(texto), vec![(2usize, Some(412u64))]);
        let abertas = BTreeSet::from([412u64]);
        assert!(conferir_simulados("src/lib.rs", texto, &abertas).is_empty());
    }

    #[test]
    fn marcador_sem_issue() {
        let texto = "// SIMULADO: falta coisa";
        assert_eq!(marcadores_simulado(texto), vec![(1usize, None)]);
        let abertas = BTreeSet::new();
        assert_eq!(
            conferir_simulados("src/x.rs", texto, &abertas),
            vec!["src/x.rs:1: // SIMULADO: sem issue (#número)".to_string()]
        );
    }

    #[test]
    fn issue_fechada() {
        let texto = "// SIMULADO: ver #7";
        let abertas = BTreeSet::from([8u64]);
        assert_eq!(
            conferir_simulados("a.rs", texto, &abertas),
            vec!["a.rs:1: // SIMULADO: issue #7 não está aberta".to_string()]
        );
    }

    #[test]
    fn numero_enorme_nao_entra_em_panico() {
        let texto = "// SIMULADO: ver #99999999999999999999999";
        assert_eq!(marcadores_simulado(texto), vec![(1usize, Some(u64::MAX))]);
    }

    #[test]
    fn cerquilha_antes_do_marcador_nao_conta() {
        let texto = "// #99 // SIMULADO: falta api";
        assert_eq!(marcadores_simulado(texto), vec![(1usize, None)]);
        let abertas = BTreeSet::new();
        assert_eq!(
            conferir_simulados("a.rs", texto, &abertas),
            vec!["a.rs:1: // SIMULADO: sem issue (#número)".to_string()]
        );
    }
}
