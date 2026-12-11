//! Worktrees de subagente (F37.15, parte 2): cada parte de uma mudança grande numa cópia de
//! trabalho própria do repositório (`git worktree`), numa branch própria. Assim vários
//! subagentes mexem no mesmo projeto ao mesmo tempo sem pisar um no outro, e o pai junta as
//! branches no fim.
//!
//! A worktree fica em `<raiz>/.zylos/worktrees/<nome>` (dentro da pasta já liberada, e fora
//! do `git status` pelo `info/exclude`). Ao fim do subagente, o que ele mudou vira um commit
//! na branch; sem mudança, a worktree e a branch somem.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// Onde as worktrees ficam, a partir da raiz do repositório.
pub const PASTA: &str = ".zylos/worktrees";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Worktree {
    /// A pasta da worktree; o subagente trabalha nela.
    pub pasta: String,
    pub branch: String,
    /// Commit de onde a branch saiu.
    pub base: String,
}

/// Como a worktree terminou.
#[derive(Debug, Clone, PartialEq)]
pub enum Fechamento {
    /// O subagente não mudou nada: worktree e branch apagadas.
    SemMudanca,
    /// Mudanças na branch: `resumo` é o `git diff --shortstat`.
    Mudou { commits: u32, resumo: String },
}

/// Pasta vazia, fora de qualquer repositório, para `core.hooksPath`: um caminho relativo seria
/// lido dentro da worktree, onde o subagente pode escrever um gancho.
fn sem_ganchos() -> String {
    static PASTA_VAZIA: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let p = PASTA_VAZIA.get_or_init(|| {
        let p = std::env::temp_dir().join(format!(
            "zylos-sem-ganchos-{}",
            uuid::Uuid::new_v4().simple()
        ));
        let _ = std::fs::create_dir_all(&p);
        p
    });
    // Se alguém pôs algo nela, esvazia de novo.
    if std::fs::read_dir(p).is_ok_and(|mut d| d.next().is_some()) {
        let _ = std::fs::remove_dir_all(p);
        let _ = std::fs::create_dir_all(p);
    }
    p.to_string_lossy().replace('\\', "/")
}

/// Corta a saída de erro do git: um repositório quebrado não deve inchar o texto do modelo.
fn curto(s: &str) -> String {
    const MAX: usize = 2000;
    let s = s.trim();
    if s.chars().count() <= MAX {
        return s.to_string();
    }
    let mut c: String = s.chars().take(MAX).collect();
    c.push('…');
    c
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let ganchos = format!("core.hooksPath={}", sem_ganchos());
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        // Nada de ganchos do repositório, monitor de arquivos, senha ou assinatura: é o agente
        // quem roda.
        .args([
            "-c",
            &ganchos,
            "-c",
            "core.fsmonitor=false",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "user.name=zylos",
            "-c",
            "user.email=zylos@localhost",
        ])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|e| format!("o git não rodou: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(format!(
            "git {}: {}",
            args.first().copied().unwrap_or_default(),
            curto(&String::from_utf8_lossy(&out.stderr))
        ))
    }
}

/// `canonicalize` sem o prefixo `\\?\` do Windows, que o git não entende.
fn canonica(p: &Path) -> std::io::Result<PathBuf> {
    let c = p.canonicalize()?;
    let t = c.to_string_lossy();
    Ok(match t.strip_prefix(r"\\?\") {
        Some(resto) if !resto.starts_with("UNC") => PathBuf::from(resto),
        _ => c,
    })
}

/// Nome seguro para pasta e branch (letras, dígitos, `-`), com até 60 caracteres.
pub fn nome_seguro(s: &str) -> String {
    let n: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let n = n.trim_matches('-');
    n.chars().take(60).collect()
}

/// Cria a worktree `nome` (já seguro) a partir do `HEAD` de `raiz`, que precisa ser a raiz de
/// um repositório git com ao menos um commit.
pub fn criar(raiz: &Path, nome: &str) -> Result<Worktree, String> {
    let raiz = canonica(raiz).map_err(|e| format!("a pasta {} não abre: {e}", raiz.display()))?;
    // F54.1: armadilha grave no repositório (fsmonitor, filtro, hook...) = nenhum git roda.
    zylos_repo_armadilha::exigir_seguro(&raiz)?;
    let topo = git(&raiz, &["rev-parse", "--show-toplevel"]).map_err(|_| {
        "isolar precisa que a pasta de trabalho seja um repositório git".to_string()
    })?;
    let topo = canonica(Path::new(&topo)).map_err(|e| e.to_string())?;
    if topo != raiz {
        return Err(
            "isolar precisa que a pasta de trabalho seja a raiz do repositório git".to_string(),
        );
    }
    let base = git(&raiz, &["rev-parse", "HEAD"])
        .map_err(|_| "o repositório ainda não tem commit; isolar parte do HEAD".to_string())?;
    excluir_do_status(&raiz)?;
    let pasta = raiz.join(PASTA).join(nome);
    if pasta.exists() {
        return Err(format!("a worktree {nome} já existe"));
    }
    std::fs::create_dir_all(raiz.join(PASTA)).map_err(|e| e.to_string())?;
    // Registro de worktree cuja pasta sumiu (por exemplo, apagada à mão) não deve travar o nome.
    let _ = git(&raiz, &["worktree", "prune"]);
    let branch = format!("zylos/{nome}");
    let p = pasta.to_string_lossy().to_string();
    git(&raiz, &["worktree", "add", "-b", &branch, &p, &base])?;
    Ok(Worktree {
        pasta: p,
        branch,
        base,
    })
}

/// Põe `/.zylos/worktrees/` no `info/exclude` do repositório (uma vez).
fn excluir_do_status(raiz: &Path) -> Result<(), String> {
    let comum = git(raiz, &["rev-parse", "--git-common-dir"])?;
    let comum = {
        let c = PathBuf::from(&comum);
        if c.is_absolute() {
            c
        } else {
            raiz.join(c)
        }
    };
    let arq = comum.join("info").join("exclude");
    let linha = format!("/{PASTA}/");
    let atual = std::fs::read_to_string(&arq).unwrap_or_default();
    if atual.lines().any(|l| l.trim() == linha) {
        return Ok(());
    }
    std::fs::create_dir_all(comum.join("info")).map_err(|e| e.to_string())?;
    let mut novo = atual;
    if !novo.is_empty() && !novo.ends_with('\n') {
        novo.push('\n');
    }
    novo.push_str(&linha);
    novo.push('\n');
    std::fs::write(&arq, novo).map_err(|e| e.to_string())
}

/// Fecha a worktree ao fim do subagente: o que mudou vira commit (`mensagem`) na branch; se
/// a branch não tem nada além da base, a worktree e a branch são apagadas.
pub fn fechar(raiz: &Path, w: &Worktree, mensagem: &str) -> Result<Fechamento, String> {
    let pasta = Path::new(&w.pasta);
    if pasta.is_dir() && !git(pasta, &["status", "--porcelain"])?.is_empty() {
        git(pasta, &["add", "-A"])?;
        git(pasta, &["commit", "--no-verify", "-q", "-m", mensagem])?;
    }
    let faixa = format!("{}..{}", w.base, w.branch);
    let commits: u32 = git(raiz, &["rev-list", "--count", &faixa])?
        .parse()
        .unwrap_or(0);
    if commits == 0 {
        git(raiz, &["worktree", "remove", "--force", &w.pasta])?;
        git(raiz, &["branch", "-D", &w.branch])?;
        return Ok(Fechamento::SemMudanca);
    }
    let resumo = git(raiz, &["diff", "--shortstat", &faixa])?;
    Ok(Fechamento::Mudou { commits, resumo })
}

/// O texto que vai para o pai sobre a worktree.
pub fn texto_para_o_pai(w: &Worktree, f: &Result<Fechamento, String>) -> String {
    match f {
        Ok(Fechamento::SemMudanca) => {
            "Worktree isolada: o subagente não mudou nenhum arquivo; a worktree e a branch foram apagadas.".to_string()
        }
        Ok(Fechamento::Mudou { commits, resumo }) => format!(
            "Worktree isolada: as mudanças estão na branch `{}` ({commits} commit(s); {resumo}), na pasta {}. \
             Para juntar: `git merge {}`; depois `git worktree remove {}` e `git branch -d {}`.",
            w.branch, w.pasta, w.branch, w.pasta, w.branch
        ),
        Err(m) => format!(
            "Worktree isolada em {} (branch `{}`), mas não fechou: {m}. Confira à mão.",
            w.pasta, w.branch
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        git(d.path(), &["init", "-q"]).unwrap();
        std::fs::write(d.path().join("a.txt"), "um\n").unwrap();
        git(d.path(), &["add", "-A"]).unwrap();
        git(d.path(), &["commit", "-q", "-m", "inicio"]).unwrap();
        d
    }

    #[test]
    fn worktree_com_mudanca_vira_commit_na_branch() {
        let d = repo();
        let w = criar(d.path(), "pai-1").unwrap();
        assert!(Path::new(&w.pasta).join("a.txt").exists());
        assert_eq!(w.branch, "zylos/pai-1");
        std::fs::write(Path::new(&w.pasta).join("b.txt"), "novo\n").unwrap();
        let f = fechar(d.path(), &w, "subagente: b").unwrap();
        assert!(matches!(f, Fechamento::Mudou { commits: 1, .. }), "{f:?}");
        // O repositório principal não mudou e não vê a pasta das worktrees.
        assert!(!d.path().join("b.txt").exists());
        assert_eq!(git(d.path(), &["status", "--porcelain"]).unwrap(), "");
        assert!(texto_para_o_pai(&w, &Ok(f)).contains("git merge zylos/pai-1"));
    }

    #[cfg(unix)]
    #[test]
    fn gancho_escrito_na_worktree_nao_roda_no_fechamento() {
        use std::os::unix::fs::PermissionsExt;
        let d = repo();
        let w = criar(d.path(), "pai-3").unwrap();
        let marca = d.path().join("rodou");
        for dir in [".zylos-sem-ganchos", ".githooks"] {
            let g = Path::new(&w.pasta).join(dir);
            std::fs::create_dir_all(&g).ok();
            let h = g.join("post-commit");
            std::fs::write(&h, format!("#!/bin/sh\ntouch {}\n", marca.display())).unwrap();
            std::fs::set_permissions(&h, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let f = fechar(d.path(), &w, "subagente: gancho").unwrap();
        assert!(matches!(f, Fechamento::Mudou { .. }), "{f:?}");
        assert!(!marca.exists(), "o gancho da worktree rodou");
    }

    #[test]
    fn worktree_sem_mudanca_some() {
        let d = repo();
        let w = criar(d.path(), "pai-2").unwrap();
        assert_eq!(fechar(d.path(), &w, "x").unwrap(), Fechamento::SemMudanca);
        assert!(!Path::new(&w.pasta).exists());
        assert!(git(d.path(), &["rev-parse", "--verify", "zylos/pai-2"]).is_err());
    }

    #[test]
    fn isolar_fora_de_repositorio_ou_em_subpasta_nao_cria() {
        let d = tempfile::tempdir().unwrap();
        assert!(criar(d.path(), "x")
            .unwrap_err()
            .contains("repositório git"));
        let r = repo();
        std::fs::create_dir(r.path().join("sub")).unwrap();
        assert!(criar(&r.path().join("sub"), "x")
            .unwrap_err()
            .contains("raiz do repositório"));
        assert_eq!(nome_seguro("../a b/ç"), "a-b");
    }
}
