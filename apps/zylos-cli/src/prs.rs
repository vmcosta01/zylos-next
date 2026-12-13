//! `zylos prs`: a fila de merge dos PRs do próprio zylos (37.1).
//!
//! Configuração em `<dados>/prs/config.json`, estado em `<dados>/prs/estado.json` e clone
//! dedicado em `<dados>/prs/repo` (nunca a pasta de trabalho). Token do GitHub em
//! `ZYLOS_GITHUB_TOKEN` (ou `GITHUB_TOKEN`).

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use std::path::PathBuf;
use zylos_prs::arquivo::{self, ConfigArquivo};
use zylos_prs::ciclo::{Ambiente, InvestigadorBasico, SemAvisos};
use zylos_prs::forja::Forja;
use zylos_prs::Estado;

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
    /// Gancho pre-push (F54.2): recusa push com caminho pessoal, id interno ou segredo
    PrePush {
        /// Nome do remoto (o git passa como 1º argumento)
        remoto: String,
        /// URL do remoto (2º argumento do git; não usado)
        url: Option<String>,
    },
    /// Instala o gancho pre-push da F54.2 no repositório da pasta atual
    InstalarGuarda,
}

fn pasta() -> PathBuf {
    arquivo::pasta_em(&zylos_pensar::casa_zylos(&|k| std::env::var(k).ok()))
}

fn token() -> Result<String> {
    arquivo::token(&|k| std::env::var(k).ok())
        .context("defina ZYLOS_GITHUB_TOKEN com um token do GitHub")
}

fn ler_config() -> Result<ConfigArquivo> {
    arquivo::ler(&pasta()).map_err(anyhow::Error::msg)
}

pub async fn rodar(acao: PrsAcao, json: bool) -> Result<()> {
    let estado_arq = pasta().join("estado.json");
    match acao {
        PrsAcao::PrePush { remoto, .. } => {
            std::process::exit(zylos_prs::vazamento::pre_push(&remoto));
        }
        PrsAcao::InstalarGuarda => {
            let msg = zylos_prs::vazamento::instalar_guarda().map_err(anyhow::Error::msg)?;
            println!("{msg}");
            return Ok(());
        }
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
            // F54.1: o clone não roda nada, mas as próximas etapas rodam git nele.
            if let Err(motivo) = zylos_repo_armadilha::exigir_seguro(&destino) {
                bail!(
                    "o repositório clonado em {} tem armadilhas e não será usado:\n{motivo}",
                    destino.display()
                );
            }
            println!("Clone da fila pronto em {}.", destino.display());
        }
        PrsAcao::Rodar { simular } => {
            let mut c = ler_config()?;
            c.fila.simular |= simular;
            let token = token()?;
            let (f, mut repo) =
                arquivo::montar(&c, &pasta(), &token).map_err(anyhow::Error::msg)?;
            let mut estado = Estado::ler(&estado_arq)?;
            let agora = chrono::Utc::now().to_rfc3339();
            let (revisor, falha_revisor) =
                zylos_prs::revisor::montar(c.fila.revisor.clone(), &|k| std::env::var(k).ok());
            let (revisao_codigo, falha_revisao) =
                zylos_prs::revisor_codigo::montar(c.fila.revisao_codigo.clone(), &|k| {
                    std::env::var(k).ok()
                });
            // O teste do lote é síncrono e longo: fora das threads do tokio.
            let mut r = tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(zylos_prs::rodar(
                    Ambiente {
                        forja: &f,
                        repo: &mut repo,
                        avisos: &SemAvisos,
                        investigador: &InvestigadorBasico,
                        revisor: revisor.as_ref(),
                        revisao: revisao_codigo.as_deref(),
                    },
                    &mut estado,
                    &c.fila,
                    &agora,
                ))
            });
            r.erros.extend(falha_revisor);
            r.erros.extend(falha_revisao);
            estado.gravar(&estado_arq)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                println!("{}", r.texto());
            }
        }
        PrsAcao::Sim { numero } => {
            let c = ler_config()?;
            let (f, _) = arquivo::montar(&c, &pasta(), &token()?).map_err(anyhow::Error::msg)?;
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
