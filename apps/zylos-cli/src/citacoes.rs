//! `zylos citacoes`: confere as citações de lei de um texto contra o acervo local (F64.1).
//!
//! Sai com 1 quando alguma citação aponta artigo que não existe, para servir de portão antes de
//! mandar uma peça. Nada de rede nem de modelo; o acervo é só lido.

use std::io::Read;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Args;

#[derive(Args)]
pub struct ArgsCitacoes {
    /// O arquivo com o texto, ou `-` para ler da entrada padrão
    pub arquivo: String,
    /// Pasta do acervo de normas (a que tem `jsonl/`)
    #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
    pub acervo: PathBuf,
}

/// Roda a conferência e devolve o código de saída (0 sem 🔴, 1 com 🔴).
pub fn rodar(a: ArgsCitacoes, json: bool) -> Result<i32> {
    let texto = if a.arquivo == "-" {
        let mut t = String::new();
        std::io::stdin()
            .read_to_string(&mut t)
            .context("lendo o texto da entrada padrão")?;
        t
    } else {
        std::fs::read_to_string(&a.arquivo).with_context(|| format!("lendo {}", a.arquivo))?
    };
    let acervo = zylos_juridico::Acervo::carregar(&a.acervo).context("lendo o acervo de normas")?;
    let r = zylos_juridico::verificar(&texto, &acervo);
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else {
        print!("{}", zylos_juridico::relatorio_texto(&r));
    }
    // Quem chama sai com `process::exit`, que não esvazia a saída padrão.
    std::io::Write::flush(&mut std::io::stdout())?;
    Ok(i32::from(r.tem_inexistente()))
}
