use std::path::PathBuf;
use std::process::Command;

/// Operações git locais usadas pelo experimento.
pub trait Repositorio {
    /// Diz se a árvore de trabalho está limpa.
    fn limpo(&self) -> Result<bool, String>;
    /// Nome do ramo atual.
    fn ramo_atual(&self) -> Result<String, String>;
    /// Cria e entra num ramo novo.
    fn criar_ramo(&self, nome: &str) -> Result<(), String>;
    /// Faz `add -A` + commit e devolve o sha curto.
    fn commitar(&self, mensagem: &str) -> Result<String, String>;
    /// Desfaz o último commit (reset --hard HEAD~1).
    fn desfazer_ultimo(&self) -> Result<(), String>;
    /// Descarta toda mudança e arquivo não rastreado.
    fn descartar(&self) -> Result<(), String>;
}

/// Repositório git real num diretório local.
#[derive(Debug, Clone)]
pub struct GitLocal {
    /// Raiz do repositório.
    pub raiz: PathBuf,
}

impl GitLocal {
    fn git(&self, args: &[&str]) -> Result<String, String> {
        let saida = Command::new("git")
            .arg("-C")
            .arg(&self.raiz)
            .args([
                "-c",
                "user.name=zylos-experimento",
                "-c",
                "user.email=experimento@zylos.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.autocrlf=false",
                "-c",
                "core.quotepath=off",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|e| format!("não deu para rodar o git ({e}); instale o git"))?;
        if !saida.status.success() {
            return Err(format!(
                "git {} falhou: {}",
                args.join(" "),
                String::from_utf8_lossy(&saida.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&saida.stdout).into_owned())
    }
}

impl Repositorio for GitLocal {
    fn limpo(&self) -> Result<bool, String> {
        Ok(self.git(&["status", "--porcelain"])?.trim().is_empty())
    }

    fn ramo_atual(&self) -> Result<String, String> {
        let saida = self.git(&["rev-parse", "--abbrev-ref", "HEAD"])?;
        Ok(saida.trim().to_string())
    }

    fn criar_ramo(&self, nome: &str) -> Result<(), String> {
        if nome.starts_with('-') || nome.contains(' ') {
            return Err(format!("nome de ramo inválido: {nome}"));
        }
        self.git(&["checkout", "-b", nome]).map(|_| ())
    }

    fn commitar(&self, mensagem: &str) -> Result<String, String> {
        self.git(&["add", "-A"])?;
        self.git(&["commit", "--no-verify", "-m", mensagem])?;
        let sha = self.git(&["rev-parse", "--short", "HEAD"])?;
        Ok(sha.trim().to_string())
    }

    fn desfazer_ultimo(&self) -> Result<(), String> {
        self.git(&["reset", "--hard", "HEAD~1"]).map(|_| ())
    }

    fn descartar(&self) -> Result<(), String> {
        self.git(&["reset", "--hard", "HEAD"])?;
        self.git(&["clean", "-fd"]).map(|_| ())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::tempdir;

    fn tem_git() -> bool {
        Command::new("git").arg("--version").output().is_ok()
    }

    fn repo_novo() -> (tempfile::TempDir, GitLocal) {
        let raiz = tempdir().unwrap();
        let git = GitLocal {
            raiz: raiz.path().to_path_buf(),
        };
        let saida = Command::new("git")
            .arg("init")
            .arg("-b")
            .arg("master")
            .arg(git.raiz.join("."))
            .output()
            .unwrap();
        assert!(saida.status.success(), "git init falhou");
        git.git(&["config", "user.name", "t"]).unwrap();
        git.git(&["config", "user.email", "t@t.invalid"]).unwrap();
        std::fs::write(git.raiz.join("a.txt"), "um\n").unwrap();
        (raiz, git)
    }

    #[test]
    fn ciclo_de_commit_e_desfazer() {
        if !tem_git() {
            return;
        }
        let (_raiz, git) = repo_novo();
        git.git(&["add", "-A"]).unwrap();
        git.git(&["commit", "-m", "inicial"]).unwrap();
        assert!(git.limpo().unwrap());
        assert_eq!(git.ramo_atual().unwrap(), "master");
        std::fs::write(git.raiz.join("a.txt"), "dois\n").unwrap();
        assert!(!git.limpo().unwrap());
        let sha = git.commitar("troca").unwrap();
        assert!(!sha.is_empty());
        assert!(git.limpo().unwrap());
        git.desfazer_ultimo().unwrap();
        assert_eq!(
            std::fs::read_to_string(git.raiz.join("a.txt")).unwrap(),
            "um\n"
        );
    }

    #[test]
    fn descartar_limpa_tudo() {
        if !tem_git() {
            return;
        }
        let (_raiz, git) = repo_novo();
        git.git(&["add", "-A"]).unwrap();
        git.git(&["commit", "-m", "inicial"]).unwrap();
        std::fs::write(git.raiz.join("a.txt"), "mudou\n").unwrap();
        std::fs::write(git.raiz.join("b.txt"), "novo\n").unwrap();
        git.descartar().unwrap();
        assert!(git.limpo().unwrap());
        assert_eq!(
            std::fs::read_to_string(git.raiz.join("a.txt")).unwrap(),
            "um\n"
        );
        assert!(!git.raiz.join("b.txt").exists());
    }

    #[test]
    fn cria_ramo_novo() {
        if !tem_git() {
            return;
        }
        let (_raiz, git) = repo_novo();
        git.git(&["add", "-A"]).unwrap();
        git.git(&["commit", "-m", "inicial"]).unwrap();
        git.criar_ramo("experimento").unwrap();
        assert_eq!(git.ramo_atual().unwrap(), "experimento");
    }
}
