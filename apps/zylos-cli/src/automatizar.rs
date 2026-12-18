//! `zylos automatizar` (F47.2): as 4 perguntas da rubrica e o mapa do que automatizar a partir
//! de um arquivo TOML (`[[tarefa]]`) ou JSON (lista) com as respostas da pessoa.

use std::path::Path;

use anyhow::{Context, Result};
use clap::Subcommand;
use zylos_skills::automatizar::{self, Tarefa, PERGUNTAS};

#[derive(Subcommand, Debug)]
pub enum AutomatizarAcao {
    /// As 4 perguntas (0, 1 ou 2 cada) e um modelo de arquivo para responder
    Perguntas,
    /// Ordena as tarefas do arquivo por ganho (nota/8 × minutos) e sugere a próxima skill
    Mapa {
        /// Arquivo .toml (`[[tarefa]]`) ou .json (lista de tarefas)
        arquivo: std::path::PathBuf,
    },
}

#[derive(serde::Deserialize)]
struct ArquivoToml {
    #[serde(default)]
    tarefa: Vec<Tarefa>,
}

const MODELO: &str = "[[tarefa]]\nnome = \"Relatório semanal de vendas\"\nrepete = 2\nregra = 2\ndigital = 2\nerro_barato = 1\nminutos_por_mes = 240\n";

pub fn rodar(acao: AutomatizarAcao, json: bool) -> Result<()> {
    match acao {
        AutomatizarAcao::Perguntas => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({"perguntas": PERGUNTAS, "modelo": MODELO})
                );
            } else {
                for (i, p) in PERGUNTAS.iter().enumerate() {
                    println!("{}. {p}", i + 1);
                }
                println!("\nModelo de arquivo (zylos automatizar mapa tarefas.toml):\n\n{MODELO}");
            }
        }
        AutomatizarAcao::Mapa { arquivo } => {
            let linhas = automatizar::mapa(&ler(&arquivo)?).map_err(anyhow::Error::msg)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&linhas)?);
            } else {
                print!("{}", automatizar::texto(&linhas));
            }
        }
    }
    Ok(())
}

fn ler(arquivo: &Path) -> Result<Vec<Tarefa>> {
    let texto = std::fs::read_to_string(arquivo)
        .with_context(|| format!("não deu para ler {}", arquivo.display()))?;
    if arquivo
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        Ok(serde_json::from_str(&texto).with_context(|| {
            format!(
                "JSON inválido em {} (esperava uma lista de tarefas)",
                arquivo.display()
            )
        })?)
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
    fn modelo_vira_mapa() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.toml");
        std::fs::write(&p, MODELO).unwrap();
        let tarefas = ler(&p).unwrap();
        assert_eq!(tarefas.len(), 1);
        let m = automatizar::mapa(&tarefas).unwrap();
        assert_eq!(m[0].ganho, 210.0);
        let pj = dir.path().join("t.json");
        std::fs::write(&pj, serde_json::to_string(&tarefas).unwrap()).unwrap();
        assert_eq!(ler(&pj).unwrap(), tarefas);
    }
}
