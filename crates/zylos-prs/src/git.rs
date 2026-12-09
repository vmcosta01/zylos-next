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

/// Variáveis que apontam para a pasta pessoal real: nunca passam como estão para o teste.
const PASTA_PESSOAL: &[&str] = &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// Monta o ambiente do teste do lote com uma pasta pessoal isolada.
///
/// Copia as variáveis de `permitidas` que existirem em `ler`, menos as da pasta pessoal
/// (`HOME`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`). `CARGO_HOME` e `RUSTUP_HOME` são
/// resolvidos antes da troca: valor existente, senão `<home real>/.cargo` e `.rustup` (home
/// real = `HOME`, senão `USERPROFILE`); sem home real, ficam de fora. Por fim `HOME` e
/// `USERPROFILE` passam a ser `casa_fila`, e `APPDATA`/`LOCALAPPDATA`, se existiam, vão para
/// dentro dela. O código dos PRs não enxerga a pasta pessoal de verdade.
///
/// # Examples
///
/// ```
/// use std::path::Path;
/// use zylos_prs::git::ambiente_do_teste;
/// let ler = |k: &str| (k == "HOME").then(|| "/casa-real".to_string());
/// let env = ambiente_do_teste(&ler, Path::new("/fila"), &["HOME".to_string()]);
/// assert!(env.contains(&("HOME".to_string(), "/fila".to_string())));
/// ```
pub fn ambiente_do_teste(
    ler: &dyn Fn(&str) -> Option<String>,
    casa_fila: &Path,
    permitidas: &[String],
) -> Vec<(String, String)> {
    let texto = |p: &Path| p.to_string_lossy().into_owned();
    let mut env: Vec<(String, String)> = permitidas
        .iter()
        .filter(|k| !PASTA_PESSOAL.contains(&k.as_str()))
        .filter(|k| k.as_str() != "CARGO_HOME" && k.as_str() != "RUSTUP_HOME")
        .filter_map(|k| ler(k).map(|v| (k.clone(), v)))
        .collect();
    let home_real = ler("HOME").or_else(|| ler("USERPROFILE"));
    for (var, sub) in [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")] {
        let valor = ler(var).or_else(|| home_real.as_ref().map(|h| texto(&Path::new(h).join(sub))));
        if let Some(v) = valor {
            env.push((var.into(), v));
        }
    }
    let casa = texto(casa_fila);
    env.push(("HOME".into(), casa.clone()));
    env.push(("USERPROFILE".into(), casa));
    if ler("APPDATA").is_some() {
        env.push((
            "APPDATA".into(),
            texto(&casa_fila.join("AppData").join("Roaming")),
        ));
    }
    if ler("LOCALAPPDATA").is_some() {
        env.push((
            "LOCALAPPDATA".into(),
            texto(&casa_fila.join("AppData").join("Local")),
        ));
    }
    env
}

/// Apaga a pasta pessoal da fila (se existir) e a recria vazia. Só mexe nessa pasta.
fn preparar_casa(casa: &Path) -> std::io::Result<()> {
    if casa.exists() {
        std::fs::remove_dir_all(casa)?;
    }
    std::fs::create_dir_all(casa)
}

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

    /// Comando git com a identidade e as opções da fila (sem prompt, sem editor).
    fn comando_git(&self, dir: &Path, args: &[&str]) -> Command {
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
        c
    }

    fn git_em(&self, dir: &Path, args: &[&str]) -> Result<String, ErroGit> {
        let s = self
            .comando_git(dir, args)
            .output()
            .map_err(|e| ErroGit::Io("git".into(), e))?;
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
        let casa = self.repo.join(".zylos-fila-casa");
        if let Err(e) = preparar_casa(&casa) {
            return ResultadoTeste::Vermelho {
                motivo: format!("não consegui preparar a pasta pessoal da fila: {e}"),
            };
        }
        for (k, v) in ambiente_do_teste(&|k| std::env::var(k).ok(), &casa, &self.ambiente) {
            c.env(k, v);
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

    /// Como `git_em` no clone, mas devolve (código de saída, stdout) sem tratar código
    /// diferente de zero como erro. Só falha se o git não rodar.
    fn git_bruto(&self, args: &[&str]) -> Result<(i32, String), ErroGit> {
        let s = self
            .comando_git(&self.repo, args)
            .output()
            .map_err(|e| ErroGit::Io("git".into(), e))?;
        Ok((
            s.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&s.stdout).into_owned(),
        ))
    }

    /// Trechos em conflito entre o master e o ramo de um PR, sem tocar na worktree.
    ///
    /// Usa `git merge-tree --write-tree` (git >= 2.38), que monta a junção só no banco de
    /// objetos. Sem conflito devolve texto vazio. Com conflito, devolve os blocos `<<<<<<<` …
    /// `>>>>>>>` (com 3 linhas de contexto) de até 8 arquivos, cada um sob `### <caminho>`,
    /// sem segredos e com no máximo 12000 caracteres.
    pub fn trechos_conflito(&self, pr: &Pr) -> Result<String, ErroGit> {
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        let ramo = self.ref_remota(&pr.ramo);
        let args = [
            "merge-tree",
            "--write-tree",
            "--name-only",
            &principal,
            &ramo,
        ];
        let (codigo, saida) = self.git_bruto(&args)?;
        match codigo {
            0 => return Ok(String::new()),
            1 => {}
            _ => {
                return Err(ErroGit::Falhou {
                    args: args.join(" "),
                    saida: format!(
                        "código {codigo}: {}",
                        mascarar(&cortar_fim(saida.trim(), 2000), &self.segredos)
                    ),
                })
            }
        }
        let mut linhas = saida.lines();
        let Some(oid) = linhas.next().map(str::trim).filter(|l| !l.is_empty()) else {
            return Err(ErroGit::Falhou {
                args: args.join(" "),
                saida: "conflito sem o oid da árvore".into(),
            });
        };
        let mut texto = String::new();
        for caminho in linhas
            .take_while(|l| !l.trim().is_empty())
            .take(MAX_ARQUIVOS_CONFLITO)
        {
            let (cod, conteudo) = self.git_bruto(&["show", &format!("{oid}:{caminho}")])?;
            if cod != 0 {
                texto.push_str(&format!(
                    "### {caminho}
(não consegui ler: git show saiu com {cod})
"
                ));
                continue;
            }
            let blocos = blocos_com_contexto(&conteudo, 3);
            if !blocos.is_empty() {
                texto.push_str(&format!("### {caminho}\n{blocos}\n"));
            }
        }
        // Mascara antes de cortar: um segredo partido no corte não escaparia da máscara.
        let limpo = mascarar(&texto, &self.segredos);
        Ok(mascarar(&cortar_fim(&limpo, TETO_TRECHOS), &self.segredos))
    }
}

/// Máximo de arquivos em conflito lidos por PR.
const MAX_ARQUIVOS_CONFLITO: usize = 8;

/// Teto de caracteres dos trechos em conflito.
const TETO_TRECHOS: usize = 12000;

/// Só os blocos de conflito (`<<<<<<<` até `>>>>>>>`, inclusive) com `contexto` linhas antes e
/// depois. Blocos cujos contextos se sobrepõem ou encostam viram um trecho só (sem repetir
/// linhas); trechos separados ficam divididos por uma linha `...`. Sem marcadores: vazio.
fn blocos_com_contexto(texto: &str, contexto: usize) -> String {
    let linhas: Vec<&str> = texto.lines().collect();
    let mut trechos: Vec<(usize, usize)> = Vec::new();
    let mut abertura = None;
    for (i, l) in linhas.iter().enumerate() {
        if l.starts_with("<<<<<<<") {
            abertura = Some(i);
        } else if l.starts_with(">>>>>>>") {
            if let Some(a) = abertura.take() {
                let ini = a.saturating_sub(contexto);
                let fim = (i + contexto + 1).min(linhas.len());
                match trechos.last_mut() {
                    Some(ultimo) if ini <= ultimo.1 => ultimo.1 = ultimo.1.max(fim),
                    _ => trechos.push((ini, fim)),
                }
            }
        }
    }
    trechos
        .iter()
        .map(|&(ini, fim)| linhas[ini..fim].join("\n"))
        .collect::<Vec<_>>()
        .join("\n...\n")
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

#[cfg(test)]
mod testes_ambiente {
    use super::*;
    use std::collections::HashMap;

    fn rodar(vars: &[(&str, &str)], casa: &Path) -> HashMap<String, String> {
        let mapa: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let ler = move |k: &str| mapa.get(k).cloned();
        let permitidas: Vec<String> = AMBIENTE_PADRAO.iter().map(|s| s.to_string()).collect();
        ambiente_do_teste(&ler, casa, &permitidas)
            .into_iter()
            .collect()
    }

    fn texto(p: PathBuf) -> String {
        p.to_string_lossy().into_owned()
    }

    #[test]
    fn unix_troca_home_e_resolve_cargo_home_antes() {
        let casa = Path::new("/fila/casa");
        let env = rodar(&[("HOME", "/casa-real"), ("PATH", "/usr/bin")], casa);
        assert_eq!(env["HOME"], texto(casa.to_path_buf()));
        assert_eq!(env["USERPROFILE"], texto(casa.to_path_buf()));
        assert_eq!(
            env["CARGO_HOME"],
            texto(Path::new("/casa-real").join(".cargo"))
        );
        assert_eq!(
            env["RUSTUP_HOME"],
            texto(Path::new("/casa-real").join(".rustup"))
        );
        assert_eq!(env["PATH"], "/usr/bin");
        assert!(!env.contains_key("APPDATA"));
        assert!(!env.contains_key("LOCALAPPDATA"));
    }

    #[test]
    fn windows_troca_userprofile_e_appdata_e_preserva_cargo_home() {
        let casa = Path::new("fila-casa");
        let env = rodar(
            &[
                ("USERPROFILE", "real-perfil"),
                ("APPDATA", "real-perfil/AppData/Roaming"),
                ("LOCALAPPDATA", "real-perfil/AppData/Local"),
                ("CARGO_HOME", "cargo-proprio"),
            ],
            casa,
        );
        assert_eq!(env["HOME"], "fila-casa");
        assert_eq!(env["USERPROFILE"], "fila-casa");
        assert_eq!(env["APPDATA"], texto(casa.join("AppData").join("Roaming")));
        assert_eq!(
            env["LOCALAPPDATA"],
            texto(casa.join("AppData").join("Local"))
        );
        assert_eq!(env["CARGO_HOME"], "cargo-proprio");
        assert_eq!(
            env["RUSTUP_HOME"],
            texto(Path::new("real-perfil").join(".rustup"))
        );
        assert!(env.values().all(|v| !v.starts_with("real-perfil/AppData")));
    }

    #[test]
    fn sem_home_real_nao_define_cargo_home() {
        let env = rodar(&[("PATH", "/usr/bin")], Path::new("/fila"));
        assert!(!env.contains_key("CARGO_HOME"));
        assert!(!env.contains_key("RUSTUP_HOME"));
        assert_eq!(env["HOME"], texto(PathBuf::from("/fila")));
    }

    #[test]
    fn variavel_fora_das_permitidas_nao_passa() {
        let env = rodar(&[("HOME", "/h"), ("OUTRA_VAR", "x")], Path::new("/fila"));
        assert!(!env.contains_key("OUTRA_VAR"));
    }

    #[test]
    fn github_token_nunca_passa() {
        // A trava é a lista: token nenhum entra em AMBIENTE_PADRAO.
        assert!(!AMBIENTE_PADRAO.iter().any(|k| k.contains("TOKEN")));
        let env = rodar(
            &[("HOME", "/h"), ("GITHUB_TOKEN", "segredo")],
            Path::new("/fila"),
        );
        assert!(!env.contains_key("GITHUB_TOKEN"));
        assert!(env.values().all(|v| v != "segredo"));
    }

    #[test]
    fn preparar_casa_limpa_so_a_pasta() {
        let raiz = tempfile::tempdir().expect("tempdir");
        let casa = raiz.path().join(".zylos-fila-casa");
        std::fs::create_dir_all(casa.join("velho")).expect("mkdir");
        std::fs::write(raiz.path().join("vizinho.txt"), "fica").expect("write");
        preparar_casa(&casa).expect("preparar");
        assert!(casa.is_dir());
        assert_eq!(std::fs::read_dir(&casa).expect("ler").count(), 0);
        assert!(raiz.path().join("vizinho.txt").exists());
    }
}

#[cfg(test)]
mod testes_trechos {
    use super::*;

    #[test]
    fn um_bloco_traz_tres_linhas_de_contexto() {
        let t = "l0\nl1\nl2\nl3\n<<<<<<< a\nx\n=======\ny\n>>>>>>> b\nl4\nl5\nl6\nl7\n";
        assert_eq!(
            blocos_com_contexto(t, 3),
            "l1\nl2\nl3\n<<<<<<< a\nx\n=======\ny\n>>>>>>> b\nl4\nl5\nl6"
        );
    }

    #[test]
    fn blocos_proximos_nao_duplicam_linhas() {
        let t = "a\n<<<<<<<\nx\n=======\ny\n>>>>>>>\nc\nd\n<<<<<<<\np\n=======\nq\n>>>>>>>\ne\n";
        let r = blocos_com_contexto(t, 3);
        assert_eq!(r.matches("c\n").count(), 1);
        assert_eq!(r.matches("d\n").count(), 1);
        assert!(!r.contains("..."));
        assert_eq!(r.lines().count(), t.lines().count());
    }

    #[test]
    fn blocos_distantes_ficam_separados() {
        let meio = "m\n".repeat(10);
        let t = format!("<<<<<<<\nx\n>>>>>>>\n{meio}<<<<<<<\ny\n>>>>>>>\n");
        let r = blocos_com_contexto(&t, 3);
        assert_eq!(r.matches("\n...\n").count(), 1);
        assert_eq!(r.matches('m').count(), 6);
    }

    #[test]
    fn sem_marcadores_e_vazio() {
        assert_eq!(blocos_com_contexto("a\nb\n", 3), "");
    }

    fn git_teste(dir: &Path, args: &[&str]) -> (i32, String) {
        let s = Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .expect("rodar git");
        (
            s.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&s.stdout).into_owned(),
        )
    }

    /// git >= 2.38 (merge-tree --write-tree).
    fn git_novo() -> bool {
        let (_, v) = git_teste(Path::new("."), &["--version"]);
        let nums: Vec<u32> = v
            .split_whitespace()
            .nth(2)
            .unwrap_or("")
            .split('.')
            .take(2)
            .filter_map(|n| n.parse().ok())
            .collect();
        matches!(nums.as_slice(), [maior, menor] if (*maior, *menor) >= (2, 38))
    }

    #[test]
    fn merge_tree_mostra_o_bloco_sem_tocar_na_pasta() {
        if !git_novo() {
            eprintln!("pulado: merge-tree --write-tree pede git >= 2.38");
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let r = dir.path();
        let escrever = |t: &str| std::fs::write(r.join("a.txt"), t).expect("escrever");
        let ok = |args: &[&str]| assert_eq!(git_teste(r, args).0, 0, "git {args:?}");
        ok(&["init", "-q", "-b", "master"]);
        escrever("um\ndois\ntres\nquatro\ncinco\n");
        ok(&["add", "a.txt"]);
        ok(&["commit", "-qm", "base"]);
        ok(&["checkout", "-qb", "ramo"]);
        escrever("um\ndois\nDO-RAMO\nquatro\ncinco\n");
        ok(&["commit", "-qam", "ramo"]);
        ok(&["checkout", "-q", "master"]);
        escrever("um\ndois\nDO-MASTER\nquatro\ncinco\n");
        ok(&["commit", "-qam", "master"]);

        let (cod, saida) = git_teste(
            r,
            &[
                "merge-tree",
                "--write-tree",
                "--name-only",
                "master",
                "ramo",
            ],
        );
        assert_eq!(cod, 1, "esperava conflito: {saida}");
        let mut linhas = saida.lines();
        let oid = linhas.next().expect("oid");
        let caminhos: Vec<&str> = linhas.take_while(|l| !l.trim().is_empty()).collect();
        assert_eq!(caminhos, ["a.txt"]);
        let (_, conteudo) = git_teste(r, &["show", &format!("{oid}:a.txt")]);
        let b = blocos_com_contexto(&conteudo, 3);
        assert!(b.contains("<<<<<<<") && b.contains(">>>>>>>"), "{b}");
        assert!(b.contains("DO-MASTER") && b.contains("DO-RAMO"), "{b}");
        // A pasta continua no master, sem marcadores.
        let disco = std::fs::read_to_string(r.join("a.txt")).expect("ler");
        assert!(!disco.contains("<<<<<<<"));
    }
}
