//! `zylos-cli politicas` (F32.8): confere as políticas em camadas sem subir o gateway.
//!
//! Uso:
//! - `zylos-cli politicas testar` lê as três camadas e roda os `[[exemplo]]` de cada arquivo.
//! - `--ferramenta` (com `--argumentos` em JSON) diz qual regra vale para uma chamada.
//! - Arquivo ausente é normal; erro de leitura ou exemplo que não bate derruba o comando.

use std::path::{Path, PathBuf};

use zylos_pensar::politicas::{nome_efeito, Camada, Efeito, Politicas};
use zylos_pensar::Config;

/// Argumentos de `zylos-cli politicas`.
#[derive(clap::Args)]
pub struct ArgsPoliticas {
    #[command(subcommand)]
    pub(crate) acao: AcaoPoliticas,
}

/// O que fazer.
#[derive(clap::Subcommand)]
pub(crate) enum AcaoPoliticas {
    /// Confere as políticas e mostra a regra que vale, sem subir nada.
    Testar {
        /// Bot dono da camada mais específica (`<bot>/politicas.toml`).
        #[arg(long)]
        bot: Option<String>,

        /// Projeto com `.zylos/politicas.toml` próprio.
        #[arg(long)]
        projeto: Option<PathBuf>,

        /// Ferramenta a conferir numa chamada concreta.
        #[arg(long)]
        ferramenta: Option<String>,

        /// Argumentos dessa chamada, em JSON.
        #[arg(long, default_value = "{}")]
        argumentos: String,
    },
}

/// As camadas na ordem geral → específica; o caminho sai sempre, exista ou não.
fn camadas(bot: Option<&str>, projeto: Option<&Path>) -> Vec<(Camada, PathBuf)> {
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    let mut saida = vec![(Camada::Instalacao, casa.join("politicas.toml"))];
    if let Some(p) = projeto {
        saida.push((Camada::Projeto, p.join(".zylos").join("politicas.toml")));
    }
    if let Some(b) = bot {
        let pasta = Config::do_ambiente().pasta_bots;
        saida.push((Camada::Bot, pasta.join(b).join("politicas.toml")));
    }
    saida
}

/// Roda o subcomando: lista os arquivos, carrega e, se pedido, avalia uma chamada.
pub fn rodar(a: ArgsPoliticas) -> anyhow::Result<()> {
    let AcaoPoliticas::Testar {
        bot,
        projeto,
        ferramenta,
        argumentos,
    } = a.acao;

    let camadas = camadas(bot.as_deref(), projeto.as_deref());
    for (camada, caminho) in &camadas {
        let estado = if caminho.exists() {
            "existe"
        } else {
            "ausente"
        };
        println!("{camada:?}: {} ({estado})", caminho.display());
    }

    let politicas = match Politicas::carregar(&camadas) {
        Ok(p) => p,
        Err(e) => anyhow::bail!("{e}"),
    };
    println!(
        "ok: {} regras; os exemplos passaram",
        politicas.regras.len()
    );

    if let Some(ferramenta) = ferramenta {
        let args: serde_json::Value = serde_json::from_str(&argumentos)
            .map_err(|e| anyhow::anyhow!("--argumentos não é JSON: {e}"))?;
        match politicas.avaliar(&ferramenta, &args) {
            None => println!("{ferramenta}: nenhuma regra (vale o [aprovacao] do bot)"),
            Some(d) => {
                let motivo = match &d.regra.motivo {
                    Some(m) => format!(", {m}"),
                    None => String::new(),
                };
                println!(
                    "{ferramenta}: {} (camada {:?}{motivo})",
                    nome_efeito(d.efeito),
                    d.regra.camada
                );
                if d.efeito == Efeito::Permitir && d.regra.camada == Camada::Projeto {
                    println!("aviso: `permitir` do projeto não afrouxa a aprovação; só restringe");
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_bot_nem_projeto_so_a_instalacao() {
        let c = camadas(None, None);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].0, Camada::Instalacao);
        assert!(c[0].1.ends_with("politicas.toml"));
    }
}
