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
    /// Tarefas que se repetem no seu uso, com os minutos medidos, num arquivo para completar
    Uso {
        /// Período em meses (1, 3, 6 ou 12)
        #[arg(long, default_value = "1", value_parser = crate::resumo::meses)]
        meses: u32,
    },
}

#[derive(serde::Deserialize)]
struct ArquivoToml {
    #[serde(default)]
    tarefa: Vec<Tarefa>,
}

const MODELO: &str = "[[tarefa]]\nnome = \"Relatório semanal de vendas\"\nrepete = 2\nregra = 2\ndigital = 2\nerro_barato = 1\nminutos_por_mes = 240\n";

pub async fn rodar(base: &str, acao: AutomatizarAcao, json: bool) -> Result<()> {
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
        AutomatizarAcao::Uso { meses } => {
            let url = format!(
                "{}/api/v1/automatizar/uso?meses={meses}",
                base.trim_end_matches('/')
            );
            let r = crate::http::cliente(std::time::Duration::from_secs(60))?
                .get(url)
                .send()
                .await
                .context("não deu para falar com o gateway")?;
            let ok = r.status().is_success();
            let t = r.text().await.context("resposta do gateway ilegível")?;
            let v: serde_json::Value = serde_json::from_str(&t).unwrap_or(serde_json::Value::Null);
            if !ok {
                anyhow::bail!("{}", v["detail"].as_str().unwrap_or(&t).trim());
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                print!("{}", texto_uso(&v));
            }
        }
    }
    Ok(())
}

/// TOML para completar a partir do uso real: os minutos são o tempo em que o zylos
/// trabalhou, não o tempo que a tarefa tomaria à mão.
pub fn texto_uso(v: &serde_json::Value) -> String {
    let mut s = String::from(
        "# Tarefas que se repetem no seu uso. Salve num arquivo e responda `regra` e `erro_barato`.\n\
        # Os minutos são o tempo em que o zylos trabalhou: corrija se à mão demora mais.\n\
        # Depois rode: zylos automatizar mapa ARQUIVO\n",
    );
    let sugestoes = v["sugestoes"].as_array().map_or(&[][..], Vec::as_slice);
    if sugestoes.is_empty() {
        s.push_str("# Nada se repetiu no período.\n");
        return s;
    }
    for sug in sugestoes {
        let nome = sug["nome"].as_str().unwrap_or("");
        let repete = sug["repete"].as_u64().unwrap_or(0);
        let digital = sug["digital"].as_u64().unwrap_or(0);
        let minutos = sug["minutos_por_mes"].as_f64().unwrap_or(0.0);
        let vezes = sug["vezes"].as_u64().unwrap_or(0);
        s.push_str(&format!(
            "\n[[tarefa]] # {vezes} vezes no período\n\
            nome = {nome}\n\
            repete = {repete}\n\
            regra =  # {regra}\n\
            digital = {digital}\n\
            erro_barato =  # {erro_barato}\n\
            minutos_por_mes = {minutos}\n",
            nome = toml::Value::String(nome.to_string()),
            regra = automatizar::PERGUNTAS[1],
            erro_barato = automatizar::PERGUNTAS[3],
        ));
    }
    s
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
    fn uso_completo_vira_mapa_e_sem_completar_da_erro() {
        let v = serde_json::json!({
            "meses": 1,
            "execucoes": 40,
            "sugestoes": [
                {"nome": "Relatório \"semanal\" \\ de vendas", "vezes": 6, "minutos_por_mes": 42.5, "repete": 2, "digital": 2},
                {"nome": "Resumo de e-mails", "vezes": 3, "minutos_por_mes": 10.0, "repete": 1, "digital": 1}
            ]
        });
        let texto = texto_uso(&v);
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("uso.toml");
        std::fs::write(&p, &texto).unwrap();
        assert!(ler(&p).is_err());
        let completo = texto
            .replace("regra = ", "regra = 2")
            .replace("erro_barato = ", "erro_barato = 1");
        std::fs::write(&p, &completo).unwrap();
        let tarefas = ler(&p).unwrap();
        assert_eq!(tarefas.len(), 2);
        assert_eq!(tarefas[0].nome, "Relatório \"semanal\" \\ de vendas");
        assert_eq!(tarefas[0].repete, 2);
        assert_eq!(tarefas[0].digital, 2);
        assert_eq!(tarefas[0].minutos_por_mes, 42.5);
        let m = automatizar::mapa(&tarefas).unwrap();
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn uso_sem_sugestoes() {
        let texto = texto_uso(&serde_json::json!({"meses": 1, "execucoes": 0, "sugestoes": []}));
        assert!(texto.contains("# Nada se repetiu no período."));
    }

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
