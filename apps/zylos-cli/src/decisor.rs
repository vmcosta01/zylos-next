//! Decisor em sombra (F77): portão e exportação.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use zylos_decisor::portao::Regras;
use zylos_decisor::registro::juntar;
use zylos_evolucao::decisor::{julgar, relatorio, Julgamento, RegrasAntiSorte};

/// Subcomandos do decisor em sombra.
#[derive(Args)]
pub struct ArgsDecisor {
    /// O que fazer com o decisor em sombra.
    #[command(subcommand)]
    pub acao: AcaoDecisor,
}

/// Ações do decisor em sombra.
#[derive(Subcommand)]
pub enum AcaoDecisor {
    /// Julga os casos gravados contra as regras do portão.
    Portao {
        /// Pasta com os registros `decisor-*.jsonl` (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
        /// Mínimo de casos com sombra para avaliar um ponto (padrão: o das regras).
        #[arg(long)]
        minimo: Option<usize>,
    },
    /// Exporta os exemplos de treino em `treino.jsonl`, `validacao.jsonl` e `manifesto.json`.
    Exportar {
        /// Pasta com os registros `decisor-*.jsonl` (padrão: `~/.zylos/decisor`).
        #[arg(long)]
        pasta: Option<PathBuf>,
        /// Pasta de saída dos arquivos exportados.
        #[arg(long)]
        saida: PathBuf,
        /// Fração dos exemplos reservada para validação.
        #[arg(long, default_value_t = 0.1)]
        fracao_validacao: f64,
        /// Semente da divisão treino/validação.
        #[arg(long, default_value = "zylos")]
        semente: String,
    },
}

/// Pasta padrão dos registros do decisor: `~/.zylos/decisor`.
fn pasta_padrao() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()).join("decisor")
}
/// Resolve a pasta de registros, usando o padrão quando não informada.
fn pasta_de(pasta: Option<PathBuf>) -> PathBuf {
    pasta.unwrap_or_else(pasta_padrao)
}

/// Roda o decisor em sombra: portão ou exportação.
pub fn rodar(a: ArgsDecisor, json: bool) -> Result<()> {
    match a.acao {
        AcaoDecisor::Portao { pasta, minimo } => portao(pasta, minimo, json),
        AcaoDecisor::Exportar {
            pasta,
            saida,
            fracao_validacao,
            semente,
        } => exportar(pasta, saida, fracao_validacao, semente),
    }
}

/// Julga os casos da pasta e imprime o relatório do portão.
fn portao(pasta: Option<PathBuf>, minimo: Option<usize>, json: bool) -> Result<()> {
    let pasta = pasta_de(pasta);
    let mut regras = Regras::default();
    if let Some(minimo) = minimo {
        regras.minimo_casos = minimo;
    }
    let exemplos = juntar(&pasta)
        .with_context(|| format!("não consegui ler os registros de {}", pasta.display()))?;
    let julgamentos = julgar(&exemplos, &regras, &RegrasAntiSorte::default());
    if json {
        let texto = serde_json::to_string_pretty(&julgamentos)
            .context("falha ao serializar os julgamentos em JSON")?;
        println!("{texto}");
    } else {
        println!("{}", relatorio(&julgamentos, &regras));
    }
    Ok(())
}

/// Exporta os exemplos de treino para a pasta de saída.
fn exportar(
    pasta: Option<PathBuf>,
    saida: PathBuf,
    fracao_validacao: f64,
    semente: String,
) -> Result<()> {
    let pasta = pasta_de(pasta);
    let exemplos = juntar(&pasta)
        .with_context(|| format!("não consegui ler os registros de {}", pasta.display()))?;
    let resultado =
        zylos_agente::trajetorias::exportar_decisor(&exemplos, &saida, fracao_validacao, &semente)
            .with_context(|| format!("falha ao exportar o decisor para {}", saida.display()))?;
    println!(
        "treino: {} exemplos em {}",
        resultado.treino,
        saida.join("treino.jsonl").display()
    );
    println!(
        "validação: {} exemplos em {}",
        resultado.validacao,
        saida.join("validacao.jsonl").display()
    );
    println!("manifesto: {}", saida.join("manifesto.json").display());
    println!(
        "descartadas: {} exemplos em {}",
        resultado.descartadas,
        saida.join("descartadas.json").display()
    );
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pasta_padrao_eh_dentro_da_casa_zylos() {
        let pasta = pasta_padrao();
        assert!(
            pasta.ends_with("decisor"),
            "a pasta padrão deve terminar em decisor: {}",
            pasta.display()
        );
    }
}
