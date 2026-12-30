//! Modo programador: `git.status`, `git.diff`, `git.commit` e `testes.rodar`.
//!
//! Tudo roda dentro do espaço de trabalho da execução (que pode apontar para um
//! repositório local aprovado). O `git` não sobe para um repositório acima do espaço
//! (`GIT_CEILING_DIRECTORIES`), não roda hooks, fsmonitor nem diff externo, e nunca
//! pergunta senha. `testes.rodar` executa o código do repositório nesta máquina, fora
//! de sandbox, por isso pede aprovação.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::process::Command;
use zylos_egress::sistema::Sistema;

use crate::arquivos::{raiz, resolver};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Os testes que terminaram com este código e esta saída valem como verdes? Código 0 sem nenhum
/// teste rodado não é verificação (F61.1).
pub fn testes_passaram(codigo: Option<i32>, saida: &str) -> bool {
    codigo == Some(0) && zylos_prs::ci::testes_rodados(saida) != Some(0)
}

const MAX_SAIDA: usize = 20_000;

/// 43.4: o git do agente nunca herda o token nem as credenciais de quem roda o zylos. O único
/// token que chega a ele é o próprio do zylos, que `git.enviar` põe depois.
const AMBIENTE_PROIBIDO: &[&str] = &[
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GH_ENTERPRISE_TOKEN",
    "GITHUB_ENTERPRISE_TOKEN",
    "ZYLOS_GITHUB_TOKEN",
    "ZYLOS_PRS_GITHUB_TOKEN",
    "GIT_ASKPASS",
    "SSH_ASKPASS",
    "GIT_SSH",
    "GIT_SSH_COMMAND",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_SYSTEM",
    "GIT_AUTHOR_NAME",
    "GIT_AUTHOR_EMAIL",
    "GIT_COMMITTER_NAME",
    "GIT_COMMITTER_EMAIL",
];

/// `ZYLOS_GIT_CREDENCIAIS_DA_PESSOA=1`: o git do agente volta a usar o ajudante de credencial
/// e a chave SSH da pessoa (o token e a identidade continuam fora).
fn credenciais_da_pessoa() -> bool {
    std::env::var("ZYLOS_GIT_CREDENCIAIS_DA_PESSOA").is_ok_and(|v| v == "1")
}

/// As ferramentas do modo programador.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    let v: Vec<Arc<dyn Ferramenta>> = vec![
        Arc::new(Status::default()),
        Arc::new(Diff::default()),
        Arc::new(Commit::default()),
        Arc::new(Testes::default()),
    ];
    v.into_iter().chain(crate::fundo::todas()).collect()
}

/// Saída de um comando.
pub(crate) struct Rodou {
    pub(crate) codigo: Option<i32>,
    pub(crate) saida: String,
    pub(crate) erro: String,
}

fn cortar_inicio(t: &str) -> String {
    crate::corte::inicio(t, MAX_SAIDA, |n| format!("\n[cortado: {n} caracteres]"))
}

/// Guarda o fim (onde ficam as falhas dos testes).
fn cortar_fim(t: &str) -> String {
    crate::corte::fim(t, MAX_SAIDA, |n| {
        format!("[cortado: {n} caracteres; este é o fim]\n")
    })
}

/// Ao sair de [`rodar`], também com a chamada largada no meio, só volta com o comando morto: um
/// `git worktree add` cancelado criava a pasta da cópia depois de a limpeza passar (defeito 233).
struct MorreAntesDeVoltar(zylos_processos::arvore::Arvore);

impl Drop for MorreAntesDeVoltar {
    fn drop(&mut self) {
        if !self.0.matar_e_esperar(Duration::from_secs(2)) {
            tracing::warn!("o comando cancelado não morreu em 2 s");
        }
    }
}

pub(crate) async fn rodar(
    mut c: Command,
    ctx: &Contexto,
    limite: Duration,
) -> Result<Rodou, ErroFerramenta> {
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let _ = zylos_egress::ambiente_filho::proteger(c.as_std_mut(), ctx.pasta_trabalho.as_deref());
    zylos_processos::arvore::preparar(&mut c);
    let filho = c
        .spawn()
        .map_err(|e| ErroFerramenta::falhou(format!("não deu para rodar o comando: {e}")))?;
    // No Windows o `git` do PATH só abre o git de verdade: sem a árvore, o cancelado seguia vivo
    // e terminava o trabalho depois da limpeza (defeito 233).
    let _arvore = zylos_processos::arvore::Arvore::prender(&filho)
        .inspect_err(|e| tracing::warn!("não deu para prender os filhos do comando: {e}"))
        .ok()
        .map(MorreAntesDeVoltar);
    let espera = filho.wait_with_output();
    tokio::select! {
        r = tokio::time::timeout(limite, espera) => match r {
            Ok(Ok(o)) => Ok(Rodou {
                codigo: o.status.code(),
                saida: String::from_utf8_lossy(&o.stdout).into_owned(),
                erro: String::from_utf8_lossy(&o.stderr).into_owned(),
            }),
            Ok(Err(e)) => Err(ErroFerramenta::falhou(e.to_string())),
            Err(_) => Err(ErroFerramenta::falhou(format!(
                "passou do tempo-limite de {} s",
                limite.as_secs()
            ))),
        },
        _ = ctx.cancelar.cancelled() => Err(ErroFerramenta::falhou("execução cancelada")),
    }
}

pub(crate) fn git(pasta: &Path, raiz: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(zylos_egress::programa_fixo::comando("git"));
    let sem_hooks = raiz.join(".zylos").join("sem-hooks");
    c.current_dir(pasta)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("LC_ALL", "C")
        .arg("--no-pager")
        .arg("-c")
        .arg(format!("core.hooksPath={}", sem_hooks.display()))
        .args(["-c", "core.fsmonitor=false", "-c", "core.quotePath=false"]);
    for var in AMBIENTE_PROIBIDO {
        c.env_remove(var);
    }
    if !credenciais_da_pessoa() {
        // Valor vazio zera a lista de ajudantes de credencial do sistema e do usuário.
        c.args(["-c", "credential.helper="])
            .env_remove("SSH_AUTH_SOCK");
    }
    if let Some(acima) = raiz.parent() {
        c.env("GIT_CEILING_DIRECTORIES", acima);
    }
    c.args(args);
    c
}

/// F54.1: antes de rodar git num repositório, confere armadilhas (só lendo arquivos).
/// O resultado "seguro" fica guardado por raiz de repositório durante o processo; achado
/// grave nunca fica guardado (é conferido de novo a cada vez).
pub(crate) fn conferir_armadilhas(repo: &Path) -> Result<(), ErroFerramenta> {
    static SEGUROS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
        std::sync::OnceLock::new();

    let cache = SEGUROS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
    let guard = cache.lock().unwrap_or_else(|e| e.into_inner());

    if guard.contains(repo) {
        return Ok(());
    }
    drop(guard);

    match zylos_repo_armadilha::exigir_seguro(repo) {
        Ok(_) => {
            let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
            guard.insert(repo.to_path_buf());
            Ok(())
        }
        Err(e) => Err(ErroFerramenta::falhou(format!(
            "não vou rodar git aqui: {e}"
        ))),
    }
}

/// 43.4: recusa repositório com credencial própria no `.git/config` (ajudante de credencial
/// ou URL com usuário/senha): o agente não pode usar uma credencial que veio com o repositório.
pub(crate) fn conferir_credencial_local(repo: &Path) -> Result<(), ErroFerramenta> {
    let Some(texto) = config_local(repo) else {
        return Ok(());
    };
    let mut secao = String::new();
    for linha in texto.lines().map(str::trim) {
        if linha.starts_with('#') || linha.starts_with(';') {
            continue;
        }
        if let Some(resto) = linha.strip_prefix('[') {
            secao = resto
                .split([']', ' ', '"'])
                .next()
                .unwrap_or("")
                .to_lowercase();
            continue;
        }
        let Some((chave, valor)) = linha.split_once('=') else {
            continue;
        };
        let chave = chave.trim().to_lowercase();
        if secao == "credential" && chave == "helper" {
            return Err(ErroFerramenta::falhou(
                "não vou rodar git aqui: o .git/config do repositório tem credential.helper próprio",
            ));
        }
        if (chave == "url" || chave == "pushurl") && url_com_credencial(valor.trim()) {
            return Err(ErroFerramenta::falhou(
                "não vou rodar git aqui: o .git/config do repositório tem URL com credencial",
            ));
        }
    }
    Ok(())
}

/// O `.git/config` do repositório (seguindo `gitdir:` quando `.git` é arquivo).
fn config_local(repo: &Path) -> Option<String> {
    let ponto_git = repo.join(".git");
    let pasta_git = if ponto_git.is_file() {
        let texto = std::fs::read_to_string(&ponto_git).ok()?;
        repo.join(texto.trim().strip_prefix("gitdir:")?.trim())
    } else {
        ponto_git
    };
    std::fs::read_to_string(pasta_git.join("config")).ok()
}

/// `https://usuario:senha@host/...` ou `https://token@host/...`. Em `ssh://git@host` o
/// usuário não é segredo (a chave fica fora do repositório).
fn url_com_credencial(url: &str) -> bool {
    let Some((esquema, resto)) = url.split_once("://") else {
        return false;
    };
    if !esquema.eq_ignore_ascii_case("http") && !esquema.eq_ignore_ascii_case("https") {
        return false;
    }
    let autoridade = resto.split('/').next().unwrap_or(resto);
    autoridade.contains('@')
}

/// Acha a raiz do repositório git subindo de `pasta` até `limite` (inclusive).
/// Retorna None se não achar `.git` (pasta ou arquivo) nesse caminho.
fn raiz_git_ate(pasta: &Path, limite: &Path) -> Option<PathBuf> {
    let mut atual = pasta;
    loop {
        let git_path = atual.join(".git");
        if git_path.symlink_metadata().is_ok() {
            return Some(atual.to_path_buf());
        }
        if atual == limite || atual.parent().is_none() {
            return None;
        }
        atual = atual.parent()?;
    }
}

pub(crate) async fn git_ok(
    pasta: &Path,
    raiz: &Path,
    args: &[&str],
    ctx: &Contexto,
) -> Result<String, ErroFerramenta> {
    if let Some(repo) = raiz_git_ate(pasta, raiz) {
        conferir_armadilhas(&repo)?;
        conferir_credencial_local(&repo)?;
    }
    let r = rodar(git(pasta, raiz, args), ctx, Duration::from_secs(60)).await?;
    if r.codigo == Some(0) {
        Ok(r.saida)
    } else {
        Err(ErroFerramenta::falhou(format!(
            "git {} falhou: {}",
            args.first().copied().unwrap_or(""),
            r.erro.trim()
        )))
    }
}

/// O git do Windows entra numa junção como se fosse pasta comum: o commit levaria arquivos de
/// fora do projeto (defeito 102). Confere no disco o que o `git add` pegaria.
async fn recusar_juncoes(
    pasta: &Path,
    raiz: &Path,
    alvos: &[&str],
    ctx: &Contexto,
) -> Result<(), ErroFerramenta> {
    use zylos_repo_armadilha::diff::{conferir_no_disco, Truque};
    let mut args = vec!["ls-files", "-z", "-o", "-m", "--exclude-standard", "--"];
    args.extend(alvos);
    let nomes: Vec<String> = git_ok(pasta, raiz, &args, ctx)
        .await?
        .split('\0')
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect();
    let juncoes: Vec<String> = conferir_no_disco(pasta, &nomes)
        .into_iter()
        .filter(|a| a.truque == Truque::Juncao)
        .map(|a| a.caminho)
        .collect();
    if juncoes.is_empty() {
        return Ok(());
    }
    Err(ErroFerramenta::falhou(format!(
        "commit recusado: {} é um atalho de pasta (junção) e o git levaria arquivos de fora do \
         projeto. Tire o atalho, ponha-o no .gitignore ou diga em `arquivos` só o que é do projeto.",
        juncoes.join(", ")
    )))
}

/// Raiz do repositório que contém `pasta`, se houver (sem sair do espaço). Git trocado, ausente
/// ou que passou do tempo é erro: dizer "não é um repositório" esconderia o motivo e faria o
/// `git.commit` tentar criar outro (defeito 202).
pub(crate) async fn repositorio(
    pasta: &Path,
    raiz: &Path,
    ctx: &Contexto,
) -> Result<Option<PathBuf>, ErroFerramenta> {
    zylos_egress::programa_fixo::conferido("git").map_err(ErroFerramenta::falhou)?;
    let r = rodar(
        git(pasta, raiz, &["rev-parse", "--show-toplevel"]),
        ctx,
        Duration::from_secs(30),
    )
    .await?;
    Ok((r.codigo == Some(0)).then(|| PathBuf::from(r.saida.trim())))
}

pub(crate) fn pasta_arg(a: &Value, ctx: &Contexto) -> Result<(PathBuf, PathBuf), ErroFerramenta> {
    let r = raiz(ctx)?;
    let p = resolver(&r, a.get("caminho").and_then(Value::as_str).unwrap_or("."))?;
    if !p.is_dir() {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "caminho deve ser uma pasta do espaço".into(),
        ));
    }
    Ok((r, p))
}

/// Caminhos de arquivo pedidos, já conferidos dentro do espaço, relativos à pasta.
fn arquivos_arg(a: &Value, raiz: &Path, pasta: &Path) -> Result<Vec<String>, ErroFerramenta> {
    let mut out = Vec::new();
    if let Some(l) = a.get("arquivos").and_then(Value::as_array) {
        for v in l {
            let rel = v.as_str().unwrap_or("");
            let base = pasta.strip_prefix(raiz).unwrap_or(Path::new(""));
            let completo = base.join(rel);
            resolver(raiz, &completo.to_string_lossy())?;
            if rel.starts_with('-') {
                return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "{rel:?} não é um caminho"
                )));
            }
            out.push(rel.to_string());
        }
    }
    Ok(out)
}

macro_rules! ferramenta {
    ($tipo:ident, $nome:expr, $desc:expr, $esquema:expr, $efeito:expr $(, $metodo:ident($($arg:expr),*))* $(,)?) => {
        pub struct $tipo {
            perfil: Perfil,
        }
        impl Default for $tipo {
            fn default() -> Self {
                $tipo {
                    perfil: Perfil::novo($nome, $desc, $esquema, $efeito)$(.$metodo($($arg),*))*,
                }
            }
        }
    };
}

ferramenta!(
    Status,
    "git.status",
    "Mostra o ramo e os arquivos mudados do repositório git no espaço de trabalho.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta do repositório, relativa ao espaço. Padrão: raiz."}
        },
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Status {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        if repositorio(&pasta, &raiz, ctx).await?.is_none() {
            return Ok(Saida::texto(
                "Esta pasta não é um repositório git. git.commit cria um no primeiro commit.",
            )
            .com_dados(json!({"repositorio": false})));
        }
        let s = git_ok(
            &pasta,
            &raiz,
            &[
                "status",
                "--porcelain=v1",
                "--branch",
                "--untracked-files=all",
            ],
            ctx,
        )
        .await?;
        let mut ramo = None;
        let mut arquivos = Vec::new();
        for l in s.lines() {
            if let Some(r) = l.strip_prefix("## ") {
                ramo = Some(r.split("...").next().unwrap_or(r).to_string());
            } else if l.len() > 3 {
                arquivos.push(json!({"estado": l[..2].trim(), "caminho": &l[3..]}));
            }
        }
        let log = git_ok(&pasta, &raiz, &["log", "-5", "--oneline"], ctx)
            .await
            .unwrap_or_default();
        let mut texto = format!(
            "Ramo: {}\n",
            ramo.clone().unwrap_or_else(|| "(nenhum)".into())
        );
        if arquivos.is_empty() {
            texto.push_str("Nada mudou desde o último commit.\n");
        } else {
            texto.push_str(&format!("{} arquivo(s) mudado(s):\n", arquivos.len()));
            for l in s.lines().filter(|l| !l.starts_with("## ")) {
                texto.push_str(l);
                texto.push('\n');
            }
        }
        if !log.trim().is_empty() {
            texto.push_str("Últimos commits:\n");
            texto.push_str(&log);
        }
        Ok(Saida::texto(cortar_inicio(&texto)).com_dados(json!({
            "repositorio": true,
            "ramo": ramo,
            "arquivos": arquivos,
        })))
    }
}

ferramenta!(
    Diff,
    "git.diff",
    "Mostra as mudanças (diff) do repositório git no espaço: as não preparadas, ou as \
     preparadas para o commit com preparado=true.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta do repositório. Padrão: raiz."},
            "arquivos": {"type": "array", "items": {"type": "string"}, "maxItems": 100},
            "preparado": {"type": "boolean"}
        },
        "additionalProperties": false
    }),
    Efeito::Leitura
);

#[async_trait]
impl Ferramenta for Diff {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        if repositorio(&pasta, &raiz, ctx).await?.is_none() {
            return Err(ErroFerramenta::falhou(
                "esta pasta não é um repositório git",
            ));
        }
        let arquivos = arquivos_arg(&a, &raiz, &pasta)?;
        let mut args = vec!["diff", "--no-ext-diff", "--no-color"];
        if a.get("preparado").and_then(Value::as_bool) == Some(true) {
            args.push("--cached");
        }
        args.push("--");
        args.extend(arquivos.iter().map(String::as_str));
        let d = git_ok(&pasta, &raiz, &args, ctx).await?;
        let linhas = d.lines().count();
        let texto = if d.trim().is_empty() {
            "Sem mudanças.".to_string()
        } else {
            cortar_inicio(&d)
        };
        Ok(Saida::texto(texto).com_dados(json!({"linhas": linhas})))
    }
}

ferramenta!(
    Commit,
    "git.commit",
    "Faz um commit no repositório git do espaço (cria o repositório se não existir). \
     Sem 'arquivos', inclui todas as mudanças.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta do repositório. Padrão: raiz."},
            "mensagem": {"type": "string", "minLength": 1, "maxLength": 5000},
            "arquivos": {"type": "array", "items": {"type": "string"}, "maxItems": 500}
        },
        "required": ["mensagem"],
        "additionalProperties": false
    }),
    Efeito::EscritaLocal
);

#[async_trait]
impl Ferramenta for Commit {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let mensagem = a
            .get("mensagem")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if mensagem.is_empty() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "falta a mensagem".into(),
            ));
        }
        // CÓRTEX C22: todo commit do agente leva o id da execução.
        let mensagem = crate::trailer::com_trailer_execucao(&mensagem, &ctx.id_execucao);
        let mensagem = crate::trailer::com_modelo(&mensagem, ctx.modelo.as_deref());
        let arquivos = arquivos_arg(&a, &raiz, &pasta)?;
        let criou = if repositorio(&pasta, &raiz, ctx).await?.is_none() {
            git_ok(&pasta, &raiz, &["init", "-q"], ctx).await?;
            true
        } else {
            false
        };
        let alvos: Vec<&str> = if arquivos.is_empty() {
            vec!["."]
        } else {
            arquivos.iter().map(String::as_str).collect()
        };
        recusar_juncoes(&pasta, &raiz, &alvos, ctx).await?;
        let mut add = vec!["add", "-A", "--"];
        add.extend(alvos);
        git_ok(&pasta, &raiz, &add, ctx).await?;
        // Com `arquivos`, só eles entram: o que outra conversa já preparou na mesma pasta
        // continua no índice. Durante um merge o git recusa commit parcial.
        let em_merge = git_ok(
            &pasta,
            &raiz,
            &["rev-parse", "-q", "--verify", "MERGE_HEAD"],
            ctx,
        )
        .await
        .is_ok();
        let mut so_estes: Vec<&str> = Vec::new();
        if !arquivos.is_empty() && !em_merge {
            so_estes.push("--");
            so_estes.extend(arquivos.iter().map(String::as_str));
        }
        let mut diff = vec!["diff", "--cached", "--quiet"];
        diff.extend(&so_estes);
        let preparado = rodar(git(&pasta, &raiz, &diff), ctx, Duration::from_secs(60)).await?;
        if preparado.codigo == Some(0) {
            return Ok(Saida::texto("Nada para commitar.").com_dados(json!({"commit": null})));
        }
        // Usa a identidade do repositório; sem ela, uma genérica do agente.
        let tem_email = git_ok(&pasta, &raiz, &["config", "user.email"], ctx)
            .await
            .map(|e| !e.trim().is_empty())
            .unwrap_or(false);
        let mut args: Vec<&str> = Vec::new();
        if !tem_email {
            args.extend([
                "-c",
                "user.name=Agente Zylos",
                "-c",
                "user.email=agente@zylos.local",
            ]);
        }
        args.extend(["commit", "-q", "--no-verify", "-m", mensagem.as_str()]);
        args.extend(&so_estes);
        git_ok(&pasta, &raiz, &args, ctx).await?;
        let hash = git_ok(&pasta, &raiz, &["rev-parse", "--short", "HEAD"], ctx).await?;
        let hash = hash.trim().to_string();
        let resumo = git_ok(&pasta, &raiz, &["show", "--stat", "--format=", "HEAD"], ctx)
            .await
            .unwrap_or_default();
        Ok(Saida::texto(format!(
            "Commit {hash}{}.\n{}",
            if criou { " (repositório criado)" } else { "" },
            cortar_inicio(resumo.trim())
        ))
        .com_dados(json!({"commit": hash, "repositorio_criado": criou})))
    }
}

/// Como rodar os testes de um projeto.
#[derive(Debug, Clone, PartialEq)]
pub struct Corredor {
    pub nome: &'static str,
    pub programa: &'static str,
    pub args: Vec<&'static str>,
}

/// O `npm` desta máquina. No Windows ele é `npm.cmd`: o `CreateProcess` não acha o script sem
/// extensão e `testes.rodar` dava "program not found" (aceite de 2026-12-08). A regra dos três
/// sistemas fica em [`Sistema::npm`], testada no CI Linux (F59.8).
pub const NPM: &str = Sistema::ATUAL.npm();
/// O Python desta máquina (ver [`Sistema::python`]).
pub const PYTHON: &str = Sistema::ATUAL.python();

/// O erro de quem pede testes numa pasta sem projeto.
pub const SEM_CORREDOR: &str = "não achei como rodar os testes aqui (Cargo.toml, package.json, \
     pyproject.toml, go.mod ou Makefile). Se a tarefa não tem código, siga sem testes.";

/// O `package.json` tem `scripts.test` de verdade? Sem ele o `npm test` dá "Missing script", e
/// o padrão do `npm init` só imprime erro. Arquivo ilegível conta como sim: na dúvida, tenta.
fn npm_tem_teste(pasta: &Path) -> bool {
    let Some(v) = std::fs::read_to_string(pasta.join("package.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return true;
    };
    v.pointer("/scripts/test")
        .and_then(Value::as_str)
        .is_some_and(|t| !t.trim().is_empty() && !t.contains("no test specified"))
}

/// Descobre o corredor pelos arquivos da pasta, ou pelo nome pedido.
pub fn corredor(pasta: &Path, pedido: Option<&str>) -> Option<Corredor> {
    let c = |nome, programa, args: &[&'static str]| Corredor {
        nome,
        programa,
        args: args.to_vec(),
    };
    let tem = |f: &str| pasta.join(f).exists();
    let escolhido = match pedido.filter(|p| *p != "auto") {
        Some(p) => p,
        None if tem("Cargo.toml") => "cargo",
        None if tem("package.json") && npm_tem_teste(pasta) => "npm",
        None if tem("pyproject.toml") || tem("pytest.ini") || tem("setup.py") => "pytest",
        None if tem("go.mod") => "go",
        None if tem("Makefile") => "make",
        None => return None,
    };
    Some(match escolhido {
        "cargo" => c("cargo", "cargo", &["test"]),
        "npm" => c("npm", NPM, &["test", "--"]),
        "pytest" => c("pytest", PYTHON, &["-m", "pytest", "-q"]),
        "go" => c("go", "go", &["test", "./..."]),
        "make" => c("make", "make", &["test"]),
        _ => return None,
    })
}

async fn tem_pytest(python: &str, pasta: &Path) -> bool {
    let mut c = Command::new(python);
    crate::ambiente_de_projeto(&mut c);
    c.current_dir(pasta)
        .args(["-c", "import pytest"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
}

/// A linha de shell que roda os testes dentro do sandbox (F25.1l). O filtro já passou por
/// `filtro_ok` e vai entre aspas simples. Sem pytest na imagem (o sandbox não tem rede para
/// instalar), cai no `unittest` da biblioteca padrão.
pub fn comando_shell(cr: &Corredor, filtro: Option<&str>) -> String {
    let f = |prefixo: &str| {
        filtro
            .map(|f| format!(" {prefixo}'{f}'"))
            .unwrap_or_default()
    };
    match cr.nome {
        "pytest" => format!(
            "if python3 -c 'import pytest' 2>/dev/null; then python3 -m pytest -q -p no:cacheprovider{}; \
             else python3 -m unittest discover -v{}; fi",
            f("-k "),
            f("-k ")
        ),
        "go" => format!("go test ./...{}", f("-run ")),
        "make" => "make test".into(),
        _ => format!("{} {}{}", cr.programa, cr.args.join(" "), f("")),
    }
}

pub(crate) fn filtro_ok(f: &str) -> bool {
    !f.is_empty()
        && f.len() <= 200
        && !f.starts_with('-')
        && f.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '.' | '/' | '-' | '[' | ']'))
}

ferramenta!(
    Testes,
    "testes.rodar",
    "Roda os testes do projeto no espaço de trabalho (cargo, npm, pytest, go ou make, \
     descoberto pelos arquivos). Devolve se passaram e o fim da saída. Se passar de esperar_s \
     (padrão 120 s), continua em segundo plano: as linhas novas e o fim chegam sozinhos, e \
     processo.ler / processo.parar acompanham. fundo=true volta na hora.",
    json!({
        "type": "object",
        "properties": {
            "caminho": {"type": "string", "description": "Pasta do projeto. Padrão: raiz."},
            "corredor": {"type": "string", "enum": ["auto", "cargo", "npm", "pytest", "go", "make"]},
            "filtro": {"type": "string", "description": "Nome (ou parte) dos testes a rodar."},
            "tempo_limite_s": {"type": "integer", "minimum": 10, "maximum": 1800},
            "esperar_s": {"type": "integer", "minimum": 0, "maximum": 1800, "description": "Quanto esperar antes de deixar em segundo plano. Padrão 120."},
            "fundo": {"type": "boolean", "description": "Roda em segundo plano e volta na hora."}
        },
        "additionalProperties": false
    }),
    Efeito::EscritaExterna,
    que_roda_codigo(),
    // O maior `esperar_s` mais a espera por uma vaga; o padrão de 30 s cortava teste longo.
    com_tempo_limite(Duration::from_secs(1800 + 120))
);

#[async_trait]
impl Ferramenta for Testes {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (_, pasta) = pasta_arg(&a, ctx)?;
        let pedido = a.get("corredor").and_then(Value::as_str);
        let Some(cr) = corredor(&pasta, pedido) else {
            return Err(ErroFerramenta::falhou(SEM_CORREDOR));
        };
        let mut cr = cr;
        // Sem pytest instalado, o `unittest` da biblioteca padrão roda os mesmos testes.
        if cr.nome == "pytest" && !tem_pytest(cr.programa, &pasta).await {
            cr.args = vec!["-m", "unittest", "discover", "-v"];
        }
        let mut c = Command::new(cr.programa);
        crate::ambiente_de_projeto(&mut c);
        c.current_dir(&pasta).args(&cr.args);
        if let Some(f) = a.get("filtro").and_then(Value::as_str) {
            if !filtro_ok(f) {
                return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "filtro {f:?} inválido"
                )));
            }
            match cr.nome {
                "go" => {
                    c.args(["-run", f]);
                }
                "pytest" => {
                    // `-k` vale para o pytest e para o `unittest`.
                    c.args(["-k", f]);
                }
                "make" => {}
                _ => {
                    c.arg(f);
                }
            }
        }
        let limite = a
            .get("tempo_limite_s")
            .and_then(Value::as_u64)
            .unwrap_or(600)
            .clamp(10, 1800);
        let esperar = if a.get("fundo").and_then(Value::as_bool) == Some(true) {
            0
        } else {
            a.get("esperar_s")
                .and_then(Value::as_u64)
                .unwrap_or(120)
                .min(limite)
        };
        let inicio = std::time::Instant::now();
        let comando = format!("{} {}", cr.programa, cr.args.join(" "));
        // F65.2: testes contam no orçamento de processos pesados da máquina.
        let vaga = crate::fundo::vaga_pesada(format!("testes: {comando}"), ctx).await?;
        let p = crate::fundo::iniciar_segurando(
            c,
            comando.clone(),
            ctx,
            Duration::from_secs(limite),
            vaga,
        )?;
        let terminou = tokio::select! {
            t = p.esperar(Duration::from_secs(esperar)) => t,
            _ = ctx.cancelar.cancelled() => {
                p.parar();
                return Err(ErroFerramenta::falhou("execução cancelada"));
            }
        };
        if !terminou {
            return Ok(Saida::texto(format!(
                "Os testes ({comando}) continuam em segundo plano como processo {id}. As linhas \
                 novas e o resultado chegam nas próximas voltas; para esperar, use processo.ler \
                 com id {id} e esperar_s; para parar, processo.parar.",
                id = p.id
            ))
            .com_dados(json!({
                "fundo": true,
                "processo": p.id,
                "corredor": cr.nome,
            })));
        }
        p.marcar_visto();
        let fim = p.fim();
        let codigo = fim.as_ref().and_then(|f| f.codigo);
        if fim.as_ref().is_some_and(|f| f.como == "tempo") {
            return Err(ErroFerramenta::falhou(format!(
                "passou do tempo-limite de {limite} s. Repita com tempo_limite_s maior (máximo \
                 1800) e fundo = true, para seguir trabalhando enquanto roda, ou use filtro para \
                 rodar menos testes.
Fim da saída:
{}",
                cortar_fim(p.saida().trim())
            )));
        }
        let tudo = p.saida();
        let testes = zylos_prs::ci::testes_rodados(&tudo);
        let zero_testes = testes == Some(0);
        let passou = testes_passaram(codigo, &tudo);
        let resumo = if zero_testes {
            "nenhum teste rodou (zero casos): isso não conta como verificação; confira o filtro \
             ou se os testes existem"
        } else if passou {
            "ok"
        } else {
            "com falhas"
        };
        let texto = format!(
            "{} ({}): {} em {:.1} s, código {}.\n{}",
            if passou { "Passou" } else { "Falhou" },
            comando,
            resumo,
            inicio.elapsed().as_secs_f64(),
            codigo.map(|c| c.to_string()).unwrap_or_else(|| "?".into()),
            cortar_fim(tudo.trim())
        );
        let mut dados = json!({
            "passou": passou,
            "codigo": codigo,
            "corredor": cr.nome,
            "segundos": inicio.elapsed().as_secs_f64(),
        });
        if let Some(n) = testes {
            dados["testes"] = json!(n);
        }
        if zero_testes {
            dados["zero_testes"] = json!(true);
        }
        Ok(Saida::texto(texto).com_dados(dados))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(d: &Path) -> Contexto {
        Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(d.to_path_buf()),
            ..Default::default()
        }
    }

    fn texto(s: &Saida) -> String {
        s.partes
            .iter()
            .filter_map(|p| match p {
                zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.clone()),
                _ => None,
            })
            .collect()
    }

    /// Defeito 233: o comando cancelado leva junto o programa que ele abriu.
    #[tokio::test]
    async fn cancelar_mata_tambem_o_programa_aberto_pelo_comando() {
        let d = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let mut c = {
            let mut c = Command::new("sh");
            c.args(["-c", "(echo x > comecou; sleep 2; echo x > sobra) & wait"]);
            c
        };
        #[cfg(windows)]
        let mut c = {
            let mut c = Command::new("cmd");
            c.arg("/C")
                .raw_arg("cmd /C \"echo x> comecou & ping -n 3 127.0.0.1 >nul & echo x> sobra\"");
            c
        };
        c.current_dir(d.path());
        let cx = ctx(d.path());
        let cancela = async {
            while !d.path().join("comecou").exists() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            cx.cancelar.cancel();
        };
        let (r, ()) = tokio::time::timeout(Duration::from_secs(30), async {
            tokio::join!(rodar(c, &cx, Duration::from_secs(20)), cancela)
        })
        .await
        .unwrap();
        assert!(r.is_err());
        tokio::time::sleep(Duration::from_secs(4)).await;
        assert!(!d.path().join("sobra").exists());
    }

    fn tem_git() -> bool {
        std::process::Command::new("git")
            .arg("--version")
            .output()
            .is_ok()
    }

    #[tokio::test]
    async fn status_commit_e_diff_no_espaco() {
        if !tem_git() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let espaco = d.path().join("exec");
        let c = ctx(&espaco);
        let s = Status::default().executar(json!({}), &c).await.unwrap();
        assert_eq!(s.dados.unwrap()["repositorio"], false);

        std::fs::create_dir_all(&espaco).unwrap();
        std::fs::write(espaco.join("a.txt"), "um\n").unwrap();
        let s = Commit::default()
            .executar(json!({"mensagem": "primeiro"}), &c)
            .await
            .unwrap();
        let dados = s.dados.clone().unwrap();
        assert_eq!(dados["repositorio_criado"], true, "{}", texto(&s));
        assert!(dados["commit"].as_str().unwrap().len() >= 7);
        let corpo = std::process::Command::new("git")
            .args(["log", "-1", "--format=%B"])
            .current_dir(&espaco)
            .output()
            .unwrap();
        let corpo = String::from_utf8_lossy(&corpo.stdout);
        assert!(
            corpo.contains(&format!("Execucao: {}", c.id_execucao)),
            "{corpo}"
        );

        std::fs::write(espaco.join("a.txt"), "um\ndois\n").unwrap();
        std::fs::write(espaco.join("b.txt"), "novo\n").unwrap();
        let s = Status::default().executar(json!({}), &c).await.unwrap();
        let dados = s.dados.unwrap();
        assert_eq!(dados["arquivos"].as_array().unwrap().len(), 2, "{dados}");
        let s = Diff::default().executar(json!({}), &c).await.unwrap();
        assert!(texto(&s).contains("+dois"), "{}", texto(&s));

        // Só um arquivo entra no commit.
        let s = Commit::default()
            .executar(json!({"mensagem": "só a", "arquivos": ["a.txt"]}), &c)
            .await
            .unwrap();
        assert!(s.dados.unwrap()["commit"].is_string());
        let s = Status::default().executar(json!({}), &c).await.unwrap();
        let arq = s.dados.unwrap()["arquivos"].clone();
        assert_eq!(arq.as_array().unwrap().len(), 1);
        assert_eq!(arq[0]["caminho"], "b.txt");

        // Caminho que foge do espaço é recusado.
        assert!(Diff::default()
            .executar(json!({"arquivos": ["../../etc/passwd"]}), &c)
            .await
            .is_err());
        assert!(Commit::default()
            .executar(json!({"mensagem": "x", "arquivos": ["--all"]}), &c)
            .await
            .is_err());
    }

    #[tokio::test]
    async fn nao_usa_repositorio_acima_do_espaco() {
        if !tem_git() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(d.path())
            .output()
            .unwrap();
        let espaco = d.path().join("espacos").join("exec");
        std::fs::create_dir_all(&espaco).unwrap();
        let s = Status::default()
            .executar(json!({}), &ctx(&espaco))
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["repositorio"], false);
    }

    #[tokio::test]
    async fn testes_python_sem_pytest_caem_no_unittest() {
        let py = PYTHON;
        if std::process::Command::new(py)
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("pyproject.toml"), "[project]\nname = \"x\"\n").unwrap();
        std::fs::write(
            d.path().join("m.py"),
            "def dobro(x):\n    return x + x + 1\n",
        )
        .unwrap();
        std::fs::write(
            d.path().join("test_m.py"),
            "import unittest\nfrom m import dobro\n\nclass T(unittest.TestCase):\n    def test_dobro(self):\n        self.assertEqual(dobro(2), 4)\n",
        )
        .unwrap();
        let c = ctx(d.path());
        let s = Testes::default().executar(json!({}), &c).await.unwrap();
        assert_eq!(s.comuns().passou, Some(false), "{}", texto(&s));
        std::fs::write(d.path().join("m.py"), "def dobro(x):\n    return x + x\n").unwrap();
        let s = Testes::default().executar(json!({}), &c).await.unwrap();
        assert_eq!(s.comuns().passou, Some(true), "{}", texto(&s));
    }

    #[tokio::test]
    async fn commit_com_arquivos_nao_leva_o_que_outra_conversa_preparou() {
        if !tem_git() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let espaco = d.path().join("exec");
        std::fs::create_dir_all(&espaco).unwrap();
        let c = ctx(&espaco);
        let git = |args: &[&str]| {
            let s = std::process::Command::new("git")
                .args(args)
                .current_dir(&espaco)
                .output()
                .unwrap();
            assert!(s.status.success(), "git {args:?}");
            String::from_utf8_lossy(&s.stdout).trim().to_string()
        };
        git(&["init", "-q"]);
        std::fs::write(espaco.join("animais.txt"), "gato\n").unwrap();
        std::fs::write(espaco.join("cores.txt"), "azul\n").unwrap();
        git(&["add", "animais.txt"]);
        Commit::default()
            .executar(json!({"mensagem": "cores", "arquivos": ["cores.txt"]}), &c)
            .await
            .unwrap();
        assert_eq!(
            git(&["show", "--name-only", "--format=", "HEAD"]),
            "cores.txt"
        );
        assert_eq!(git(&["diff", "--cached", "--name-only"]), "animais.txt");
        // Pedir só um arquivo sem mudança não commita o que está preparado.
        let s = Commit::default()
            .executar(json!({"mensagem": "nada", "arquivos": ["cores.txt"]}), &c)
            .await
            .unwrap();
        assert!(s.dados.unwrap()["commit"].is_null());
    }

    #[test]
    fn package_json_sem_script_de_teste_nao_e_npm() {
        let d = tempfile::tempdir().unwrap();
        let nome = |pacote: &str| {
            std::fs::write(d.path().join("package.json"), pacote).unwrap();
            corredor(d.path(), None).map(|c| c.nome)
        };
        assert_eq!(nome("{}"), None);
        assert_eq!(
            nome(r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#),
            None
        );
        assert_eq!(nome(r#"{"scripts":{"test":"node --test"}}"#), Some("npm"));
        assert_eq!(nome("{ quebrado"), Some("npm"));
        std::fs::write(d.path().join("go.mod"), "module x").unwrap();
        assert_eq!(nome("{}"), Some("go"));
    }

    #[test]
    fn descobre_o_corredor() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(corredor(d.path(), None), None);
        std::fs::write(d.path().join("go.mod"), "module x").unwrap();
        assert_eq!(corredor(d.path(), None).unwrap().nome, "go");
        std::fs::write(d.path().join("Cargo.toml"), "").unwrap();
        assert_eq!(corredor(d.path(), None).unwrap().nome, "cargo");
        assert_eq!(corredor(d.path(), Some("pytest")).unwrap().programa, PYTHON);
        // No Windows o npm é `npm.cmd`; sem a extensão o processo não acha o programa.
        let npm = corredor(d.path(), Some("npm")).unwrap().programa;
        assert_eq!(npm, Sistema::ATUAL.npm());
        let cr = corredor(d.path(), Some("pytest")).unwrap();
        let sh = comando_shell(&cr, Some("test_x"));
        assert!(
            sh.contains("python3 -m unittest discover -v -k 'test_x'"),
            "{sh}"
        );
        assert_eq!(
            comando_shell(&corredor(d.path(), Some("cargo")).unwrap(), None),
            "cargo test"
        );
        assert_eq!(corredor(d.path(), Some("rm")), None);
        assert!(filtro_ok("modulo::teste_x"));
        assert!(!filtro_ok("--exec=rm"));
        assert!(!filtro_ok("a;b"));
    }

    #[tokio::test]
    async fn roda_testes_com_make() {
        let tem_make = std::process::Command::new("make")
            .arg("--version")
            .output()
            .is_ok();
        if !tem_make {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("Makefile"), "test:\n\t@echo tudo certo\n").unwrap();
        let s = Testes::default()
            .executar(json!({}), &ctx(d.path()))
            .await
            .unwrap();
        assert_eq!(s.comuns().passou, Some(true));
        assert!(texto(&s).contains("tudo certo"));
        std::fs::write(
            d.path().join("Makefile"),
            "test:\n\t@echo quebrou; exit 3\n",
        )
        .unwrap();
        let s = Testes::default()
            .executar(json!({}), &ctx(d.path()))
            .await
            .unwrap();
        assert_eq!(s.comuns().passou, Some(false));
    }

    #[tokio::test]
    async fn zero_testes_rodados_nao_conta_como_verde() {
        let tem_make = std::process::Command::new("make")
            .arg("--version")
            .output()
            .is_ok();
        if !tem_make {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("Makefile"),
            "test:\n\t@echo 'test result: ok. 0 passed; 0 failed; 0 ignored'\n",
        )
        .unwrap();
        let s = Testes::default()
            .executar(json!({}), &ctx(d.path()))
            .await
            .unwrap();
        assert_eq!(s.comuns().passou, Some(false));
        assert!(texto(&s).contains("nenhum teste rodou"), "{}", texto(&s));
        let dados = s.dados.as_ref().unwrap();
        assert_eq!(dados["testes"], 0);
        assert_eq!(dados["zero_testes"], true);
    }
}

#[cfg(test)]
mod testes_credenciais {
    use super::*;

    fn repo_com_config(config: &str) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join(".git")).unwrap();
        std::fs::write(d.path().join(".git/config"), config).unwrap();
        d
    }

    #[test]
    fn recusa_credencial_no_config_do_repositorio() {
        for config in [
            "[credential]\n\thelper = store\n",
            "[credential \"https://github.com\"]\n\thelper = !cat /tmp/x\n",
            "[remote \"origin\"]\n\turl = https://x:segredo@github.com/a/b.git\n",
            "[remote \"origin\"]\n\tpushurl = https://ghp_abc@github.com/a/b.git\n",
        ] {
            let d = repo_com_config(config);
            assert!(conferir_credencial_local(d.path()).is_err(), "{config}");
        }
        let d = repo_com_config(
            "[remote \"origin\"]\n\turl = git@github.com:a/b.git\n\turl = ssh://git@github.com/a/b.git\n\turl = https://github.com/a/b.git\n",
        );
        assert!(conferir_credencial_local(d.path()).is_ok());
    }

    #[test]
    fn git_do_agente_nao_herda_credenciais() {
        let d = tempfile::tempdir().unwrap();
        let c = git(d.path(), d.path(), &["status"]);
        let c = c.as_std();
        let tirado = |nome: &str| c.get_envs().any(|(k, v)| k == nome && v.is_none());
        assert!(tirado("GH_TOKEN") && tirado("GIT_AUTHOR_EMAIL"));
        if !credenciais_da_pessoa() {
            assert!(c.get_args().any(|a| a == "credential.helper="));
            assert!(tirado("SSH_AUTH_SOCK"));
        }
    }
}

#[cfg(test)]
mod testes_armadilha {
    use super::*;
    use std::fs;

    #[test]
    fn raiz_git_ate_acha_subpasta() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path();
        let git_dir = raiz.join(".git");
        fs::create_dir(&git_dir).unwrap();

        let sub = raiz.join("src").join("mod");
        fs::create_dir_all(&sub).unwrap();

        let achado = raiz_git_ate(&sub, raiz);
        assert_eq!(achado, Some(raiz.to_path_buf()));
    }

    #[test]
    fn raiz_git_ate_para_no_limite() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path();
        let fora = raiz.join("fora");
        fs::create_dir(&fora).unwrap();

        let achado = raiz_git_ate(&fora, raiz);
        assert_eq!(achado, None);
    }

    /// Defeito 102: a junção do Windows é seguida pelo `git add`.
    #[cfg(windows)]
    #[tokio::test]
    async fn commit_nao_leva_arquivo_de_fora_por_uma_juncao() {
        let d = tempfile::tempdir().unwrap();
        let (projeto, fora) = (d.path().join("projeto"), d.path().join("fora"));
        fs::create_dir_all(&projeto).unwrap();
        fs::create_dir_all(&fora).unwrap();
        fs::write(fora.join("alheio.txt"), "x").unwrap();
        fs::write(projeto.join("meu.txt"), "x").unwrap();
        let feito = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([projeto.join("atalho"), fora.clone()])
            .output()
            .unwrap();
        assert!(feito.status.success(), "{feito:?}");
        let ctx = Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(projeto.clone()),
            ..Default::default()
        };
        let commit = Commit::default();
        let e = commit
            .executar(json!({"mensagem": "tudo"}), &ctx)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("junção"), "{e}");
        let so_meu = json!({"mensagem": "só o meu", "arquivos": ["meu.txt"]});
        assert!(commit.executar(so_meu, &ctx).await.is_ok());
    }

    #[test]
    fn conferir_armadilhas_err_fsmonitor() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let git_dir = repo.join(".git");
        fs::create_dir(&git_dir).unwrap();

        let config = git_dir.join("config");
        fs::write(&config, "[core]\n\tfsmonitor = /tmp/x\n").unwrap();

        let resultado = conferir_armadilhas(repo);
        assert!(resultado.is_err());
    }

    #[test]
    fn conferir_armadilhas_ok_bare_false() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let git_dir = repo.join(".git");
        fs::create_dir(&git_dir).unwrap();

        let config = git_dir.join("config");
        fs::write(&config, "[core]\n\tbare = false\n").unwrap();

        let resultado = conferir_armadilhas(repo);
        assert!(resultado.is_ok());
    }

    #[test]
    fn conferir_armadilhas_usa_cache() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let git_dir = repo.join(".git");
        fs::create_dir(&git_dir).unwrap();

        let config = git_dir.join("config");
        fs::write(&config, "[core]\n\tbare = false\n").unwrap();

        let r1 = conferir_armadilhas(repo);
        assert!(r1.is_ok());

        // Remove o config, mas o cache deve manter o resultado
        fs::remove_file(&config).unwrap();

        let r2 = conferir_armadilhas(repo);
        assert!(r2.is_ok());
    }
}
