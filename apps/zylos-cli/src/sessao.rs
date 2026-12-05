//! Sessões portáteis (F37.21): listar, renomear, exportar para arquivo, importar em outra
//! máquina e o link `zylos://sessao/<id>` que abre a sessão no app.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde_json::{json, Value};

#[derive(Subcommand)]
pub enum SessaoAcao {
    /// Lista as sessões (conversas guardadas no gateway)
    Listar,
    /// Dá um nome à sessão
    Renomear { id: String, nome: String },
    /// Exporta a sessão num arquivo JSON (chaves e senhas saem trocadas)
    Exportar {
        id: String,
        /// Arquivo de saída (padrão: imprime na tela)
        #[arg(short, long)]
        saida: Option<PathBuf>,
    },
    /// Importa um arquivo exportado: vira uma sessão nova, a primeira do chat daquele bot
    Importar {
        /// Arquivo JSON (`-` lê da entrada padrão)
        arquivo: PathBuf,
    },
    /// O link que abre a sessão no app do zylos
    Link { id: String },
}

/// O link `zylos://` de uma sessão.
pub fn link(id: &str) -> String {
    format!("zylos://sessao/{id}")
}

async fn json(r: reqwest::Response) -> Result<Value> {
    let s = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !s.is_success() {
        bail!(
            "o gateway respondeu {s} {}",
            v["error"].as_str().unwrap_or("")
        );
    }
    Ok(v)
}

pub async fn rodar(cli: &reqwest::Client, base: &str, acao: SessaoAcao) -> Result<()> {
    let falar = "não deu para falar com o gateway";
    let base = base.trim_end_matches('/');
    match acao {
        SessaoAcao::Listar => {
            let v = json(
                cli.get(format!("{base}/api/v1/threads"))
                    .send()
                    .await
                    .context(falar)?,
            )
            .await?;
            let l = v["threads"].as_array().cloned().unwrap_or_default();
            if l.is_empty() {
                println!("Nenhuma sessão guardada.");
            }
            for t in l {
                println!(
                    "{}  {}  [{}]  {} mensagens",
                    t["id"].as_str().unwrap_or(""),
                    t["name"].as_str().unwrap_or(""),
                    t["bot_id"].as_str().unwrap_or(""),
                    t["message_count"]
                );
            }
        }
        SessaoAcao::Renomear { id, nome } => {
            json(
                cli.patch(format!("{base}/api/v1/threads/{id}"))
                    .json(&json!({ "name": nome }))
                    .send()
                    .await
                    .context(falar)?,
            )
            .await?;
            println!("Sessão renomeada.");
        }
        SessaoAcao::Exportar { id, saida } => {
            let v = json(
                cli.get(format!("{base}/api/v1/threads/{id}/exportar"))
                    .send()
                    .await
                    .context(falar)?,
            )
            .await?;
            let texto = serde_json::to_string_pretty(&v)?;
            match saida {
                Some(p) => {
                    std::fs::write(&p, texto)
                        .with_context(|| format!("não deu para gravar {}", p.display()))?;
                    eprintln!("Sessão gravada em {}.", p.display());
                }
                None => println!("{texto}"),
            }
        }
        SessaoAcao::Importar { arquivo } => {
            let texto = if arquivo.as_os_str() == "-" {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)
                    .context("não deu para ler a entrada padrão")?;
                s
            } else {
                std::fs::read_to_string(&arquivo)
                    .with_context(|| format!("não deu para ler {}", arquivo.display()))?
            };
            let pacote: Value = serde_json::from_str(&texto).context("o arquivo não é JSON")?;
            let v = json(
                cli.post(format!("{base}/api/v1/threads/importar"))
                    .json(&pacote)
                    .send()
                    .await
                    .context(falar)?,
            )
            .await?;
            let id = v["id"].as_str().unwrap_or("?");
            println!(
                "Sessão importada: {} ({} mensagens).\nAbrir no app: {}",
                v["name"].as_str().unwrap_or(""),
                v["message_count"],
                link(id)
            );
        }
        SessaoAcao::Link { id } => println!("{}", link(&id)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn link_da_sessao() {
        assert_eq!(super::link("abc-1"), "zylos://sessao/abc-1");
    }
}
