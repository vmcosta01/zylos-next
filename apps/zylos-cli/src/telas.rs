//! F65.21: compara uma foto de tela com a referência por zonas de grade.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Args;

#[derive(Debug, Args)]
pub struct ArgsCompararTelas {
    /// Foto da tela a comparar (PNG).
    pub foto: PathBuf,
    /// Tela de referência (PNG).
    pub referencia: PathBuf,
    /// Grade da comparação, como `8x8` (linhas x colunas).
    #[arg(long, default_value = "8x8")]
    pub grade: String,
    /// Tolerância máxima de diferença por zona.
    #[arg(long, default_value_t = 12.0)]
    pub tolerancia: f64,
}

/// Lê os dois PNGs, compara por zonas e imprime o relatório.
/// Retorna `1` quando alguma zona reprova, `0` quando aprova.
pub fn rodar(args: ArgsCompararTelas) -> Result<i32> {
    let (linhas, colunas) = grade(&args.grade)?;
    let foto = std::fs::read(&args.foto)
        .with_context(|| format!("não li a foto {}", args.foto.display()))?;
    let referencia = std::fs::read(&args.referencia)
        .with_context(|| format!("não li a referência {}", args.referencia.display()))?;
    let comparacao = zylos_visual_qa::zonas::comparar_png(
        &foto,
        &referencia,
        (linhas, colunas),
        args.tolerancia,
    )
    .map_err(anyhow::Error::msg)?;
    println!("{}", zylos_visual_qa::zonas::relatorio(&comparacao));
    Ok(if comparacao.aprovado { 0 } else { 1 })
}

fn grade(texto: &str) -> Result<(u32, u32)> {
    let (linhas, colunas) = texto.split_once('x').ok_or_else(|| {
        anyhow::anyhow!("grade inválida: {texto} (use linhas x colunas, ex.: 8x8)")
    })?;
    let linhas: u32 = linhas
        .trim()
        .parse()
        .map_err(|_| anyhow::anyhow!("grade inválida: {texto}"))?;
    let colunas: u32 = colunas
        .trim()
        .parse()
        .map_err(|_| anyhow::anyhow!("grade inválida: {texto}"))?;
    if linhas == 0 || colunas == 0 {
        return Err(anyhow::anyhow!("grade inválida: {texto}"));
    }
    Ok((linhas, colunas))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grade_valida() {
        assert_eq!(grade("8x8").unwrap(), (8, 8));
        assert_eq!(grade(" 4 x 2 ").unwrap(), (4, 2));
    }

    #[test]
    fn grade_invalida() {
        assert!(grade("8").is_err());
        assert!(grade("8x").is_err());
        assert!(grade("ax8").is_err());
        assert!(grade("0x8").is_err());
        assert!(grade("8x0").is_err());
    }
}
