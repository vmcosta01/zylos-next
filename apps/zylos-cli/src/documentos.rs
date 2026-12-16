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
    /// Gera o _index.md de cada pasta com notas (F45.9); --conferir só aponta os desatualizados
    Indice {
        /// A pasta (padrão: a atual)
        pasta: Option<PathBuf>,
        /// Não grava: sai com erro se algum índice está desatualizado (para o CI)
        #[arg(long)]
        conferir: bool,
    },
}

pub fn rodar(args: ArgsDocumentos, json_saida: bool) -> Result<()> {
    match args.acao {
        AcaoDocumentos::Links { pasta } => {
            links(pasta.unwrap_or_else(|| PathBuf::from(".")), json_saida)
        }
        AcaoDocumentos::Proibidos { lista, alvos } => conferir_proibidos(&lista, &alvos),
        AcaoDocumentos::Impressao { termo } => {
            println!("{}", proibidos::impressao(&termo));
            Ok(())
        }
        AcaoDocumentos::Indice { pasta, conferir } => indice(&pasta_ou_atual(pasta), conferir),
    }
}

fn pasta_ou_atual(pasta: Option<PathBuf>) -> PathBuf {
    pasta.unwrap_or_else(|| PathBuf::from("."))
}

fn indice(pasta: &Path, so_conferir: bool) -> Result<()> {
    if !so_conferir {
        let gravados = zylos_documentos::indice_pasta::aplicar(pasta)
            .with_context(|| format!("gravar os índices em {}", pasta.display()))?;
        println!("{gravados} índice(s) gravado(s)");
        return Ok(());
    }
    let velhos = zylos_documentos::indice_pasta::conferir(pasta);
    for v in &velhos {
        eprintln!("desatualizado: {}", v.display());
    }
    if !velhos.is_empty() {
        bail!(
            "{} índice(s) desatualizado(s): rode zylos-cli documentos indice",
            velhos.len()
        );
    }
    println!("índices em dia");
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
