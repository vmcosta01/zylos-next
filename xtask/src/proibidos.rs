//! `cargo xtask proibidos [--base REF]`: as linhas que o PR acrescenta não podem ter termo da
//! lista `.github/proibidos.sha256` (F45.7). A lista só tem impressões, e a falha mostra só
//! `arquivo:linha`, nunca o termo: o repositório é público.

use anyhow::{bail, Context, Result};
use zylos_documentos::proibidos::Lista;

const LISTA: &str = ".github/proibidos.sha256";

/// Uma linha acrescentada pelo diff.
struct Acrescentada {
    arquivo: String,
    linha: usize,
    texto: String,
}

/// Lê `git diff --unified=0`: `+++ b/arquivo`, `@@ -a,b +c,d @@` e as linhas com `+`.
fn acrescentadas(diff: &str) -> Vec<Acrescentada> {
    let mut v = Vec::new();
    let mut arquivo = String::new();
    let mut proxima = 0usize;
    for linha in diff.lines() {
        if let Some(caminho) = linha.strip_prefix("+++ ") {
            arquivo = caminho.strip_prefix("b/").unwrap_or(caminho).to_string();
        } else if let Some(cabeca) = linha.strip_prefix("@@ ") {
            let novo = cabeca.split_whitespace().find(|p| p.starts_with('+'));
            let inicio = novo.and_then(|p| p[1..].split(',').next()?.parse().ok());
            proxima = inicio.unwrap_or(0);
        } else if let Some(texto) = linha.strip_prefix('+') {
            v.push(Acrescentada {
                arquivo: arquivo.clone(),
                linha: proxima,
                texto: texto.to_string(),
            });
            proxima += 1;
        }
    }
    v
}

fn base_padrao() -> String {
    match std::env::var("GITHUB_BASE_REF") {
        Ok(r) if !r.is_empty() => format!("origin/{r}"),
        _ => "origin/master".to_string(),
    }
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let base = crate::opcao(&mut args, "--base")?.unwrap_or_else(base_padrao);
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let Ok(texto) = std::fs::read_to_string(raiz.join(LISTA)) else {
        println!("proibidos: sem {LISTA}, nada a conferir");
        return Ok(());
    };
    let lista = Lista::ler(&texto);
    let saida = std::process::Command::new("git")
        .args([
            "diff",
            "--unified=0",
            "--no-color",
            &format!("{base}...HEAD"),
        ])
        .current_dir(&raiz)
        .output()
        .context("rodar git diff")?;
    if !saida.status.success() {
        bail!(
            "git diff falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let linhas = acrescentadas(&String::from_utf8_lossy(&saida.stdout));
    let achados: Vec<&Acrescentada> = linhas
        .iter()
        .filter(|l| !lista.conferir(&l.texto).is_empty())
        .collect();
    if achados.is_empty() {
        println!("proibidos: ok ({} linha(s) acrescentada(s))", linhas.len());
        return Ok(());
    }
    for a in &achados {
        eprintln!("- {}:{}", a.arquivo, a.linha);
    }
    bail!(
        "{} linha(s) acrescentada(s) com termo da lista {LISTA} (F45.7)",
        achados.len()
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_as_linhas_acrescentadas_com_o_numero_novo() {
        let diff = "diff --git a/x.md b/x.md\n--- a/x.md\n+++ b/x.md\n@@ -3,0 +4,2 @@\n+um\n+dois\n@@ -9 +11 @@\n-velho\n+novo\n";
        let v: Vec<(String, usize, String)> = acrescentadas(diff)
            .into_iter()
            .map(|a| (a.arquivo, a.linha, a.texto))
            .collect();
        assert_eq!(
            v,
            vec![
                ("x.md".to_string(), 4, "um".to_string()),
                ("x.md".to_string(), 5, "dois".to_string()),
                ("x.md".to_string(), 11, "novo".to_string()),
            ]
        );
    }
}
