//! `zylos exner`: do grafo de argumentos à peça em .docx, com o certificado ao lado (F64.6b).
//! Sai com 1 quando o certificado é PARCIAL. A lógica está em `zylos_juridico::exner`.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Args;
use zylos_juridico::exner::{self, Grafo};
use zylos_juridico::verificar::Acervo;

#[derive(Args)]
pub struct ArgsExner {
    /// O grafo (JSON): objetivos, argumentos, afirmações com evidência, fontes
    pub grafo: PathBuf,
    /// O .docx a gerar (o certificado sai ao lado, em .certificado.md)
    #[arg(long)]
    pub saida: PathBuf,
    /// Pasta do acervo de normas, para conferir as citações da peça
    #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
    pub acervo: Option<PathBuf>,
}

pub fn rodar(a: ArgsExner, json: bool) -> Result<i32> {
    let texto = std::fs::read_to_string(&a.grafo)
        .with_context(|| format!("lendo {}", a.grafo.display()))?;
    let g: Grafo = serde_json::from_str(&texto).context("o grafo não é um JSON válido")?;
    let acervo = match &a.acervo {
        Some(p) => Some(Acervo::carregar(p).context("lendo o acervo de normas")?),
        None => None,
    };
    let p = exner::produzir(&g, acervo.as_ref());
    std::fs::write(&a.saida, &p.docx).with_context(|| format!("gravando {}", a.saida.display()))?;
    let cert = a.saida.with_extension("certificado.md");
    std::fs::write(&cert, exner::certificado(&p))
        .with_context(|| format!("gravando {}", cert.display()))?;
    if json {
        println!("{}", serde_json::to_string(&p)?);
    } else {
        print!("{}", exner::certificado(&p));
        println!(
            "\n(peça em {}; certificado em {})",
            a.saida.display(),
            cert.display()
        );
    }
    Ok(i32::from(p.estado != "CONFERIDO"))
}
