//! `zylos eval`, `zylos custo` e `zylos rastros` (fase F5).

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};

#[derive(Subcommand)]
pub enum EvalAcao {
    /// Lista os datasets
    Datasets,
    /// Roda um dataset contra um bot e, se pedir, compara com outros
    Rodar {
        /// Id do dataset
        dataset: String,
        /// Bot do lado A
        #[arg(long)]
        bot: String,
        /// Bots dos outros lados (pode repetir)
        #[arg(long)]
        comparar: Vec<String>,
        /// Bot cujo modelo dá a nota dos critérios "juiz"
        #[arg(long)]
        juiz: Option<String>,
        /// Não espera terminar: só mostra o id
        #[arg(long)]
        sem_esperar: bool,
    },
    /// Mostra um experimento
    Ver { id: String },
}

#[derive(Subcommand)]
pub enum RastrosAcao {
    /// Execuções recentes
    Listar {
        #[arg(long)]
        bot: Option<String>,
        #[arg(long, default_value = "20")]
        limite: usize,
    },
    /// Os spans de uma execução
    Ver { id: String },
    /// O rastro no formato OTLP/HTTP JSON (para mandar a um coletor)
    Exportar { id: String },
}

fn url(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho)
}

fn cliente() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?)
}

async fn ler(r: reqwest::Response) -> Result<Value> {
    let ok = r.status().is_success();
    let txt = r.text().await.context("resposta do gateway ilegível")?;
    let v: Value = serde_json::from_str(&txt).unwrap_or(Value::Null);
    if !ok {
        let d = v["detail"].as_str().map(str::to_string).unwrap_or(txt);
        bail!("{}", d.trim());
    }
    Ok(v)
}

async fn get(base: &str, caminho: &str) -> Result<Value> {
    let r = cliente()?
        .get(url(base, caminho))
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    ler(r).await
}

async fn post(base: &str, caminho: &str, corpo: &Value) -> Result<Value> {
    let r = cliente()?
        .post(url(base, caminho))
        .json(corpo)
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    ler(r).await
}

fn usd(v: &Value) -> String {
    format!("US$ {:.4}", v.as_f64().unwrap_or(0.0))
}

/// Tabela do resumo de um experimento, um lado por linha.
pub fn texto_do_experimento(x: &Value) -> String {
    let mut s = format!(
        "{} · {} · {}/{} casos\n",
        x["dataset_nome"].as_str().unwrap_or_default(),
        x["estado"].as_str().unwrap_or_default(),
        x["rodadas"].as_array().map(|a| a.len()).unwrap_or(0),
        x["total"].as_u64().unwrap_or(0),
    );
    s.push_str(&format!(
        "{:<16} {:>6} {:>13} {:>9} {:>7}\n",
        "lado", "nota", "custo", "tempo", "falhas"
    ));
    for l in x["resumo"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "{:<16} {:>5.0}% {:>13} {:>8.1}s {:>7}\n",
            l["rotulo"].as_str().unwrap_or_default(),
            l["nota_media"].as_f64().unwrap_or(0.0) * 100.0,
            usd(&l["custo_usd"]),
            l["segundos_medio"].as_f64().unwrap_or(0.0),
            l["falhas"].as_u64().unwrap_or(0),
        ));
    }
    s
}

pub fn texto_dos_custos(v: &Value) -> String {
    let mut s = format!(
        "Últimos {} dias: {} em {} execuções ({} tokens de entrada, {} de saída)\n",
        v["dias"].as_i64().unwrap_or(0),
        usd(&v["total_usd"]),
        v["execucoes"].as_u64().unwrap_or(0),
        v["tokens_entrada"].as_u64().unwrap_or(0),
        v["tokens_saida"].as_u64().unwrap_or(0),
    );
    for (titulo, lista, chave) in [
        ("Por bot", "por_bot", "bot"),
        ("Por modelo", "por_modelo", "modelo"),
        ("Por dia", "por_dia", "dia"),
    ] {
        let itens = v[lista].as_array().cloned().unwrap_or_default();
        if itens.is_empty() {
            continue;
        }
        s.push_str(&format!("\n{titulo}\n"));
        for i in itens {
            s.push_str(&format!(
                "  {:<24} {:>13}  {} chamadas\n",
                i[chave].as_str().unwrap_or_default(),
                usd(&i["custo_usd"]),
                i["chamadas"].as_u64().unwrap_or(0),
            ));
        }
    }
    if let Some(f) = v["por_ferramenta"].as_array().filter(|a| !a.is_empty()) {
        s.push_str("\nPor ferramenta\n");
        for i in f {
            s.push_str(&format!(
                "  {:<24} {:>5} chamadas  {:>3} erros  {:.1}s\n",
                i["ferramenta"].as_str().unwrap_or_default(),
                i["chamadas"].as_u64().unwrap_or(0),
                i["erros"].as_u64().unwrap_or(0),
                i["segundos"].as_f64().unwrap_or(0.0),
            ));
        }
    }
    s
}

pub fn texto_do_rastro(v: &Value) -> String {
    let mut s = String::new();
    for sp in v["spans"].as_array().into_iter().flatten() {
        let ini = sp["inicio"].as_str().unwrap_or_default();
        let fim = sp["fim"].as_str().unwrap_or_default();
        let dur = match (
            chrono::DateTime::parse_from_rfc3339(ini),
            chrono::DateTime::parse_from_rfc3339(fim),
        ) {
            (Ok(a), Ok(b)) => (b - a).num_milliseconds() as f64 / 1000.0,
            _ => 0.0,
        };
        let recuo = if sp["pai_id"].is_null() { "" } else { "  " };
        let custo = sp["atributos"]["zylos.custo_usd"]
            .as_f64()
            .map(|c| format!("  US$ {c:.4}"))
            .unwrap_or_default();
        let erro = if sp["erro"].as_bool().unwrap_or(false) {
            "  ERRO"
        } else {
            ""
        };
        s.push_str(&format!(
            "{recuo}{:<40} {:>7.2}s{custo}{erro}\n",
            sp["nome"].as_str().unwrap_or_default(),
            dur
        ));
    }
    s
}

pub async fn eval(base: &str, json_saida: bool, acao: EvalAcao) -> Result<()> {
    match acao {
        EvalAcao::Datasets => {
            let v = get(base, "datasets").await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for d in v["datasets"].as_array().into_iter().flatten() {
                    println!(
                        "{}  {}  ({} casos)",
                        d["id"].as_str().unwrap_or_default(),
                        d["nome"].as_str().unwrap_or_default(),
                        d["casos"]
                    );
                }
            }
        }
        EvalAcao::Rodar {
            dataset,
            bot,
            comparar,
            juiz,
            sem_esperar,
        } => {
            let mut lados = vec![json!({"bot": bot})];
            lados.extend(comparar.iter().map(|b| json!({"bot": b})));
            let mut corpo = json!({"dataset": dataset, "lados": lados});
            if let Some(j) = juiz {
                corpo["juiz"] = json!(j);
            }
            let v = post(base, "experimentos", &corpo).await?;
            let id = v["experimento_id"].as_str().unwrap_or_default().to_string();
            if sem_esperar {
                println!("{id}");
                return Ok(());
            }
            eprintln!("experimento {id} rodando...");
            loop {
                let x = get(base, &format!("experimentos/{id}")).await?;
                if x["estado"] == "concluido" {
                    if json_saida {
                        println!("{}", serde_json::to_string_pretty(&x)?);
                    } else {
                        print!("{}", texto_do_experimento(&x));
                    }
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }
        }
        EvalAcao::Ver { id } => {
            let x = get(base, &format!("experimentos/{id}")).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&x)?);
            } else {
                print!("{}", texto_do_experimento(&x));
            }
        }
    }
    Ok(())
}

/// `--desde 7d` ou `--desde 30` → dias.
pub fn dias(desde: &str) -> Result<i64> {
    let t = desde.trim().trim_end_matches(['d', 'D']);
    t.parse::<i64>()
        .ok()
        .filter(|n| *n > 0)
        .with_context(|| format!("--desde precisa ser em dias, como 7d (veio {desde})"))
}

pub async fn custo(base: &str, json_saida: bool, desde: &str, bot: Option<String>) -> Result<()> {
    let mut caminho = format!("custos?dias={}", dias(desde)?);
    if let Some(b) = bot {
        caminho.push_str(&format!("&bot={b}"));
    }
    let v = get(base, &caminho).await?;
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        print!("{}", texto_dos_custos(&v));
    }
    Ok(())
}

pub async fn rastros(base: &str, json_saida: bool, acao: RastrosAcao) -> Result<()> {
    match acao {
        RastrosAcao::Listar { bot, limite } => {
            let mut c = format!("execucoes?limite={limite}");
            if let Some(b) = bot {
                c.push_str(&format!("&bot={b}"));
            }
            let v = get(base, &c).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for e in v["execucoes"].as_array().into_iter().flatten() {
                    println!(
                        "{}  {:<12} {:<22} {}  {}",
                        e["id"].as_str().unwrap_or_default(),
                        e["bot"].as_str().unwrap_or_default(),
                        e["estado"].as_str().unwrap_or_default(),
                        usd(&e["gasto"]["custo_usd"]),
                        e["tarefa"]
                            .as_str()
                            .unwrap_or_default()
                            .chars()
                            .take(60)
                            .collect::<String>(),
                    );
                }
            }
        }
        RastrosAcao::Ver { id } => {
            let v = get(base, &format!("execucoes/{id}/rastro")).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                print!("{}", texto_do_rastro(&v));
            }
        }
        RastrosAcao::Exportar { id } => {
            let v = get(base, &format!("execucoes/{id}/rastro/otlp")).await?;
            println!("{}", serde_json::to_string_pretty(&v)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_dias() {
        assert_eq!(dias("7d").unwrap(), 7);
        assert_eq!(dias("30").unwrap(), 30);
        assert!(dias("semana").is_err());
        assert!(dias("0d").is_err());
    }

    #[test]
    fn tabelas() {
        let x = json!({
            "dataset_nome": "contas", "estado": "concluido", "total": 2,
            "rodadas": [{}, {}],
            "resumo": [{"rotulo": "A", "nota_media": 0.5, "custo_usd": 0.01, "segundos_medio": 1.5, "falhas": 1}]
        });
        let t = texto_do_experimento(&x);
        assert!(t.contains("2/2"));
        assert!(t.contains("50%"));
        let c = texto_dos_custos(&json!({"dias": 7, "total_usd": 1.0, "execucoes": 2,
            "por_bot": [{"bot": "calc", "custo_usd": 1.0, "chamadas": 3}]}));
        assert!(c.contains("calc"));
        let r = texto_do_rastro(&json!({"spans": [
            {"nome": "invoke_agent calc", "pai_id": null, "inicio": "2026-01-01T00:00:00Z", "fim": "2026-01-01T00:00:02Z", "atributos": {}},
            {"nome": "chat m", "pai_id": "x", "inicio": "2026-01-01T00:00:00Z", "fim": "2026-01-01T00:00:01Z", "atributos": {"zylos.custo_usd": 0.5}, "erro": true}
        ]}));
        assert!(r.contains("2.00s"));
        assert!(r.contains("  chat m"));
        assert!(r.contains("ERRO"));
    }
}
