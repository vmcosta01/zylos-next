//! Operações de git num clone dedicado da fila: montar o candidato do lote e testar, atualizar
//! o ramo de um PR com o master, e preparar a reversão de um merge que deixou o master vermelho.
//!
//! Tudo roda numa worktree separada (`<clone>/.zylos-fila`), nunca na pasta de trabalho do
//! Victor. Nada aqui força push: atualizar um ramo é sempre um merge do master por cima.

use crate::conflitos::{self, Tipo};
use crate::fila::{Bancada, ResultadoTeste};
use crate::modelo::Pr;
use crate::prova_do_teste::{julgar, testes_novos, voltas, Mudado, Prova, Volta};
use crate::seguranca::{cortar_fim, mascarar};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use zylos_posse::dono;
use zylos_repo_armadilha::diff::{auditar, ler_diff_tree, ler_ls_tree, resumo, Politica};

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
    if let Some(guardado) =
        dono::abrir_espaco(casa, "fila-casa", "fila-casa").map_err(std::io::Error::other)?
    {
        tracing::warn!(
            "a pasta {} não era nossa; guardada em {}",
            casa.display(),
            guardado.display()
        );
    }
    std::fs::create_dir_all(casa)?;
    dono::marcar(casa, "fila-casa", "fila-casa").map_err(std::io::Error::other)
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
    /// Caminhos exatos que uma pessoa já aceitou: neles mudar configuração de build/agentes ou
    /// criar `build.rs` não barra o PR (F58.1).
    pub higiene_aceitos: Vec<String>,
    /// F46.9: com `Some`, só publica em ramos que uma concessão viva cobre (prefixo e prazo),
    /// conferido antes de qualquer acesso à rede. `None` mantém o comportamento de antes.
    pub concessoes: Option<std::sync::Arc<crate::concessao::Concessoes>>,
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

/// Troca cada pasta por seu apelido, em qualquer das escritas que aparecem numa saída: `\`, `/`,
/// `\\` (dentro de JSON), `\\?\` na frente e a do Git Bash (`/c/Users`), com ou sem maiúsculas.
fn sem_caminhos_locais(texto: &str, pastas: &[(PathBuf, &str)]) -> String {
    let mut t = texto.to_string();
    for (pasta, apelido) in pastas {
        let pasta = pasta.to_string_lossy();
        let pasta = pasta
            .trim_start_matches(r"\\?\")
            .trim_end_matches(['/', '\\']);
        // A raiz do disco (ou nada) não identifica ninguém e estragaria o texto todo.
        if pasta.len() < 4 {
            continue;
        }
        let barra = pasta.replace('\\', "/");
        let mut escritas = vec![pasta.to_string(), pasta.replace('\\', r"\\"), barra.clone()];
        if let Some((disco, resto)) = barra.split_once(":/") {
            escritas.push(format!("/{disco}/{resto}"));
        }
        for e in escritas {
            t = trocar_pasta(&t, &e, apelido);
        }
    }
    t.replace(r"\\?\.", ".").replace(r"\\?\~", "~")
}

/// Troca `pasta` por `apelido` sem olhar maiúsculas, só onde o nome da pasta acaba ali.
fn trocar_pasta(texto: &str, pasta: &str, apelido: &str) -> String {
    // Só ASCII muda de caixa: as posições continuam valendo no texto original.
    let (baixo, alvo) = (texto.to_ascii_lowercase(), pasta.to_ascii_lowercase());
    let mut saida = String::with_capacity(texto.len());
    let mut desde = 0;
    for (i, _) in baixo.match_indices(&alvo) {
        let fim = i + alvo.len();
        let continua = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
        if texto[fim..].starts_with(continua) {
            continue;
        }
        saida.push_str(&texto[desde..i]);
        saida.push_str(apelido);
        desde = fim;
    }
    saida + &texto[desde..]
}

/// Como começa todo arquivo PNG.
const CABECALHO_PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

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
            higiene_aceitos: vec![],
            concessoes: None,
        }
    }

    fn pasta_trabalho(&self) -> PathBuf {
        self.repo.join(".zylos-fila")
    }

    /// `texto` pronto para um comentário no PR, que é público: sem as pastas desta máquina (que
    /// levam o nome da pessoa), sem segredos e só o fim. Troca antes de cortar: um caminho ou um
    /// segredo partido no corte escaparia.
    fn publico(&self, texto: &str, teto: usize) -> String {
        let casa = ["USERPROFILE", "HOME"]
            .into_iter()
            .filter_map(std::env::var_os);
        let mut pastas = vec![(self.pasta_trabalho(), "."), (self.repo.clone(), ".")];
        pastas.extend(casa.map(|c| (PathBuf::from(c), "~")));
        let limpo = mascarar(&sem_caminhos_locais(texto.trim(), &pastas), &self.segredos);
        cortar_fim(&limpo, teto)
    }

    /// Comando git com a identidade e as opções da fila (sem prompt, sem editor).
    fn comando_git(&self, dir: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(zylos_egress::programa_fixo::comando("git"));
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
                saida: self.publico(&saida, 2000),
            });
        }
        Ok(saida)
    }

    fn git(&self, args: &[&str]) -> Result<String, ErroGit> {
        self.git_em(&self.repo, args)
    }

    /// 48.1: um arquivo direto de um commit (`git show {sha}:{caminho}`), sem tocar na pasta de
    /// trabalho. Teto de 64 KiB, UTF-8 com perdas; sha vazio, caminho inseguro ou erro → None.
    pub fn ler_no_commit(&self, sha: &str, caminho: &str) -> Option<String> {
        const TETO_ARQUIVO: usize = 64 * 1024;
        if sha.is_empty() || sha.starts_with('-') || !caminho_relativo_seguro(caminho) {
            return None;
        }
        // O commit novo do PR pode ainda não ter chegado aqui (defeito 77): busca e tenta de novo.
        let commit = format!("{sha}^{{commit}}");
        if self.git(&["cat-file", "-e", &commit]).is_err() {
            self.buscar().ok()?;
        }
        let bytes = self
            .git_bytes(&["show", &format!("{sha}:{caminho}")])
            .ok()?;
        let fim = bytes.len().min(TETO_ARQUIVO);
        Some(String::from_utf8_lossy(&bytes[..fim]).into_owned())
    }

    /// 54.8: hash da árvore de um commit (`git rev-parse {sha}^{tree}`), em minúsculas. Sha
    /// vazio ou começando com `-`, commit desconhecido ou saída estranha → None.
    pub fn arvore(&self, sha: &str) -> Option<String> {
        if sha.is_empty() || sha.starts_with('-') {
            return None;
        }
        let alvo = format!("{sha}^{{tree}}");
        let hash = self
            .git(&["rev-parse", "--verify", "--quiet", &alvo])
            .ok()?
            .trim()
            .to_ascii_lowercase();
        let valido = matches!(hash.len(), 40 | 64) && hash.chars().all(|c| c.is_ascii_hexdigit());
        valido.then_some(hash)
    }

    /// Como [`GitLocal::git`], mas devolve a saída em bytes (nomes de arquivo podem não ser UTF-8).
    fn git_bytes(&self, args: &[&str]) -> Result<Vec<u8>, ErroGit> {
        let s = self
            .comando_git(&self.repo, args)
            .output()
            .map_err(|e| ErroGit::Io("git".into(), e))?;
        if !s.status.success() {
            return Err(ErroGit::Falhou {
                args: args.join(" "),
                saida: self.publico(&String::from_utf8_lossy(&s.stderr), 2000),
            });
        }
        Ok(s.stdout)
    }

    /// Higiene do diff do PR (F58.1), lida só dos objetos do git: nada é posto na pasta de
    /// trabalho nem rodado antes. `Err` traz o motivo para a pessoa.
    fn auditar_pr(&self, principal: &str, pr: &Pr) -> Result<(), String> {
        let erro = |e: ErroGit| format!("não consegui ler o diff do #{}: {e}", pr.numero);
        let base = self
            .git(&["merge-base", principal, &pr.sha])
            .map_err(erro)?;
        let diff = self
            .git_bytes(&[
                "diff-tree",
                "-r",
                "-z",
                "--raw",
                "--no-renames",
                base.trim(),
                &pr.sha,
            ])
            .map_err(erro)?;
        let arvore_bytes = self
            .git_bytes(&["ls-tree", "-r", "-z", "--name-only", &pr.sha])
            .map_err(erro)?;
        let entradas = ler_diff_tree(&diff).map_err(|e| format!("#{}: {e}", pr.numero))?;
        let arvore = ler_ls_tree(&arvore_bytes).map_err(|e| format!("#{}: {e}", pr.numero))?;
        let politica = Politica {
            aceitos: self.higiene_aceitos.clone(),
            escopo: vec![],
        };
        let achados = auditar(&entradas, &arvore, &politica);
        if achados.is_empty() {
            return Ok(());
        }
        Err(mascarar(
            &format!(
                "#{} recusado pela higiene do diff (F58.1), nada foi rodado:\n{}",
                pr.numero,
                resumo(&achados)
            ),
            &self.segredos,
        ))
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
        if let Some(guardado) = dono::abrir_espaco(&wt, "fila", "fila").map_err(|e| {
            ErroGit::Io(
                format!("não deu para abrir o espaço de {}", wt.display()),
                std::io::Error::other(e),
            )
        })? {
            tracing::warn!(
                "a worktree {} não era nossa; guardada em {}",
                wt.display(),
                guardado.display()
            );
        }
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
        // Também a worktree feita antes de existir a marca.
        dono::marcar(&wt, "fila", "fila").map_err(|e| {
            ErroGit::Io(
                format!("não deu para marcar {}", wt.display()),
                std::io::Error::other(e),
            )
        })?;
        Ok(())
    }

    /// Defeito 111: junta os PRs aprovados sobre `antes`, na ordem testada, e publica tudo num
    /// envio só, para o master rodar o CI uma vez. Devolve o merge de cada PR. `Ok(None)` = não
    /// deu (conflito, ramo que andou depois do teste, envio recusado): vale o merge um a um.
    pub fn publicar_trem(
        &self,
        antes: &str,
        prs: &[Pr],
    ) -> Result<Option<Vec<(u64, String)>>, ErroGit> {
        if let Some(c) = &self.concessoes {
            if c.permite(&self.principal, crate::concessao::agora_unix())
                .is_err()
            {
                return Ok(None);
            }
        }
        self.buscar()?;
        self.preparar(antes)?;
        let mut merges = Vec::with_capacity(prs.len());
        for pr in prs {
            let no_remoto = self.git(&["rev-parse", &self.ref_remota(&pr.ramo)]);
            if no_remoto.ok().as_deref().map(str::trim) != Some(pr.sha.as_str()) {
                tracing::warn!(numero = pr.numero, "trem: o ramo mudou depois do teste");
                return Ok(None);
            }
            let mensagem = format!("Merge pull request #{}: {}", pr.numero, pr.titulo);
            if self.juntar(&pr.sha, &mensagem)?.is_err() {
                tracing::warn!(numero = pr.numero, "trem: conflito ao juntar");
                return Ok(None);
            }
            let sha = self.wt(&["rev-parse", "HEAD"])?.trim().to_string();
            merges.push((pr.numero, sha));
        }
        let destino = format!("HEAD:refs/heads/{}", self.principal);
        let espera = format!("--force-with-lease=refs/heads/{}:{antes}", self.principal);
        if let Err(e) = self.wt(&["push", "--quiet", &espera, &self.remoto, &destino]) {
            // A resposta pode ter se perdido com o envio já feito: quem diz é o remoto.
            self.buscar()?;
            let la = self.git(&["rev-parse", &self.ref_remota(&self.principal)])?;
            if merges.last().map(|(_, s)| s.as_str()) != Some(la.trim()) {
                tracing::warn!(erro = %e, "trem: envio recusado, vai um a um");
                return Ok(None);
            }
        }
        Ok(Some(merges))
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
    /// `so` não vazio roda só esses testes (filtros depois do `--`, 54.12).
    fn rodar_teste(&self, so: &[String]) -> ResultadoTeste {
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
        c.args(args);
        if !so.is_empty() {
            if !args.iter().any(|a| a == "--") {
                c.arg("--");
            }
            c.args(so);
        }
        c.current_dir(self.pasta_trabalho())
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
            Some(s) if s.success() && crate::ci::zero_run(&saida) => ResultadoTeste::Vermelho {
                motivo: "ZERO-RUN: o comando de teste passou sem rodar nenhum teste".into(),
            },
            Some(s) if s.success() => ResultadoTeste::Verde,
            Some(s) => {
                let motivo = format!(
                    "o teste saiu com {}:\n{}",
                    s.code().map_or("sinal".into(), |c| c.to_string()),
                    self.publico(&saida, 1500)
                );
                let testes = testes_falhos(&saida);
                if testes.is_empty() {
                    ResultadoTeste::Vermelho { motivo }
                } else {
                    ResultadoTeste::Falharam { motivo, testes }
                }
            }
            None => ResultadoTeste::Vermelho {
                motivo: format!(
                    "o teste passou do tempo limite de {} min",
                    self.tempo_limite.as_secs() / 60
                ),
            },
        }
    }

    /// Envia o HEAD da worktree para `ramo`. Antes, anota os commits que só existem aqui: são os
    /// que esta fila fez, e é por essa lista que ela reconhece os próprios PRs (defeito 349).
    fn enviar(&self, ramo: &str) -> Result<(), ErroGit> {
        let remotos = format!("--remotes={}", self.remoto);
        let novos = self.wt(&["rev-list", "HEAD", "--not", &remotos])?;
        let arquivo = self.arquivo_dos_feitos()?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&arquivo)
            .and_then(|mut f| std::io::Write::write_all(&mut f, novos.as_bytes()))
            .map_err(|e| ErroGit::Io(format!("anotar em {}", arquivo.display()), e))?;
        let destino = format!("HEAD:refs/heads/{ramo}");
        self.wt(&["push", "--quiet", &self.remoto, &destino])?;
        Ok(())
    }

    /// Fica dentro do `.git` do clone: nenhum PR consegue escrever ali.
    fn arquivo_dos_feitos(&self) -> Result<PathBuf, ErroGit> {
        let git = self.git(&["rev-parse", "--git-common-dir"])?;
        Ok(self.repo.join(git.trim()).join("zylos-commits-da-fila"))
    }

    /// Os commits que esta fila fez.
    pub fn commits_feitos(&self) -> std::collections::BTreeSet<String> {
        self.arquivo_dos_feitos()
            .ok()
            .and_then(|a| std::fs::read_to_string(a).ok())
            .map(|t| t.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// Commit atual de um ramo remoto.
    pub fn sha_remoto(&self, ramo: &str) -> Result<String, ErroGit> {
        Ok(self
            .git(&["rev-parse", &self.ref_remota(ramo)])?
            .trim()
            .to_string())
    }

    /// Confere a permissão de publicar `ramo` antes da rede. Sem concessões, não exige nada.
    fn conferir_concessao(&self, ramo: &str, operacao: &str) -> Result<(), ErroGit> {
        if let Some(c) = &self.concessoes {
            c.permite(ramo, crate::concessao::agora_unix())
                .map_err(|r| ErroGit::Falhou {
                    args: operacao.into(),
                    saida: r.to_string(),
                })?;
        }
        Ok(())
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
        self.conferir_concessao(&pr.ramo, "atualizar_ramo")?;
        self.preparar(&ramo)?;
        let msg = format!("Atualiza com o {} (fila do zylos)", self.principal);
        match self.juntar(&principal, &msg)? {
            Err(arquivos) => Ok(Atualizacao::Conflito { arquivos }),
            Ok(resolvidos) => {
                self.enviar(&pr.ramo)?;
                let sha = self.wt(&["rev-parse", "HEAD"])?.trim().to_string();
                Ok(Atualizacao::Atualizado { sha, resolvidos })
            }
        }
    }

    /// Prepara e envia um ramo com a reversão de merges do master (PR e commit), dados do mais
    /// antigo ao mais novo. Devolve o nome do ramo.
    pub fn reverter(&self, merges: &[(u64, String)]) -> Result<String, ErroGit> {
        self.conferir_concessao("zylos/reverte", "reverter")?;
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        self.preparar(&principal)?;
        let mut ramo = "zylos/reverte".to_string();
        for (numero, sha) in merges.iter().rev() {
            // O squash da fila tem um pai; o merge do trem ou feito à mão tem dois e pede `-m 1`.
            let pais = self.wt(&["rev-list", "--parents", "-n", "1", sha])?;
            if pais.split_whitespace().count() > 2 {
                self.wt(&["revert", "--no-edit", "-m", "1", sha])?;
            } else {
                self.wt(&["revert", "--no-edit", sha])?;
            }
            ramo.push_str(&format!("-{numero}"));
        }
        // Com o commit no nome: a segunda reversão do mesmo PR não esbarra na primeira.
        if let Some((_, sha)) = merges.last() {
            ramo.push('-');
            ramo.extend(sha.chars().take(12));
        }
        self.enviar(&ramo)?;
        Ok(ramo)
    }

    /// F58.3: arquivos que mudaram entre dois commits (`git diff --name-only`). `None` quando o
    /// git falha (commit ausente, por exemplo).
    pub fn arquivos_mudados(&self, de: &str, ate: &str) -> Option<Vec<String>> {
        if [de, ate].iter().any(|r| r.is_empty() || r.starts_with('-')) {
            return None;
        }
        let saida = self
            .git(&["diff", "--name-only", "--no-renames", de, ate, "--"])
            .ok()?;
        Some(
            saida
                .lines()
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect(),
        )
    }

    /// `true` se o ramo existe no remoto (depois de `buscar`).
    pub fn ramo_existe(&self, ramo: &str) -> Result<bool, ErroGit> {
        self.buscar()?;
        Ok(self
            .git(&["rev-parse", "--verify", "--quiet", &self.ref_remota(ramo)])
            .is_ok())
    }

    /// Publica um ramo novo a partir do master remoto com os arquivos dados (caminho relativo à
    /// raiz do repositório, conteúdo) num único commit com `mensagem`, e envia (push normal,
    /// nunca forçado). Recusa caminho absoluto, com `..`, vazio, ou dentro de `.git`. Recusa se o
    /// ramo já existir no remoto (não sobrescreve trabalho de ninguém). Devolve o sha do commit.
    pub fn publicar_ramo<C: AsRef<[u8]>>(
        &self,
        ramo: &str,
        arquivos: &[(String, C)],
        mensagem: &str,
    ) -> Result<String, ErroGit> {
        self.publicar_ramo_removendo(ramo, arquivos, &[], mensagem)
    }

    /// Publica as fotos de um PR num ramo só delas e devolve o commit, para o link não mudar. Se
    /// uma tentativa anterior já publicou o ramo, devolve o commit que está lá.
    pub fn publicar_fotos(
        &self,
        ramo: &str,
        fotos: &[(String, Vec<u8>)],
        mensagem: &str,
    ) -> Result<String, ErroGit> {
        if self.ramo_existe(ramo)? {
            let sha = self.git(&["rev-parse", &self.ref_remota(ramo)])?;
            return Ok(sha.trim().to_string());
        }
        self.publicar_ramo(ramo, fotos, mensagem)
    }

    /// Como [`GitLocal::publicar_ramo`], apagando também os caminhos de `remover` (que não
    /// precisam existir). Usado pelo PR de carimbo (54.11).
    pub fn publicar_ramo_removendo<C: AsRef<[u8]>>(
        &self,
        ramo: &str,
        arquivos: &[(String, C)],
        remover: &[String],
        mensagem: &str,
    ) -> Result<String, ErroGit> {
        if ramo.is_empty()
            || ramo.starts_with('-')
            || self.git(&["check-ref-format", "--branch", ramo]).is_err()
        {
            return Err(ErroGit::Falhou {
                args: "publicar_ramo".into(),
                saida: format!("nome de ramo inválido: `{ramo}`"),
            });
        }
        self.conferir_concessao(ramo, "publicar_ramo")?;
        if arquivos.is_empty() && remover.is_empty() {
            return Err(ErroGit::Falhou {
                args: "publicar_ramo".into(),
                saida: "lista de arquivos vazia: nada para publicar".into(),
            });
        }
        for caminho in arquivos.iter().map(|(c, _)| c).chain(remover) {
            if !caminho_relativo_seguro(caminho) {
                return Err(ErroGit::Falhou {
                    args: "publicar_ramo".into(),
                    saida: format!(
                        "caminho recusado: `{caminho}` não é um caminho relativo seguro"
                    ),
                });
            }
        }
        self.buscar()?;
        // F54.2: no repositório público, nada com caminho pessoal, id interno ou segredo sai.
        // Só conta linha nova: o que já está no ramo principal já foi publicado.
        if matches!(
            crate::vazamento::visibilidade(&self.repo),
            crate::vazamento::Visibilidade::Publico
        ) {
            let principal = self.ref_remota(&self.principal);
            let mut achados = Vec::new();
            for (caminho, conteudo) in arquivos {
                let conteudo = conteudo.as_ref();
                // Foto não tem linhas para varrer.
                if conteudo.starts_with(CABECALHO_PNG) {
                    continue;
                }
                let Ok(conteudo) = std::str::from_utf8(conteudo) else {
                    achados.extend(crate::vazamento::varrer_bytes(caminho, conteudo));
                    continue;
                };
                let antes = self
                    .git(&["show", &format!("{principal}:{caminho}")])
                    .unwrap_or_default();
                let antigas: std::collections::HashSet<&str> = antes.lines().collect();
                let novas: String = conteudo
                    .lines()
                    .map(|l| if antigas.contains(l) { "" } else { l })
                    .collect::<Vec<_>>()
                    .join("\n");
                achados.extend(crate::vazamento::varrer_texto(caminho, &novas));
            }
            if let Some(a) = achados.first() {
                return Err(ErroGit::Falhou {
                    args: "publicar_ramo".into(),
                    saida: format!(
                        "vazamento recusado no repositório público: {}:{} ({:?}) e mais {}",
                        a.arquivo,
                        a.linha,
                        a.tipo,
                        achados.len() - 1
                    ),
                });
            }
        }
        if self
            .git(&["rev-parse", "--verify", "--quiet", &self.ref_remota(ramo)])
            .is_ok()
        {
            return Err(ErroGit::Falhou {
                args: "publicar_ramo".into(),
                saida: format!("o ramo `{ramo}` já existe no remoto; não vou sobrescrevê-lo"),
            });
        }
        let principal = self.ref_remota(&self.principal);
        self.preparar(&principal)?;
        for (caminho, conteudo) in arquivos {
            let mut prefixo = String::new();
            for parte in caminho.split('/') {
                if !prefixo.is_empty() {
                    prefixo.push('/');
                }
                prefixo.push_str(parte);
                let alvo = self.pasta_trabalho().join(&prefixo);
                if let Ok(meta) = std::fs::symlink_metadata(&alvo) {
                    if meta.file_type().is_symlink() {
                        return Err(ErroGit::Falhou {
                            args: "publicar_ramo".into(),
                            saida: format!(
                                "caminho recusado: `{caminho}` passa por um link simbólico"
                            ),
                        });
                    }
                }
            }
            let destino = self.pasta_trabalho().join(caminho);
            if let Some(pai) = destino.parent() {
                std::fs::create_dir_all(pai)
                    .map_err(|e| ErroGit::Io(format!("criar pasta {}", pai.display()), e))?;
            }
            std::fs::write(&destino, conteudo)
                .map_err(|e| ErroGit::Io(format!("gravar {}", destino.display()), e))?;
            let rel = caminho.as_str();
            self.wt(&["add", "--", rel])?;
        }
        for caminho in remover {
            self.wt(&["rm", "-q", "--ignore-unmatch", "--", caminho])?;
        }
        self.wt(&["commit", "-q", "-m", mensagem])?;
        self.enviar(ramo)?;
        Ok(self.wt(&["rev-parse", "HEAD"])?.trim().to_string())
    }

    /// 54.11: monta e publica o ramo de carimbo depois de um lote. Lê do master atual o
    /// TRACKRECORD, o CHANGELOG e os registros `docs/trackrecord.d/<n>.md` dos PRs que
    /// entraram, junta tudo e apaga os registros copiados. `Ok(None)` quando não há nada a
    /// carimbar (nenhum arquivo mudaria).
    pub fn carimbar(
        &self,
        prs: &[(u64, String)],
    ) -> Result<Option<crate::carimbo::RamoDeCarimbo>, ErroGit> {
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        let ler = |caminho: &str| self.git(&["show", &format!("{principal}:{caminho}")]).ok();
        let mut registros = vec![];
        let mut remover = vec![];
        let mut arquivos = vec![];
        // Sem TRACKRECORD no master os registros ficam onde estão: apagar seria perdê-los.
        if let Some(tr) = ler("docs/TRACKRECORD.md") {
            for (n, _) in prs {
                let caminho = format!("docs/trackrecord.d/{n}.md");
                if let Some(t) = ler(&caminho) {
                    registros.push((*n, t));
                    remover.push(caminho);
                }
            }
            let novo = crate::carimbo::juntar_trackrecord(&tr, &registros);
            if novo != tr {
                arquivos.push(("docs/TRACKRECORD.md".to_string(), novo));
            }
        }
        if let Some(cl) = ler("CHANGELOG.md") {
            let novo = crate::carimbo::changelog_com(&cl, prs);
            if novo != cl {
                arquivos.push(("CHANGELOG.md".to_string(), novo));
            }
        }
        if arquivos.is_empty() && remover.is_empty() {
            return Ok(None);
        }
        let sha = self.git(&["rev-parse", &principal])?;
        let ramo = crate::carimbo::ramo_do_carimbo(sha.trim());
        let numeros: Vec<u64> = prs.iter().map(|(n, _)| *n).collect();
        self.publicar_ramo_removendo(
            &ramo,
            &arquivos,
            &remover,
            &crate::carimbo::titulo(&numeros),
        )?;
        Ok(Some((ramo, arquivos)))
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
    /// Commit da base (master remoto), merge-base com o head do PR e o diff entre os dois
    /// (cortado em `teto` caracteres, guardando o começo), para a revisão de código presa ao par
    /// base × head (F58.9).
    pub fn contexto_revisao(
        &self,
        pr: &Pr,
        teto: usize,
    ) -> Result<(String, String, String), ErroGit> {
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        let base = self.git(&["rev-parse", &principal])?.trim().to_string();
        let mb = self
            .git(&["merge-base", &base, &pr.sha])?
            .trim()
            .to_string();
        let diff = self.git(&["diff", "--no-color", "--no-ext-diff", &mb, &pr.sha])?;
        let diff = mascarar(&diff, &self.segredos);
        let diff = if diff.chars().count() > teto {
            let mut d: String = diff.chars().take(teto).collect();
            d.push_str("\n[… diff cortado aqui; o resto não foi enviado]\n");
            d
        } else {
            diff
        };
        Ok((base, mb, diff))
    }

    /// O arquivo existe no commit? Diferente de [`Self::ler_no_commit`], não confunde "não
    /// existe" com "não consegui olhar".
    pub fn existe_no_commit(&self, sha: &str, caminho: &str) -> Result<bool, ErroGit> {
        let olhar = || self.git(&["ls-tree", "--name-only", sha, "--", caminho]);
        let saida = olhar().or_else(|_| self.buscar().and_then(|_| olhar()))?;
        Ok(!saida.trim().is_empty())
    }

    /// Mensagens dos commits que só o PR tem.
    pub fn mensagens(&self, pr: &Pr) -> Result<String, ErroGit> {
        let intervalo = format!("{}..{}", self.base_do_pr(pr)?, pr.sha);
        self.git(&["log", "--format=%B", &intervalo])
    }

    /// Chave, caminho pessoal, e-mail ou id interno nos commits do PR (F54.2), já mascarados.
    pub fn vazamentos(&self, pr: &Pr) -> Result<String, ErroGit> {
        let base = self.base_do_pr(pr)?;
        let ramo = &pr.ramo;
        let veredito = crate::vazamento::verificar_push(
            &self.repo,
            &self.remoto,
            &self.principal,
            &format!("{ramo} {} {ramo} {base}", pr.sha),
            crate::vazamento::visibilidade(&self.repo),
        )
        .map_err(|saida| ErroGit::Falhou {
            args: "vazamentos".into(),
            saida,
        })?;
        Ok(if veredito.barra() {
            veredito.relatorio()
        } else {
            String::new()
        })
    }

    /// Onde o PR saiu do principal: daí em diante os commits são só dele.
    fn base_do_pr(&self, pr: &Pr) -> Result<String, ErroGit> {
        self.buscar()?;
        let principal = self.ref_remota(&self.principal);
        let base = self.git(&["merge-base", &principal, &pr.sha])?;
        Ok(base.trim().to_string())
    }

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
                    saida: format!("código {codigo}: {}", self.publico(&saida, 2000)),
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
        Ok(self.publico(&texto, TETO_TRECHOS))
    }

    /// 85.7: roda os testes novos do PR com o conserto e sem ele. Tudo na worktree da fila, que
    /// volta ao commit do PR no fim. Se o processo morrer no meio, a próxima
    /// `GitLocal::preparar` a limpa antes de usar.
    pub fn provar_teste(&self, pr: &Pr) -> Prova {
        self.tentar_prova(pr)
            .unwrap_or_else(|motivo| Prova::NaoRodou { motivo })
    }

    fn tentar_prova(&self, pr: &Pr) -> Result<Prova, String> {
        let texto = |e: ErroGit| e.to_string();
        self.buscar().map_err(texto)?;
        let principal = self.ref_remota(&self.principal);
        self.auditar_pr(&principal, pr)?;
        let base = self
            .git(&["merge-base", &principal, &pr.sha])
            .map_err(texto)?;
        let base = base.trim();
        let mudados = self.mudados(base, &pr.sha)?;
        let novos = testes_novos(&mudados);
        if novos.is_empty() {
            return Ok(julgar(
                &ResultadoTeste::Verde,
                &ResultadoTeste::Verde,
                &novos,
            ));
        }
        self.preparar(&pr.sha).map_err(texto)?;
        let com = self.rodar_teste(&novos);
        let prova = if com == ResultadoTeste::Verde {
            self.preparar(&pr.sha)
                .and_then(|_| self.desfazer_conserto(base, &mudados))
                .map(|_| julgar(&com, &self.rodar_teste(&novos), &novos))
        } else {
            Ok(julgar(&com, &com, &novos))
        };
        self.preparar(&pr.sha)
            .map_err(|e| format!("a pasta da fila não voltou ao commit do PR: {e}"))?;
        prova.map_err(texto)
    }

    /// Os arquivos que o PR mudou, com o conteúdo dos dois lados.
    fn mudados(&self, base: &str, sha: &str) -> Result<Vec<Mudado>, String> {
        let saida = self
            .git_bytes(&[
                "diff-tree",
                "-r",
                "-z",
                "--no-renames",
                "--name-only",
                base,
                sha,
            ])
            .map_err(|e| e.to_string())?;
        saida
            .split(|b| *b == 0)
            .filter(|nome| !nome.is_empty())
            .map(|nome| {
                let caminho = std::str::from_utf8(nome)
                    .ok()
                    .filter(|c| caminho_relativo_seguro(c))
                    .ok_or_else(|| {
                        format!(
                            "nome de arquivo recusado: {}",
                            String::from_utf8_lossy(nome)
                        )
                    })?;
                let lado = |c: &str| self.conteudo(c, caminho).map_err(|e| e.to_string());
                Ok(Mudado {
                    caminho: caminho.to_string(),
                    antes: lado(base)?,
                    depois: lado(sha)?,
                })
            })
            .collect()
    }

    /// O arquivo inteiro num commit; `None` se não existe nele.
    fn conteudo(&self, commit: &str, caminho: &str) -> Result<Option<Vec<u8>>, ErroGit> {
        // Sem `:(literal)`, um nome com `*` ou `[` casaria com outros arquivos.
        let literal = format!(":(literal){caminho}");
        let existe = self.git_bytes(&["ls-tree", "-z", "--name-only", commit, "--", &literal])?;
        if existe.is_empty() {
            return Ok(None);
        }
        self.git_bytes(&["show", &format!("{commit}:{caminho}")])
            .map(Some)
    }

    /// Deixa na worktree o código da base com os testes do PR.
    fn desfazer_conserto(&self, base: &str, mudados: &[Mudado]) -> Result<(), ErroGit> {
        for (m, volta) in mudados.iter().zip(voltas(mudados)) {
            if volta == Volta::Fica {
                continue;
            }
            let literal = format!(":(literal){}", m.caminho);
            if m.antes.is_none() {
                self.wt(&["rm", "-q", "-f", "--", &literal])?;
                continue;
            }
            self.wt(&["checkout", "-q", base, "--", &literal])?;
            if let Volta::Misto(texto) = volta {
                let destino = self.pasta_trabalho().join(&m.caminho);
                std::fs::write(&destino, texto)
                    .map_err(|e| ErroGit::Io(format!("gravar {}", destino.display()), e))?;
            }
        }
        Ok(())
    }
}

/// Máximo de arquivos em conflito lidos por PR.
const MAX_ARQUIVOS_CONFLITO: usize = 8;

/// Teto de caracteres dos trechos em conflito.
const TETO_TRECHOS: usize = 12000;

/// Só os blocos de conflito (`<<<<<<<` até `>>>>>>>`, inclusive) com `contexto` linhas antes e
/// depois. Blocos cujos contextos se sobrepõem ou encostam viram um trecho só (sem repetir
/// linhas); trechos separados ficam divididos por uma linha `...`. Sem marcadores: vazio.
/// Caminho relativo à raiz do repositório que pode ser gravado: sem `..`, `.`, partes vazias,
/// `.git` (em qualquer caixa), raiz absoluta ou letra de unidade. Aceita `/` ou `\\`.
/// Nomes dos testes que falharam na saída do libtest (`test modulo::nome ... FAILED`), sem
/// repetição e na ordem em que aparecem. Nome estranho (espaço, aspas) fica de fora.
pub fn testes_falhos(saida: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for l in saida.lines() {
        let Some(nome) = l
            .trim()
            .strip_prefix("test ")
            .and_then(|r| r.strip_suffix(" ... FAILED"))
        else {
            continue;
        };
        // O nome vira argumento do comando de teste: nada que pareça opção (`-x`, `--y`).
        let valido = nome.starts_with(|c: char| c.is_alphanumeric() || c == '_')
            && nome
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'));
        if valido && !v.iter().any(|x| x == nome) {
            v.push(nome.to_string());
        }
    }
    v
}

fn caminho_relativo_seguro(caminho: &str) -> bool {
    let c = caminho.replace('\\', "/");
    !c.is_empty()
        && !c.starts_with('/')
        && !c.contains(':')
        && c.split('/').all(|parte| {
            !parte.is_empty()
                && parte != "."
                && parte != ".."
                && !parte.eq_ignore_ascii_case(".git")
        })
}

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
    // Sem o `--`, o kill do procps 4.0.4 (Ubuntu 24.04) lê só o primeiro dígito do grupo: `-1840`
    // vira `-1`, que é todo processo do usuário.
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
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
        self.testar_so(prefixo, lote, &[])
    }

    fn testar_so(&mut self, prefixo: &[Pr], lote: &[Pr], testes: &[String]) -> ResultadoTeste {
        if let Err(e) = self.buscar() {
            return ResultadoTeste::Vermelho {
                motivo: format!("não consegui buscar o remoto: {e}"),
            };
        }
        let principal = self.ref_remota(&self.principal);
        // F58.1: antes de pôr qualquer arquivo de PR na pasta ou rodar teste.
        for pr in prefixo.iter().chain(lote) {
            if let Err(motivo) = self.auditar_pr(&principal, pr) {
                return ResultadoTeste::Vermelho { motivo };
            }
        }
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
        self.rodar_teste(testes)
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
    fn le_os_testes_que_falharam() {
        let saida = "running 3 tests\ntest a::ok ... ok\ntest a::quebra ... FAILED\ntest b::c::d ... FAILED\n\nfailures:\n    a::quebra\ntest a::quebra ... FAILED\ntest x y ... FAILED\ntest --config=x ... FAILED\ntest -q ... FAILED\n";
        assert_eq!(testes_falhos(saida), vec!["a::quebra", "b::c::d"]);
        assert!(testes_falhos("test result: ok. 3 passed").is_empty());
    }

    #[test]
    fn sem_marcadores_e_vazio() {
        assert_eq!(blocos_com_contexto("a\nb\n", 3), "");
    }

    #[test]
    fn ler_no_commit_le_do_commit_e_recusa_caminho_inseguro() {
        let dir = tempfile::tempdir().expect("tempdir");
        let r = dir.path();
        let ok = |args: &[&str]| assert_eq!(git_teste(r, args).0, 0, "git {args:?}");
        ok(&["init", "-q", "-b", "master"]);
        std::fs::write(r.join("a.txt"), "conteudo\n").expect("escrever");
        ok(&["add", "a.txt"]);
        ok(&["commit", "-qm", "base"]);
        let (_, sha) = git_teste(r, &["rev-parse", "HEAD"]);
        let sha = sha.trim();
        let gl = GitLocal::novo(r.to_path_buf(), vec![]);
        assert_eq!(
            gl.ler_no_commit(sha, "a.txt").as_deref(),
            Some("conteudo\n")
        );
        assert_eq!(gl.ler_no_commit(sha, "../x"), None);
        assert_eq!(gl.ler_no_commit(sha, "nao-existe.txt"), None);
        assert_eq!(gl.ler_no_commit("", "a.txt"), None);
    }

    #[test]
    fn ler_no_commit_busca_o_commit_que_ainda_nao_chegou() {
        let dir = tempfile::tempdir().unwrap();
        let (origem, copia) = (dir.path().join("origem"), dir.path().join("copia"));
        std::fs::create_dir(&origem).unwrap();
        let commit = |texto: &str| {
            std::fs::write(origem.join("a.txt"), texto).unwrap();
            assert_eq!(git_teste(&origem, &["add", "a.txt"]).0, 0);
            assert_eq!(git_teste(&origem, &["commit", "-qm", "x"]).0, 0);
            git_teste(&origem, &["rev-parse", "HEAD"])
                .1
                .trim()
                .to_string()
        };
        assert_eq!(git_teste(&origem, &["init", "-q", "-b", "master"]).0, 0);
        commit("velho");
        assert_eq!(
            git_teste(dir.path(), &["clone", "-q", "origem", "copia"]).0,
            0
        );
        let novo = commit("novo");
        let gl = GitLocal::novo(copia, vec![]);
        assert_eq!(gl.ler_no_commit(&novo, "a.txt").as_deref(), Some("novo"));
        assert_eq!(gl.ler_no_commit(&"0".repeat(40), "a.txt"), None);
    }

    #[test]
    fn caminho_local_nao_sai_em_nenhuma_escrita() {
        let pastas = [
            (PathBuf::from(r"C:\Users\fulana\proj\.zylos-fila"), "."),
            (PathBuf::from(r"C:\Users\fulana\proj"), "."),
            (PathBuf::from(r"C:\Users\fulana"), "~"),
        ];
        let saida = r#"panicked at C:\Users\fulana\proj\.zylos-fila\src\a.rs:3
c:/users/fulana/proj/src/b.rs {"p":"C:\\Users\\fulana\\x"} \\?\C:\Users\fulana\proj\c /c/Users/fulana/d é"#;
        let limpo = sem_caminhos_locais(saida, &pastas);
        assert!(!limpo.to_lowercase().contains("fulana"), "{limpo}");
        assert!(
            limpo.contains(r".\src\a.rs:3") && limpo.contains("./src/b.rs"),
            "{limpo}"
        );
        let unix = [(PathBuf::from("/home/fulana"), "~")];
        assert_eq!(
            sem_caminhos_locais("/home/fulana/x /home/fulanao", &unix),
            "~/x /home/fulanao"
        );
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

#[cfg(test)]
mod testes_publicar {
    use super::*;

    /// Como `git_teste` dos outros testes: roda git em `dir` e devolve (código, stdout).
    fn git_t(dir: &Path, args: &[&str]) -> (i32, String) {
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
            .args(args)
            .output()
            .expect("git não rodou");
        (
            s.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&s.stdout),
                String::from_utf8_lossy(&s.stderr)
            ),
        )
    }

    /// Monta remoto bare + clone de trabalho (com commit no master) + clone dedicado da fila.
    fn montar() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let base = dir.path();
        let bare = base.join("remoto.git");
        let trabalho = base.join("trabalho");
        let clone = base.join("fila");
        let (c1, _) = git_t(
            base,
            &[
                "init",
                "-q",
                "--bare",
                "-b",
                "master",
                &bare.to_string_lossy(),
            ],
        );
        let bare_str = bare.to_string_lossy().to_string();
        assert_eq!(c1, 0, "bare: {bare_str}");
        let (c2, o2) = git_t(
            base,
            &["clone", "-q", &bare_str, &trabalho.to_string_lossy()],
        );
        assert_eq!(c2, 0, "clone: {o2}");
        std::fs::write(trabalho.join("inicial.txt"), "base\n").expect("escrever");
        git_t(&trabalho, &["add", "--", "inicial.txt"]);
        let (c3, o3) = git_t(&trabalho, &["commit", "-q", "-m", "inicial"]);
        assert_eq!(c3, 0, "commit: {o3}");
        let (c4, o4) = git_t(&trabalho, &["push", "-q", "origin", "master"]);
        assert_eq!(c4, 0, "push: {o4}");
        let (c5, o5) = git_t(base, &["clone", "-q", &bare_str, &clone.to_string_lossy()]);
        assert_eq!(c5, 0, "clone fila: {o5}");
        (dir, bare, trabalho, clone)
    }

    fn g(bare: &Path, args: &[&str]) -> (i32, String) {
        let mut a = vec!["--git-dir".to_string(), bare.to_string_lossy().to_string()];
        a.extend(args.iter().map(|s| s.to_string()));
        let refs: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
        git_t(Path::new("."), &refs)
    }

    /// Defeito 111: os PRs do trem entram num envio só; ramo que andou depois do teste, não.
    #[test]
    fn trem_publica_os_prs_num_envio_so() {
        let (_dir, bare, trabalho, clone) = montar();
        let antes = git_t(&trabalho, &["rev-parse", "HEAD"])
            .1
            .trim()
            .to_string();
        let prs: Vec<Pr> = (1..=2)
            .map(|n| {
                let ramo = format!("pr-{n}");
                git_t(&trabalho, &["checkout", "-qB", &ramo, &antes]);
                std::fs::write(trabalho.join(format!("{n}.txt")), "x\n").expect("escrever");
                git_t(&trabalho, &["add", "-A"]);
                git_t(&trabalho, &["commit", "-q", "-m", "pr"]);
                git_t(&trabalho, &["push", "-q", "origin", &ramo]);
                Pr {
                    numero: n,
                    titulo: "t".into(),
                    ramo,
                    base: "master".into(),
                    sha: git_t(&trabalho, &["rev-parse", "HEAD"]).1.trim().into(),
                    autor: "ana".into(),
                    rascunho: false,
                    de_fork: false,
                    criado_em: String::new(),
                }
            })
            .collect();
        let gl = GitLocal::novo(clone, vec![]);
        let mut velho = prs.clone();
        velho[1].sha = antes.clone();
        assert_eq!(gl.publicar_trem(&antes, &velho).unwrap(), None);
        assert_eq!(g(&bare, &["rev-parse", "master"]).1.trim(), antes);

        let merges = gl.publicar_trem(&antes, &prs).unwrap().unwrap();
        assert_eq!(merges.len(), 2);
        assert_eq!(g(&bare, &["rev-parse", "master"]).1.trim(), merges[1].1);
        for p in &prs {
            let (dentro, _) = g(&bare, &["merge-base", "--is-ancestor", &p.sha, "master"]);
            assert_eq!(dentro, 0);
        }
        // O master já não é o `antes` do teste: nada é enviado por cima.
        assert_eq!(gl.publicar_trem(&antes, &prs[..1]).unwrap(), None);
        assert_eq!(g(&bare, &["rev-parse", "master"]).1.trim(), merges[1].1);
    }

    #[test]
    fn contexto_da_revisao_traz_base_merge_base_e_diff_do_pr() {
        let (_dir, _bare, trabalho, clone) = montar();
        let (_, inicial) = git_t(&trabalho, &["rev-parse", "HEAD"]);
        git_t(&trabalho, &["checkout", "-qb", "pr-1"]);
        std::fs::write(trabalho.join("novo.txt"), "linha do PR\n").expect("escrever");
        git_t(&trabalho, &["add", "--", "novo.txt"]);
        git_t(&trabalho, &["commit", "-q", "-m", "pr"]);
        let (_, head) = git_t(&trabalho, &["rev-parse", "HEAD"]);
        git_t(&trabalho, &["push", "-q", "origin", "pr-1"]);
        // O master anda depois: a base muda, o merge-base continua o commit inicial.
        git_t(&trabalho, &["checkout", "-q", "master"]);
        std::fs::write(trabalho.join("outro.txt"), "do master\n").expect("escrever");
        git_t(&trabalho, &["add", "--", "outro.txt"]);
        git_t(&trabalho, &["commit", "-q", "-m", "master anda"]);
        let (_, base) = git_t(&trabalho, &["rev-parse", "HEAD"]);
        git_t(&trabalho, &["push", "-q", "origin", "master"]);

        let gl = GitLocal::novo(clone, vec![]);
        let pr = Pr {
            numero: 1,
            titulo: "t".into(),
            ramo: "pr-1".into(),
            base: "master".into(),
            sha: head.trim().into(),
            autor: "zylos".into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        };
        let (b, mb, diff) = gl.contexto_revisao(&pr, 10_000).expect("contexto");
        assert_eq!(b, base.trim());
        assert_eq!(mb, inicial.trim());
        assert!(diff.contains("+linha do PR"), "{diff}");
        assert!(!diff.contains("do master"), "o diff é só do PR: {diff}");
        let (_, _, cortado) = gl.contexto_revisao(&pr, 20).expect("contexto");
        assert!(cortado.contains("diff cortado aqui"));
    }

    #[test]
    fn concessao_libera_so_o_prefixo_e_revogar_fecha_na_hora() {
        use crate::concessao::{agora_unix, Concessoes};
        let (_dir, bare, _trabalho, clone) = montar();
        let mut gl = GitLocal::novo(clone, vec![]);
        let c = std::sync::Arc::new(Concessoes::nova());
        gl.concessoes = Some(c.clone());
        let arquivos = vec![("a.txt".to_string(), "a\n".to_string())];
        // Sem concessão: recusa antes da rede.
        let e = gl.publicar_ramo("zylos/a", &arquivos, "m").unwrap_err();
        assert!(e.to_string().contains("permissão"), "{e}");
        let id = c
            .conceder(vec!["zylos/".into()], 600, agora_unix())
            .expect("conceder");
        gl.publicar_ramo("zylos/a", &arquivos, "m")
            .expect("dentro do prefixo");
        let e = gl.publicar_ramo("outro/b", &arquivos, "m").unwrap_err();
        assert!(e.to_string().contains("fora dos prefixos"), "{e}");
        c.revogar(&id).expect("revogar");
        let e = gl.publicar_ramo("zylos/c", &arquivos, "m").unwrap_err();
        assert!(e.to_string().contains("revogada"), "{e}");
        let (_, ramos) = git_t(&bare, &["branch", "--list"]);
        assert!(
            ramos.contains("zylos/a") && !ramos.contains("outro/b") && !ramos.contains("zylos/c")
        );
    }

    #[test]
    fn atualizar_ramo_e_reverter_fora_do_prefixo_nao_tocam_o_remoto() {
        use crate::concessao::{agora_unix, Concessoes};
        let (_dir, bare, _trabalho, clone) = montar();
        let mut gl = GitLocal::novo(clone, vec![]);
        let c = std::sync::Arc::new(Concessoes::nova());
        gl.concessoes = Some(c.clone());
        c.conceder(vec!["robo/".into()], 600, agora_unix()).unwrap();
        let pr = Pr {
            numero: 1,
            titulo: "t".into(),
            ramo: "outro/b".into(),
            base: "master".into(),
            sha: String::new(),
            autor: "ana".into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        };
        let e = gl.atualizar_ramo(&pr).unwrap_err();
        assert!(e.to_string().contains("fora dos prefixos"), "{e}");
        let e = gl.reverter(&[(1, "abc123".into())]).unwrap_err();
        assert!(e.to_string().contains("fora dos prefixos"), "{e}");
        let (_, ramos) = git_t(&bare, &["branch", "--list"]);
        assert!(!ramos.contains("outro/b") && !ramos.contains("zylos/reverte"));
    }

    #[test]
    fn fotos_vao_inteiras_num_ramo_so_delas_e_uma_vez_so() {
        let (_dir, bare, _trabalho, clone) = montar();
        let gl = GitLocal::novo(clone, vec![]);
        let foto = [CABECALHO_PNG, &[0, 255, 254, 10, 13][..]].concat();
        let fotos = vec![("docs/fotos-de-pr/m1/antes.png".to_string(), foto.clone())];
        let sha = gl
            .publicar_fotos("zylos/m1-fotos", &fotos, "fotos")
            .expect("publicar");
        let (c, tamanho) = g(
            &bare,
            &[
                "cat-file",
                "-s",
                "zylos/m1-fotos:docs/fotos-de-pr/m1/antes.png",
            ],
        );
        assert_eq!((c, tamanho.trim()), (0, foto.len().to_string().as_str()));
        let de_novo = gl
            .publicar_fotos("zylos/m1-fotos", &fotos, "fotos")
            .expect("publicar de novo");
        assert_eq!(de_novo, sha);
    }

    #[test]
    fn cria_ramo_no_remoto_com_arquivo_e_mensagem() {
        let (_dir, bare, _trabalho, clone) = montar();
        let gl = GitLocal::novo(clone, vec![]);
        let arquivos = vec![
            ("docs/leia-me.md".to_string(), "# olá\n".to_string()),
            ("codigo.rs".to_string(), "fn main() {}\n".to_string()),
        ];
        let sha = gl
            .publicar_ramo("zylos/fix-1", &arquivos, "corrige a coisa")
            .expect("publicar_ramo falhou");
        assert_eq!(sha.len(), 40);
        let (c, saida) = g(&bare, &["show", "zylos/fix-1:docs/leia-me.md"]);
        assert_eq!(c, 0, "show: {saida}");
        assert_eq!(saida, "# olá\n");
        let (c2, s2) = g(&bare, &["show", "zylos/fix-1:codigo.rs"]);
        assert_eq!(c2, 0, "show: {s2}");
        assert_eq!(s2, "fn main() {}\n");
        let (c3, s3) = g(&bare, &["log", "-1", "--format=%s", "zylos/fix-1"]);
        assert_eq!(c3, 0, "log: {s3}");
        assert_eq!(s3.trim(), "corrige a coisa");
        // O ramo novo parte do master remoto.
        let (c4, s4) = g(
            &bare,
            &["merge-base", "--is-ancestor", "master", "zylos/fix-1"],
        );
        assert_eq!(c4, 0, "merge-base: {s4}");
    }

    #[test]
    fn carimbo_junta_registros_e_changelog_e_apaga_os_copiados() {
        let (_dir, bare, trabalho, clone) = montar();
        std::fs::create_dir_all(trabalho.join("docs/trackrecord.d")).expect("pasta");
        std::fs::write(trabalho.join("docs/TRACKRECORD.md"), "# Registro\n").expect("tr");
        std::fs::write(
            trabalho.join("CHANGELOG.md"),
            "# Changelog\n\n## [1.0.0]\n\n- velho\n",
        )
        .expect("cl");
        std::fs::write(trabalho.join("docs/trackrecord.d/7.md"), "### 7: feito\n").expect("r7");
        git_t(&trabalho, &["add", "-A"]);
        git_t(&trabalho, &["commit", "-q", "-m", "docs"]);
        let (c, o) = git_t(&trabalho, &["push", "-q", "origin", "master"]);
        assert_eq!(c, 0, "push: {o}");
        let gl = GitLocal::novo(clone, vec![]);
        let (ramo, arquivos) = gl
            .carimbar(&[(7, "Sete".into()), (8, "Oito".into())])
            .expect("carimbar")
            .expect("tinha o que carimbar");
        assert!(ramo.starts_with("zylos/carimbo/"));
        let caminhos: Vec<&str> = arquivos.iter().map(|(c, _)| c.as_str()).collect();
        assert_eq!(caminhos, ["docs/TRACKRECORD.md", "CHANGELOG.md"]);
        let (_, tr) = g(&bare, &["show", &format!("{ramo}:docs/TRACKRECORD.md")]);
        assert_eq!(tr, "# Registro\n\n### 7: feito\n");
        let (_, cl) = g(&bare, &["show", &format!("{ramo}:CHANGELOG.md")]);
        assert!(
            cl.contains("## [Não lançado]\n\n- #7 Sete\n- #8 Oito\n\n## [1.0.0]"),
            "{cl}"
        );
        let (c, _) = g(
            &bare,
            &["cat-file", "-e", &format!("{ramo}:docs/trackrecord.d/7.md")],
        );
        assert_ne!(c, 0, "o registro copiado sai do ramo");
        // Defeito 349: a fila reconhece o commit que fez, e só ele.
        let (_, sha) = g(&bare, &["rev-parse", &ramo]);
        let feitos: Vec<_> = gl.commits_feitos().into_iter().collect();
        assert_eq!(feitos, [sha.trim()]);
    }

    #[test]
    fn ramo_ja_existente_da_erro() {
        let (_dir, bare, _trabalho, clone) = montar();
        let gl = GitLocal::novo(clone, vec![]);
        let arquivos = vec![("a.txt".to_string(), "a\n".to_string())];
        gl.publicar_ramo("zylos/dup", &arquivos, "primeira")
            .expect("primeira publicação falhou");
        let r = gl.publicar_ramo("zylos/dup", &arquivos, "segunda");
        assert!(r.is_err(), "segunda publicação devia falhar");
        let (c, s) = g(&bare, &["log", "-1", "--format=%s", "zylos/dup"]);
        assert_eq!(c, 0, "log: {s}");
        assert_eq!(s.trim(), "primeira", "o remoto não devia ter mudado");
    }

    #[test]
    fn caminho_seguro_so_relativo_e_fora_do_git() {
        for ok in ["a.txt", "crates/x/tests/cacador_1.rs", "docs/a b.md"] {
            assert!(caminho_relativo_seguro(ok), "{ok}");
        }
        for ruim in [
            "",
            "/abs",
            "../fora",
            "a/../b",
            "a//b",
            "./a",
            ".git/config",
            ".GIT/hooks/x",
            "a/.Git/x",
            "C:/x",
            "..\\fora",
            "a\\..\\b",
        ] {
            assert!(!caminho_relativo_seguro(ruim), "{ruim}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_no_caminho_e_recusado() {
        let (_dir, bare, trabalho, clone) = montar();
        std::os::unix::fs::symlink("/tmp", trabalho.join("atalho")).expect("symlink");
        assert_eq!(git_t(&trabalho, &["add", "--", "atalho"]).0, 0);
        assert_eq!(git_t(&trabalho, &["commit", "-q", "-m", "link"]).0, 0);
        assert_eq!(git_t(&trabalho, &["push", "-q", "origin", "master"]).0, 0);
        let gl = GitLocal::novo(clone, vec![]);
        assert!(!gl.ramo_existe("zylos/link").expect("ramo_existe"));
        let r = gl.publicar_ramo("zylos/link", &[("atalho/x.txt".into(), "x")], "m");
        let erro = r.expect_err("devia recusar o link").to_string();
        assert!(erro.contains("link simbólico"), "{erro}");
        let (_, ramos) = g(&bare, &["branch", "--list", "zylos/link"]);
        assert!(ramos.trim().is_empty(), "{ramos}");
        gl.publicar_ramo("zylos/link", &[("ok.txt".into(), "ok")], "m")
            .expect("publicação boa");
        assert!(gl.ramo_existe("zylos/link").expect("ramo_existe"));
    }

    #[test]
    fn nome_de_ramo_que_o_git_nao_aceita_e_recusado() {
        let (_dir, _bare, _trabalho, clone) = montar();
        let gl = GitLocal::novo(clone, vec![]);
        for ruim in ["a:b", "a b", "a..b", "x.lock", "a~1"] {
            assert!(
                gl.publicar_ramo(ruim, &[("a.txt".into(), "a")], "m")
                    .is_err(),
                "{ruim}"
            );
        }
    }

    #[test]
    fn caminhos_perigosos_sao_recusados() {
        let (_dir, bare, _trabalho, clone) = montar();
        let gl = GitLocal::novo(clone, vec![]);
        for caminho in ["../fora.txt", "/abs.txt", ".git/config"] {
            let arquivos = vec![(caminho.to_string(), "x\n".to_string())];
            let r = gl.publicar_ramo("zylos/ruim", &arquivos, "não deve valer");
            assert!(r.is_err(), "`{caminho}` devia ser recusado");
        }
        let (_, ramos) = g(&bare, &["branch", "--list", "zylos/ruim"]);
        assert!(
            ramos.trim().is_empty(),
            "nenhum ramo novo devia existir: {ramos}"
        );
    }

    #[test]
    fn lista_vazia_e_ramo_invalido_da_erro() {
        let (_dir, bare, _trabalho, clone) = montar();
        let gl = GitLocal::novo(clone, vec![]);
        let arquivos = vec![("a.txt".to_string(), "a\n".to_string())];
        assert!(gl
            .publicar_ramo::<String>("zylos/vazia", &[], "nada")
            .is_err());
        assert!(gl.publicar_ramo("", &arquivos, "sem nome").is_err());
        assert!(gl.publicar_ramo("-dash", &arquivos, "traço").is_err());
        let (_, ramos) = g(&bare, &["branch", "--list", "zylos/*"]);
        assert!(
            ramos.trim().is_empty(),
            "nenhum ramo devia ter sido criado: {ramos}"
        );
    }

    fn commitar_no_ramo(trabalho: &Path, ramo: &str, arquivos: &[(&str, &str)]) -> String {
        git_t(trabalho, &["checkout", "-q", "-b", ramo]);
        for (caminho, conteudo) in arquivos {
            let destino = trabalho.join(caminho);
            std::fs::create_dir_all(destino.parent().expect("pai")).expect("mkdir");
            std::fs::write(&destino, conteudo).expect("escrever");
        }
        #[cfg(unix)]
        if ramo == "link" {
            std::os::unix::fs::symlink("inicial.txt", trabalho.join("atalho")).expect("link");
        }
        git_t(trabalho, &["add", "-A"]);
        let (c, o) = git_t(trabalho, &["commit", "-q", "-m", ramo]);
        assert_eq!(c, 0, "commit: {o}");
        let (_, sha) = git_t(trabalho, &["rev-parse", "HEAD"]);
        let (c, o) = git_t(trabalho, &["push", "-q", "origin", ramo]);
        assert_eq!(c, 0, "push: {o}");
        git_t(trabalho, &["checkout", "-q", "master"]);
        sha.trim().to_string()
    }

    fn pr_de(numero: u64, ramo: &str, sha: &str) -> Pr {
        Pr {
            numero,
            titulo: ramo.into(),
            ramo: ramo.into(),
            base: "master".into(),
            sha: sha.into(),
            autor: "zylos".into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        }
    }

    #[test]
    fn higiene_passa_pr_limpo_e_barra_cargo_config_ate_ser_aceito() {
        let (_dir, _bare, trabalho, clone) = montar();
        let limpo = commitar_no_ramo(&trabalho, "limpo", &[("docs/ok.md", "ok\n")]);
        let cargo = commitar_no_ramo(&trabalho, "cargo", &[(".cargo/config.toml", "[build]\n")]);
        let mut gl = GitLocal::novo(clone, vec![]);
        gl.buscar().unwrap();
        assert_eq!(
            gl.auditar_pr("origin/master", &pr_de(1, "limpo", &limpo)),
            Ok(())
        );
        let e = gl
            .auditar_pr("origin/master", &pr_de(2, "cargo", &cargo))
            .unwrap_err();
        assert!(e.contains("#2") && e.contains(".cargo/config.toml"), "{e}");
        gl.higiene_aceitos = vec![".cargo/config.toml".into()];
        assert_eq!(
            gl.auditar_pr("origin/master", &pr_de(2, "cargo", &cargo)),
            Ok(())
        );
    }

    #[test]
    fn bancada_recusa_pr_com_truque_sem_rodar_o_teste() {
        let (dir, _bare, trabalho, clone) = montar();
        let sha = commitar_no_ramo(&trabalho, "toolchain", &[("rust-toolchain.toml", "x\n")]);
        let marca = dir.path().join("rodou");
        let mut gl = GitLocal::novo(
            clone.clone(),
            vec![
                "git".into(),
                "init".into(),
                marca.to_string_lossy().to_string(),
            ],
        );
        let r = gl.testar(&[], &[pr_de(7, "toolchain", &sha)]);
        assert!(
            matches!(&r, ResultadoTeste::Vermelho { motivo } if motivo.contains("rust-toolchain.toml")),
            "{r:?}"
        );
        assert!(!marca.exists(), "o teste não podia ter rodado");
        assert!(
            !clone.join(".zylos-fila").exists(),
            "a pasta da fila não podia ser montada"
        );
    }

    #[cfg(unix)]
    #[test]
    fn higiene_barra_link_simbolico() {
        let (_dir, _bare, trabalho, clone) = montar();
        let sha = commitar_no_ramo(&trabalho, "link", &[]);
        let gl = GitLocal::novo(clone, vec![]);
        gl.buscar().unwrap();
        let e = gl
            .auditar_pr("origin/master", &pr_de(3, "link", &sha))
            .unwrap_err();
        assert!(e.contains("atalho") && e.contains("link simbólico"), "{e}");
    }

    /// Imita o `cargo test` com um teste só, `pega_defeito`: `falha_se` é a condição do shell em
    /// que ele falha, e `antes` roda primeiro.
    #[cfg(unix)]
    fn fila_com_teste(clone: PathBuf, antes: &str, falha_se: &str) -> GitLocal {
        let resumo = |r: &str, ok, mal| {
            format!(
                "echo 'test result: {r}. {ok} passed; {mal} failed; 0 ignored; 0 measured; \
                 0 filtered out; finished in 0.00s'"
            )
        };
        let script = format!(
            "{antes}\nif {falha_se}; then echo 'test testes::pega_defeito ... FAILED'; {}; exit 101; \
             fi; echo 'test testes::pega_defeito ... ok'; {}",
            resumo("FAILED", 0, 1),
            resumo("ok", 1, 0)
        );
        GitLocal::novo(clone, vec!["sh".into(), "-c".into(), script, "sh".into()])
    }

    /// Um master com defeito em `src/lib.rs` e um PR que o conserta, com `extra` junto.
    #[cfg(unix)]
    fn conserto(trabalho: &Path, extra: &[(&str, &str)]) -> Pr {
        std::fs::create_dir_all(trabalho.join("src")).expect("src");
        std::fs::write(trabalho.join("src/lib.rs"), "// defeito\n").expect("escrever");
        git_t(trabalho, &["add", "-A"]);
        git_t(trabalho, &["commit", "-q", "-m", "defeito"]);
        let (c, o) = git_t(trabalho, &["push", "-q", "origin", "master"]);
        assert_eq!(c, 0, "push: {o}");
        let mut arquivos = vec![("src/lib.rs", "// certo\n"), ("src/novo.rs", "// novo\n")];
        arquivos.extend(extra);
        let sha = commitar_no_ramo(trabalho, "conserto", &arquivos);
        pr_de(1, "conserto", &sha)
    }

    #[cfg(unix)]
    const CASO: (&str, &str) = ("tests/caso.rs", "#[test]\nfn pega_defeito() {}\n");

    #[cfg(unix)]
    fn assert_pasta_no_commit(gl: &GitLocal, pr: &Pr) {
        let pasta = gl.pasta_trabalho();
        let (_, estado) = git_t(&pasta, &["status", "--porcelain"]);
        assert_eq!(estado, "");
        let (_, head) = git_t(&pasta, &["rev-parse", "HEAD"]);
        assert_eq!(head.trim(), pr.sha);
    }

    #[cfg(unix)]
    #[test]
    fn prova_aceita_o_teste_que_falha_sem_o_conserto() {
        let (_dir, _bare, trabalho, clone) = montar();
        let pr = conserto(&trabalho, &[CASO]);
        // Sem o conserto, o arquivo que ele criou some e o teste novo continua lá.
        let falha = "grep -q defeito src/lib.rs && test ! -e src/novo.rs && test -e tests/caso.rs";
        let gl = fila_com_teste(clone, "", falha);
        let testes = vec!["testes::pega_defeito".to_string()];
        assert_eq!(gl.provar_teste(&pr), Prova::Provado { testes });
        assert_pasta_no_commit(&gl, &pr);
    }

    #[cfg(unix)]
    #[test]
    fn prova_recusa_o_teste_que_passa_sem_o_conserto() {
        let (_dir, _bare, trabalho, clone) = montar();
        let pr = conserto(&trabalho, &[CASO]);
        let gl = fila_com_teste(clone, "", "false");
        let p = gl.provar_teste(&pr);
        assert!(
            matches!(&p, Prova::Recusado { motivo } if motivo.contains("sem o conserto")),
            "{p:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn prova_recusa_conserto_sem_teste_novo_sem_rodar_nada() {
        let (dir, _bare, trabalho, clone) = montar();
        let pr = conserto(&trabalho, &[]);
        let marca = dir.path().join("rodou");
        let gl = fila_com_teste(clone, &format!("touch '{}'", marca.display()), "false");
        let p = gl.provar_teste(&pr);
        assert!(
            matches!(&p, Prova::Recusado { motivo } if motivo.contains("não traz teste")),
            "{p:?}"
        );
        assert!(!marca.exists());
    }

    #[cfg(unix)]
    #[test]
    fn prova_interrompida_devolve_a_pasta_identica_e_nao_aprova() {
        let (_dir, _bare, trabalho, clone) = montar();
        let pr = conserto(&trabalho, &[CASO]);
        let suja = "if grep -q defeito src/lib.rs; then echo sujo >> src/lib.rs; touch lixo.txt; \
                    sleep 30; fi";
        let mut gl = fila_com_teste(clone, suja, "false");
        gl.tempo_limite = Duration::from_secs(1);
        let p = gl.provar_teste(&pr);
        assert!(
            matches!(&p, Prova::NaoRodou { motivo } if motivo.contains("tempo limite")),
            "{p:?}"
        );
        assert_pasta_no_commit(&gl, &pr);
    }

    #[cfg(unix)]
    #[test]
    fn prova_sem_comando_de_teste_nao_conta_como_aprovada() {
        let (_dir, _bare, trabalho, clone) = montar();
        let pr = conserto(&trabalho, &[CASO]);
        let p = GitLocal::novo(clone, vec![]).provar_teste(&pr);
        assert!(
            matches!(&p, Prova::NaoRodou { motivo } if motivo.contains("não configurado")),
            "{p:?}"
        );
    }
}
