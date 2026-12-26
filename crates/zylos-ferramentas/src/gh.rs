//! 43.4: `github.gh`, a CLI do GitHub presa ao repositório da tarefa. Só roda com o token
//! próprio do zylos (nunca o login de quem usa a máquina), num ambiente limpo e com
//! configuração própria; outro repositório, caminho absoluto e `../` são recusados.

use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::process::Command;

use crate::programador::{git_ok, pasta_arg, rodar};
use crate::repositorio::{dono_repo, OpcoesGithub};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Um comando aceito: (comando, subcomando, opções com valor, opções sem valor). `-R` e
/// `--repo` valem em todos. O que não está aqui é recusado: `issue transfer`, `pr merge`,
/// `pr create` (é da `github.abrir_pr`, que confere as regras do repositório),
/// `pr checkout`, projetos (são do dono, não do repositório) e tudo o que abre o navegador.
type Aceito = (&'static str, &'static str, &'static str, &'static str);

const ACEITOS: &[Aceito] = &[
    ("issue", "list", LISTA, ""),
    ("issue", "view", "--json --jq -q", "--comments -c"),
    ("issue", "create", "--title -t --body -b --body-file -F --label -l --assignee -a --milestone -m", ""),
    ("issue", "comment", "--body -b --body-file -F", "--edit-last"),
    ("issue", "close", "--comment -c --reason -r", ""),
    ("issue", "reopen", "--comment -c", ""),
    ("issue", "edit", EDITAR, ""),
    ("pr", "list", LISTA, "--draft -d"),
    ("pr", "view", "--json --jq -q", "--comments -c"),
    ("pr", "comment", "--body -b --body-file -F", "--edit-last"),
    ("pr", "diff", "--color", "--name-only --patch"),
    ("pr", "checks", "--json --jq -q", "--required"),
    ("pr", "close", "--comment -c", ""),
    ("pr", "reopen", "--comment -c", ""),
    ("pr", "edit", EDITAR, ""),
    ("pr", "ready", "", "--undo"),
    ("pr", "review", "--body -b --body-file -F", "--approve -a --request-changes -r --comment -c"),
    ("run", "list", "--limit -L --status -s --workflow -w --event -e --branch -b --commit -c --user -u --json --jq -q", "--all -a"),
    ("run", "view", "--job -j --attempt -a --json --jq -q", "--log --log-failed --exit-status --verbose -v"),
    ("run", "rerun", "--job -j", "--failed"),
    ("run", "cancel", "", ""),
    ("workflow", "list", "--limit -L --json --jq -q", "--all -a"),
    ("workflow", "view", "--ref -r", "--yaml -y"),
    ("workflow", "run", "--ref -r --field -F --raw-field -f", ""),
    ("release", "list", "--limit -L --json --jq -q", ""),
    ("release", "view", "--json --jq -q", ""),
    ("release", "create", "--title -t --notes -n --notes-file -F --target", "--draft -d --prerelease -p --generate-notes --verify-tag"),
    ("release", "upload", "", "--clobber"),
    ("label", "list", "--limit -L --search -S --json --jq -q", ""),
    ("label", "create", "--color -c --description -d", "--force -f"),
    ("repo", "view", "--json --jq -q --branch -b", ""),
    ("api", "", "--method -X --raw-field -f --field -F --jq -q --template -t --header -H", "--paginate --slurp --include -i"),
];

const LISTA: &str = "--limit -L --state -s --label -l --assignee -a --author -A --search -S \
                     --base -B --head -H --json --jq -q";
const EDITAR: &str = "--title -t --body -b --body-file -F --base -B --add-label --remove-label \
                      --add-assignee --remove-assignee --add-reviewer --remove-reviewer \
                      --milestone -m";

/// Variáveis do processo que passam para o `gh` (o resto é limpo).
const AMBIENTE_MINIMO: &[&str] = &["PATH", "HOME", "USERPROFILE", "SYSTEMROOT", "TEMP", "TMP"];

pub struct Gh {
    perfil: Perfil,
    op: OpcoesGithub,
}

impl Gh {
    pub fn novo(op: OpcoesGithub) -> Self {
        Gh {
            perfil: Perfil::novo(
                "github.gh",
                "Roda a CLI gh do GitHub só no repositório da tarefa (o origin da pasta): api \
                 repos/<dono>/<repo>/..., issue, pr, run, workflow, release, label, repo view. \
                 Outro repositório, caminho absoluto, ../, pr merge e pr create (use \
                 github.abrir_pr) são recusados. Opção curta separada do valor: -R dono/repo.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string"},
                        "args": {
                            "type": "array",
                            "items": {"type": "string", "maxLength": 2000},
                            "minItems": 1,
                            "maxItems": 40
                        }
                    },
                    "required": ["args"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            op,
        }
    }

    fn comando(
        &self,
        pasta: &std::path::Path,
        config: &std::path::Path,
        repo: &str,
        token: &str,
    ) -> Command {
        let mut c = Command::new("gh");
        c.current_dir(pasta).env_clear();
        for var in AMBIENTE_MINIMO {
            if let Some(v) = std::env::var_os(var) {
                c.env(var, v);
            }
        }
        c.env("GH_REPO", repo)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .env("NO_COLOR", "1")
            .env("GH_CONFIG_DIR", config)
            .env("GH_TOKEN", token);
        if let Some(host) = host_enterprise(&self.op.api) {
            c.env("GH_HOST", host);
        }
        c
    }
}

/// `GH_HOST` quando a API não é a do github.com.
fn host_enterprise(api: &str) -> Option<&str> {
    if api == "https://api.github.com" {
        return None;
    }
    api.split_once("://")?.1.split('/').next()
}

#[async_trait]
impl Ferramenta for Gh {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let token = self.op.token.as_deref().ok_or_else(|| {
            ErroFerramenta::falhou(
                "sem ZYLOS_GITHUB_TOKEN: o gh do agente nunca usa o login da pessoa",
            )
        })?;
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let args: Vec<String> = a
            .get("args")
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        // git_ok já recusa repositório com credencial própria no .git/config.
        let url = git_ok(&pasta, &raiz, &["remote", "get-url", "origin"], ctx).await?;
        let (dono, repo) = dono_repo(url.trim(), self.op.qualquer_servidor)
            .ok_or_else(|| ErroFerramenta::falhou("a pasta não tem origin no GitHub"))?;
        conferir_args(&args, &dono, &repo)?;
        let config = raiz.join(".zylos").join("gh");
        std::fs::create_dir_all(&config)
            .map_err(|e| ErroFerramenta::falhou(format!("pasta de configuração do gh: {e}")))?;
        let mut c = self.comando(&pasta, &config, &format!("{dono}/{repo}"), token);
        c.args(&args);
        let r = rodar(c, ctx, Duration::from_secs(120)).await?;
        let saida = crate::corte::fim(
            &self.op.esconder(&format!("{}{}", r.saida, r.erro)),
            20_000,
            |n| format!("[cortado: {n} caracteres]\n"),
        );
        if r.codigo != Some(0) {
            return Err(ErroFerramenta::falhou(format!(
                "gh falhou: {}",
                saida.trim()
            )));
        }
        Ok(Saida::texto(saida.trim().to_string()))
    }
}

fn recusa(motivo: String) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(format!("github.gh: {motivo}"))
}

/// Os argumentos só podem tocar o repositório `dono/repo` da tarefa. É uma lista do que passa
/// (defeito 118): opção que não está em [`ACEITOS`], letra colada ao valor e endereço de outro
/// repositório são recusados.
pub(crate) fn conferir_args(args: &[String], dono: &str, repo: &str) -> Result<(), ErroFerramenta> {
    let alvo = format!("{dono}/{repo}");
    let Some(comando) = args.first().map(String::as_str) else {
        return Err(recusa("faltam os argumentos".into()));
    };
    let segundo = args.get(1).map(String::as_str).unwrap_or("");
    let sub = if comando == "api" { "" } else { segundo };
    let Some((_, _, com_valor, sem_valor)) =
        ACEITOS.iter().find(|(c, s, ..)| *c == comando && *s == sub)
    else {
        return Err(recusa(format!("{comando:?} {sub:?} não é aceito")));
    };
    if comando == "api" {
        conferir_caminho_api(segundo, &alvo)?;
        if escreve_na_api(args) {
            conferir_escrita_api(segundo, &alvo)?;
        }
    }
    let mut resto = args.iter().skip(2).map(String::as_str);
    let mut posicao = 0;
    while let Some(arg) = resto.next() {
        if !arg.starts_with('-') {
            conferir_posicional(comando, sub, posicao, arg, &alvo)?;
            posicao += 1;
            continue;
        }
        let (nome, colado) = match arg.split_once('=') {
            Some((n, v)) if arg.starts_with("--") => (n, Some(v)),
            _ => (arg, None),
        };
        let na_lista = |lista: &str| lista.split_whitespace().any(|o| o == nome);
        if na_lista(sem_valor) && colado.is_none() {
            continue;
        }
        if !na_lista(com_valor) && !matches!(nome, "-R" | "--repo") {
            return Err(recusa(format!(
                "{arg:?} não é aceito em {comando} {sub} (opção curta vai separada do valor)"
            )));
        }
        let Some(valor) = colado.or_else(|| resto.next()) else {
            return Err(recusa(format!("{nome} sem valor")));
        };
        conferir_valor(comando, nome, valor, &alvo)?;
    }
    Ok(())
}

fn conferir_valor(
    comando: &str,
    nome: &str,
    valor: &str,
    alvo: &str,
) -> Result<(), ErroFerramenta> {
    let longe = || recusa(format!("{valor:?}: caminho absoluto ou fora da pasta"));
    match nome {
        "-R" | "--repo" if !valor.eq_ignore_ascii_case(alvo) => {
            Err(recusa(format!("só o repositório {alvo}")))
        }
        "--body-file" | "--notes-file" if fora_da_pasta(valor) => Err(longe()),
        // `-F` é `campo=@arquivo` em `api` e `workflow`, e o arquivo do texto nos outros.
        "-F" | "--field" if comando == "api" || comando == "workflow" => {
            match valor.split_once('=') {
                Some((_, v)) if v.starts_with('@') && fora_da_pasta(v) => Err(longe()),
                Some(_) => Ok(()),
                None => Err(recusa(format!("{nome} é campo=valor"))),
            }
        }
        "-F" if fora_da_pasta(valor) => Err(longe()),
        // `dono:ramo` é o ramo de outra cópia do repositório.
        "--head" | "-H" if comando == "pr" && valor.contains(':') => {
            Err(recusa(format!("{valor:?}: só ramo do repositório {alvo}")))
        }
        "--header" | "-H"
            if comando == "api" && !valor.to_ascii_lowercase().starts_with("accept:") =>
        {
            Err(recusa("o único cabeçalho aceito é Accept".into()))
        }
        // O jq do gh lê o ambiente, onde está o token.
        "--jq" | "-q"
            if valor
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|p| p.eq_ignore_ascii_case("env")) =>
        {
            Err(recusa("o filtro jq não pode ler o ambiente".into()))
        }
        _ => Ok(()),
    }
}

/// O que não é opção: número, ramo, etiqueta ou arquivo a enviar. O endereço completo só vale
/// para issue e PR do próprio repositório.
fn conferir_posicional(
    comando: &str,
    sub: &str,
    posicao: usize,
    arg: &str,
    alvo: &str,
) -> Result<(), ErroFerramenta> {
    match (comando, sub) {
        ("api", _) => return Err(recusa(format!("{arg:?}: a api aceita um caminho só"))),
        ("repo", _) if !arg.eq_ignore_ascii_case(alvo) => {
            return Err(recusa(format!("só o repositório {alvo}")));
        }
        ("release", "create" | "upload") if posicao > 0 && fora_da_pasta(arg) => {
            return Err(recusa(format!(
                "{arg:?}: caminho absoluto ou fora da pasta"
            )));
        }
        ("release", "create" | "upload") if posicao > 0 => return Ok(()),
        ("issue" | "pr", _) => {
            let baixo = arg.to_lowercase();
            let numero = baixo
                .strip_prefix(&format!("https://github.com/{}/", alvo.to_lowercase()))
                .and_then(|r| {
                    r.strip_prefix("issues/")
                        .or_else(|| r.strip_prefix("pull/"))
                });
            if numero.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
                return Ok(());
            }
        }
        _ => {}
    }
    // Sobra número, ramo ou nome: `:` é endereço ou ramo de outra cópia.
    if arg.contains(':') || fora_da_pasta(arg) {
        return Err(recusa(format!("{arg:?}: só o repositório {alvo}")));
    }
    Ok(())
}

fn conferir_caminho_api(caminho: &str, alvo: &str) -> Result<(), ErroFerramenta> {
    let c = caminho.strip_prefix('/').unwrap_or(caminho).to_lowercase();
    let base = format!("repos/{}", alvo.to_lowercase());
    let no_repo =
        c == base || c.starts_with(&format!("{base}/")) || c.starts_with(&format!("{base}?"));
    if !no_repo || ["..", "://", "%2e", "%2f"].iter().any(|p| c.contains(p)) {
        return Err(recusa(format!("a api só aceita caminhos em repos/{alvo}")));
    }
    // O mesmo que fica de fora nos comandos: passar o repositório adiante, copiar e fazer merge.
    let rota = c.split('?').next().unwrap_or("");
    if ["/transfer", "/forks", "/generate", "/merge", "/merges"]
        .iter()
        .any(|p| rota.trim_end_matches('/').ends_with(p))
    {
        return Err(recusa(format!("{caminho:?} não é aceito na api")));
    }
    Ok(())
}

/// Como o gh decide: vale o método pedido; sem ele, campo vira POST.
fn escreve_na_api(args: &[String]) -> bool {
    let valor_de = |i: usize, nome: &str| match args[i].strip_prefix(nome) {
        Some("") => args.get(i + 1).map(String::as_str),
        Some(resto) => resto.strip_prefix('='),
        None => None,
    };
    let mut metodos =
        (0..args.len()).filter_map(|i| valor_de(i, "--method").or_else(|| valor_de(i, "-X")));
    match metodos.next_back() {
        Some(m) => !["GET", "HEAD"].iter().any(|l| m.eq_ignore_ascii_case(l)),
        None => args.iter().any(|a| {
            let nome = a.split('=').next().unwrap_or("");
            ["-f", "-F", "--field", "--raw-field"].contains(&nome)
        }),
    }
}

/// Pela api só se escreve em conversa e etiqueta. Gravar arquivo, mover ramo e abrir pull request
/// por aqui passaria por fora de `git.enviar` e `github.abrir_pr`, que conferem as regras.
fn conferir_escrita_api(caminho: &str, alvo: &str) -> Result<(), ErroFerramenta> {
    let c = caminho.strip_prefix('/').unwrap_or(caminho).to_lowercase();
    let c = c.split('?').next().unwrap_or("");
    let rota = c
        .strip_prefix(&format!("repos/{}", alvo.to_lowercase()))
        .unwrap_or("");
    let conversa = ["/issues", "/labels", "/milestones"].iter().any(|p| {
        rota.strip_prefix(p)
            .is_some_and(|r| r.is_empty() || r.starts_with('/'))
    });
    let em_pr_aberto = rota.len() > "/pulls/".len() && rota.starts_with("/pulls/")
        || rota.starts_with("/actions/runs/");
    if conversa || em_pr_aberto {
        return Ok(());
    }
    Err(recusa(format!(
        "a api não grava em {caminho:?}: use git.enviar para enviar e github.abrir_pr para abrir \
         pull request"
    )))
}

/// Caminho absoluto, `~`, drive do Windows ou `../`, também como valor de `campo=` e como
/// arquivo que o gh lê (`@arquivo`).
fn fora_da_pasta(arg: &str) -> bool {
    let valor = arg.split_once('=').map_or(arg, |(_, v)| v);
    let valor = valor.strip_prefix('@').unwrap_or(valor);
    let drive = valor.len() >= 2
        && valor.as_bytes()[1] == b':'
        && valor.as_bytes()[0].is_ascii_alphabetic();
    let sobe = valor.split(['/', '\\']).any(|parte| parte == "..");
    valor.starts_with(['/', '\\', '~']) || drive || sobe
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conferir(args: &[&str]) -> Result<(), ErroFerramenta> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        conferir_args(&args, "Dono", "repo")
    }

    #[test]
    fn aceita_o_repositorio_da_tarefa() {
        for args in [
            &[
                "api",
                "/repos/dono/REPO/issues/3/comments",
                "-f",
                "body=@zylos ok",
            ][..],
            &["issue", "comment", "3", "--body", "@victor pronto"],
            &["pr", "view", "5", "-R", "dono/repo"],
            &["repo", "view"],
            &["release", "upload", "v1", "dist/zylos.zip"],
            &["api", "repos/dono/repo/issues", "-F", "body=@notas.md"],
            &[
                "api",
                "repos/dono/repo/contents/a.md",
                "-X",
                "GET",
                "-f",
                "ref=x",
            ],
            &[
                "api",
                "repos/dono/repo/pulls/5",
                "--method=PATCH",
                "-f",
                "title=x",
            ],
            &[
                "api",
                "repos/dono/repo/issues",
                "--header=Accept: text/x",
                "--paginate",
            ],
            &["pr", "view", "https://github.com/dono/repo/pull/5"],
            &[
                "pr",
                "view",
                "minha/branch",
                "--json",
                "title,body",
                "-q",
                ".title",
            ],
            &["pr", "view", "5", "--repo", "DONO/REPO"],
            &["repo", "view", "dono/repo"],
            // Texto livre pode citar outro repositório e começar com barra.
            &[
                "issue",
                "create",
                "-t",
                "ver https://github.com/o/r/pull/1",
                "--body=/oi",
            ],
        ] {
            assert!(conferir(args).is_ok(), "{args:?}");
        }
    }

    #[test]
    fn recusa_outro_repositorio_caminho_de_fora_e_login() {
        for args in [
            &["api", "repos/outro/repo/issues"][..],
            &["api", "repos/dono/repo/../../outro/repo"],
            &["api", "user"],
            &["api", "graphql"],
            &["pr", "list", "--repo=outro/repo"],
            &["issue", "list", "-R", "outro/repo"],
            &["release", "upload", "v1", "/etc/passwd"],
            &["release", "upload", "v1", "../segredo.txt"],
            &["release", "upload", "v1", "C:\\Users\\x\\a.txt"],
            &["api", "repos/dono/repo/issues", "-F", "body=@/etc/passwd"],
            &["issue", "create", "--body-file", "../segredo.md"],
            &["api", "repos/dono/repo", "--input", "a.json"],
            &["auth", "status"],
            &["repo", "clone", "dono/repo"],
            &["search", "code", "x"],
            &["pr", "view", "5", "-Routro/repo"],
            &["pr", "view", "5", "-R=outro/repo"],
            &["pr", "view", "5", "-cR", "outro/repo"],
            &["pr", "view", "5", "-R", "dono/repo", "--repo", "outro/repo"],
            &["pr", "view", "https://github.com/outro/repo/pull/5"],
            &["pr", "view", "http://github.com/outro/repo/pull/5"],
            &["pr", "view", "https://github.com/dono/repo-2/pull/5"],
            &["pr", "view", "outro:ramo"],
            &["pr", "create", "--title", "x"],
            &["api", "repos/dono/repo/pulls", "-f", "head=x"],
            &["api", "repos/dono/repo/pulls/", "-f", "head=x"],
            &["api", "repos/dono/repo/contents/a.md", "-X", "PUT"],
            &[
                "api",
                "repos/dono/repo/git/refs/heads/main",
                "--method=PATCH",
            ],
            &["api", "repos/dono/repo/labelsx", "-X", "POST"],
            &["pr", "view", "5", "--", "-R"],
            &["pr", "merge", "5"],
            &["pr", "view", "5", "--jq", "env.GH_TOKEN"],
            &["issue", "view", "https://github.com/outro/repo/issues/3"],
            &["issue", "transfer", "3", "outro/repo"],
            &["issue", "view", "3", "--desconhecida", "x"],
            &["repo", "view", "outro/repo"],
            &["release", "download", "v1"],
            &["release", "view", "v1", "-R"],
            &["api", "repos/dono/repo", "repos/outro/repo"],
            &["api", "repos/dono/repo/transfer", "-f", "new_owner=x"],
            &["api", "repos/dono/repo/%2e%2e/outro"],
            &["api", "repos/dono/repo/issues", "-H", "Authorization: x"],
            &["api", "repos/dono/repo", "--hostname=x.com"],
            &[],
        ] {
            assert!(conferir(args).is_err(), "{args:?}");
        }
    }
}
