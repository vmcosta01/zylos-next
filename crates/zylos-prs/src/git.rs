//! Operações de git num clone dedicado da fila: montar o candidato do lote e testar, atualizar
//! o ramo de um PR com o master, e preparar a reversão de um merge que deixou o master vermelho.
//!
//! Tudo roda numa worktree separada (`<clone>/.zylos-fila`), nunca na pasta de trabalho do
//! Victor. Nada aqui força push: atualizar um ramo é sempre um merge do master por cima.

use crate::conflitos::{self, Tipo};
use crate::fila::{Bancada, ResultadoTeste};
use crate::modelo::Pr;
use crate::seguranca::{cortar_fim, mascarar};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Erro de git ou do comando de teste.
#[derive(Debug, thiserror::Error)]
pub enum ErroGit {
    #[error("git {args} falhou: {saida}")]
    Falhou { args: String, saida: String },
    #[error("não consegui rodar {0}: {1}")]
    Io(String, std::io::Error),
}

/// Variáveis de ambiente que o teste do lote recebe. O resto (tokens, chaves) fica de fora.
pub const AMBIENTE_PADRAO: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "CARGO_TARGET_DIR",
    "TMP",
    "TEMP",
    "TMPDIR",
    "SYSTEMROOT",
    "SystemRoot",
    "COMSPEC",
    "LANG",
    "LC_ALL",
];

/// Configuração do clone da fila.
#[derive(Debug, Clone)]
pub struct GitLocal {
    /// Clone dedicado (não a pasta de trabalho do Victor).
    pub repo: PathBuf,
    pub remoto: String,
    pub principal: String,
    /// Comando do teste do lote, ex.: `["cargo", "test", "--workspace"]`.
    pub comando_teste: Vec<String>,
    /// Variáveis de ambiente que o teste herda.
    pub ambiente: Vec<String>,
    pub tempo_limite: Duration,
    /// Valores que nunca podem aparecer no motivo de falha.
    pub segredos: Vec<String>,
    /// Nome e e-mail dos commits que a fila faz (merges do master, resolução de conflito).
    pub autor_nome: String,
    pub autor_email: String,
}

/// Resultado de atualizar o ramo de um PR com o master.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Atualizacao {
    /// O ramo já tinha o master; nada mudou.
    JaEstava,
    /// Merge do master feito e enviado. `resolvidos` são os arquivos de conflito simples.
    Atualizado {
        sha: String,
        resolvidos: Vec<String>,
    },
    /// Conflito de lógica: precisa de revisão.
    Conflito { arquivos: Vec<String> },
}

impl GitLocal {
    pub fn novo(repo: impl Into<PathBuf>, comando_teste: Vec<String>) -> Self {
        GitLocal {
            repo: repo.into(),
            remoto: "origin".into(),
            principal: "master".into(),
            comando_teste,
            ambiente: AMBIENTE_PADRAO.iter().map(|s| s.to_string()).collect(),
            tempo_limite: Duration::from_secs(60 * 60),
            segredos: vec![],
            autor_nome: "zylos".into(),
            autor_email: "zylos@localhost".into(),
        }
    }

    fn pasta_trabalho(&self) -> PathBuf {
        self.repo.join(".zylos-fila")
    }

    fn git_em(&self, dir: &Path, args: &[&str]) -> Result<String, ErroGit> {
        let mut c = Command::new("git");
        c.current_dir(dir)
            .args([
                "-c",
                &format!("user.name={}", self.autor_nome),
                "-c",
                &format!("user.email={}", self.autor_email),
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.autocrlf=false",
                // Com a base no bloco, a união sabe se um lado apagou ou mudou uma linha.
                "-c",
                "merge.conflictStyle=diff3",
            ])
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_EDITOR", "true")
            .stdin(Stdio::null());
        let s = c.output().map_err(|e| ErroGit::Io("git".into(), e))?;
        let mut saida = String::from_utf8_lossy(&s.stdout).into_owned();
        if !s.status.success() {
            saida.push_str(&String::from_utf8_lossy(&s.stderr));
            return Err(ErroGit::Falhou {
                args: args.join(" "),
                saida: mascarar(&cortar_fim(saida.trim(), 2000), &self.segredos),
            });
        }
        Ok(saida)
    }

    fn git(&self, args: &[&str]) -> Result<String, ErroGit> {
        self.git_em(&self.repo, args)
    }

    fn wt(&self, args: &[&str]) -> Result<String, ErroGit> {
        self.git_em(&self.pasta_trabalho(), args)
    }

    fn ref_remota(&self, ramo: &str) -> String {
        format!("{}/{}", self.remoto, ramo)
    }

    /// Busca o remoto (master e ramos dos PRs).
    pub fn buscar(&self) -> Result<(), ErroGit> {
        self.git(&["fetch", "--prune", "--quiet", &self.remoto])
            .map(|_| ())
    }

    /// Cria (uma vez) a worktree da fila e a deixa limpa no commit pedido.
    fn preparar(&self, em: &str) -> Result<(), ErroGit> {
        let erro = match self.preparar_uma_vez(em) {
            Ok(()) => return Ok(()),
            Err(e) => e,
        };
        // Só recria se a worktree estiver quebrada (registro podado, pasta pela metade). Outro
        // erro (commit que não existe, lock) volta como está, sem perder o build incremental.
        // (Sem o arquivo `.git` o git subiria até o clone principal, por isso os dois testes.)
        if self.pasta_trabalho().join(".git").exists()
            && self.wt(&["rev-parse", "--git-dir"]).is_ok()
        {
            return Err(erro);
        }
        let wt = self.pasta_trabalho();
        let _ = std::fs::remove_dir_all(&wt);
        let _ = self.git(&["worktree", "prune"]);
        self.preparar_uma_vez(em)
    }

    fn preparar_uma_vez(&self, em: &str) -> Result<(), ErroGit> {
        let wt = self.pasta_trabalho();
        if !wt.join(".git").exists() {
            let _ = self.git(&["worktree", "prune"]);
            let caminho = wt.to_string_lossy().to_string();
            self.git(&["worktree", "add", "--force", "--detach", &caminho, em])?;
        }
        let _ = self.wt(&["merge", "--abort"]);
        let _ = self.wt(&["revert", "--abort"]);
        self.wt(&["checkout", "--quiet", "--force", "--detach", em])?;
        self.wt(&["reset", "--quiet", "--hard", em])?;
        // Sem -x: arquivos ignorados (target/) ficam, para o build ser incremental.
        self.wt(&["clean", "-fdq"])?;
        Ok(())
    }

    /// Junta `origem` no HEAD da worktree. Conflito simples é resolvido; de lógica aborta.
    /// Devolve os arquivos resolvidos, ou `Err(arquivos)` com os de lógica.
    fn juntar(
        &self,
        origem: &str,
        mensagem: &str,
    ) -> Result<Result<Vec<String>, Vec<String>>, ErroGit> {
        match self.wt(&["merge", "--no-ff", "--no-edit", "-m", mensagem, origem]) {
            Ok(_) => Ok(Ok(vec![])),
            Err(e) => {
                let pendentes = self.wt(&["diff", "--name-only", "--diff-filter=U"])?;
                let arquivos: Vec<String> = pendentes
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(String::from)
                    .collect();
                if arquivos.is_empty() {
                    let _ = self.wt(&["merge", "--abort"]);
                    return Err(e);
                }
                let mut logica = vec![];
                let mut resolvidos = vec![];
                for a in &arquivos {
                    let caminho = self.pasta_trabalho().join(a);
                    let ok = conflitos::tipo_do_arquivo(a) == Tipo::Simples
                        && std::fs::read_to_string(&caminho)
                            .ok()
                            .and_then(|t| conflitos::resolver_uniao(a, &t).ok())
                            .and_then(|r| std::fs::write(&caminho, r.texto).ok())
                            .is_some();
                    if ok {
                        resolvidos.push(a.clone());
                    } else {
                        logica.push(a.clone());
                    }
                }
                if !logica.is_empty() {
                    let _ = self.wt(&["merge", "--abort"]);
                    return Ok(Err(logica));
                }
                for a in &resolvidos {
                    self.wt(&["add", "--", a])?;
                }
                self.wt(&["commit", "--no-edit", "--quiet"])?;
                Ok(Ok(resolvidos))
            }
        }
    }

    /// Roda o comando de teste na worktree, sem segredos no ambiente e com tempo limite.
    fn rodar_teste(&self) -> ResultadoTeste {
        let Some((prog, args)) = self.comando_teste.split_first() else {
            return ResultadoTeste::Vermelho {
                motivo: "comando de teste não configurado".into(),
            };
        };
        let mut c = Command::new(prog);
        #[cfg(unix)]
        {
            // Grupo próprio, para o tempo limite matar também os netos (rustc, testes).
            use std::os::unix::process::CommandExt;
            c.process_group(0);
        }
        c.args(args)
            .current_dir(self.pasta_trabalho())
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for k in &self.ambiente {
            if let Ok(v) = std::env::var(k) {
                c.env(k, v);
            }
        }
        let mut filho = match c.spawn() {
            Ok(f) => f,
            Err(e) => {
                return ResultadoTeste::Vermelho {
                    motivo: format!("não consegui rodar {prog}: {e}"),
                }
            }
        };
        let pid = filho.id();
        let o = ler_com_teto(
            filho
                .stdout
                .take()
                .map(|s| Box::new(s) as Box<dyn Read + Send>),
        );
        let e = ler_com_teto(
            filho
                .stderr
                .take()
                .map(|s| Box::new(s) as Box<dyn Read + Send>),
        );
        let inicio = Instant::now();
        let status = loop {
            match filho.try_wait() {
                Ok(Some(s)) => break Some(s),
                Ok(None) if inicio.elapsed() > self.tempo_limite => {
                    matar_arvore(pid);
                    let _ = filho.kill();
                    let _ = filho.wait();
                    break None;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(100)),
                Err(_) => break None,
            }
        };
        // Um neto que sobreviveu pode segurar o pipe aberto: não espera por ele para sempre.
        let espera = Duration::from_secs(10);
        let mut saida =
            String::from_utf8_lossy(&o.recv_timeout(espera).unwrap_or_default()).into_owned();
        saida.push_str(&String::from_utf8_lossy(
            &e.recv_timeout(espera).unwrap_or_default(),
        ));
        match status {
            Some(s) if s.success() => ResultadoTeste::Verde,
            Some(s) => ResultadoTeste::Vermelho {
                motivo: mascarar(
                    &format!(
                        "o teste saiu com {}:\n{}",
                        s.code().map_or("sinal".into(), |c| c.to_string()),
                        cortar_fim(saida.trim(), 1500)
                    ),
                    &self.segredos,
                ),
            },
            None => ResultadoTeste::Vermelho {
                motivo: format!(
                    "o teste passou do tempo limite de {} min",
                    self.tempo_limite.as_secs() / 60
                ),
            },
        }
    }

    /// Commit atual de um ramo remoto.
    pub fn sha_remoto(&self, ramo: &str) -> Result<String, ErroGit> {
        Ok(self
            .git(&["rev-parse", &self.ref_remota(ramo)])?
            .trim()
            .to_string())
    }

    /// Atualiza o ramo de um PR com o master (merge, nunca rebase nem push forçado).
    pub fn atualizar_ramo(&self, pr: &Pr) -> Result<Atualizacao, ErroGit> {
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        let ramo = self.ref_remota(&pr.ramo);
        if self
            .git(&["merge-base", "--is-ancestor", &principal, &ramo])
            .is_ok()
        {
            return Ok(Atualizacao::JaEstava);
        }
        self.preparar(&ramo)?;
        let msg = format!("Atualiza com o {} (fila do zylos)", self.principal);
        match self.juntar(&principal, &msg)? {
            Err(arquivos) => Ok(Atualizacao::Conflito { arquivos }),
            Ok(resolvidos) => {
                let destino = format!("HEAD:refs/heads/{}", pr.ramo);
                self.wt(&["push", "--quiet", &self.remoto, &destino])?;
                let sha = self.wt(&["rev-parse", "HEAD"])?.trim().to_string();
                Ok(Atualizacao::Atualizado { sha, resolvidos })
            }
        }
    }

    /// Prepara e envia um ramo com a reversão de um commit do master. Devolve o nome do ramo.
    pub fn reverter(&self, sha: &str, numero: u64) -> Result<String, ErroGit> {
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        self.preparar(&principal)?;
        // A fila faz squash, mas um merge feito à mão tem dois pais e pede `-m 1`.
        let pais = self.wt(&["rev-list", "--parents", "-n", "1", sha])?;
        if pais.split_whitespace().count() > 2 {
            self.wt(&["revert", "--no-edit", "-m", "1", sha])?;
        } else {
            self.wt(&["revert", "--no-edit", sha])?;
        }
        // Com o commit no nome: a segunda reversão do mesmo PR não esbarra na primeira.
        let curto: String = sha.chars().take(12).collect();
        let ramo = format!("zylos/reverte-{numero}-{curto}");
        let destino = format!("HEAD:refs/heads/{ramo}");
        self.wt(&["push", "--quiet", &self.remoto, &destino])?;
        Ok(ramo)
    }
}

/// Teto da saída guardada de cada pipe do teste (o fim é o que interessa).
const TETO_SAIDA: usize = 1 << 20;

/// Lê o pipe numa thread, guardando só o último `TETO_SAIDA` de bytes.
fn ler_com_teto(r: Option<Box<dyn Read + Send>>) -> std::sync::mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut v = Vec::new();
        if let Some(mut r) = r {
            let mut buf = [0u8; 8192];
            loop {
                match r.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        v.extend_from_slice(&buf[..n]);
                        if v.len() > 2 * TETO_SAIDA {
                            v.drain(..v.len() - TETO_SAIDA);
                        }
                    }
                }
            }
        }
        let _ = tx.send(v);
    });
    rx
}

/// Mata o processo do teste e os filhos dele.
fn matar_arvore(pid: u32) {
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", &format!("-{pid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

impl Bancada for GitLocal {
    fn testar(&mut self, prefixo: &[Pr], lote: &[Pr]) -> ResultadoTeste {
        if let Err(e) = self.buscar() {
            return ResultadoTeste::Vermelho {
                motivo: format!("não consegui buscar o remoto: {e}"),
            };
        }
        let principal = self.ref_remota(&self.principal);
        if let Err(e) = self.preparar(&principal) {
            return ResultadoTeste::Vermelho {
                motivo: format!("não consegui preparar a pasta da fila: {e}"),
            };
        }
        for pr in prefixo.iter().chain(lote) {
            let msg = format!("fila: #{} {}", pr.numero, pr.titulo);
            // Testa exatamente o commit que foi lido (e aprovado), não o que chegou depois.
            match self.juntar(&pr.sha, &msg) {
                Ok(Ok(_)) => {}
                Ok(Err(arquivos)) => {
                    return ResultadoTeste::Conflito {
                        numero: pr.numero,
                        arquivos,
                    }
                }
                Err(e) => {
                    return ResultadoTeste::Vermelho {
                        motivo: format!("não consegui juntar o #{}: {e}", pr.numero),
                    }
                }
            }
        }
        self.rodar_teste()
    }
}
