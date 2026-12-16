//! `zylos lote dividir ARQUIVO` (F47.3): prevê os arquivos de cada tarefa pelo mapa de código
//! e mostra em que ondas rodar o lote sem conflito de merge.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;
use zylos_grafo_codigo::lote::{self, TarefaLote};
use zylos_grafo_codigo::{GrafoCodigo, OpcoesGrafo};

#[derive(Subcommand, Debug)]
pub enum LoteAcao {
    /// Divide as tarefas do arquivo (.toml com `[[tarefa]]` ou .json) em ondas sem conflito
    Dividir {
        arquivo: PathBuf,
        /// Raiz do repositório para o mapa de código
        #[arg(long, default_value = ".")]
        raiz: PathBuf,
        /// Separar só quem prevê o mesmo arquivo (padrão: o mesmo pacote, mais seguro)
        #[arg(long)]
        por_arquivo: bool,
    },
}

#[derive(serde::Deserialize)]
struct ArquivoToml {
    #[serde(default)]
    tarefa: Vec<TarefaLote>,
}

pub fn rodar(acao: LoteAcao, json: bool) -> Result<()> {
    let LoteAcao::Dividir {
        arquivo,
        raiz,
        por_arquivo,
    } = acao;
    let tarefas = ler(&arquivo)?;
    let grafo = GrafoCodigo::construir(&raiz, &OpcoesGrafo::default())
        .with_context(|| format!("não deu para montar o mapa de código de {}", raiz.display()))?;
    let previsoes: Vec<_> = tarefas.iter().map(|t| lote::prever(&grafo, t)).collect();
    let g = if por_arquivo {
        lote::Granularidade::Arquivo
    } else {
        lote::Granularidade::Pacote
    };
    let d = lote::dividir(&previsoes, g);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &serde_json::json!({"divisao": d, "previsoes": previsoes})
            )?
        );
    } else {
        print!("{}", lote::relatorio(&d, &previsoes));
    }
    Ok(())
}

fn ler(arquivo: &Path) -> Result<Vec<TarefaLote>> {
    let texto = std::fs::read_to_string(arquivo)
        .with_context(|| format!("não deu para ler {}", arquivo.display()))?;
    if arquivo
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        serde_json::from_str(&texto)
            .with_context(|| format!("JSON inválido em {} (lista de tarefas)", arquivo.display()))
    } else {
        Ok(toml::from_str::<ArquivoToml>(&texto)
            .with_context(|| format!("TOML inválido em {}", arquivo.display()))?
            .tarefa)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_toml_e_json() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("t.toml");
        std::fs::write(&p, "[[tarefa]]\nid = \"a\"\ntexto = \"mexe em src/x.rs\"\n").unwrap();
        let t = ler(&p).unwrap();
        assert_eq!((t.len(), t[0].id.as_str()), (1, "a"));
        let pj = d.path().join("t.json");
        std::fs::write(&pj, r#"[{"id":"b","texto":"x","arquivos":["y.rs"]}]"#).unwrap();
        assert_eq!(ler(&pj).unwrap()[0].arquivos, vec!["y.rs"]);
    }
}
