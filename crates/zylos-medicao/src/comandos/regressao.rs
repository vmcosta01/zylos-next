//! Acha, no histórico do git, a versão que deixou um comando lento (F98.9).

use std::path::{Path, PathBuf};
use std::process::Command;

use zylos_medicao::disputa::{Amostra, Ate, Disputa, Passo, Vez};
use zylos_medicao::procura::{Achado, Procura};
use zylos_medicao::prova::{Parecer, Regras, Sentido};

use super::{comando, regras, semente, Leitura, Opcoes};

/// Uma compilação não passa disto.
const COMPILAR: std::time::Duration = std::time::Duration::from_secs(3600);

pub async fn rodar(mut o: Opcoes) -> Result<bool, String> {
    let repo = PathBuf::from(o.texto("--repo").unwrap_or_else(|| ".".into()));
    let (boa, lenta) = (o.exigir("--boa")?, o.exigir("--lenta")?);
    let preparar = o.comando("--preparar")?;
    let (regras, sentido) = regras(&mut o)?;
    let leitura = Leitura::das_opcoes(&mut o)?;
    o.fim()?;
    let versoes = versoes(&repo, &boa, &lenta)?;
    let mut procura = Procura::nova(versoes.len())?;

    let pasta = std::env::temp_dir().join(format!("zylos-regressao-{}", std::process::id()));
    let banca = Banca {
        boa: Copia::criar(&repo, pasta.join("boa"), &versoes[0])?,
        outra: Copia::criar(&repo, pasta.join("outra"), &versoes[versoes.len() - 1])?,
        preparar,
        comando: o.resto,
        leitura,
        regras,
        sentido,
    };
    banca.preparar(&banca.boa).await?;
    banca.preparar(&banca.outra).await?;
    if !banca.mais_lenta().await? {
        println!("não ficou provado que a versão lenta é mais lenta que a boa");
        return Ok(false);
    }
    while let Some(i) = procura.proxima() {
        let achado = banca.olhar(&versoes[i]).await?;
        println!("{}: {achado:?}", &versoes[i][..12]);
        procura.anotar(i, achado);
    }
    let suspeitas = &versoes[procura.suspeitas()];
    println!("a lentidão entrou aqui:");
    for s in suspeitas {
        print!(
            "  {}",
            git(&repo, &["log", "-1", "--format=%h %cs %s", s, "--"])?
        );
    }
    Ok(true)
}

/// As versões da linha principal, da boa à lenta.
fn versoes(repo: &Path, boa: &str, lenta: &str) -> Result<Vec<String>, String> {
    let sha = |rev: &str| {
        git(
            repo,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{rev}^{{commit}}"),
            ],
        )
        .map(|s| s.trim().to_string())
    };
    let (boa, lenta) = (sha(boa)?, sha(lenta)?);
    git(repo, &["merge-base", "--is-ancestor", &boa, &lenta])
        .map_err(|_| "a versão boa tem de vir antes da lenta no histórico".to_string())?;
    let meio = git(
        repo,
        &[
            "rev-list",
            "--reverse",
            "--first-parent",
            &format!("{boa}..{lenta}"),
        ],
    )?;
    let mut v = vec![boa];
    v.extend(meio.lines().map(str::to_string));
    Ok(v)
}

struct Banca {
    boa: Copia,
    outra: Copia,
    preparar: Option<Vec<String>>,
    comando: Vec<String>,
    leitura: Leitura,
    regras: Regras,
    sentido: Sentido,
}

impl Banca {
    /// Mede a versão contra a boa.
    async fn olhar(&self, sha: &str) -> Result<Achado, String> {
        git(&self.outra.pasta, &["reset", "--hard", sha])?;
        if self.preparar(&self.outra).await.is_err() || self.medir(&self.outra).await.is_err() {
            return Ok(Achado::NaoMede);
        }
        Ok(if self.mais_lenta().await? {
            Achado::Lenta
        } else {
            Achado::Boa
        })
    }

    async fn preparar(&self, c: &Copia) -> Result<(), String> {
        let Some(argv) = &self.preparar else {
            return Ok(());
        };
        let mut cmd = comando(&c.trocar(argv), &c.pasta)?;
        cmd.env("CARGO_TARGET_DIR", c.compilados());
        let s = zylos_processos::arvore::saida(cmd, COMPILAR).await?;
        if s.status.success() {
            return Ok(());
        }
        let erro = String::from_utf8_lossy(&s.stderr);
        Err(format!(
            "{} não compila: {}",
            c.pasta.display(),
            erro.lines().last().unwrap_or_default()
        ))
    }

    async fn medir(&self, c: &Copia) -> Result<Amostra, String> {
        self.leitura.medir(&c.trocar(&self.comando), &c.pasta).await
    }

    /// A outra é provadamente mais lenta: nos papéis da prova, a boa é a "mudança" que ganha dela.
    async fn mais_lenta(&self) -> Result<bool, String> {
        let mut d = Disputa::nova(self.regras, self.sentido, semente(), Ate::Decidir);
        loop {
            let copia = match d.vez() {
                Vez::Original => &self.outra,
                Vez::Mudanca => &self.boa,
            };
            if let Passo::Fim(c) = d.anotar(self.medir(copia).await?)? {
                return Ok(c.parecer == Parecer::Provada);
            }
        }
    }
}

/// Uma cópia do repositório numa versão. Some ao ser solta.
struct Copia {
    repo: PathBuf,
    pasta: PathBuf,
}

impl Copia {
    fn criar(repo: &Path, pasta: PathBuf, sha: &str) -> Result<Copia, String> {
        let p = pasta.to_string_lossy();
        git(repo, &["worktree", "add", "--detach", &p, sha])?;
        Ok(Copia {
            repo: repo.to_path_buf(),
            pasta,
        })
    }

    fn compilados(&self) -> PathBuf {
        self.pasta.join("target")
    }

    fn trocar(&self, argv: &[String]) -> Vec<String> {
        let pasta = self.compilados();
        argv.iter()
            .map(|a| a.replace("{compilados}", &pasta.to_string_lossy()))
            .collect()
    }
}

impl Drop for Copia {
    fn drop(&mut self) {
        let p = self.pasta.to_string_lossy();
        if let Err(e) = git(&self.repo, &["worktree", "remove", "--force", &p]) {
            eprintln!("aviso: a cópia {p} ficou para trás: {e}");
        }
        // Só sai se já estiver vazia.
        if let Some(mae) = self.pasta.parent() {
            let _ = std::fs::remove_dir(mae);
        }
    }
}

fn git(pasta: &Path, args: &[&str]) -> Result<String, String> {
    let s = Command::new("git")
        .arg("-C")
        .arg(pasta)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !s.status.success() {
        return Err(format!(
            "git {}: {}",
            args[0],
            String::from_utf8_lossy(&s.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&s.stdout).into_owned())
}
