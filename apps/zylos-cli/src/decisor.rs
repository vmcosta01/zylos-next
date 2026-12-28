//! Decisor em sombra (F77): portão e exportação.

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use zylos_decisor::portao::Regras;
use zylos_decisor::registro::juntar;
use zylos_evolucao::anti_sorte::RegrasAntiSorte;
use zylos_evolucao::decisor::{julgar, relatorio};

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
    /// Cria, rotula e junta exemplos inventados para treinar o decisor (F77.5).
    Exemplos(crate::decisor_exemplos::ArgsExemplos),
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
        AcaoDecisor::Exemplos(a) => crate::decisor_exemplos::rodar(a, json),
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
    let x = zylos_agente::trajetorias::exportar_decisor(&exemplos, fracao_validacao, &semente);
    std::fs::create_dir_all(&saida)
        .with_context(|| format!("não consegui criar {}", saida.display()))?;
    let jsonl = |linhas: &[serde_json::Value]| -> String {
        linhas.iter().map(|l| format!("{l}\n")).collect()
    };
    let gravar = |nome: &str, conteudo: String| -> Result<()> {
        let caminho = saida.join(nome);
        std::fs::write(&caminho, conteudo)
            .with_context(|| format!("não consegui gravar {}", caminho.display()))
    };
    gravar("treino.jsonl", jsonl(&x.treino))?;
    gravar("validacao.jsonl", jsonl(&x.validacao))?;
    gravar(
        "manifesto.json",
        serde_json::to_string_pretty(&x.manifesto)?,
    )?;
    gravar(
        "descartadas.json",
        serde_json::to_string_pretty(&x.descartadas)?,
    )?;
    println!(
        "{} exemplos de treino, {} de validação e {} descartados, em {}",
        x.treino.len(),
        x.validacao.len(),
        x.descartadas.len(),
        saida.display()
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
