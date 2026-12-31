//! Worktree por conversa (F31 31.8): cada conversa de um projeto ligado a um repositório git
//! trabalha numa cópia própria (`git worktree`), num ramo só dela, e assim duas conversas
//! não pisam nos arquivos uma da outra. A cópia fica na pasta do projeto
//! (`<empresa>/worktrees/<id>`); concluir uma conversa sem mudança apaga a cópia e o ramo.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A cópia de trabalho de uma conversa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeConversa {
    /// O repositório de onde a cópia saiu.
    pub repo: PathBuf,
    /// A pasta da cópia.
    pub pasta: PathBuf,
    /// O ramo só desta conversa.
    pub ramo: String,
    /// O commit de onde a cópia partiu.
    pub base: String,
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let s = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git não rodou: {e}"))?;
    if s.status.success() {
        Ok(String::from_utf8_lossy(&s.stdout).trim().to_string())
    } else {
        Err(format!(
            "git {} falhou: {}",
            args.first().unwrap_or(&""),
            String::from_utf8_lossy(&s.stderr).trim()
        ))
    }
}

/// O primeiro repositório git (com pelo menos um commit) entre as pastas do projeto.
pub fn repositorio(pastas: &[PathBuf]) -> Option<PathBuf> {
    pastas.iter().find_map(|p| {
        let topo = git(p, &["rev-parse", "--show-toplevel"]).ok()?;
        git(p, &["rev-parse", "--verify", "HEAD"]).ok()?;
        Some(PathBuf::from(topo))
    })
}

/// O ramo da conversa `id` do projeto `projeto`.
pub fn ramo_da(projeto: &str, id: u64) -> String {
    format!("zylos/{projeto}/conversa-{id}")
}

/// Cria a cópia em `pasta` a partir do HEAD de `repo`, no ramo `ramo`. Se o ramo já existe
/// (uma cópia apagada à mão), a cópia volta nele.
pub fn criar(repo: &Path, pasta: &Path, ramo: &str) -> Result<WorktreeConversa, String> {
    criar_de(repo, pasta, ramo, &[])
}

fn ramo_existe(repo: &Path, ramo: &str) -> bool {
    git(
        repo,
        &["rev-parse", "--verify", &format!("refs/heads/{ramo}")],
    )
    .is_ok()
}

/// Como [`criar`], mas um ramo novo nasce com o trabalho de `origens` (as conversas que esta
/// continua): parte do HEAD e junta o ramo de cada uma. Origem cujo ramo já foi apagado
/// (terminou sem mudanças) não conta; origem com mudança sem commit é erro, porque a cópia
/// nova sairia sem ela.
pub fn criar_de(
    repo: &Path,
    pasta: &Path,
    ramo: &str,
    origens: &[WorktreeConversa],
) -> Result<WorktreeConversa, String> {
    if let Some(d) = pasta.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let destino = pasta.to_string_lossy().to_string();
    // Registro de uma cópia apagada à mão (ou que caiu no meio) impede o `worktree add`.
    let _ = git(repo, &["worktree", "prune"]);
    let copia = |base: String| WorktreeConversa {
        repo: repo.to_path_buf(),
        pasta: pasta.to_path_buf(),
        ramo: ramo.to_string(),
        base,
    };
    if ramo_existe(repo, ramo) {
        // Ramo de uma cópia anterior desta conversa: a base é onde ele saiu do HEAD, para que
        // um ramo sem commit próprio conte como sem mudanças e um com trabalho continue
        // guardado.
        let base = git(repo, &["merge-base", "HEAD", ramo])?;
        git(repo, &["worktree", "add", &destino, ramo])?;
        return Ok(copia(base));
    }
    let mut ramos = Vec::new();
    for o in origens.iter().filter(|o| ramo_existe(repo, &o.ramo)) {
        if o.existe() && o.tem_sem_commit()? {
            return Err(format!(
                "a cópia do ramo {} tem mudanças sem commit",
                o.ramo
            ));
        }
        ramos.push(o.ramo.as_str());
    }
    git(repo, &["worktree", "add", "-b", ramo, &destino, "HEAD"])?;
    for origem in ramos {
        let junta = [
            "-c",
            "user.name=Agente Zylos",
            "-c",
            "user.email=agente@zylos.local",
            "merge",
            "-q",
            "--no-edit",
            origem,
        ];
        if git(pasta, &junta).is_err() {
            let _ = git(repo, &["worktree", "remove", "--force", &destino]);
            let _ = git(repo, &["branch", "-D", ramo]);
            return Err(format!(
                "o ramo {origem} dá conflito com o que já está na cópia"
            ));
        }
    }
    Ok(copia(git(pasta, &["rev-parse", "HEAD"])?))
}

impl WorktreeConversa {
    /// A cópia ainda existe no disco.
    pub fn existe(&self) -> bool {
        self.pasta.join(".git").exists()
    }

    /// Há arquivo mudado que não está em commit.
    pub fn tem_sem_commit(&self) -> Result<bool, String> {
        Ok(!git(&self.pasta, &["status", "--porcelain"])?.is_empty())
    }

    /// Sem arquivo mudado e sem commit além da base.
    pub fn sem_mudancas(&self) -> Result<bool, String> {
        let head = git(&self.pasta, &["rev-parse", "HEAD"])?;
        Ok(!self.tem_sem_commit()? && head == self.base)
    }

    /// Apaga a cópia e o ramo. Só use quando [`Self::sem_mudancas`].
    pub fn remover(&self) -> Result<(), String> {
        let destino = self.pasta.to_string_lossy().to_string();
        git(&self.repo, &["worktree", "remove", "--force", &destino])?;
        git(&self.repo, &["branch", "-D", &self.ramo]).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_de_teste(d: &Path) -> PathBuf {
        let r = d.join("app");
        std::fs::create_dir_all(&r).unwrap();
        for a in [
            &["init", "-q", "-b", "main"][..],
            &["config", "user.email", "t@t"],
            &["config", "user.name", "t"],
        ] {
            git(&r, a).unwrap();
        }
        std::fs::write(r.join("a.txt"), "1").unwrap();
        git(&r, &["add", "."]).unwrap();
        git(&r, &["commit", "-qm", "c"]).unwrap();
        r
    }

    #[test]
    fn cria_reconhece_mudanca_e_remove() {
        let d = tempfile::tempdir().unwrap();
        // Pasta sem git não serve; a de dentro do repositório leva ao topo.
        let solta = d.path().join("solta");
        std::fs::create_dir_all(&solta).unwrap();
        assert_eq!(repositorio(std::slice::from_ref(&solta)), None);
        let r = repo_de_teste(d.path());
        std::fs::create_dir_all(r.join("src")).unwrap();
        let topo = repositorio(&[solta, r.join("src")]).unwrap();
        assert_eq!(topo.canonicalize().unwrap(), r.canonicalize().unwrap());

        let w = criar(&r, &d.path().join("wt/1"), &ramo_da("site", 1)).unwrap();
        assert!(w.existe());
        assert_eq!(w.ramo, "zylos/site/conversa-1");
        assert!(w.sem_mudancas().unwrap());
        std::fs::write(w.pasta.join("b.txt"), "2").unwrap();
        assert!(!w.sem_mudancas().unwrap());
        std::fs::remove_file(w.pasta.join("b.txt")).unwrap();
        w.remover().unwrap();
        assert!(!w.existe());
        assert!(git(
            &r,
            &["rev-parse", "--verify", "refs/heads/zylos/site/conversa-1"]
        )
        .is_err());
    }

    #[test]
    fn copia_da_onda_seguinte_nasce_do_trabalho_das_anteriores() {
        let d = tempfile::tempdir().unwrap();
        let r = repo_de_teste(d.path());
        let wt = |n: u64| (d.path().join(format!("wt/{n}")), ramo_da("site", n));
        let feita = |n: u64, arquivo: &str, texto: &str| {
            let (pasta, ramo) = wt(n);
            let w = criar(&r, &pasta, &ramo).unwrap();
            std::fs::write(w.pasta.join(arquivo), texto).unwrap();
            git(&w.pasta, &["add", "."]).unwrap();
            git(&w.pasta, &["commit", "-qm", arquivo]).unwrap();
            w
        };
        let um = feita(1, "um.txt", "1");
        let dois = feita(2, "dois.txt", "2");
        let (pasta, ramo) = wt(3);
        let w = criar_de(&r, &pasta, &ramo, &[um.clone(), dois.clone()]).unwrap();
        assert!(w.pasta.join("um.txt").exists() && w.pasta.join("dois.txt").exists());
        assert!(
            w.sem_mudancas().unwrap(),
            "o que veio das origens não é dela"
        );

        // Mudança sem commit na origem, ou conflito entre as origens: erro, e nada fica.
        std::fs::write(um.pasta.join("solto.txt"), "x").unwrap();
        let (pasta, ramo) = wt(4);
        let e = criar_de(&r, &pasta, &ramo, std::slice::from_ref(&um)).unwrap_err();
        assert!(e.contains("sem commit"), "{e}");
        let tres = feita(5, "dois.txt", "outra");
        let e = criar_de(&r, &pasta, &ramo, &[dois, tres.clone()]).unwrap_err();
        assert!(e.contains("conflito"), "{e}");
        assert!(!pasta.exists() && !ramo_existe(&r, &ramo));

        // Origem que terminou sem ramo não atrapalha.
        tres.remover().unwrap();
        let w = criar_de(&r, &pasta, &ramo, &[tres]).unwrap();
        assert_eq!(w.base, git(&r, &["rev-parse", "HEAD"]).unwrap());
    }

    #[test]
    fn ramo_que_sobrou_recria_a_copia_com_a_base_certa() {
        let d = tempfile::tempdir().unwrap();
        let r = repo_de_teste(d.path());
        let ramo = ramo_da("site", 2);
        // Uma cópia anterior apagada à mão deixa o ramo e o registro do worktree.
        let w = criar(&r, &d.path().join("wt/2"), &ramo).unwrap();
        std::fs::remove_dir_all(&w.pasta).unwrap();
        // O projeto anda depois disso.
        std::fs::write(r.join("a.txt"), "2").unwrap();
        git(&r, &["commit", "-qam", "c2"]).unwrap();
        let w = criar(&r, &d.path().join("wt/2"), &ramo).unwrap();
        assert!(w.existe());
        // O ramo não tem commit próprio: conta como sem mudanças e pode ser apagado.
        assert!(w.sem_mudancas().unwrap());
        // Com um commit próprio no ramo, não.
        std::fs::write(w.pasta.join("b.txt"), "x").unwrap();
        git(&w.pasta, &["add", "."]).unwrap();
        git(&w.pasta, &["commit", "-qm", "b"]).unwrap();
        assert!(!w.sem_mudancas().unwrap());
    }
}
