//! `zylos rotina` (F35.9): grava um fluxo feito à mão no navegador e vira skill.
//!
//! - `zylos rotina gravar <nome> <url>`: abre o navegador com janela, você faz o fluxo e
//!   aperta Enter aqui no terminal. A skill vai para `~/.zylos/skills/<nome>` (sem senhas).
//! - `zylos rotina repetir <nome>`: repete sozinho. Segredos vêm de variáveis
//!   `ZYLOS_SEGREDO_<NOME>` (o nome em maiúsculas), nunca do arquivo.

use std::path::PathBuf;

use anyhow::{bail, Context};
use zylos_browser::cdp::{Navegador, OpcoesNavegador};
use zylos_browser::gravador::{
    escrever_skill, ler_passos, reproduzir, segredos_da_rotina, Gravador,
};

#[derive(clap::Subcommand, Debug)]
pub enum RotinaAcao {
    /// Abre o navegador, grava o que você fizer e salva como skill
    Gravar {
        nome: String,
        url: String,
        /// O que a rotina faz (vai na descrição da skill)
        #[arg(long, default_value = "Rotina gravada por demonstração")]
        descricao: String,
    },
    /// Repete uma rotina gravada, sem ninguém
    Repetir {
        nome: String,
        /// Sem janela
        #[arg(long)]
        sem_janela: bool,
    },
}

fn pasta(nome: &str) -> anyhow::Result<PathBuf> {
    if !nome
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        || nome.is_empty()
    {
        bail!("nome inválido: use letras, números, - e _");
    }
    let amb = |k: &str| std::env::var(k).ok();
    Ok(zylos_ferramentas::skills::raizes_do_ambiente(&amb)
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("skills"))
        .join(nome))
}

fn var_segredo(nome: &str) -> String {
    format!("ZYLOS_SEGREDO_{}", nome.to_uppercase())
}

pub async fn rotina(acao: RotinaAcao) -> anyhow::Result<()> {
    match acao {
        RotinaAcao::Gravar {
            nome,
            url,
            descricao,
        } => {
            let destino = pasta(&nome)?;
            let op = OpcoesNavegador {
                sem_janela: false,
                ..Default::default()
            };
            let nav = Navegador::abrir(&op).await.context("abrindo o navegador")?;
            let aba = nav.nova_aba().await?;
            aba.navegar(&url).await?;
            let g = Gravador::comecar(&aba, Default::default()).await?;
            println!("Gravando. Faça o fluxo no navegador e aperte Enter aqui quando terminar.");
            tokio::task::spawn_blocking(|| {
                let mut s = String::new();
                let _ = std::io::stdin().read_line(&mut s);
            })
            .await?;
            let passos = g.parar().await;
            escrever_skill(&destino, &nome, &descricao, &passos)?;
            println!(
                "{} passo(s) gravados em {}.",
                passos.len(),
                destino.display()
            );
            let segs = segredos_da_rotina(&passos);
            if !segs.is_empty() {
                println!("Segredos que a rotina vai pedir (não foram gravados):");
                for s in segs {
                    println!("  {s}  (defina {} para repetir)", var_segredo(&s));
                }
            }
        }
        RotinaAcao::Repetir { nome, sem_janela } => {
            let origem = pasta(&nome)?;
            let passos =
                ler_passos(&origem).with_context(|| format!("lendo {}", origem.display()))?;
            let op = OpcoesNavegador {
                sem_janela,
                ..Default::default()
            };
            let nav = Navegador::abrir(&op).await.context("abrindo o navegador")?;
            let aba = nav.nova_aba().await?;
            reproduzir(&aba, &passos, &|s| std::env::var(var_segredo(s)).ok()).await?;
            println!(
                "Rotina {nome} repetida ({} passos). Página final: {}",
                passos.len(),
                aba.titulo().await.unwrap_or_default()
            );
        }
    }
    Ok(())
}
