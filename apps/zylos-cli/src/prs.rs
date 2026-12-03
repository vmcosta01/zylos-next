//! `zylos prs`: a fila de merge dos PRs do próprio zylos (37.1).
//!
//! Configuração em `<dados>/prs/config.json`, estado em `<dados>/prs/estado.json` e clone
//! dedicado em `<dados>/prs/repo` (nunca a pasta de trabalho). Token do GitHub em
//! `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`).

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use zylos_prs::ciclo::{Ambiente, InvestigadorBasico, SemAvisos};
use zylos_prs::forja::{Forja, Github};
use zylos_prs::git::GitLocal;
use zylos_prs::{Config, Estado};

#[derive(Subcommand)]
pub enum PrsAcao {
    /// Clona o repositório na pasta da fila (uma vez)
    Preparar {
        /// URL do repositório (https)
        url: String,
    },
    /// Uma rodada da fila: CI, sim/regras, lotes, merge e conferência do master
    Rodar {
        /// Só mostra o que faria (sem merge, push, comentário nem rerun)
        #[arg(long)]
        simular: bool,
    },
    /// Dá o sim para o PR entrar no master (vale só para o commit atual dele)
    Sim { numero: u64 },
    /// Retira o sim de um PR
    Nao { numero: u64 },
    /// Mostra sims, merges conferidos e gasto do dia
    Estado,
}

/// Arquivo de configuração: a fila mais onde está o repositório e como testar.
#[derive(Debug, Serialize, Deserialize)]
struct ConfigArquivo {
    /// `dono/nome` no GitHub.
    repositorio: String,
    #[serde(default = "api_padrao")]
    api: String,
    /// Comando do teste do lote, ex.: ["cargo", "test", "--workspace"].
    comando_teste: Vec<String>,
    #[serde(default = "minutos_padrao")]
    tempo_limite_min: u64,
    #[serde(flatten)]
    fila: Config,
}

fn api_padrao() -> String {
    "https://api.github.com".into()
}
fn minutos_padrao() -> u64 {
    60
}

fn pasta() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()).join("prs")
}

fn token() -> Result<String> {
    std::env::var("ZYLOS_GITHUB_TOKEN")
        .or_else(|_| std::env::var("GITHUB_TOKEN"))
        .ok()
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.trim().to_string())
        .context("defina ZYLOS_GITHUB_TOKEN com um token do GitHub")
}

fn ler_config() -> Result<ConfigArquivo> {
    let c = pasta().join("config.json");
    let t = std::fs::read_to_string(&c).with_context(|| {
        format!(
            "sem configuração em {}; veja docs/fila-de-prs.md para o modelo",
            c.display()
        )
    })?;
    serde_json::from_str(&t).context("config.json inválido")
}

fn forja(c: &ConfigArquivo, token: &str) -> Result<Github> {
    let Some((dono, repo)) = c.repositorio.split_once('/') else {
        bail!("repositorio deve ser dono/nome");
    };
    Ok(Github::novo(&c.api, dono, repo, token, &c.fila.principal))
}

pub async fn rodar(acao: PrsAcao, json: bool) -> Result<()> {
    let estado_arq = pasta().join("estado.json");
    match acao {
        PrsAcao::Preparar { url } => {
            let destino = pasta().join("repo");
            if destino.join(".git").exists() {
                println!("O clone da fila já existe em {}.", destino.display());
                return Ok(());
            }
            std::fs::create_dir_all(pasta())?;
            let s = std::process::Command::new("git")
                .args(["clone", "--quiet", &url])
                .arg(&destino)
                .status()?;
            if !s.success() {
                bail!("git clone falhou");
            }
            println!("Clone da fila pronto em {}.", destino.display());
        }
        PrsAcao::Rodar { simular } => {
            let mut c = ler_config()?;
            c.fila.simular |= simular;
            let token = token()?;
            let f = forja(&c, &token)?;
            let mut repo = GitLocal::novo(pasta().join("repo"), c.comando_teste.clone());
            repo.principal = c.fila.principal.clone();
            repo.tempo_limite = std::time::Duration::from_secs(c.tempo_limite_min * 60);
            repo.segredos = vec![token.clone()];
            let mut estado = Estado::ler(&estado_arq)?;
            let agora = chrono::Utc::now().to_rfc3339();
            // O teste do lote é síncrono e longo: fora das threads do tokio.
            let r = tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(zylos_prs::rodar(
                    Ambiente {
                        forja: &f,
                        repo: &mut repo,
                        avisos: &SemAvisos,
                        investigador: &InvestigadorBasico,
                    },
                    &mut estado,
                    &c.fila,
                    &agora,
                ))
            });
            estado.gravar(&estado_arq)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                println!("{}", r.texto());
            }
        }
        PrsAcao::Sim { numero } => {
            let c = ler_config()?;
            let f = forja(&c, &token()?)?;
            let pr = f
                .prs_abertos()
                .await?
                .into_iter()
                .find(|p| p.numero == numero)
                .with_context(|| format!("o PR #{numero} não está aberto"))?;
            let mut estado = Estado::ler(&estado_arq)?;
            estado.dar_sim(numero, &pr.sha, "cli", &chrono::Utc::now().to_rfc3339());
            estado.gravar(&estado_arq)?;
            println!(
                "Sim registrado para o #{numero} \"{}\" no commit {}. Se alguém mandar um commit novo, o sim deixa de valer.",
                pr.titulo,
                &pr.sha[..pr.sha.len().min(10)]
            );
        }
        PrsAcao::Nao { numero } => {
            let mut estado = Estado::ler(&estado_arq)?;
            let tinha = estado.sims.remove(&numero).is_some();
            estado.gravar(&estado_arq)?;
            println!(
                "{}",
                if tinha {
                    format!("Sim do #{numero} retirado.")
                } else {
                    format!("O #{numero} não tinha sim.")
                }
            );
        }
        PrsAcao::Estado => {
            let estado = Estado::ler(&estado_arq)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&estado)?);
            } else {
                let hoje = chrono::Utc::now().format("%Y-%m-%d").to_string();
                println!("Sims: {}", estado.sims.len());
                for s in estado.sims.values() {
                    println!(
                        "  #{} no commit {} ({})",
                        s.numero,
                        &s.sha[..s.sha.len().min(10)],
                        s.canal
                    );
                }
                println!("Merges da fila: {}", estado.merges.len());
                for m in estado.merges.iter().rev().take(10) {
                    println!(
                        "  #{} {} {}",
                        m.numero,
                        &m.sha[..m.sha.len().min(10)],
                        if m.conferido {
                            "master conferido"
                        } else {
                            "conferindo o master"
                        }
                    );
                }
                println!("Gasto hoje: US$ {:.2}", estado.gasto_do_dia(&hoje));
            }
        }
    }
    Ok(())
}
