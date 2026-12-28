//! `zylos-cli skills travar|conferir` (F51.4): grava e confere o `skills.lock` das pastas de
//! skills. Com o lock gravado, uma skill que mudou não carrega até travar de novo.
//!
//! `zylos-cli skills buscar|importar` (F51.3, F51.5, F51.7): acha skills num catálogo (pasta
//! ou repositório git) e instala uma como "não verificada", depois de mostrar a prévia e a
//! pessoa confirmar.
//!
//! `zylos-cli skills escolha` (F78.9): o banco de prova da escolha.

use std::path::PathBuf;

use anyhow::{anyhow, bail, Result};
use clap::{Args, Subcommand};
use zylos_ferramentas::{skills, skills_importar, skills_lock};
use zylos_skills::escolha;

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
    /// Mede se cada pedido de exemplo acha a skill certa e mostra as que se confundem
    Escolha {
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

fn abrir_fonte(fonte: &str) -> Result<skills_importar::Fonte> {
    let teto = skills_importar::teto_do_clone(&|k| std::env::var(k).ok());
    skills_importar::abrir_fonte(fonte, true, teto).map_err(|e| anyhow!(e))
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
        AcaoSkills::Escolha { pasta } => {
            let raizes = raizes(pasta)?;
            let catalogo = skills::para_escolha(&skills::descobrir(&raizes, None));
            let exemplos = skills::exemplos_de_escolha(&raizes).map_err(|e| anyhow!(e))?;
            if exemplos.is_empty() {
                println!("Nenhum pedido de exemplo ({}).", escolha::ARQUIVO_EXEMPLOS);
            } else {
                println!("{}", escolha::medir(&catalogo, &exemplos).relatorio());
            }
            for p in escolha::parecidas(&catalogo, escolha::LIMITE_PARECIDAS) {
                println!(
                    "Parecidas ({:.0}%): {} e {}",
                    p.semelhanca * 100.0,
                    p.a,
                    p.b
                );
            }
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
            let mut previa =
                skills_importar::previa(&origem, &raiz, &hosts).map_err(|e| anyhow!(e))?;
            let osv = zylos_ferramentas::osv::Osv::do_ambiente(&|k| std::env::var(k).ok())
                .map_err(|e| anyhow!(e))?;
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current()
                    .block_on(skills_importar::conferir_dependencias(&mut previa, &osv))
            });
            println!("{}", previa.texto());
            if previa.bloqueada() {
                bail!("esta skill está bloqueada pelos avisos acima; nada foi instalado");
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
