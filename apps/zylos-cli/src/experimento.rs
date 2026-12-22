//! `zylos evolucao experimento` (F43.14/43.15): o laço noturno de experimentos, direto no PC.
//!
//! Roda tudo local, sem passar pelo gateway: monta o git local, os bots (propositor e, se
//! houver, revisor), chama o laço `rodar` e imprime a tabela. Com `--pr`, faz push do ramo e
//! abre PR rascunho no github, mas só quando ao menos uma tentativa foi mantida.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use zylos_evolucao::experimento::alvo::Alvo;
use zylos_evolucao::experimento::bots::{
    conferir_modelos_diferentes, EstrategistaBot, PropositorBot, RevisorBot,
};
use zylos_evolucao::experimento::git::GitLocal;
use zylos_evolucao::experimento::laco::{
    ganho_percentual, rodar, tabela_markdown, Bots, Desfecho, Estrategista, Relatorio, Revisor,
};
use zylos_evolucao::pesquisador::{EstadoItem, Pauta};
use zylos_prs::forja::{Forja, Github};

/// Opções do comando `zylos evolucao experimento` (vão direto para `rodar_experimento`).
#[derive(clap::Args)]
pub struct Opcoes {
    /// Arquivo toml do alvo do experimento
    #[arg(long)]
    pub alvo: String,
    /// Raiz do repositório
    #[arg(long, default_value = ".")]
    pub raiz: String,
    /// Pasta de saída (padrão: `<casa zylos>/evolucao/experimentos/<nome>/`)
    #[arg(long)]
    pub saida: Option<String>,
    /// Bot que propõe as mudanças
    #[arg(long)]
    pub propositor: String,
    /// Bot que revisa, de modelo diferente do propositor
    #[arg(long)]
    pub revisor: Option<String>,
    /// Faz push do ramo e abre PR rascunho quando algo foi mantido
    #[arg(long)]
    pub pr: bool,
}

/// Tira dono e repositório do remote origin do github.
/// Aceita `https://github.com/dono/repo(.git)` e `git@github.com:dono/repo(.git)`.
pub fn dono_repo(url: &str) -> Option<(String, String)> {
    let u = url.trim().trim_end_matches(".git");
    let resto = u
        .strip_prefix("https://github.com/")
        .or_else(|| u.strip_prefix("git@github.com:"))?;
    let mut p = resto.split('/');
    let dono = p.next()?;
    let repo = p.next()?;
    if dono.is_empty() || repo.is_empty() || p.next().is_some() {
        return None;
    }
    Some((dono.to_string(), repo.to_string()))
}

/// Roda o comando `git` e devolve a saída padrão, ou erro com a saída de erro.
fn git(raiz: &Path, args: &[&str]) -> Result<String> {
    let s = std::process::Command::new("git")
        .arg("-C")
        .arg(raiz)
        .args(args)
        .output()
        .context("não deu para rodar o git")?;
    if !s.status.success() {
        bail!(
            "git {} falhou: {}",
            args.join(" "),
            String::from_utf8_lossy(&s.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&s.stdout).trim().to_string())
}

/// Com `--pr`: push do ramo e PR rascunho, só quando houve ao menos uma Mantida.
async fn abrir_pr(o: &Opcoes, raiz: &Path, alvo: &Alvo, r: &Relatorio) -> Result<()> {
    if !r
        .linhas
        .iter()
        .any(|l| matches!(l.desfecho, Desfecho::Mantida | Desfecho::Simplificada))
    {
        println!("nada foi mantido: sem push e sem PR");
        return Ok(());
    }
    let url = git(raiz, &["remote", "get-url", "origin"])?;
    let (dono, repo) =
        dono_repo(&url).with_context(|| format!("não entendi o remote origin: {url}"))?;
    let token = zylos_prs::arquivo::token(&|k| std::env::var(k).ok()).context(
        "sem token do github: defina ZYLOS_GITHUB_TOKEN ou GITHUB_TOKEN para abrir o PR",
    )?;
    git(raiz, &["push", "-u", "origin", &r.ramo])?;
    let selo = alvo
        .selo(raiz, &PathBuf::from(o.alvo.trim()))
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let selo8: String = selo.chars().take(8).collect();
    let comando = alvo.comando.join(" ");
    let titulo = format!("experimento {}: {:.1}%", alvo.nome, ganho_percentual(r));
    let corpo = format!(
        "{}\n\n{}\n\nMedido por: `{}`; selo {selo8}\n",
        alvo.objetivo,
        tabela_markdown(r),
        comando
    );
    let forja = Github::novo("https://api.github.com", &dono, &repo, &token, "master");
    let n = forja
        .abrir_pr(&r.ramo, &titulo, &corpo, true)
        .await
        .map_err(|e| anyhow::anyhow!("não deu para abrir o PR: {e:?}"))?;
    println!("PR rascunho aberto: #{n}");
    Ok(())
}

/// Perguntas pendentes da pauta do pesquisador (33.6); sem pauta, nenhuma.
fn ideias_do_pesquisador(casa: &Path) -> Vec<String> {
    let arquivo = zylos_evolucao::Pastas::na_casa(casa).pauta();
    Pauta::abrir(arquivo)
        .map(|p| {
            p.itens()
                .iter()
                .filter(|i| i.estado == EstadoItem::Pendente)
                .map(|i| i.pergunta.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// Roda o experimento inteiro no PC, local, e imprime a tabela do diário.
pub async fn rodar_experimento(o: &Opcoes) -> Result<()> {
    let raiz = PathBuf::from(o.raiz.trim());
    let arquivo_alvo = PathBuf::from(o.alvo.trim());
    let alvo = Alvo::ler(&arquivo_alvo).map_err(|e| {
        anyhow::anyhow!("não deu para ler o alvo {}: {}", arquivo_alvo.display(), e)
    })?;

    let cfg = zylos_pensar::Config::do_ambiente();
    if let Some(revisor) = &o.revisor {
        conferir_modelos_diferentes(&cfg, &o.propositor, revisor)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }

    // Pasta de saída: padrão é <casa zylos>/evolucao/experimentos/<nome>/.
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    let pasta = match &o.saida {
        Some(p) => PathBuf::from(p.trim()),
        None => casa.join("evolucao/experimentos").join(&alvo.nome),
    };

    let propositor = PropositorBot::novo(cfg.clone(), &o.propositor);
    let revisor = o
        .revisor
        .as_deref()
        .map(|b| RevisorBot::novo(cfg.clone(), b));
    // F43.17: quando empaca, o mesmo bot pede direção nova, com a pauta do pesquisador.
    let estrategista = EstrategistaBot {
        propositor: PropositorBot::novo(cfg.clone(), &o.propositor),
        ideias_do_pesquisador: ideias_do_pesquisador(&casa),
    };
    let repo = GitLocal { raiz: raiz.clone() };
    let r = rodar(
        &alvo,
        &arquivo_alvo,
        &repo,
        &raiz,
        Bots {
            propositor: &propositor,
            revisor: revisor.as_ref().map(|r| r as &dyn Revisor),
            estrategista: Some(&estrategista as &dyn Estrategista),
        },
        &pasta,
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    print!("{}", tabela_markdown(&r));
    println!(
        "melhor: {} (base: {}, ganho: {:.1}%)",
        r.melhor,
        r.base,
        ganho_percentual(&r)
    );
    println!("resultados em {}", pasta.display());
    println!(
        "relatório da manhã (palpites primeiro): {}",
        pasta.join("manha.md").display()
    );

    if o.pr {
        abrir_pr(o, &raiz, &alvo, &r).await?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::dono_repo;

    #[test]
    fn le_urls_do_github() {
        assert_eq!(
            dono_repo("https://github.com/a/b.git"),
            Some(("a".into(), "b".into()))
        );
        assert_eq!(
            dono_repo("git@github.com:a/b.git"),
            Some(("a".into(), "b".into()))
        );
        assert_eq!(
            dono_repo("https://github.com/a/b"),
            Some(("a".into(), "b".into()))
        );
        assert_eq!(dono_repo("https://gitlab.com/a/b"), None);
        assert_eq!(dono_repo("https://github.com/a/b/extra"), None);
    }
}
