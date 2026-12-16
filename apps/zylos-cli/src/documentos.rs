//! `zylos-cli documentos`: conferências de markdown que rodam sem gateway (F45.5).

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use serde_json::json;
use zylos_documentos::{links, proibidos};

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
    /// Confere arquivos (ou pastas: .md, .txt, .rs) contra uma lista de termos proibidos (F45.7)
    Proibidos {
        /// A lista: um termo ou uma impressão sha256:<hex> por linha
        lista: PathBuf,
        /// Arquivos ou pastas a conferir
        #[arg(required = true)]
        alvos: Vec<PathBuf>,
    },
    /// A impressão de um termo, para pôr numa lista pública sem o termo em claro
    Impressao { termo: String },
}

pub fn rodar(args: ArgsDocumentos, json_saida: bool) -> Result<()> {
    match args.acao {
        AcaoDocumentos::Links { pasta } => {
            links(pasta.unwrap_or_else(|| PathBuf::from(".")), json_saida)
        }
        AcaoDocumentos::Proibidos { lista, alvos } => conferir_proibidos(&lista, &alvos),
        AcaoDocumentos::Impressao { termo } => {
            // A conferência só olha sequências de até 6 palavras: impressão maior nunca acharia.
            if proibidos::normalizar(&termo).len() > 6 {
                bail!("o termo passa de 6 palavras e nunca seria achado");
            }
            println!("{}", proibidos::impressao(&termo));
            Ok(())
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

/// Os arquivos a conferir: o próprio arquivo, ou os .md/.txt/.rs dentro da pasta.
fn arquivos_de(alvo: &Path, saida: &mut Vec<PathBuf>) -> Result<()> {
    if alvo.is_file() {
        saida.push(alvo.to_path_buf());
        return Ok(());
    }
    for entrada in std::fs::read_dir(alvo).with_context(|| format!("ler {}", alvo.display()))? {
        let caminho = entrada?.path();
        let conferido = caminho
            .extension()
            .is_some_and(|e| e == "md" || e == "txt" || e == "rs");
        if caminho.is_dir() {
            arquivos_de(&caminho, saida)?;
        } else if conferido {
            saida.push(caminho);
        }
    }
    Ok(())
}

fn conferir_proibidos(lista: &Path, alvos: &[PathBuf]) -> Result<()> {
    let texto =
        std::fs::read_to_string(lista).with_context(|| format!("ler {}", lista.display()))?;
    let lista = proibidos::Lista::ler(&texto);
    let mut arquivos = Vec::new();
    for alvo in alvos {
        arquivos_de(alvo, &mut arquivos)?;
    }
    let mut total = 0;
    for arquivo in &arquivos {
        let Ok(conteudo) = std::fs::read_to_string(arquivo) else {
            continue;
        };
        for achado in lista.conferir(&conteudo) {
            let termo = achado
                .termo
                .as_deref()
                .unwrap_or("termo da lista (impressão)");
            eprintln!("{}:{}: {termo}", arquivo.display(), achado.linha);
            total += 1;
        }
    }
    if total > 0 {
        bail!(
            "{total} termo(s) proibido(s) em {} arquivo(s) conferido(s)",
            arquivos.len()
        );
    }
    println!("proibidos: ok ({} arquivo(s))", arquivos.len());
    Ok(())
}
