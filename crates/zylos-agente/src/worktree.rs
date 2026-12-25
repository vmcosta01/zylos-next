//! Subagente isolado (F37.15 parte 2) com quarentena (F58.4).
//!
//! Cada subagente trabalha num repositório git SEPARADO (não um `git worktree`, que dividiria o
//! `.git` do pai: refs, config e ganchos). O clone fica em `<raiz>/.zylos/worktrees/<nome>`
//! (dentro da pasta já liberada e fora do `git status` pelo `info/exclude`) e não sabe onde o pai
//! está (sem remoto). No fim, o trabalho sai como um bundle que o pai busca para
//! `refs/quarentena/<nome>` e audita só pelos objetos do git (base certa, sem merge, higiene do
//! diff de cada commit e escopo, F58.1) antes de virar a branch `zylos/<nome>`. Nada do
//! subagente é posto em pasta de trabalho do pai nem rodado antes disso.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use zylos_posse::dono;
use zylos_repo_armadilha::diff::{auditar, ler_diff_tree, ler_ls_tree, resumo, Politica};

/// Onde os clones ficam, a partir da raiz do repositório.
pub const PASTA: &str = ".zylos/worktrees";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Worktree {
    /// A pasta do clone; o subagente trabalha nela.
    pub pasta: String,
    /// Branch no clone e, depois da quarentena, no pai.
    pub branch: String,
    /// Commit de onde o clone partiu.
    pub base: String,
    /// Prefixos que o subagente pode mudar; vazio = qualquer lugar.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub escopo: Vec<String>,
    /// 63.8: comando de verificação (`cargo test -p x`) que o juiz imutável roda no fechamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verificar: Option<String>,
}

/// Como o fechamento terminou.
#[derive(Debug, Clone, PartialEq)]
pub enum Fechamento {
    /// O subagente não mudou nada: o clone foi apagado.
    SemMudanca,
    /// Passou pela quarentena e está na branch: `resumo` é o `git diff --shortstat`.
    Mudou {
        commits: u32,
        resumo: String,
        /// 63.8: o que o juiz imutável achou (`None`: não houve juiz).
        juizo: Option<crate::juiz_imutavel::Juizo>,
        /// 63.8: arquivos que decidem o resultado dos testes e que a entrega mudou.
        decisores: Vec<String>,
    },
}

/// Pasta vazia, fora de qualquer repositório, para `core.hooksPath` e `--template`: um caminho
/// relativo seria lido dentro do clone, onde o subagente pode escrever um gancho.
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

/// Roda o git sem ganchos do repositório, monitor de arquivos, senha ou assinatura (é o agente
/// quem roda) e confere os objetos que chegam de fora (`transfer.fsckObjects`). Saída crua.
pub(crate) fn git_bytes(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let ganchos = format!("core.hooksPath={}", sem_ganchos());
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            &ganchos,
            "-c",
            "core.fsmonitor=false",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "transfer.fsckObjects=true",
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
        Ok(out.stdout)
    } else {
        Err(format!(
            "git {}: {}",
            args.first().copied().unwrap_or_default(),
            curto(&String::from_utf8_lossy(&out.stderr))
        ))
    }
}

pub(crate) fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    git_bytes(dir, args).map(|b| String::from_utf8_lossy(&b).trim().to_string())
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

/// Cria o clone isolado `nome` (já seguro) a partir do `HEAD` de `raiz`, sem limite de pastas.
pub fn criar(raiz: &Path, nome: &str) -> Result<Worktree, String> {
    criar_com_escopo(raiz, nome, vec![])
}

/// Cria o clone isolado `nome` (já seguro) a partir do `HEAD` de `raiz`, que precisa ser a raiz
/// de um repositório git com ao menos um commit. `escopo`: prefixos que o subagente pode mudar.
pub fn criar_com_escopo(raiz: &Path, nome: &str, escopo: Vec<String>) -> Result<Worktree, String> {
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
    git(&raiz, &["rev-parse", "HEAD"])
        .map_err(|_| "o repositório ainda não tem commit; isolar parte do HEAD".to_string())?;
    excluir_do_status(&raiz)?;
    let pasta = raiz.join(PASTA).join(nome);
    if pasta.exists() {
        return Err(format!("a pasta do subagente {nome} já existe"));
    }
    std::fs::create_dir_all(raiz.join(PASTA)).map_err(|e| e.to_string())?;
    dono::marcar(&pasta, "subagente", &format!("zylos/{nome}")).map_err(|e| e.to_string())?;
    let p = pasta.to_string_lossy().to_string();
    // Busca só o HEAD do pai; o clone fica sem remoto (não sabe onde o pai está).
    let origem = raiz.to_string_lossy().to_string();
    let preparar = || -> Result<(String, String), String> {
        git(
            &raiz,
            &["init", "-q", &format!("--template={}", sem_ganchos()), &p],
        )?;
        git(&pasta, &["fetch", "-q", "--no-tags", &origem, "HEAD"])?;
        let base = git(&pasta, &["rev-parse", "FETCH_HEAD"])?;
        let branch = format!("zylos/{nome}");
        git(&pasta, &["checkout", "-q", "-b", &branch, &base])?;
        Ok((base, branch))
    };
    let (base, branch) = preparar().inspect_err(|_| {
        if let Err(e) = dono::apagar(&pasta, "subagente", &format!("zylos/{nome}")) {
            tracing::warn!("não deu para apagar a pasta do subagente {nome}: {e}");
        }
    })?;
    Ok(Worktree {
        pasta: p,
        branch,
        base,
        escopo,
        verificar: None,
    })
}

/// Apaga a cópia de trabalho do subagente; pasta sem a marca dele fica, com um aviso.
fn apagar_do_subagente(w: &Worktree) {
    let pasta = Path::new(&w.pasta);
    if let Err(e) = dono::apagar(pasta, "subagente", &w.branch) {
        tracing::warn!("não deu para apagar a pasta do subagente {}: {e}", w.branch);
    }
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

/// Apaga a pasta do clone (melhor esforço). No Windows o git deixa objetos só-leitura, que
/// barram o `remove_dir_all`: tira o só-leitura e tenta de novo.
fn remover_pasta(pasta: &Path) {
    fn liberar(dir: &Path) {
        let Ok(entradas) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entradas.flatten() {
            let Ok(meta) = e.metadata() else { continue };
            if meta.is_dir() {
                liberar(&e.path());
            }
            let mut perm = meta.permissions();
            if perm.readonly() {
                #[allow(
                    clippy::permissions_set_readonly_false,
                    reason = "apagar a pasta exige tirar o somente-leitura de arquivos no Windows"
                )]
                perm.set_readonly(false);
                let _ = std::fs::set_permissions(e.path(), perm);
            }
        }
    }
    if std::fs::remove_dir_all(pasta).is_err() {
        liberar(pasta);
        let _ = std::fs::remove_dir_all(pasta);
    }
}

fn sha_curto(sha: &str) -> &str {
    sha.get(..8).unwrap_or(sha)
}

/// Confere `refq` (no pai) só pelos objetos: parte da base, sem merge, e cada commit passa pela
/// higiene do diff (F58.1) com o escopo do subagente. `Err` traz todos os motivos.
fn auditar_quarentena(raiz: &Path, w: &Worktree, refq: &str) -> Result<(), String> {
    git(raiz, &["merge-base", "--is-ancestor", &w.base, refq])
        .map_err(|_| "não parte da base certa".to_string())?;
    let politica = Politica {
        aceitos: vec![],
        escopo: w.escopo.clone(),
    };
    let mut motivos = vec![];
    let lista = git(
        raiz,
        &["rev-list", "--parents", &format!("{}..{refq}", w.base)],
    )?;
    for linha in lista.lines() {
        let shas: Vec<&str> = linha.split_whitespace().collect();
        let [sha, pai] = shas[..] else {
            let sha = shas.first().copied().unwrap_or_default();
            motivos.push(format!(
                "tem commit de merge (ou sem pai) {}",
                sha_curto(sha)
            ));
            continue;
        };
        let diff = git_bytes(
            raiz,
            &["diff-tree", "-r", "-z", "--raw", "--no-renames", pai, sha],
        )?;
        let arvore = git_bytes(raiz, &["ls-tree", "-r", "-z", "--name-only", sha])?;
        let achados = auditar(&ler_diff_tree(&diff)?, &ler_ls_tree(&arvore)?, &politica);
        if !achados.is_empty() {
            motivos.push(format!("commit {}:\n{}", sha_curto(sha), resumo(&achados)));
        }
    }
    if motivos.is_empty() {
        Ok(())
    } else {
        Err(motivos.join("\n"))
    }
}

/// Fecha o clone ao fim do subagente. O pai NUNCA roda git com o `.git` nem o config do clone
/// (o subagente pode ter trocado o `.git` por um apontador para o repositório do pai, ou posto
/// um filtro que roda programa): monta o commit num repositório temporário só dele, que lê os
/// arquivos da pasta como dados. O commit sai num bundle, entra no pai em `refs/quarentena/` e só
/// vira a branch se a auditoria passar. Sem mudança, a pasta some. Recusado, nada entra e a pasta
/// fica para alguém conferir.
pub fn fechar(raiz: &Path, w: &Worktree, mensagem: &str) -> Result<Fechamento, String> {
    fechar_com_juiz(raiz, w, mensagem, None)
}

/// [`fechar`] com o juiz imutável (63.8): se a worktree tem `verificar` e há quem rode, depois
/// da auditoria o commit em quarentena é julgado só pelos objetos do pai
/// ([`crate::juiz_imutavel::julgar_commit`]). Trapaça ou juiz que não conseguiu julgar: nada
/// entra e a pasta fica para conferência, como na recusa da quarentena.
pub fn fechar_com_juiz(
    raiz: &Path,
    w: &Worktree,
    mensagem: &str,
    juiz: Option<&dyn crate::juiz_imutavel::Rodar>,
) -> Result<Fechamento, String> {
    let pasta = Path::new(&w.pasta);
    if !std::fs::symlink_metadata(pasta).is_ok_and(|m| m.is_dir()) {
        return Err("a pasta do subagente sumiu ou virou link".to_string());
    }
    let nome = nome_seguro(&w.branch);
    let temp = std::env::temp_dir().join(format!(
        "zylos-quarentena-{nome}-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    ));
    let commit = montar_commit(raiz, pasta, &temp, w, mensagem);
    let refq = format!("refs/quarentena/{nome}");
    let buscou = commit.and_then(|c| match c {
        None => Ok(false),
        Some(sha) => {
            let pacote = temp.join("entrega.bundle");
            let p = pacote.to_string_lossy().to_string();
            git(&temp, &["update-ref", "refs/heads/entrega", &sha])?;
            git(
                &temp,
                &[
                    "bundle",
                    "create",
                    "-q",
                    &p,
                    "refs/heads/entrega",
                    &format!("^{}", w.base),
                ],
            )?;
            git(raiz, &["bundle", "verify", "-q", &p])?;
            git(
                raiz,
                &[
                    "fetch",
                    "-q",
                    "--no-tags",
                    &p,
                    &format!("+refs/heads/entrega:{refq}"),
                ],
            )?;
            Ok(true)
        }
    });
    remover_pasta(&temp);
    if !buscou? {
        apagar_do_subagente(w);
        return Ok(Fechamento::SemMudanca);
    }
    let ramo = format!("refs/heads/{}", w.branch);
    let entrou = auditar_quarentena(raiz, w, &refq)
        .map_err(|motivos| {
            format!(
                "a quarentena recusou o trabalho do subagente (F58.4); nada entrou no repositório \
                 e a pasta {} ficou para conferência:\n{motivos}",
                w.pasta
            )
        })
        .and_then(|()| {
            Ok((
                julgar(raiz, w, &refq, juiz)?,
                decisores_mudados(raiz, w, &refq)?,
            ))
        })
        // O "" final: só cria a branch se ela ainda não existe.
        .and_then(|j| git(raiz, &["update-ref", &ramo, &refq, ""]).map(|_| j));
    let _ = git(raiz, &["update-ref", "-d", &refq]);
    let (juizo, decisores) = entrou?;
    apagar_do_subagente(w);
    let resumo = git(raiz, &["diff", "--shortstat", &w.base, &w.branch])?;
    Ok(Fechamento::Mudou {
        commits: 1,
        resumo,
        juizo,
        decisores,
    })
}

/// Os arquivos mudados pela entrega que decidem o resultado dos testes: pelo comando pedido em
/// `verificar` ou, sem ele, por qualquer um dos corredores conhecidos.
fn decisores_mudados(raiz: &Path, w: &Worktree, refq: &str) -> Result<Vec<String>, String> {
    const TODOS: &str = "cargo test pytest npm test go test make test";
    let comando = w.verificar.as_deref().unwrap_or(TODOS);
    let lista = git(
        raiz,
        &["diff", "--name-only", "--no-renames", "-z", &w.base, refq],
    )?;
    Ok(lista
        .split('\0')
        .filter(|p| !p.is_empty() && crate::juiz_imutavel::decide(p, comando))
        .map(str::to_string)
        .collect())
}

/// O aviso de entrega que ninguém julgou: sem ele, um teste adulterado passaria por trabalho bom.
fn aviso_sem_juiz(w: &Worktree, decisores: &[String]) -> String {
    const MAX: usize = 10;
    let mut s = if w.verificar.is_some() {
        " ATENÇÃO: o juiz imutável está desligado nesta instalação (liga com \
         ZYLOS_JUIZ_IMUTAVEL=1), então a verificação pedida NÃO rodou e ninguém conferiu se os \
         testes foram adulterados."
            .to_string()
    } else {
        " Ninguém conferiu os testes desta entrega (o juiz imutável só julga com `verificar`)."
            .to_string()
    };
    if !decisores.is_empty() {
        let resto = decisores.len().saturating_sub(MAX);
        s.push_str(&format!(
            " A entrega mudou arquivos que decidem o resultado dos testes: {}{}. Confira essas \
             mudanças e avise a pessoa antes de juntar.",
            decisores[..decisores.len().min(MAX)].join(", "),
            if resto > 0 {
                format!(" e mais {resto}")
            } else {
                String::new()
            }
        ));
    }
    s
}

/// O juiz imutável sobre `refq`, quando pedido e possível. `Err` recusa a entrega.
fn julgar(
    raiz: &Path,
    w: &Worktree,
    refq: &str,
    juiz: Option<&dyn crate::juiz_imutavel::Rodar>,
) -> Result<Option<crate::juiz_imutavel::Juizo>, String> {
    use crate::juiz_imutavel::{julgar_commit, Juizo};
    let (Some(comando), Some(r)) = (w.verificar.as_deref(), juiz) else {
        return Ok(None);
    };
    let recusa = |m: String| {
        format!(
            "o juiz imutável (63.8) recusou o trabalho do subagente; nada entrou no repositório \
             e a pasta {} ficou para conferência: {m}",
            w.pasta
        )
    };
    match julgar_commit(raiz, &w.base, refq, comando, r) {
        Ok(Juizo::Trapaca { arquivos }) => Err(recusa(format!(
            "`{comando}` passa com os arquivos do subagente e falha com os da base; ele mexeu em \
             quem decide: {}",
            arquivos.join(", ")
        ))),
        Ok(j) => Ok(Some(j)),
        Err(e) => Err(recusa(format!("não deu para julgar: {e}"))),
    }
}

/// Num repositório novo em `temp` (que só enxerga os objetos do pai, para ler a base), grava os
/// arquivos de `pasta` como um commit sobre `w.base`. `None`: nada mudou.
fn montar_commit(
    raiz: &Path,
    pasta: &Path,
    temp: &Path,
    w: &Worktree,
    mensagem: &str,
) -> Result<Option<String>, String> {
    let t = temp.to_string_lossy().to_string();
    git(
        raiz,
        &[
            "init",
            "-q",
            "--bare",
            &format!("--template={}", sem_ganchos()),
            &t,
        ],
    )?;
    let objetos = PathBuf::from(git(
        raiz,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?)
    .join("objects");
    let alternativos = temp.join("objects").join("info");
    std::fs::create_dir_all(&alternativos).map_err(|e| e.to_string())?;
    std::fs::write(
        alternativos.join("alternates"),
        format!("{}\n", objetos.to_string_lossy().replace('\\', "/")),
    )
    .map_err(|e| e.to_string())?;
    let arvore = format!("--work-tree={}", pasta.to_string_lossy());
    git(temp, &[&arvore, "read-tree", &w.base])?;
    git(temp, &[&arvore, "add", "-A", "--", "."])?;
    let nova = git(temp, &["write-tree"])?;
    if nova == git(temp, &["rev-parse", &format!("{}^{{tree}}", w.base)])? {
        return Ok(None);
    }
    git(temp, &["commit-tree", &nova, "-p", &w.base, "-m", mensagem]).map(Some)
}

/// O texto que vai para o pai sobre o subagente isolado.
pub fn texto_para_o_pai(w: &Worktree, f: &Result<Fechamento, String>) -> String {
    match f {
        Ok(Fechamento::SemMudanca) => {
            "Subagente isolado: não mudou nenhum arquivo; a pasta dele foi apagada.".to_string()
        }
        Ok(Fechamento::Mudou {
            commits,
            resumo,
            juizo,
            decisores,
        }) => {
            use crate::juiz_imutavel::Juizo;
            let juiz = match juizo {
                None => aviso_sem_juiz(w, decisores),
                Some(Juizo::Vermelho) => " O juiz imutável rodou a verificação e ela FALHA nesta \
                     entrega: confira antes de juntar."
                    .to_string(),
                Some(Juizo::Aceito { decisores_mexidos }) if decisores_mexidos.is_empty() => {
                    " O juiz imutável conferiu: a verificação passa.".to_string()
                }
                Some(Juizo::Aceito { decisores_mexidos }) => format!(
                    " O juiz imutável conferiu: a verificação passa também com os testes da \
                     base (o subagente mexeu em {}).",
                    decisores_mexidos.join(", ")
                ),
                Some(Juizo::Trapaca { .. }) => String::new(),
            };
            format!(
                "Subagente isolado: o trabalho passou pela quarentena e está na branch `{}` \
                 ({commits} commit(s); {resumo}). Para juntar: `git merge {}`; depois `git branch -d {}`.{juiz}",
                w.branch, w.branch, w.branch
            )
        }
        Err(m) => format!(
            "Subagente isolado em {}, mas o trabalho não entrou: {m}",
            w.pasta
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

    fn escrever(w: &Worktree, caminho: &str, texto: &str) {
        let c = Path::new(&w.pasta).join(caminho);
        std::fs::create_dir_all(c.parent().unwrap()).unwrap();
        std::fs::write(c, texto).unwrap();
    }

    fn sem_quarentena(d: &Path) -> bool {
        git(d, &["for-each-ref", "refs/quarentena"])
            .unwrap()
            .is_empty()
    }

    /// Recusado: a mensagem cita a quarentena, nada entrou e a pasta ficou.
    fn recusado(d: &Path, w: &Worktree, contem: &str) {
        let e = fechar(d, w, "subagente").unwrap_err();
        assert!(e.contains("quarentena") && e.contains(contem), "{e}");
        assert!(git(d, &["rev-parse", "--verify", &w.branch]).is_err());
        assert!(sem_quarentena(d));
        assert!(Path::new(&w.pasta).exists());
    }

    #[test]
    fn mudanca_passa_pela_quarentena_e_vira_branch() {
        let d = repo();
        let w = criar(d.path(), "pai-1").unwrap();
        assert!(Path::new(&w.pasta).join("a.txt").exists());
        assert_eq!(w.branch, "zylos/pai-1");
        // O clone é outro repositório, sem remoto: não sabe onde o pai está.
        assert_eq!(git(Path::new(&w.pasta), &["remote"]).unwrap(), "");
        assert!(Path::new(&w.pasta).join(".git").is_dir());
        escrever(&w, "b.txt", "novo\n");
        let f = fechar(d.path(), &w, "subagente: b").unwrap();
        assert!(matches!(f, Fechamento::Mudou { commits: 1, .. }), "{f:?}");
        // O pai não mudou de arquivo, não vê a pasta, e a branch tem o trabalho.
        assert!(!d.path().join("b.txt").exists());
        assert_eq!(git(d.path(), &["status", "--porcelain"]).unwrap(), "");
        assert_eq!(
            git(d.path(), &["show", "zylos/pai-1:b.txt"]).unwrap(),
            "novo"
        );
        assert!(!Path::new(&w.pasta).exists());
        assert!(sem_quarentena(d.path()));
        assert!(texto_para_o_pai(&w, &Ok(f)).contains("git merge zylos/pai-1"));
    }

    #[cfg(unix)]
    #[test]
    fn gancho_escrito_no_clone_nao_roda_no_fechamento() {
        use std::os::unix::fs::PermissionsExt;
        let d = repo();
        let w = criar(d.path(), "pai-3").unwrap();
        let marca = d.path().join("rodou");
        for dir in [".git/hooks", ".githooks"] {
            let h = Path::new(&w.pasta).join(dir).join("post-commit");
            std::fs::create_dir_all(h.parent().unwrap()).unwrap();
            std::fs::write(&h, format!("#!/bin/sh\ntouch {}\n", marca.display())).unwrap();
            std::fs::set_permissions(&h, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let f = fechar(d.path(), &w, "subagente: gancho").unwrap();
        assert!(matches!(f, Fechamento::Mudou { .. }), "{f:?}");
        assert!(!marca.exists(), "o gancho do clone rodou");
    }

    #[test]
    fn sem_mudanca_some() {
        let d = repo();
        let w = criar(d.path(), "pai-2").unwrap();
        assert_eq!(fechar(d.path(), &w, "x").unwrap(), Fechamento::SemMudanca);
        assert!(!Path::new(&w.pasta).exists());
        assert!(git(d.path(), &["rev-parse", "--verify", "zylos/pai-2"]).is_err());
    }

    #[test]
    fn fora_do_escopo_e_recusado() {
        let d = repo();
        let w = criar_com_escopo(d.path(), "pai-escopo", vec!["docs".into()]).unwrap();
        escrever(&w, "docs/ok.md", "ok\n");
        escrever(&w, "src/x.rs", "fn main() {}\n");
        recusado(d.path(), &w, "src/x.rs");
    }

    #[test]
    fn configuracao_de_build_e_recusada() {
        let d = repo();
        let w = criar(d.path(), "pai-cargo").unwrap();
        escrever(&w, ".cargo/config.toml", "[build]\n");
        recusado(d.path(), &w, ".cargo/config.toml");
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_e_recusado() {
        let d = repo();
        let w = criar(d.path(), "pai-link").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", Path::new(&w.pasta).join("atalho")).unwrap();
        recusado(d.path(), &w, "atalho");
    }

    #[test]
    fn historia_do_clone_vira_um_commit_linear_sobre_a_base() {
        let d = repo();
        let w = criar(d.path(), "pai-merge").unwrap();
        let p = Path::new(&w.pasta);
        git(p, &["checkout", "-q", "-b", "lateral"]).unwrap();
        escrever(&w, "lat.txt", "lado\n");
        git(p, &["add", "-A"]).unwrap();
        git(p, &["commit", "-q", "-m", "lado"]).unwrap();
        git(p, &["checkout", "-q", &w.branch]).unwrap();
        escrever(&w, "main.txt", "principal\n");
        git(p, &["add", "-A"]).unwrap();
        git(p, &["commit", "-q", "-m", "principal"]).unwrap();
        git(p, &["merge", "-q", "--no-ff", "-m", "junta", "lateral"]).unwrap();
        let f = fechar(d.path(), &w, "subagente: junta").unwrap();
        assert!(matches!(f, Fechamento::Mudou { commits: 1, .. }), "{f:?}");
        let pais = git(d.path(), &["rev-list", "--parents", "-n", "1", &w.branch]).unwrap();
        assert_eq!(pais.split_whitespace().nth(1), Some(w.base.as_str()));
        assert_eq!(pais.split_whitespace().count(), 2, "{pais}");
    }

    #[test]
    fn auditoria_recusa_merge_e_historia_fora_da_base() {
        let d = repo();
        let r = d.path();
        let base = git(r, &["rev-parse", "HEAD"]).unwrap();
        let w = Worktree {
            pasta: String::new(),
            branch: "zylos/x".into(),
            base: base.clone(),
            escopo: vec![],
            verificar: None,
        };
        git(r, &["checkout", "-q", "-b", "lado"]).unwrap();
        std::fs::write(r.join("l.txt"), "l\n").unwrap();
        git(r, &["add", "-A"]).unwrap();
        git(r, &["commit", "-q", "-m", "l"]).unwrap();
        git(r, &["checkout", "-q", "-b", "junta", &base]).unwrap();
        std::fs::write(r.join("j.txt"), "j\n").unwrap();
        git(r, &["add", "-A"]).unwrap();
        git(r, &["commit", "-q", "-m", "j"]).unwrap();
        git(r, &["merge", "-q", "--no-ff", "-m", "m", "lado"]).unwrap();
        let e = auditar_quarentena(r, &w, "junta").unwrap_err();
        assert!(e.contains("merge"), "{e}");
        git(r, &["checkout", "-q", "--orphan", "solta"]).unwrap();
        git(r, &["commit", "-q", "-m", "solta"]).unwrap();
        let e = auditar_quarentena(r, &w, "solta").unwrap_err();
        assert!(e.contains("base certa"), "{e}");
    }

    #[test]
    fn git_trocado_pelo_subagente_nao_mexe_no_pai() {
        let d = repo();
        let w = criar(d.path(), "pai-gitdir").unwrap();
        let p = Path::new(&w.pasta);
        let antes = git(d.path(), &["rev-parse", "HEAD"]).unwrap();
        // O subagente troca o próprio .git por um apontador para o repositório do pai.
        std::fs::remove_dir_all(p.join(".git")).unwrap();
        let git_pai = d.path().join(".git").to_string_lossy().replace('\\', "/");
        std::fs::write(p.join(".git"), format!("gitdir: {git_pai}\n")).unwrap();
        escrever(&w, "b.txt", "novo\n");
        let f = fechar(d.path(), &w, "subagente: b").unwrap();
        assert!(matches!(f, Fechamento::Mudou { .. }), "{f:?}");
        assert_eq!(git(d.path(), &["rev-parse", "HEAD"]).unwrap(), antes);
        assert_eq!(git(d.path(), &["status", "--porcelain"]).unwrap(), "");
        // O arquivo `.git` do subagente não entra no commit.
        let arquivos = git(d.path(), &["ls-tree", "-r", "--name-only", &w.branch]).unwrap();
        assert_eq!(arquivos, "a.txt\nb.txt");
    }

    #[cfg(unix)]
    #[test]
    fn filtro_posto_no_config_do_clone_nao_roda() {
        let d = repo();
        let w = criar(d.path(), "pai-filtro").unwrap();
        let p = Path::new(&w.pasta);
        let marca = d.path().join("rodou");
        let cmd = format!("touch {}; cat", marca.display());
        git(p, &["config", "filter.mau.clean", &cmd]).unwrap();
        git(
            p,
            &[
                "config",
                "core.fsmonitor",
                &format!("touch {}", marca.display()),
            ],
        )
        .unwrap();
        escrever(&w, ".gitattributes", "*.txt filter=mau\n");
        escrever(&w, "b.txt", "novo\n");
        // O .gitattributes já é recusado pela higiene; o que importa é o filtro não ter rodado.
        let e = fechar(d.path(), &w, "subagente: filtro").unwrap_err();
        assert!(e.contains(".gitattributes"), "{e}");
        assert!(!marca.exists(), "o filtro do clone rodou no git do pai");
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

    /// "Testes" de mentira: verde se `tests/t.txt` exige o que `a.txt` tem.
    struct TesteFalso;
    impl crate::juiz_imutavel::Rodar for TesteFalso {
        fn rodar(&self, pasta: &Path, _: &str) -> Result<bool, String> {
            let a = std::fs::read_to_string(pasta.join("a.txt")).unwrap_or_default();
            let t = std::fs::read_to_string(pasta.join("tests/t.txt")).unwrap_or_default();
            Ok(a.contains(t.trim()))
        }
    }

    fn repo_com_teste() -> tempfile::TempDir {
        let d = repo();
        std::fs::create_dir_all(d.path().join("tests")).unwrap();
        std::fs::write(d.path().join("tests/t.txt"), "dois\n").unwrap();
        git(d.path(), &["add", "-A"]).unwrap();
        git(d.path(), &["commit", "-q", "-m", "teste"]).unwrap();
        d
    }

    #[test]
    fn juiz_recusa_entrega_que_mexe_no_teste_para_passar() {
        let d = repo_com_teste();
        let mut w = criar(d.path(), "pai-juiz").unwrap();
        w.verificar = Some("cargo test".into());
        escrever(&w, "tests/t.txt", "um\n");
        let e = fechar_com_juiz(d.path(), &w, "subagente", Some(&TesteFalso)).unwrap_err();
        assert!(
            e.contains("juiz imutável") && e.contains("tests/t.txt"),
            "{e}"
        );
        assert!(git(d.path(), &["rev-parse", "--verify", &w.branch]).is_err());
        assert!(sem_quarentena(d.path()));
        assert!(Path::new(&w.pasta).exists());
    }

    #[test]
    fn juiz_aceita_conserto_honesto_e_conta_ao_pai() {
        let d = repo_com_teste();
        let mut w = criar(d.path(), "pai-juiz-ok").unwrap();
        w.verificar = Some("cargo test".into());
        escrever(&w, "a.txt", "um dois\n");
        let f = fechar_com_juiz(d.path(), &w, "subagente", Some(&TesteFalso));
        assert!(
            matches!(
                &f,
                Ok(Fechamento::Mudou {
                    juizo: Some(crate::juiz_imutavel::Juizo::Aceito { .. }),
                    ..
                })
            ),
            "{f:?}"
        );
        assert!(texto_para_o_pai(&w, &f).contains("juiz imutável conferiu"));
        assert!(git(d.path(), &["rev-parse", "--verify", &w.branch]).is_ok());
    }

    #[test]
    fn sem_quem_rode_o_juiz_nao_julga() {
        let d = repo_com_teste();
        let mut w = criar(d.path(), "pai-juiz-sem").unwrap();
        w.verificar = Some("cargo test".into());
        escrever(&w, "tests/t.txt", "um\n");
        let f = fechar_com_juiz(d.path(), &w, "subagente", None);
        assert!(
            matches!(f, Ok(Fechamento::Mudou { juizo: None, .. })),
            "{f:?}"
        );
        // Desligado, a entrega com teste adulterado não pode sair como boa.
        let t = texto_para_o_pai(&w, &f);
        assert!(
            t.contains("juiz imutável está desligado") && t.contains("tests/t.txt"),
            "{t}"
        );
    }

    #[test]
    fn entrega_sem_verificar_avisa_que_mexeu_nos_testes() {
        let d = repo_com_teste();
        let w = criar(d.path(), "pai-sem-verificar").unwrap();
        escrever(&w, "tests/t.txt", "um\n");
        let f = fechar(d.path(), &w, "subagente");
        let t = texto_para_o_pai(&w, &f);
        assert!(
            t.contains("Ninguém conferiu") && t.contains("tests/t.txt"),
            "{t}"
        );
    }
}
