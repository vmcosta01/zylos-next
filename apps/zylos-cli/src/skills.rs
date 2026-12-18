//! `zylos-cli skills travar|conferir` (F51.4): grava e confere o `skills.lock` das pastas de
//! skills. Com o lock gravado, uma skill que mudou não carrega até travar de novo.
//!
//! `zylos-cli skills buscar|importar` (F51.3, F51.5, F51.7): acha skills num catálogo (pasta
//! ou repositório git) e instala uma como "não verificada", depois de mostrar a prévia e a
//! pessoa confirmar.

use std::path::PathBuf;

use anyhow::{anyhow, bail, Context, Result};
use clap::{Args, Subcommand};
use zylos_ferramentas::{skills, skills_importar, skills_lock};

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
    /// Procura skills numa pasta ou repositório git (ex.: um catálogo de skills)
    Buscar {
        /// Pasta local ou URL https de um repositório git
        fonte: String,
        /// Palavras no nome, na pasta ou na descrição
        #[arg(default_value = "")]
        termo: String,
    },
    /// Instala uma skill de fora como "não verificada", depois de mostrar a prévia
    Importar {
        /// Pasta da skill, pasta de catálogo ou URL https de um repositório git
        fonte: String,
        /// Nome da skill, quando a fonte é um catálogo
        #[arg(long)]
        nome: Option<String>,
        /// Pasta-raiz onde instalar (padrão: a primeira pasta de skills)
        #[arg(long)]
        pasta: Option<PathBuf>,
        /// Não pergunta (a prévia ainda é mostrada; skill bloqueada nunca instala)
        #[arg(long)]
        sim: bool,
    },
}

/// Pasta local da fonte. URL `https://` vira um clone raso numa pasta temporária, que é
/// apagada quando o valor sai de escopo.
struct Fonte {
    pasta: PathBuf,
    temporaria: bool,
}

impl Drop for Fonte {
    fn drop(&mut self) {
        if self.temporaria {
            let _ = std::fs::remove_dir_all(&self.pasta);
        }
    }
}

fn abrir_fonte(fonte: &str) -> Result<Fonte> {
    if !fonte.starts_with("https://") {
        let pasta = PathBuf::from(fonte);
        if !pasta.is_dir() {
            bail!("{fonte} não é uma pasta nem uma URL https");
        }
        return Ok(Fonte {
            pasta,
            temporaria: false,
        });
    }
    let pasta = std::env::temp_dir().join(format!(
        "zylos-skills-fonte-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    ));
    let fonte_local = Fonte {
        pasta,
        temporaria: true,
    };
    let ok = std::process::Command::new("git")
        .args(["clone", "--depth", "1", "--quiet", "--", fonte])
        .arg(&fonte_local.pasta)
        .status()
        .context("não consegui rodar o git")?
        .success();
    if !ok {
        bail!("o git não conseguiu clonar {fonte}");
    }
    Ok(fonte_local)
}

fn raizes(pasta: Option<PathBuf>) -> Result<Vec<PathBuf>> {
    let v: Vec<PathBuf> = match pasta {
        Some(p) => vec![p],
        None => skills::raizes_do_ambiente(&|k| std::env::var(k).ok())
            .into_iter()
            .filter(|p| p.is_dir())
            .collect(),
    };
    if v.is_empty() {
        bail!("nenhuma pasta de skills encontrada; use --pasta");
    }
    Ok(v)
}

pub fn rodar(a: ArgsSkills) -> Result<()> {
    match a.acao {
        AcaoSkills::Travar { pasta } => {
            for r in raizes(pasta)? {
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
            for r in raizes(pasta)? {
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
        AcaoSkills::Buscar { fonte, termo } => {
            let f = abrir_fonte(&fonte)?;
            let achadas = skills_importar::buscar(&f.pasta, &termo);
            for (pasta, nome, descricao) in achadas.iter().take(200) {
                let rel = pasta.strip_prefix(&f.pasta).unwrap_or(pasta);
                println!("{nome}  ({})\n    {descricao}", rel.display());
            }
            println!("{} skill(s).", achadas.len());
        }
        AcaoSkills::Importar {
            fonte,
            nome,
            pasta,
            sim,
        } => {
            let f = abrir_fonte(&fonte)?;
            let origem =
                skills_importar::achar(&f.pasta, nome.as_deref()).map_err(|e| anyhow!(e))?;
            let raiz = match pasta {
                Some(p) => p,
                None => skills::raizes_do_ambiente(&|k| std::env::var(k).ok())
                    .into_iter()
                    .next()
                    .ok_or_else(|| anyhow!("nenhuma pasta de skills configurada"))?,
            };
            let hosts = skills::hosts_aceitos(&|k| std::env::var(k).ok());
            let previa = skills_importar::previa(&origem, &raiz, &hosts).map_err(|e| anyhow!(e))?;
            println!("{}", previa.texto());
            if previa.bloqueada() {
                bail!("a varredura bloqueou esta skill; nada foi instalado");
            }
            let pergunta = if previa.licenca_copyleft {
                "A licença é copyleft. Instalar mesmo assim? [s/N] "
            } else {
                "Instalar? [s/N] "
            };
            if !sim && !crate::pergunta::confirmar(pergunta, "use --sim para instalar")? {
                println!("Nada foi instalado.");
                return Ok(());
            }
            skills_importar::instalar(&previa, &fonte, &raiz).map_err(|e| anyhow!(e))?;
            println!(
                "Instalada em {} como não verificada: os scripts dela só saem com aprovação.",
                previa.destino.display()
            );
        }
    }
    Ok(())
}
