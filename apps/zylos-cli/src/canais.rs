//! Canais fora do cockpit (F15 15.8): vincular a conta do Telegram a você e gerar o link
//! assinado de uma aprovação.

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::Value;

#[derive(Subcommand)]
pub enum CanaisAcao {
    /// Gera um código para mandar no canal: /vincular CÓDIGO (vale 10 minutos)
    Vincular,
    /// Lista as contas de canal vinculadas a você
    Vinculos,
    /// Desfaz um vínculo (ex.: desvincular telegram 123456)
    Desvincular { canal: String, usuario: String },
    /// Link assinado, de uso único, para decidir uma aprovação (ex.: por e-mail)
    Link {
        /// Id da aprovação
        aprovacao: String,
    },
}

async fn json(r: reqwest::Response) -> Result<Value> {
    let s = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !s.is_success() {
        let msg = v["error"].as_str().unwrap_or("");
        bail!("o gateway respondeu {s} {msg}");
    }
    Ok(v)
}

pub async fn rodar(cli: &reqwest::Client, base: &str, acao: CanaisAcao) -> Result<()> {
    let falar = "não deu para falar com o gateway";
    match acao {
        CanaisAcao::Vincular => {
            let r = cli
                .post(format!("{base}/api/v1/canais/vinculos/codigo"))
                .send()
                .await
                .context(falar)?;
            let v = json(r).await?;
            println!(
                "Mande no canal (vale 10 minutos, uma vez só):\n\n    /vincular {}\n\nA conta vai agir como {}.",
                v["codigo"].as_str().unwrap_or("?"),
                v["dono"].as_str().unwrap_or("?")
            );
        }
        CanaisAcao::Vinculos => {
            let r = cli
                .get(format!("{base}/api/v1/canais/vinculos"))
                .send()
                .await
                .context(falar)?;
            let v = json(r).await?;
            let l = v["vinculos"].as_array().cloned().unwrap_or_default();
            if l.is_empty() {
                println!("Nenhuma conta de canal vinculada.");
            }
            for x in l {
                println!(
                    "{}:{} -> {}",
                    x["canal"].as_str().unwrap_or(""),
                    x["usuario"].as_str().unwrap_or(""),
                    x["dono"].as_str().unwrap_or("")
                );
            }
        }
        CanaisAcao::Desvincular { canal, usuario } => {
            let r = cli
                .delete(format!("{base}/api/v1/canais/vinculos/{canal}/{usuario}"))
                .send()
                .await
                .context(falar)?;
            if !r.status().is_success() {
                bail!("o gateway respondeu {}", r.status());
            }
            println!("Vínculo desfeito.");
        }
        CanaisAcao::Link { aprovacao } => {
            let r = cli
                .post(format!("{base}/api/v1/aprovacoes/{aprovacao}/link"))
                .send()
                .await
                .context(falar)?;
            let v = json(r).await?;
            let caminho = v["caminho"].as_str().unwrap_or("");
            let url = v["url"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| format!("{}{caminho}", base.trim_end_matches('/')));
            println!("{url}");
            if v["url"].is_null() {
                eprintln!("(sem ZYLOS_URL_PUBLICA no gateway: o link usa o endereço desta CLI)");
            }
        }
    }
    Ok(())
}
