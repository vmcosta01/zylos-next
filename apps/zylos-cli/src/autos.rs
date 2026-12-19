//! `zylos autos`: separa o PDF de um processo em peças, classifica as remissões internas e lê
//! os sinais de revisão do PDF (F64.4). O texto vem do `pdftotext` (poppler), página por
//! página; a análise está em `zylos_juridico::{autos, prova}`. Nada sai da máquina.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use clap::Args;
use serde::Serialize;
use zylos_juridico::autos::{self, Confianca, Peca, Remissao, Sistema};
use zylos_juridico::prova::{self, Revisao};

#[derive(Args)]
pub struct ArgsAutos {
    /// O PDF dos autos
    pub arquivo: PathBuf,
}

#[derive(Serialize)]
struct Saida {
    sistema: Sistema,
    paginas: usize,
    pecas: Vec<Peca>,
    remissoes: Vec<Remissao>,
    revisao: Revisao,
}

/// O texto de cada página (o `pdftotext` separa as páginas com form feed).
fn paginas(arquivo: &Path) -> Result<Vec<String>> {
    let saida = Command::new("pdftotext")
        .args(["-layout", "-enc", "UTF-8"])
        .arg(arquivo)
        .arg("-")
        .output()
        .context("não achei o pdftotext: instale o poppler")?;
    if !saida.status.success() {
        bail!(
            "o pdftotext falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    let texto = String::from_utf8_lossy(&saida.stdout);
    let mut v: Vec<String> = texto.split('\u{c}').map(str::to_string).collect();
    // O form feed final deixa uma "página" vazia no fim.
    if v.last().is_some_and(|p| p.trim().is_empty()) {
        v.pop();
    }
    Ok(v)
}

pub fn rodar(a: ArgsAutos, json: bool) -> Result<()> {
    let bytes =
        std::fs::read(&a.arquivo).with_context(|| format!("lendo {}", a.arquivo.display()))?;
    let pags = paginas(&a.arquivo)?;
    let (sistema, pecas) = autos::pecas(&pags);
    let remissoes = autos::remissoes(&pecas, &pags);
    let s = Saida {
        sistema,
        paginas: pags.len(),
        pecas,
        remissoes,
        revisao: prova::forense_revisao(&bytes),
    };
    if json {
        println!("{}", serde_json::to_string(&s)?);
        return Ok(());
    }
    println!(
        "Autos: {:?}, {} páginas, {} peças",
        s.sistema,
        s.paginas,
        s.pecas.len()
    );
    if s.sistema == Sistema::Desconhecido {
        println!(
            "  Não reconheci PJe nem eproc: sem rodapé `Num. ... - Pág.` nem página de separação."
        );
    }
    for p in &s.pecas {
        println!(
            "  {:<14} págs. {:>4}-{:<4} {:<9} {}",
            p.id,
            p.pagina_inicio,
            p.pagina_fim,
            p.tipo,
            p.titulo.as_deref().unwrap_or("")
        );
    }
    let conta = |c: Confianca| s.remissoes.iter().filter(|r| r.confianca == c).count();
    println!(
        "Remissões: {} internas · {} ambíguas · {} quebradas",
        conta(Confianca::Interna),
        conta(Confianca::Ambigua),
        conta(Confianca::Quebrada)
    );
    for r in s
        .remissoes
        .iter()
        .filter(|r| r.confianca == Confianca::Quebrada)
    {
        println!("  quebrada: \"{}\" em {}", r.citado, r.origem);
    }
    println!("PDF: {}", s.revisao.veredito);
    if !s.revisao.acoes_perigosas.is_empty() {
        println!(
            "  ⚠️  ações que rodam ao abrir: {}",
            s.revisao.acoes_perigosas.join(", ")
        );
    }
    Ok(())
}
