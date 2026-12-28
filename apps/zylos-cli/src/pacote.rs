//! `zylos-cli pacote`: leva commits de um repositório a outro num bundle conferido (46.8), sem
//! servidor no meio.

use std::path::PathBuf;

use clap::Subcommand;
use serde::Serialize;

#[derive(Subcommand)]
pub enum PacoteAcao {
    /// Grava num arquivo os commits de `base` (fora) até `cabeca` (dentro)
    Exportar {
        /// Arquivo do pacote; o marcador vai ao lado, em `<arquivo>.marcador.json`
        destino: PathBuf,
        #[arg(long)]
        base: String,
        #[arg(long, default_value = "HEAD")]
        cabeca: String,
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
    /// Confere o pacote e avança um ramo local, só se for avanço rápido
    Importar {
        /// Arquivo do pacote, com o marcador ao lado
        pacote: PathBuf,
        /// SHA-256 que quem exportou informou
        #[arg(long)]
        sha256: String,
        #[arg(long)]
        ramo: String,
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
}

#[derive(Serialize)]
struct Importado {
    ramo: String,
    cabeca: String,
}

pub fn rodar(acao: PacoteAcao, json: bool) -> anyhow::Result<()> {
    match acao {
        PacoteAcao::Exportar {
            destino,
            base,
            cabeca,
            repo,
        } => {
            zylos_repo_armadilha::exigir_seguro(&repo).map_err(anyhow::Error::msg)?;
            let destino = std::path::absolute(&destino)?;
            let pacote = zylos_agente::pacote_git::exportar(&repo, &base, &cabeca, &destino)
                .map_err(anyhow::Error::msg)?;
            if json {
                println!("{}", serde_json::to_string(&pacote)?);
            } else {
                let caminho = pacote.caminho.display();
                println!("pacote: {caminho}");
                println!("cabeça: {}", pacote.cabeca);
                println!("sha256: {}", pacote.sha256);
                println!(
                    "importar: zylos-cli pacote importar {caminho} --sha256 {} --ramo <ramo>",
                    pacote.sha256
                );
                println!(
                    "levar junto o arquivo {caminho}.marcador.json e passar o SHA-256 por outro caminho"
                );
            }
            Ok(())
        }
        PacoteAcao::Importar {
            pacote,
            sha256,
            ramo,
            repo,
        } => {
            let pacote = std::path::absolute(&pacote)?;
            let cabeca = zylos_agente::pacote_git::importar(&repo, &pacote, &sha256, &ramo)?;
            if json {
                println!("{}", serde_json::to_string(&Importado { ramo, cabeca })?);
            } else {
                println!("ramo: {ramo}");
                println!("cabeça: {cabeca}");
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::path::Path;
    use std::process::Command;

    fn git(d: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(d)
            .args(["-c", "user.name=t", "-c", "user.email=t@exemplo.com"])
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn repo_com_dois_commits() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        git(d.path(), &["init", "-q"]);
        git(d.path(), &["symbolic-ref", "HEAD", "refs/heads/principal"]);
        std::fs::write(d.path().join("a.txt"), "um\n").unwrap();
        git(d.path(), &["add", "-A"]);
        git(d.path(), &["commit", "-q", "-m", "um"]);
        std::fs::write(d.path().join("a.txt"), "dois\n").unwrap();
        git(d.path(), &["add", "-A"]);
        git(d.path(), &["commit", "-q", "-m", "dois"]);
        d
    }

    #[test]
    fn exporta_e_importa_pelas_funcoes_rodar() {
        let origem = repo_com_dois_commits();
        let base = git(origem.path(), &["rev-parse", "HEAD~1"]);
        let cabeca = git(origem.path(), &["rev-parse", "HEAD"]);
        let destino = tempfile::tempdir().unwrap();
        git(destino.path(), &["init", "-q"]);
        let de = origem.path().to_string_lossy();
        git(
            destino.path(),
            &["fetch", "-q", &de, "principal:refs/heads/principal"],
        );
        git(
            destino.path(),
            &["update-ref", "refs/heads/principal", &base],
        );
        let bundle = destino.path().join("p.bundle");
        rodar(
            PacoteAcao::Exportar {
                destino: bundle.clone(),
                base,
                cabeca: cabeca.clone(),
                repo: origem.path().to_path_buf(),
            },
            false,
        )
        .unwrap();
        let sha256 = format!("{:x}", Sha256::digest(std::fs::read(&bundle).unwrap()));
        rodar(
            PacoteAcao::Importar {
                pacote: bundle,
                sha256,
                ramo: "principal".to_string(),
                repo: destino.path().to_path_buf(),
            },
            false,
        )
        .unwrap();
        assert_eq!(
            git(destino.path(), &["rev-parse", "refs/heads/principal"]),
            cabeca
        );
    }
}
