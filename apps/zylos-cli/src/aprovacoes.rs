//! Aprovações assinadas com a chave deste computador (F39.48).

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde::Deserialize;
use zylos_approval::assinatura_local::{ChaveLocal, DecisaoAssinada};

#[derive(Subcommand)]
pub enum AprovacoesAcao {
    /// Abre ou cria a chave local e imprime a linha para o gateway
    Chave,
    /// Busca uma aprovação pendente e envia decisão "aprovar" assinada
    Assinar {
        /// Id da aprovação
        id: String,
    },
}

async fn json(r: reqwest::Response) -> Result<serde_json::Value> {
    let s = r.status();
    let v: serde_json::Value = r.json().await.unwrap_or(serde_json::Value::Null);
    if !s.is_success() {
        let msg = v["error"].as_str().unwrap_or("");
        bail!("o gateway respondeu {s} {msg}");
    }
    Ok(v)
}

/// Caminho da chave de aprovação, resolvido por variável de ambiente ou pasta padrão.
pub fn caminho_chave(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(p) = env("ZYLOS_APROVACAO_CHAVE_ARQUIVO") {
        if !p.is_empty() {
            return Some(PathBuf::from(p));
        }
    }
    let casa = env("USERPROFILE")
        .filter(|p| !p.is_empty())
        .or_else(|| env("HOME").filter(|p| !p.is_empty()))?;
    Some(PathBuf::from(casa).join(".zylos").join("aprovacao.chave"))
}

#[derive(Deserialize)]
struct AprovacaoResposta {
    arguments_json: String,
    status: String,
    action_category: String,
    summary: String,
}

pub async fn rodar(cli: &reqwest::Client, base: &str, acao: AprovacoesAcao) -> Result<()> {
    let falar = "não deu para falar com o gateway";
    match acao {
        AprovacoesAcao::Chave => {
            let caminho = caminho_chave(|k| std::env::var(k).ok())
                .context("não foi possível determinar o diretório home (HOME ou USERPROFILE)")?;
            if let Some(pai) = caminho.parent() {
                std::fs::create_dir_all(pai)
                    .with_context(|| format!("falha ao criar pasta {}", pai.display()))?;
            }
            let chave = ChaveLocal::abrir_ou_criar(&caminho).map_err(|e| anyhow::anyhow!(e))?;
            let pub_hex = chave.publica_hex();
            println!("Chave pública: {pub_hex}");
            println!();
            println!("Cole no ambiente do gateway:");
            println!("ZYLOS_APROVACAO_CHAVES={pub_hex}");
        }
        AprovacoesAcao::Assinar { id } => {
            let url = format!("{base}/api/v1/aprovacoes/{id}");
            let r = cli.get(&url).send().await.context(falar)?;
            let v = json(r).await?;
            let aprovacao: AprovacaoResposta =
                serde_json::from_value(v).context("resposta inesperada do gateway")?;

            if aprovacao.status != "pending" {
                bail!(
                    "aprovação {} não está pendente (status atual: {})",
                    id,
                    aprovacao.status
                );
            }

            println!("Resumo: {}", aprovacao.summary);
            println!("Categoria: {}", aprovacao.action_category);

            let caminho = caminho_chave(|k| std::env::var(k).ok())
                .context("não foi possível determinar o diretório home (HOME ou USERPROFILE)")?;
            let chave = ChaveLocal::abrir_ou_criar(&caminho).map_err(|e| anyhow::anyhow!(e))?;

            let hash_args =
                zylos_approval::assinatura_local::hash_argumentos(&aprovacao.arguments_json);
            let assinada: DecisaoAssinada =
                chave.assinar(&id, "allow_once", &hash_args, chrono::Utc::now());

            let corpo = serde_json::json!({
                "decisao": "aprovar",
                "assinada": assinada,
            });
            let url_decidir = format!("{base}/api/v1/aprovacoes/{id}/decidir");
            let resp = cli
                .post(&url_decidir)
                .json(&corpo)
                .send()
                .await
                .context(falar)?;

            let status = resp.status();
            if status == reqwest::StatusCode::FORBIDDEN {
                bail!("403 Forbidden: chave não cadastrada ou assinatura inválida. Confira ZYLOS_APROVACAO_CHAVES no gateway.");
            }
            if status == reqwest::StatusCode::PRECONDITION_REQUIRED {
                bail!("428 Precondition Required: o gateway exige assinatura (ZYLOS_APROVACAO_ASSINADA=1), mas algo faltou.");
            }
            if status == reqwest::StatusCode::CONFLICT {
                bail!(
                    "409 Conflict: esta aprovação já foi decidida por outra requisição simultânea."
                );
            }
            if status == reqwest::StatusCode::GONE {
                bail!("410 Gone: a aprovação expirou ou foi removida antes da assinatura chegar.");
            }

            let v = json(resp).await?;
            println!("Aprovação {id} decidida com sucesso.");
            if let Some(novo_status) = v["status"].as_str() {
                println!("Novo status: {novo_status}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminho_chave_usa_variavel_de_ambiente() {
        let p = caminho_chave(|k| {
            if k == "ZYLOS_APROVACAO_CHAVE_ARQUIVO" {
                Some("/tmp/minha.chave".into())
            } else {
                None
            }
        });
        assert_eq!(p, Some(PathBuf::from("/tmp/minha.chave")));
    }

    #[test]
    fn caminho_chave_usa_home_quando_variavel_vazia() {
        let p = caminho_chave(|k| match k {
            "ZYLOS_APROVACAO_CHAVE_ARQUIVO" => Some(String::new()),
            "HOME" => Some("/home/user".into()),
            _ => None,
        });
        assert_eq!(p, Some(PathBuf::from("/home/user/.zylos/aprovacao.chave")));
    }

    #[test]
    fn caminho_chave_prefere_userprofile_no_windows() {
        let p = caminho_chave(|k| match k {
            "USERPROFILE" => Some(r"C:\Users\teste".into()),
            "HOME" => Some("/home/nao-usado".into()),
            _ => None,
        });
        assert_eq!(
            p,
            Some(
                PathBuf::from(r"C:\Users\teste")
                    .join(".zylos")
                    .join("aprovacao.chave")
            )
        );
    }

    #[test]
    fn caminho_chave_retorna_none_sem_home() {
        let p = caminho_chave(|_| None);
        assert_eq!(p, None);
    }
}
