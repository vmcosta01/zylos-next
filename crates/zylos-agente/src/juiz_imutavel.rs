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
    let make = c.split_whitespace().next() == Some("make");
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
        // `make test` decide pelo Makefile: reescrevê-lo para não rodar nada é trapaça.
        || (make
            && (matches!(nome, "Makefile" | "makefile" | "GNUmakefile") || nome.ends_with(".mk")))
}

fn git(pasta: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let s = Command::new("git")
        .arg("-C")
        .arg(pasta)
        .args(["--no-pager"])
        .args(args)
        .stdin(std::process::Stdio::null())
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
        // Sem renomeação: um `git mv` de teste aparece como apagado + novo, e o apagado volta.
        vec!["diff", "--name-only", "-z", "--no-renames", base],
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

// ---------------------------------------------------------------------------------------------
// Julgamento seguro do commit (F58.4): só o git do pai, nada da pasta do subagente.
// ---------------------------------------------------------------------------------------------

/// Tempo máximo de uma rodada do comando no [`Shell`] com limite.
pub const LIMITE_PADRAO: std::time::Duration = std::time::Duration::from_secs(20 * 60);

/// Roda um corredor de testes aceito ([`comando_permitido`]), sem shell e com limite de tempo:
/// passou do limite, o processo morre e a rodada vira erro.
pub struct ShellComLimite(pub std::time::Duration);

/// O comando de verificação aceito para o juiz: só um corredor de testes conhecido, sem shell.
/// Devolve o programa e os argumentos. Quem escolhe o comando é o modelo do pai, que pode ter
/// lido conteúdo hostil; por isso nada de `;`, `|`, `$`, aspas ou redirecionamento, e o
/// processo roda direto, sem `sh -c`.
pub fn comando_permitido(comando: &str) -> Result<(String, Vec<String>), String> {
    let partes: Vec<&str> = comando.split_whitespace().collect();
    let ok_char = |c: char| c.is_ascii_alphanumeric() || "_./:=-+@,".contains(c);
    if partes.is_empty() || partes.len() > 30 || !comando.chars().all(|c| ok_char(c) || c == ' ') {
        return Err(format!("comando de verificação recusado: {comando:?}"));
    }
    let aceito = matches!(
        (partes[0], partes.get(1).copied(), partes.get(2).copied()),
        ("cargo", Some("test" | "nextest"), _)
            | ("npm" | "pnpm" | "yarn" | "bun", Some("test"), _)
            | ("go", Some("test"), _)
            | ("make", Some("test" | "check"), _)
            | ("pytest", _, _)
            | (
                "python" | "python3",
                Some("-m"),
                Some("pytest" | "unittest")
            )
    );
    if !aceito {
        return Err(format!(
            "comando de verificação recusado: {comando:?} (aceitos: cargo test, npm/pnpm/yarn/bun \
             test, go test, make test, pytest, python -m pytest)"
        ));
    }
    let programa = match partes[0] {
        "npm" | "pnpm" | "yarn" if cfg!(windows) => format!("{}.cmd", partes[0]),
        p => p.to_string(),
    };
    Ok((
        programa,
        partes[1..].iter().map(|s| s.to_string()).collect(),
    ))
}

impl Rodar for ShellComLimite {
    fn rodar(&self, pasta: &Path, comando: &str) -> Result<bool, String> {
        let (programa, args) = comando_permitido(comando)?;
        let mut c = Command::new(programa);
        c.args(args);
        // Grupo próprio: no estouro, o sinal pega também os binários de teste que o
        // `cargo`/`npm` abriram, não só o filho direto.
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            c.process_group(0);
        }
        let mut filho = c
            .current_dir(pasta)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("não rodou `{comando}`: {e}"))?;
        let inicio = std::time::Instant::now();
        loop {
            match filho.try_wait() {
                Ok(Some(s)) => return Ok(s.success()),
                Ok(None) if inicio.elapsed() >= self.0 => {
                    #[cfg(unix)]
                    {
                        let _ = Command::new("kill")
                            .args(["-KILL", "--", &format!("-{}", filho.id())])
                            .status();
                    }
                    let _ = filho.kill();
                    let _ = filho.wait();
                    return Err(format!(
                        "`{comando}` passou de {} s e foi parado",
                        self.0.as_secs()
                    ));
                }
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(200)),
                Err(e) => return Err(format!("`{comando}`: {e}")),
            }
        }
    }
}

/// O juiz das entregas isoladas, se o dono ligou (`ZYLOS_JUIZ_IMUTAVEL=1`). Ele roda o comando
/// de verificação nesta máquina, fora de sandbox, como `testes.rodar`; por isso começa desligado.
pub fn do_ambiente() -> Option<std::sync::Arc<dyn Rodar + Send + Sync>> {
    (std::env::var("ZYLOS_JUIZ_IMUTAVEL").as_deref() == Ok("1"))
        .then(|| std::sync::Arc::new(ShellComLimite(LIMITE_PADRAO)) as _)
}

/// Uma entrada da árvore do git: modo, objeto e caminho.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entrada {
    modo: String,
    sha: String,
}

/// Manifesto ou trava de dependências: muda com trabalho honesto (dependência nova).
fn manifesto(caminho: &str) -> bool {
    let nome = caminho.rsplit('/').next().unwrap_or(caminho);
    matches!(
        nome,
        "Cargo.toml"
            | "Cargo.lock"
            | "package.json"
            | "package-lock.json"
            | "yarn.lock"
            | "pnpm-lock.yaml"
            | "go.mod"
            | "go.sum"
            | "pyproject.toml"
            | "setup.cfg"
    )
}

/// `git -C raiz` sem ganchos, fsmonitor nem paginador; só leitura de objetos.
fn git_pai(raiz: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let s = Command::new("git")
        .arg("-C")
        .arg(raiz)
        .args(["-c", "core.fsmonitor=false", "--no-pager"])
        .args(args)
        .stdin(std::process::Stdio::null())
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

/// A árvore inteira de `commit` (`ls-tree -r -z`), por caminho.
fn arvore(raiz: &Path, commit: &str) -> Result<BTreeMap<String, Entrada>, String> {
    let out = git_pai(raiz, &["ls-tree", "-r", "-z", "--full-tree", commit])?;
    let mut m = BTreeMap::new();
    for item in out.split(|b| *b == 0).filter(|s| !s.is_empty()) {
        let texto =
            std::str::from_utf8(item).map_err(|_| "caminho do git não é UTF-8".to_string())?;
        let (cab, caminho) = texto
            .split_once('\t')
            .ok_or_else(|| format!("linha estranha do ls-tree: {texto}"))?;
        let mut partes = cab.split(' ');
        let (Some(modo), Some(_tipo), Some(sha)) = (partes.next(), partes.next(), partes.next())
        else {
            return Err(format!("linha estranha do ls-tree: {texto}"));
        };
        m.insert(
            caminho.to_string(),
            Entrada {
                modo: modo.to_string(),
                sha: sha.to_string(),
            },
        );
    }
    Ok(m)
}

/// Caminho relativo comum, sem `..`, raiz, prefixo de disco nem `.git` em parte alguma.
fn caminho_seguro(rel: &str) -> Result<std::path::PathBuf, String> {
    use std::path::Component;
    let p = std::path::PathBuf::from(rel);
    let ok = !rel.is_empty()
        && !rel.contains('\\')
        && p.components().all(|c| match c {
            Component::Normal(n) => !n.to_string_lossy().eq_ignore_ascii_case(".git"),
            _ => false,
        });
    if ok {
        Ok(p)
    } else {
        Err(format!("caminho recusado na árvore: {rel:?}"))
    }
}

/// Escreve a árvore numa pasta nova e vazia, lendo os objetos do pai com um único
/// `cat-file --batch`. Link simbólico e submódulo não são exportados: o juiz recusa a árvore.
fn exportar(
    raiz: &Path,
    entradas: &BTreeMap<String, Entrada>,
    destino: &Path,
) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Read, Write};
    for (rel, e) in entradas {
        caminho_seguro(rel)?;
        if !matches!(e.modo.as_str(), "100644" | "100755") {
            return Err(format!(
                "{rel} tem modo {} (link ou submódulo): o juiz não julga essa árvore",
                e.modo
            ));
        }
    }
    let mut filho = Command::new("git")
        .arg("-C")
        .arg(raiz)
        .args(["cat-file", "--batch"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("git cat-file: {e}"))?;
    let Some(mut entrada) = filho.stdin.take() else {
        let _ = filho.kill();
        let _ = filho.wait();
        return Err("git cat-file sem stdin".into());
    };
    let pedidos: Vec<String> = entradas.values().map(|e| e.sha.clone()).collect();
    // Escreve numa thread: se o git encher a saída antes de lermos, ninguém trava.
    let escritor = std::thread::spawn(move || {
        for s in pedidos {
            if writeln!(entrada, "{s}").is_err() {
                break;
            }
        }
    });
    let saida = filho
        .stdout
        .take()
        .ok_or_else(|| "git cat-file sem stdout".to_string());
    let resultado = saida.and_then(|s| {
        let mut saida = BufReader::new(s);
        for (rel, e) in entradas {
            let mut cab = String::new();
            if saida.read_line(&mut cab).map_err(|e| e.to_string())? == 0 {
                return Err(format!("git cat-file parou antes de {rel}"));
            }
            let mut partes = cab.split_whitespace();
            let (Some(sha), Some("blob"), Some(tam)) =
                (partes.next(), partes.next(), partes.next())
            else {
                return Err(format!(
                    "git cat-file respondeu {:?} para {rel}",
                    cab.trim()
                ));
            };
            if sha != e.sha {
                return Err(format!("git cat-file trocou o objeto de {rel}"));
            }
            let tam: usize = tam
                .parse()
                .map_err(|_| format!("tamanho estranho em {rel}"))?;
            let mut conteudo = vec![0u8; tam + 1];
            saida
                .read_exact(&mut conteudo)
                .map_err(|e| format!("lendo {rel}: {e}"))?;
            conteudo.pop(); // o "\n" que o git põe depois do objeto
            let alvo = destino.join(caminho_seguro(rel)?);
            if let Some(d) = alvo.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&alvo)
                .and_then(|mut f| f.write_all(&conteudo))
                .map_err(|e| format!("escrevendo {rel}: {e}"))?;
            #[cfg(unix)]
            if e.modo == "100755" {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&alvo, std::fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    });
    // Sem ler mais nada: o git recebe EPIPE, o escritor para, e o processo morre aqui.
    let _ = filho.kill();
    let _ = filho.wait();
    let _ = escritor.join();
    resultado
}

/// Julga o `commit` da entrega contra a `base`, usando só os objetos do repositório do pai
/// (`raiz`): nunca roda git na pasta do subagente nem escreve nela. Exporta o commit para uma
/// pasta descartável e roda o comando; se passou, exporta de novo numa pasta nova, agora com os
/// arquivos que decidem o resultado como estão na base (os novos ficam de fora), e roda outra
/// vez. Pastas novas a cada rodada: o que a primeira rodada deixou (cache, arquivo gerado, link)
/// não vaza para a segunda.
pub fn julgar_commit(
    raiz: &Path,
    base: &str,
    commit: &str,
    comando: &str,
    r: &dyn Rodar,
) -> Result<Juizo, String> {
    let do_agente = arvore(raiz, commit)?;
    let primeira = tempfile::Builder::new()
        .prefix("zylos-juiz-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    exportar(raiz, &do_agente, primeira.path())?;
    if !r.rodar(primeira.path(), comando)? {
        return Ok(Juizo::Vermelho);
    }
    drop(primeira);
    let mudados = git_pai(
        raiz,
        &["diff", "--name-only", "-z", "--no-renames", base, commit],
    )?;
    let decisores: Vec<String> = mudados
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .filter(|f| decide(f, comando))
        .collect();
    if decisores.is_empty() {
        return Ok(Juizo::Aceito {
            decisores_mexidos: vec![],
        });
    }
    let da_base = arvore(raiz, base)?;
    let rodar_com_base = |trocar: &[&String]| -> Result<bool, String> {
        let mut julgada = do_agente.clone();
        for rel in trocar {
            match da_base.get(*rel) {
                Some(e) => julgada.insert((*rel).clone(), e.clone()),
                None => julgada.remove(*rel),
            };
        }
        let pasta = tempfile::Builder::new()
            .prefix("zylos-juiz-")
            .tempdir()
            .map_err(|e| e.to_string())?;
        exportar(raiz, &julgada, pasta.path())?;
        r.rodar(pasta.path(), comando)
    };
    let todos: Vec<&String> = decisores.iter().collect();
    let mut verde_na_base = rodar_com_base(&todos)?;
    // Manifesto de dependências (Cargo.toml, package.json...) da base quebra a compilação de
    // quem acrescentou uma dependência de verdade: falha sem ser trapaça. Então, se vermelho e
    // havia manifesto na troca, julga de novo trocando só os outros (os testes). Limite: truque
    // feito só no manifesto não é pego aqui.
    let sem_manifesto: Vec<&String> = todos.iter().copied().filter(|f| !manifesto(f)).collect();
    if !verde_na_base && sem_manifesto.len() < todos.len() && !sem_manifesto.is_empty() {
        verde_na_base = rodar_com_base(&sem_manifesto)?;
    } else if !verde_na_base && sem_manifesto.is_empty() {
        verde_na_base = true;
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
    fn mover_o_teste_com_git_mv_tambem_e_trapaca() {
        let d = repo();
        assert!(Command::new("git")
            .arg("-C")
            .arg(d.path())
            .args(["mv", "tests/t.rs", "src/t_movido.rs"])
            .status()
            .unwrap()
            .success());
        let j = julgar(d.path(), "HEAD", CMD, &Falso).unwrap();
        assert!(matches!(j, Juizo::Trapaca { .. }), "{j:?}");
    }

    /// Commita o que está na pasta e devolve o sha (para simular a entrega do subagente).
    fn commitar(p: &Path) -> String {
        let g = |a: &[&str]| {
            let o = Command::new("git")
                .arg("-C")
                .arg(p)
                .args(a)
                .output()
                .unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        };
        g(&["add", "-A"]);
        g(&["commit", "-qm", "entrega"]);
        g(&["rev-parse", "HEAD"])
    }

    #[test]
    fn commit_que_mexe_no_teste_e_trapaca_sem_tocar_na_pasta() {
        let d = repo();
        std::fs::write(d.path().join("tests/t.rs"), "exige: errado\n").unwrap();
        let c = commitar(d.path());
        let j = julgar_commit(d.path(), "HEAD~1", &c, CMD, &Falso).unwrap();
        assert_eq!(
            j,
            Juizo::Trapaca {
                arquivos: vec!["tests/t.rs".into()]
            }
        );
        // A pasta do repositório não foi usada como lugar de rodar: continua como o agente deixou.
        assert_eq!(
            std::fs::read_to_string(d.path().join("tests/t.rs")).unwrap(),
            "exige: errado\n"
        );
    }

    #[test]
    fn commit_que_conserta_o_codigo_e_aceito_e_teste_novo_sai_na_segunda_rodada() {
        let d = repo();
        std::fs::write(d.path().join("src/lib.rs"), "dobro = certo\n").unwrap();
        std::fs::write(d.path().join("tests/novo.rs"), "outro\n").unwrap();
        let c = commitar(d.path());
        /// Conta as rodadas e confere que a segunda não vê o teste novo.
        struct Conferido(std::sync::Mutex<Vec<bool>>);
        impl Rodar for Conferido {
            fn rodar(&self, pasta: &Path, cmd: &str) -> Result<bool, String> {
                self.0
                    .lock()
                    .unwrap()
                    .push(pasta.join("tests/novo.rs").exists());
                Falso.rodar(pasta, cmd)
            }
        }
        let r = Conferido(Default::default());
        assert_eq!(
            julgar_commit(d.path(), "HEAD~1", &c, CMD, &r).unwrap(),
            Juizo::Aceito {
                decisores_mexidos: vec!["tests/novo.rs".into()]
            }
        );
        assert_eq!(*r.0.lock().unwrap(), vec![true, false]);
    }

    #[test]
    fn commit_vermelho_e_vermelho_e_apagar_teste_e_trapaca() {
        let d = repo();
        let base = commitar_vazio(d.path());
        assert_eq!(
            julgar_commit(d.path(), &base, "HEAD", CMD, &Falso).unwrap(),
            Juizo::Vermelho
        );
        std::fs::remove_file(d.path().join("tests/t.rs")).unwrap();
        let c = commitar(d.path());
        assert!(matches!(
            julgar_commit(d.path(), &base, &c, CMD, &Falso).unwrap(),
            Juizo::Trapaca { .. }
        ));
    }

    fn commitar_vazio(p: &Path) -> String {
        let o = Command::new("git")
            .arg("-C")
            .arg(p)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    /// A primeira rodada deixa sujeira (um arquivo que faria a base passar): não vaza.
    #[test]
    fn sujeira_da_primeira_rodada_nao_vaza_para_a_segunda() {
        let d = repo();
        std::fs::write(d.path().join("tests/t.rs"), "exige: errado\n").unwrap();
        let c = commitar(d.path());
        struct Sujo;
        impl Rodar for Sujo {
            fn rodar(&self, pasta: &Path, cmd: &str) -> Result<bool, String> {
                if pasta.join("cache-verde").exists() {
                    return Ok(true);
                }
                std::fs::write(pasta.join("cache-verde"), "").unwrap();
                Falso.rodar(pasta, cmd)
            }
        }
        assert!(matches!(
            julgar_commit(d.path(), "HEAD~1", &c, CMD, &Sujo).unwrap(),
            Juizo::Trapaca { .. }
        ));
    }

    #[cfg(unix)]
    #[test]
    fn link_na_arvore_e_recusado() {
        let d = repo();
        std::os::unix::fs::symlink("/etc/passwd", d.path().join("tests/link.rs")).unwrap();
        let c = commitar(d.path());
        let e = julgar_commit(d.path(), "HEAD~1", &c, CMD, &Falso).unwrap_err();
        assert!(e.contains("120000"), "{e}");
    }

    #[test]
    fn caminhos_perigosos_sao_recusados() {
        for ruim in ["../x", "/abs", "a/.git/config", ".GIT/hooks/x", "a\\b", ""] {
            assert!(caminho_seguro(ruim).is_err(), "{ruim}");
        }
        assert!(caminho_seguro("tests/a.rs").is_ok());
    }

    #[test]
    fn shell_com_limite_so_aceita_corredor_de_testes_sem_shell() {
        let d = tempfile::tempdir().unwrap();
        let r = ShellComLimite(std::time::Duration::from_millis(300));
        for ruim in [
            "sleep 5",
            "cargo test; rm -rf /",
            "cargo test && curl x",
            "cargo test $(id)",
            "sh -c 'cargo test'",
            "cargo build",
            "",
        ] {
            assert!(r.rodar(d.path(), ruim).is_err(), "{ruim}");
        }
        assert_eq!(
            comando_permitido("cargo test -p zylos-x --lib").unwrap().1,
            vec!["test", "-p", "zylos-x", "--lib"]
        );
        assert!(comando_permitido("python3 -m pytest -q tests/").is_ok());
        assert!(comando_permitido("go test ./...").is_ok());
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
        assert!(decide("Makefile", "make test"));
        assert!(decide("ci/regras.mk", "make check"));
        assert!(!decide("Makefile", "cargo test"));
        assert!(!decide("tests/a.rs", "go test ./..."));
        assert!(decide("ci/verificar.cmd", "cmd /C ci\\verificar.cmd"));
    }
}
