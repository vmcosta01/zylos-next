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

/// Subcomandos aceitos (`repo` só com `view`).
const COMANDOS: &[&str] = &[
    "api", "issue", "pr", "run", "workflow", "release", "label", "repo",
];

/// Nunca aceitos em posição nenhuma: mexem em login, configuração ou em coisas fora do repo.
const PROIBIDOS: &[&str] = &[
    "--hostname",
    "--with-token",
    "--input",
    "auth",
    "config",
    "extension",
    "alias",
    "gist",
    "ssh-key",
    "gpg-key",
    "secret",
    "variable",
];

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
                 Outro repositório, caminho absoluto ou ../ são recusados.",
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

/// Os argumentos só podem tocar o repositório `dono/repo` da tarefa.
pub(crate) fn conferir_args(args: &[String], dono: &str, repo: &str) -> Result<(), ErroFerramenta> {
    let alvo = format!("{dono}/{repo}");
    let Some(comando) = args.first() else {
        return Err(recusa("faltam os argumentos".into()));
    };
    if !COMANDOS.contains(&comando.as_str()) {
        return Err(recusa(format!("o comando {comando:?} não é aceito")));
    }
    if comando == "repo" && args.get(1).map(String::as_str) != Some("view") {
        return Err(recusa("repo só com view".into()));
    }
    if comando == "api" {
        conferir_caminho_api(args.get(1).map(String::as_str).unwrap_or(""), &alvo)?;
    }
    let mut anterior = "";
    for (i, arg) in args.iter().enumerate() {
        if PROIBIDOS.contains(&arg.as_str()) || arg.starts_with("--hostname=") {
            return Err(recusa(format!("{arg:?} não é aceito")));
        }
        let repo_pedido = match arg.strip_prefix("--repo=") {
            Some(v) => Some(v),
            None if anterior == "-R" || anterior == "--repo" => Some(arg.as_str()),
            None => None,
        };
        if repo_pedido.is_some_and(|r| !r.eq_ignore_ascii_case(&alvo)) {
            return Err(recusa(format!("só o repositório {alvo}")));
        }
        // O caminho da api tem regra própria (começa com repos/...).
        let caminho_da_api = comando == "api" && i == 1;
        if !caminho_da_api && fora_da_pasta(arg) {
            return Err(recusa(format!(
                "{arg:?}: caminho absoluto ou fora da pasta"
            )));
        }
        anterior = arg;
    }
    Ok(())
}

fn conferir_caminho_api(caminho: &str, alvo: &str) -> Result<(), ErroFerramenta> {
    let c = caminho.strip_prefix('/').unwrap_or(caminho).to_lowercase();
    let base = format!("repos/{}", alvo.to_lowercase());
    let no_repo =
        c == base || c.starts_with(&format!("{base}/")) || c.starts_with(&format!("{base}?"));
    if !no_repo || c.contains("..") || c.contains("://") {
        return Err(recusa(format!("a api só aceita caminhos em repos/{alvo}")));
    }
    Ok(())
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
            &[],
        ] {
            assert!(conferir(args).is_err(), "{args:?}");
        }
    }
}
