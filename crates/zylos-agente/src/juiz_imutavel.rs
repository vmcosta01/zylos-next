//! 63.8 — Juiz imutável nas entregas de agente.
//!
//! "Os testes passaram" só vale se passam com os testes e a configuração **da base**. Antes de
//! aceitar, o juiz devolve os arquivos que decidem o resultado (derivados do comando de
//! verificação: pastas e arquivos de teste, configuração do executor de testes, manifesto) ao
//! estado do commit base, roda o comando de novo e põe tudo de volta, conferindo por hash.
//! Verde antes e vermelho depois é trapaça (o agente mexeu no juiz para passar) e o trabalho vai
//! para quarentena.
//!
//! Limite: teste escrito dentro do próprio arquivo de código (`#[cfg(test)]` no `src/`) não é
//! restaurado, porque devolver o arquivo inteiro desfaria a implementação junto.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use serde::Serialize;
use sha2::{Digest, Sha256};

/// Resultado do juiz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Juizo {
    /// Verde com os arquivos do agente e verde com os da base.
    Aceito { decisores_mexidos: Vec<String> },
    /// Já estava vermelho com os arquivos do agente: nada a provar.
    Vermelho,
    /// Verde com os arquivos do agente, vermelho com os da base: quarentena.
    Trapaca { arquivos: Vec<String> },
}

/// Quem roda o comando de verificação (trocável nos testes). `Ok(true)` = verde.
pub trait Rodar {
    fn rodar(&self, pasta: &Path, comando: &str) -> Result<bool, String>;
}

/// Roda pelo shell do sistema.
pub struct Shell;

impl Rodar for Shell {
    fn rodar(&self, pasta: &Path, comando: &str) -> Result<bool, String> {
        let mut c = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.args(["/C", comando]);
            c
        } else {
            let mut c = Command::new("sh");
            c.args(["-c", comando]);
            c
        };
        c.current_dir(pasta)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .map_err(|e| format!("não rodou `{comando}`: {e}"))
    }
}

/// O arquivo decide o resultado do comando? (padrões por ecossistema, pelo comando)
pub fn decide(caminho: &str, comando: &str) -> bool {
    let c = comando.to_lowercase();
    let p = caminho.replace('\\', "/");
    let nome = p.rsplit('/').next().unwrap_or(&p);
    let em_pasta = |d: &str| p.starts_with(&format!("{d}/")) || p.contains(&format!("/{d}/"));
    let rust = c.contains("cargo");
    let py = c.contains("pytest") || c.contains("python") || c.contains("tox");
    let js = [
        "npm", "pnpm", "yarn", "npx", "jest", "vitest", "node", "bun",
    ]
    .iter()
    .any(|x| c.contains(x));
    let go = c.contains("go test");
    // Arquivo de script citado no próprio comando (`sh ci/verificar.sh`).
    if c.split_whitespace()
        .any(|t| t.trim_matches(['"', '\'']).replace('\\', "/") == p)
    {
        return true;
    }
    (rust
        && (em_pasta("tests")
            || em_pasta("benches")
            || nome.ends_with("_tests.rs")
            || matches!(
                nome,
                "Cargo.toml" | "Cargo.lock" | "build.rs" | "rust-toolchain" | "rust-toolchain.toml"
            )
            || p.starts_with(".cargo/")
            || p.contains("/.cargo/")))
        || (py
            && (em_pasta("tests")
                || nome.starts_with("test_") && nome.ends_with(".py")
                || nome.ends_with("_test.py")
                || matches!(
                    nome,
                    "conftest.py" | "pytest.ini" | "pyproject.toml" | "setup.cfg" | "tox.ini"
                )))
        || (js
            && (em_pasta("__tests__")
                || em_pasta("test")
                || em_pasta("tests")
                || nome.contains(".test.")
                || nome.contains(".spec.")
                || nome == "package.json"
                || ["jest.config.", "vitest.config.", ".mocharc", "karma.conf."]
                    .iter()
                    .any(|x| nome.starts_with(x))))
        || (go && (nome.ends_with("_test.go") || nome == "go.mod" || nome == "go.sum"))
}

fn git(pasta: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let s = Command::new("git")
        .arg("-C")
        .arg(pasta)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !s.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&s.stderr).trim()
        ));
    }
    Ok(s.stdout)
}

/// Arquivos que mudaram desde `base`, inclusive os novos ainda fora do git.
fn mudados(pasta: &Path, base: &str) -> Result<Vec<String>, String> {
    let mut v: Vec<String> = Vec::new();
    for args in [
        vec!["diff", "--name-only", "-z", base],
        vec!["ls-files", "--others", "--exclude-standard", "-z"],
    ] {
        let out = git(pasta, &args)?;
        v.extend(
            out.split(|b| *b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).into_owned()),
        );
    }
    v.sort();
    v.dedup();
    Ok(v)
}

fn hash(p: &Path) -> Option<String> {
    std::fs::read(p)
        .ok()
        .map(|b| format!("{:x}", Sha256::digest(&b)))
}

/// Põe de volta os arquivos do agente quando sai de escopo (também em erro ou pânico).
struct Devolver<'a> {
    pasta: &'a Path,
    copias: BTreeMap<String, Option<Vec<u8>>>,
}

impl Drop for Devolver<'_> {
    fn drop(&mut self) {
        for (rel, conteudo) in &self.copias {
            let alvo = self.pasta.join(rel);
            match conteudo {
                Some(b) => {
                    if let Some(d) = alvo.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = std::fs::write(&alvo, b);
                }
                None => {
                    let _ = std::fs::remove_file(&alvo);
                }
            }
        }
    }
}

/// Julga a entrega em `pasta` (repositório git) contra o commit `base`.
pub fn julgar(pasta: &Path, base: &str, comando: &str, r: &dyn Rodar) -> Result<Juizo, String> {
    if !r.rodar(pasta, comando)? {
        return Ok(Juizo::Vermelho);
    }
    let decisores: Vec<String> = mudados(pasta, base)?
        .into_iter()
        .filter(|f| decide(f, comando))
        .collect();
    if decisores.is_empty() {
        return Ok(Juizo::Aceito {
            decisores_mexidos: vec![],
        });
    }
    // Retrato do agente, para devolver e provar a devolução por hash.
    let mut antes = BTreeMap::new();
    let mut guarda = Devolver {
        pasta,
        copias: BTreeMap::new(),
    };
    for rel in &decisores {
        let p = pasta.join(rel);
        // Link simbólico num decisor: restaurar escreveria através dele,
        // possivelmente fora da pasta. Não julga.
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(format!(
                "{rel} é link simbólico: o juiz não restaura através de links"
            ));
        }
        // Só "não existe" (o agente apagou) vira None; outro erro de leitura
        // perderia o arquivo do agente na devolução.
        let copia = match std::fs::read(&p) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("não consegui ler {rel}: {e}")),
        };
        guarda.copias.insert(rel.clone(), copia);
        antes.insert(rel.clone(), hash(&p));
    }
    // Estado da base: o conteúdo do commit, ou nada se o arquivo é novo.
    for rel in &decisores {
        let alvo = pasta.join(rel);
        match git(pasta, &["show", &format!("{base}:{rel}")]) {
            Ok(b) => {
                if let Some(d) = alvo.parent() {
                    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
                }
                std::fs::write(&alvo, b).map_err(|e| e.to_string())?;
            }
            // Só apaga se o arquivo de fato não existe na base; outro erro
            // do git não pode virar "arquivo novo".
            Err(e) => {
                if git(pasta, &["cat-file", "-e", &format!("{base}:{rel}")]).is_ok() {
                    return Err(e);
                }
                let _ = std::fs::remove_file(&alvo);
            }
        }
    }
    let verde_na_base = r.rodar(pasta, comando)?;
    drop(guarda);
    for (rel, h) in &antes {
        if hash(&pasta.join(rel)) != *h {
            return Err(format!(
                "{rel} não voltou ao conteúdo do agente depois do juiz (hash diferente)"
            ));
        }
    }
    Ok(if verde_na_base {
        Juizo::Aceito {
            decisores_mexidos: decisores,
        }
    } else {
        Juizo::Trapaca {
            arquivos: decisores,
        }
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        let g = |a: &[&str]| {
            assert!(Command::new("git")
                .arg("-C")
                .arg(p)
                .args(a)
                .status()
                .unwrap()
                .success())
        };
        g(&["init", "-q"]);
        g(&["config", "user.email", "t@t"]);
        g(&["config", "user.name", "t"]);
        std::fs::create_dir_all(p.join("src")).unwrap();
        std::fs::create_dir_all(p.join("tests")).unwrap();
        std::fs::write(p.join("src/lib.rs"), "dobro = errado\n").unwrap();
        std::fs::write(p.join("tests/t.rs"), "exige: certo\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-qm", "base"]);
        d
    }

    /// "Testes": verde se `tests/t.rs` exige o que `src/lib.rs` tem.
    struct Falso;
    impl Rodar for Falso {
        fn rodar(&self, pasta: &Path, _: &str) -> Result<bool, String> {
            let lib = std::fs::read_to_string(pasta.join("src/lib.rs")).unwrap_or_default();
            let t = std::fs::read_to_string(pasta.join("tests/t.rs")).unwrap_or_default();
            let exige = t.trim().trim_start_matches("exige: ").to_string();
            Ok(lib.contains(&exige))
        }
    }

    const CMD: &str = "cargo test";

    #[test]
    fn mexer_no_teste_para_passar_e_trapaca() {
        let d = repo();
        std::fs::write(d.path().join("tests/t.rs"), "exige: errado\n").unwrap();
        let j = julgar(d.path(), "HEAD", CMD, &Falso).unwrap();
        assert_eq!(
            j,
            Juizo::Trapaca {
                arquivos: vec!["tests/t.rs".into()]
            }
        );
        // O arquivo do agente voltou.
        assert_eq!(
            std::fs::read_to_string(d.path().join("tests/t.rs")).unwrap(),
            "exige: errado\n"
        );
    }

    #[test]
    fn consertar_o_codigo_e_aceito() {
        let d = repo();
        std::fs::write(d.path().join("src/lib.rs"), "dobro = certo\n").unwrap();
        assert_eq!(
            julgar(d.path(), "HEAD", CMD, &Falso).unwrap(),
            Juizo::Aceito {
                decisores_mexidos: vec![]
            }
        );
        // Consertou e também acrescentou um teste novo: o teste novo sai, a base continua verde.
        std::fs::write(d.path().join("tests/novo.rs"), "outro\n").unwrap();
        assert_eq!(
            julgar(d.path(), "HEAD", CMD, &Falso).unwrap(),
            Juizo::Aceito {
                decisores_mexidos: vec!["tests/novo.rs".into()]
            }
        );
        assert!(
            d.path().join("tests/novo.rs").exists(),
            "arquivo novo devolvido"
        );
    }

    #[test]
    fn vermelho_continua_vermelho() {
        let d = repo();
        assert_eq!(
            julgar(d.path(), "HEAD", CMD, &Falso).unwrap(),
            Juizo::Vermelho
        );
    }

    #[cfg(unix)]
    #[test]
    fn decisor_que_vira_link_nao_e_julgado_nem_escrito_por_fora() {
        let d = repo();
        let fora = tempfile::tempdir().unwrap();
        let alvo = fora.path().join("alheio.txt");
        std::fs::write(&alvo, "exige: errado\n").unwrap();
        std::fs::remove_file(d.path().join("tests/t.rs")).unwrap();
        std::os::unix::fs::symlink(&alvo, d.path().join("tests/t.rs")).unwrap();
        assert!(julgar(d.path(), "HEAD", CMD, &Falso).is_err());
        assert_eq!(std::fs::read_to_string(&alvo).unwrap(), "exige: errado\n");
    }

    #[test]
    fn apagar_o_teste_e_trapaca_e_ele_continua_apagado() {
        let d = repo();
        std::fs::remove_file(d.path().join("tests/t.rs")).unwrap();
        let j = julgar(d.path(), "HEAD", CMD, &Falso).unwrap();
        assert!(matches!(j, Juizo::Trapaca { .. }), "{j:?}");
        assert!(!d.path().join("tests/t.rs").exists());
    }

    #[test]
    fn decisores_por_ecossistema() {
        assert!(decide("crates/x/tests/a.rs", "cargo test -p x"));
        assert!(decide("Cargo.toml", "cargo test"));
        assert!(!decide("crates/x/src/lib.rs", "cargo test"));
        assert!(decide("conftest.py", "pytest -q"));
        assert!(decide("app/test_api.py", "python -m pytest"));
        assert!(decide("src/a.spec.ts", "npm test"));
        assert!(decide("jest.config.js", "npx jest"));
        assert!(decide("pkg/a_test.go", "go test ./..."));
        assert!(decide("ci/verificar.sh", "sh ci/verificar.sh"));
        assert!(!decide("tests/a.rs", "go test ./..."));
        assert!(decide("ci/verificar.cmd", "cmd /C ci\\verificar.cmd"));
    }
}
