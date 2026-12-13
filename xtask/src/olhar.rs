//! `cargo xtask olhar`: confere o bloco "o que o Victor precisa olhar" no corpo de um PR (F58.3).
//!
//! Lê o corpo do PR de um arquivo (o CI grava o texto lá, nunca o interpola no shell), lista os
//! arquivos que mudaram desde a base (`git diff --name-only BASE...HEAD`) e usa
//! `zylos_prs::olhar::conferir`: todo arquivo de superfície precisa estar no bloco, com uma
//! explicação em linguagem simples.

use anyhow::{bail, Context, Result};

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let corpo = crate::opcao(&mut args, "--corpo")?.context("falta --corpo ARQ")?;
    let base = crate::opcao(&mut args, "--base")?.context("falta --base REF")?;
    let exigir = crate::chave(&mut args, "--exigir");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let corpo = std::fs::read_to_string(&corpo).with_context(|| format!("ler {corpo}"))?;
    let saida = std::process::Command::new("git")
        .args(["diff", "--name-only", "-z", &format!("{base}...HEAD")])
        .current_dir(crate::raiz())
        .output()
        .context("rodar git diff")?;
    if !saida.status.success() {
        bail!(
            "git diff falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let mudados: Vec<String> = saida
        .stdout
        .split(|b| *b == 0)
        .filter(|c| !c.is_empty())
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect();
    let problemas = zylos_prs::olhar::conferir(&corpo, &mudados, exigir);
    if problemas.is_empty() {
        println!("olhar: ok ({} arquivo(s) mudados)", mudados.len());
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    eprintln!(
        "\nModelo de bloco para colar no PR:\n\n{}",
        zylos_prs::olhar::gerar(&mudados)
    );
    bail!(
        "{} problema(s) no bloco \"o que olhar\" (F58.3)",
        problemas.len()
    )
}
