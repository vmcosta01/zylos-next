//! `zylos-cli documentos`: conferências de markdown que rodam sem gateway (F45.5).

use std::path::PathBuf;

use anyhow::{bail, Result};
use clap::{Args, Subcommand};
use serde_json::json;
use zylos_documentos::links;

#[derive(Args)]
pub struct ArgsDocumentos {
    #[command(subcommand)]
    acao: AcaoDocumentos,
}

#[derive(Subcommand)]
enum AcaoDocumentos {
    /// Links relativos e entradas de CONTEXT.md quebrados; notas `status: stub` ficam de fora
    Links {
        /// A pasta a conferir (padrão: a atual)
        pasta: Option<PathBuf>,
    },
}

pub fn rodar(args: ArgsDocumentos, json_saida: bool) -> Result<()> {
    match args.acao {
        AcaoDocumentos::Links { pasta } => {
            links(pasta.unwrap_or_else(|| PathBuf::from(".")), json_saida)
        }
    }
}

fn links(pasta: PathBuf, json_saida: bool) -> Result<()> {
    let relatorio = links::conferir(&pasta);
    if json_saida {
        let quebrados: Vec<_> = relatorio
            .quebrados
            .iter()
            .map(|q| json!({"arquivo": q.arquivo, "destino": q.destino}))
            .collect();
        let saida = json!({
            "quebrados": quebrados,
            "stubs": relatorio.stubs,
            "arquivos": relatorio.arquivos,
        });
        println!("{saida}");
    } else {
        for q in &relatorio.quebrados {
            eprintln!("{} -> {}", q.arquivo, q.destino);
        }
        println!("{} notas em rascunho (status: stub)", relatorio.stubs.len());
    }
    if !relatorio.quebrados.is_empty() {
        bail!(
            "{} link(s) ou entrada(s) quebrado(s) em {} arquivo(s)",
            relatorio.quebrados.len(),
            relatorio.arquivos
        );
    }
    Ok(())
}
