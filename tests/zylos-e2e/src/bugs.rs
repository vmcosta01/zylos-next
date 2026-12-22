//! O repositório de bugs semeados (`docs/benchmarks/bugs-semeados`, F25.1l): ler o
//! `bugs.json`, copiar o repositório, aplicar a correção conhecida e rodar um teste.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// Um bug: o teste que falha e a correção conhecida.
#[derive(Debug, Clone, Deserialize)]
pub struct Bug {
    pub id: String,
    pub teste: String,
    pub arquivo: String,
    pub antigo: String,
    pub novo: String,
}

/// A pasta do repositório no checkout.
pub fn repositorio() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/benchmarks/bugs-semeados")
}

pub fn carregar(repo: &Path) -> Vec<Bug> {
    let t = std::fs::read_to_string(repo.join("bugs.json")).expect("bugs.json");
    serde_json::from_str(&t).expect("bugs.json válido")
}

/// Copia a árvore (sem `__pycache__`).
pub fn copiar(de: &Path, para: &Path) {
    std::fs::create_dir_all(para).unwrap();
    for e in std::fs::read_dir(de).unwrap().flatten() {
        let nome = e.file_name();
        if nome == "__pycache__" {
            continue;
        }
        let (o, d) = (e.path(), para.join(&nome));
        if o.is_dir() {
            copiar(&o, &d);
        } else {
            std::fs::copy(&o, &d).unwrap();
        }
    }
}

/// O Python desta máquina (`python3`, ou `python` no Windows), se houver.
pub fn python() -> Option<&'static str> {
    let candidatos: &[&str] = if cfg!(windows) {
        &["python", "py", "python3"]
    } else {
        &["python3", "python"]
    };
    candidatos.iter().copied().find(|p| {
        Command::new(p)
            .args(["-c", "import sys; assert sys.version_info >= (3, 9)"])
            .output()
            .is_ok_and(|o| o.status.success())
    })
}

/// O teste passa nesta pasta? `None` sem Python.
pub fn passa(pasta: &Path, teste: &str) -> Option<bool> {
    let py = python()?;
    let o = Command::new(py)
        .current_dir(pasta)
        .args(["-B", "-m", "unittest", teste])
        .output()
        .ok()?;
    Some(o.status.success())
}

/// Aplica a correção conhecida.
pub fn corrigir(pasta: &Path, b: &Bug) {
    let p = pasta.join(&b.arquivo);
    let t = std::fs::read_to_string(&p).unwrap();
    assert_eq!(t.matches(&b.antigo).count(), 1, "{}: trecho antigo", b.id);
    std::fs::write(&p, t.replacen(&b.antigo, &b.novo, 1)).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada teste falha no repositório semeado e passa com a sua correção (e só com ela).
    #[test]
    fn cada_bug_falha_e_a_correcao_conserta() {
        let repo = repositorio();
        let bugs = carregar(&repo);
        assert_eq!(bugs.len(), 10);
        if python().is_none() {
            eprintln!("sem Python 3.9+: só o bugs.json foi conferido");
            return;
        }
        for b in &bugs {
            let d = tempfile::tempdir().unwrap();
            copiar(&repo, d.path());
            assert_eq!(passa(d.path(), &b.teste), Some(false), "{} já passa", b.id);
            corrigir(d.path(), b);
            assert_eq!(
                passa(d.path(), &b.teste),
                Some(true),
                "{} não conserta",
                b.id
            );
        }
        // Com todas as correções, a suíte inteira passa.
        let d = tempfile::tempdir().unwrap();
        copiar(&repo, d.path());
        for b in &bugs {
            corrigir(d.path(), b);
        }
        for b in &bugs {
            assert_eq!(passa(d.path(), &b.teste), Some(true), "{}", b.id);
        }
    }
}
