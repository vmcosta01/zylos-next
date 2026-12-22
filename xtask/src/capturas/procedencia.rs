//! Procedência de cada captura (item 62.9): commit, imagem da máquina do CI e navegador.
//! A foto aprovada guarda também o número da execução que a gerou, para saber de onde veio.

use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Procedencia {
    pub commit: String,
    pub imagem: String,
    pub sistema: String,
    pub navegador: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execucao: Option<String>,
}

pub const ARQUIVO: &str = "procedencia.json";

/// Commit da rodada (GITHUB_SHA, senão o git local), imagem do runner do GitHub e sistema.
pub fn atual(navegador: &str) -> Procedencia {
    let commit = std::env::var("GITHUB_SHA")
        .ok()
        .or_else(|| {
            std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
        })
        .unwrap_or_else(|| "desconhecido".into());
    let imagem = match (std::env::var("ImageOS"), std::env::var("ImageVersion")) {
        (Ok(a), Ok(v)) => format!("{a}/{v}"),
        _ => "local".into(),
    };
    Procedencia {
        commit,
        imagem,
        sistema: std::env::consts::OS.into(),
        navegador: navegador.into(),
        execucao: None,
    }
}

/// Lê `procedencia.json` da pasta; None se faltar ou não parsear.
pub fn ler(pasta: &Path) -> Option<Procedencia> {
    let texto = std::fs::read_to_string(pasta.join(ARQUIVO)).ok()?;
    serde_json::from_str(&texto).ok()
}

/// Grava `procedencia.json` na pasta.
pub fn gravar(pasta: &Path, p: &Procedencia) -> Result<()> {
    std::fs::write(
        pasta.join(ARQUIVO),
        serde_json::to_string_pretty(p).context("serializar procedência")? + "\n",
    )
    .with_context(|| format!("gravar {}", pasta.join(ARQUIVO).display()))
}

/// Uma frase por campo de máquina diferente (commit e execução não contam).
pub fn maquina_mudou(base: &Procedencia, agora: &Procedencia) -> Vec<String> {
    let mut v = Vec::new();
    for (campo, a, b) in [
        ("imagem", &base.imagem, &agora.imagem),
        ("sistema", &base.sistema, &agora.sistema),
        ("navegador", &base.navegador, &agora.navegador),
    ] {
        if a != b {
            v.push(format!("{campo}: {a} → {b}"));
        }
    }
    v
}

/// Resumo em uma linha, para o relatório.
pub fn resumo(p: &Procedencia) -> String {
    format!(
        "commit {}, execução {}, imagem {}, navegador {}, sistema {}",
        p.commit.get(..7).unwrap_or(&p.commit),
        p.execucao.as_deref().unwrap_or("—"),
        p.imagem,
        p.navegador,
        p.sistema
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exemplo() -> Procedencia {
        Procedencia {
            commit: "111".into(),
            imagem: "ubuntu/1".into(),
            sistema: "linux".into(),
            navegador: "Chrome 1".into(),
            execucao: None,
        }
    }

    #[test]
    fn so_commit_e_execucao_nao_contam() {
        let a = exemplo();
        let mut b = a.clone();
        b.commit = "222".into();
        b.execucao = Some("7".into());
        assert!(maquina_mudou(&a, &b).is_empty());
        b.imagem = "ubuntu/2".into();
        assert_eq!(maquina_mudou(&a, &b), vec!["imagem: ubuntu/1 → ubuntu/2"]);
    }

    #[test]
    fn grava_e_le() {
        let dir = tempfile::tempdir().unwrap();
        let p = Procedencia {
            execucao: Some("3".into()),
            ..exemplo()
        };
        gravar(dir.path(), &p).unwrap();
        assert_eq!(ler(dir.path()).unwrap(), p);
    }
}
