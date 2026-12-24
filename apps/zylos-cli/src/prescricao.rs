//! `zylos prescricao` (F78.3): a conta de prescrição e decadência a partir de um arquivo de
//! fatos, sem rede e sem modelo.

use anyhow::Context as _;
use std::path::PathBuf;
use zylos_juridico::prescricao::{calcular, relatorio, Fatos};
use zylos_juridico::prescricao_regras::{regras, Prazo};

/// Argumentos de `zylos prescricao`.
#[derive(clap::Args)]
pub struct ArgsPrescricao {
    /// JSON com os fatos: {"regra": "alugueis", "inicio": "2021-03-10", ...}
    #[arg(required_unless_present = "regras", conflicts_with = "regras")]
    pub fatos: Option<PathBuf>,
    /// Lista as regras conhecidas, com o prazo e o artigo
    #[arg(long)]
    pub regras: bool,
}

pub fn rodar(a: ArgsPrescricao, json: bool) -> anyhow::Result<()> {
    let Some(caminho) = a.fatos else {
        if json {
            println!("{}", serde_json::to_string(regras())?);
            return Ok(());
        }
        for r in regras() {
            let prazo = match r.prazo {
                Prazo::Anos(n) => format!("{n} ano(s)"),
                Prazo::Meses(n) => format!("{n} meses"),
                Prazo::Dias(n) => format!("{n} dias"),
            };
            println!(
                "{}: {} — {prazo}, {}; conta {}",
                r.id, r.nome, r.artigo, r.conta_de
            );
        }
        return Ok(());
    };
    let texto = std::fs::read_to_string(&caminho)
        .with_context(|| format!("abrindo {}", caminho.display()))?;
    let fatos: Fatos = serde_json::from_str(&texto)
        .with_context(|| format!("lendo os fatos de {}", caminho.display()))?;
    let resposta = calcular(&fatos)?;
    if json {
        println!("{}", serde_json::to_string(&resposta)?);
    } else {
        println!("{}", relatorio(&resposta));
    }
    Ok(())
}
