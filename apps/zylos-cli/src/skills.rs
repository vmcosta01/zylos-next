//! `zylos-cli skills travar|conferir` (F51.4): grava e confere o `skills.lock` das pastas de
//! skills. Com o lock gravado, uma skill que mudou não carrega até travar de novo.

use std::path::PathBuf;

use anyhow::{anyhow, bail, Result};
use clap::{Args, Subcommand};
use zylos_ferramentas::{skills, skills_lock};

#[derive(Args)]
pub struct ArgsSkills {
    #[command(subcommand)]
    acao: AcaoSkills,
}

#[derive(Subcommand)]
enum AcaoSkills {
    /// Grava o skills.lock com a impressão digital de cada skill instalada
    Travar {
        /// Só esta pasta-raiz de skills (padrão: as pastas de sempre que existirem)
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
    /// Mostra o que mudou desde o skills.lock (sai com erro se algo mudou)
    Conferir {
        #[arg(long)]
        pasta: Option<PathBuf>,
    },
}

fn raizes(pasta: Option<PathBuf>) -> Vec<PathBuf> {
    match pasta {
        Some(p) => vec![p],
        None => skills::raizes_do_ambiente(&|k| std::env::var(k).ok())
            .into_iter()
            .filter(|p| p.is_dir())
            .collect(),
    }
}

pub fn rodar(a: ArgsSkills) -> Result<()> {
    match a.acao {
        AcaoSkills::Travar { pasta } => {
            for r in raizes(pasta) {
                let lock = skills_lock::travar(&r).map_err(|e| anyhow!("{}: {e}", r.display()))?;
                println!(
                    "{}: {} skills travadas em {}",
                    r.display(),
                    lock.skills.len(),
                    skills_lock::ARQUIVO_LOCK
                );
            }
        }
        AcaoSkills::Conferir { pasta } => {
            let mut total = 0;
            for r in raizes(pasta) {
                for p in skills_lock::conferir(&r).map_err(|e| anyhow!("{}: {e}", r.display()))? {
                    println!("{}/{p}", r.display());
                    total += 1;
                }
            }
            if total > 0 {
                bail!("{total} diferença(s): confira e rode `zylos-cli skills travar`");
            }
            println!("Tudo igual ao {}.", skills_lock::ARQUIVO_LOCK);
        }
    }
    Ok(())
}
