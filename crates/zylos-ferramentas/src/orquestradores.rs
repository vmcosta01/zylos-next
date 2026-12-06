//! Orquestradores de agentes de código como ferramentas: herdr e Orca, pela CLI deles.
//!
//! Os dois rodam vários agentes (Claude Code, Codex, Gemini...) lado a lado, cada um num
//! painel ou numa worktree, e têm uma CLI que outro programa pode comandar. Aqui cada um vira
//! duas ferramentas:
//!
//! - `orquestrador.<nome>.ver`: só olha (lista agentes, lê a saída, espera um estado). Não
//!   pede aprovação.
//! - `orquestrador.<nome>.agir`: abre agentes, manda pedidos e fecha. Pede aprovação e conta
//!   como saída da máquina (o texto vai para um agente que pode usar a rede).
//!
//! Os comandos vão como lista de argumentos (sem shell). Nomes e alvos só aceitam um
//! conjunto seguro de caracteres, e todo texto livre vai depois de `--` ou como `--opcao=valor`,
//! para nunca virar outra opção da CLI. O binário vem de `ZYLOS_HERDR_BIN`/`ZYLOS_ORCA_BIN`
//! (padrão `herdr` e `orca`).
//!
//! Conferido em 2026-12-01: herdr.dev/tui/docs/cli-reference e orca.dev/docs/cli/reference.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;
use tokio::process::Command;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// O maior pedaço de saída que volta ao modelo.
const MAX_SAIDA: usize = 60_000;
/// Espera máxima de uma chamada (`segundos`).
const SEGUNDOS_MAX: u64 = 1800;
const SEGUNDOS_PADRAO: u64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Herdr,
    Orca,
}

impl Tipo {
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Herdr => "herdr",
            Tipo::Orca => "orca",
        }
    }
    fn variavel(self) -> &'static str {
        match self {
            Tipo::Herdr => "ZYLOS_HERDR_BIN",
            Tipo::Orca => "ZYLOS_ORCA_BIN",
        }
    }
    fn acoes(self, agir: bool) -> &'static [&'static str] {
        match (self, agir) {
            (Tipo::Herdr, false) => &["status", "agentes", "paineis", "ler", "esperar"],
            (Tipo::Herdr, true) => &["abrir", "pedir", "fechar"],
            (Tipo::Orca, false) => &["status", "worktrees", "terminais", "ler", "esperar"],
            (Tipo::Orca, true) => &["criar", "enviar", "fechar"],
        }
    }
}

/// Nomes, alvos e ids: letras, números e `-_.:/@`, sem começar com `-`.
fn seguro(campo: &str, v: &str) -> Result<String, ErroFerramenta> {
    let ok = !v.is_empty()
        && v.len() <= 200
        && v.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:/@".contains(c));
    if ok {
        Ok(v.to_string())
    } else {
        Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "{campo} inválido (use letras, números e -_.:/@)"
        )))
    }
}

fn texto(a: &Value, campo: &str) -> Option<String> {
    a[campo]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn exigir(a: &Value, campo: &str) -> Result<String, ErroFerramenta> {
    texto(a, campo).ok_or_else(|| ErroFerramenta::ArgumentosInvalidos(format!("falta {campo}")))
}

fn alvo(a: &Value, campo: &str) -> Result<String, ErroFerramenta> {
    seguro(campo, &exigir(a, campo)?)
}

fn segundos(a: &Value) -> u64 {
    a["segundos"]
        .as_u64()
        .unwrap_or(SEGUNDOS_PADRAO)
        .clamp(1, SEGUNDOS_MAX)
}

fn linhas(a: &Value) -> String {
    a["linhas"]
        .as_u64()
        .unwrap_or(200)
        .clamp(1, 2000)
        .to_string()
}

/// Uma pasta absoluta que existe (ou a pasta de trabalho da execução).
fn pasta(a: &Value, ctx: &Contexto) -> Result<PathBuf, ErroFerramenta> {
    let p = match texto(a, "pasta") {
        Some(p) => PathBuf::from(p),
        None => ctx.pasta_trabalho.clone().ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("falta pasta (caminho absoluto)".into())
        })?,
    };
    if !p.is_absolute() || !p.is_dir() {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "pasta {} precisa ser absoluta e existir",
            p.display()
        )));
    }
    Ok(p)
}

/// Um passo: os argumentos de uma chamada da CLI.
#[derive(Debug, Clone, PartialEq)]
pub struct Passo(pub Vec<String>);

fn p(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// Os argumentos do primeiro comando de `acao` (o `abrir` do herdr tem um segundo passo,
/// montado depois com o painel criado).
pub fn montar(
    tipo: Tipo,
    acao: &str,
    a: &Value,
    pasta_ctx: Option<&Path>,
) -> Result<Passo, ErroFerramenta> {
    let ms = |a: &Value| (segundos(a) * 1000).to_string();
    let v = match (tipo, acao) {
        (Tipo::Herdr, "status") => p(&["status"]),
        (Tipo::Herdr, "agentes") => p(&["agent", "list"]),
        (Tipo::Herdr, "paineis") => {
            let mut v = p(&["pane", "list"]);
            if let Some(w) = texto(a, "workspace") {
                v.push(format!("--workspace={}", seguro("workspace", &w)?));
            }
            v
        }
        (Tipo::Herdr, "ler") => {
            let mut v = p(&["agent", "read"]);
            v.push(format!("--lines={}", linhas(a)));
            v.push("--".into());
            v.push(alvo(a, "alvo")?);
            v
        }
        (Tipo::Herdr, "esperar") => {
            let mut v = p(&["agent", "wait"]);
            v.push(format!("--timeout={}", ms(a)));
            v.push("--".into());
            v.push(alvo(a, "alvo")?);
            v
        }
        (Tipo::Herdr, "abrir") => {
            let dir = match pasta_ctx {
                Some(d) => d.to_path_buf(),
                None => {
                    return Err(ErroFerramenta::ArgumentosInvalidos(
                        "falta pasta (caminho absoluto)".into(),
                    ))
                }
            };
            let mut v = p(&["workspace", "create", "--no-focus"]);
            v.push(format!("--cwd={}", dir.display()));
            v.push(format!("--label={}", alvo(a, "nome")?));
            // O tipo é conferido aqui; o `agent start` vem no segundo passo.
            alvo(a, "agente")?;
            v
        }
        (Tipo::Herdr, "pedir") => {
            let mut v = p(&["agent", "prompt"]);
            if a["esperar"].as_bool().unwrap_or(true) {
                v.push("--wait".into());
                v.push(format!("--timeout={}", ms(a)));
            }
            v.push("--".into());
            v.push(alvo(a, "alvo")?);
            v.push(exigir(a, "texto")?);
            v
        }
        (Tipo::Herdr, "fechar") => {
            let mut v = p(&["pane", "close", "--"]);
            v.push(alvo(a, "alvo")?);
            v
        }
        (Tipo::Orca, "status") => p(&["status", "--json"]),
        (Tipo::Orca, "worktrees") => p(&["worktree", "ps", "--json"]),
        (Tipo::Orca, "terminais") => {
            let mut v = p(&["terminal", "list", "--json"]);
            if let Some(w) = texto(a, "worktree") {
                v.push(format!("--worktree={}", seguro("worktree", &w)?));
            }
            v
        }
        (Tipo::Orca, "ler") => {
            let mut v = p(&["terminal", "read", "--json"]);
            v.push(format!("--terminal={}", alvo(a, "terminal")?));
            v
        }
        (Tipo::Orca, "esperar") => {
            let mut v = p(&["terminal", "wait", "--json", "--for=tui-idle"]);
            v.push(format!("--terminal={}", alvo(a, "terminal")?));
            v.push(format!("--timeout-ms={}", ms(a)));
            v
        }
        (Tipo::Orca, "criar") => {
            let mut v = p(&["worktree", "create", "--json", "--setup=run"]);
            v.push(format!("--name={}", alvo(a, "nome")?));
            v.push(format!("--agent={}", alvo(a, "agente")?));
            if let Some(r) = texto(a, "repo") {
                v.push(format!("--repo={}", seguro("repo", &r)?));
            }
            if let Some(t) = texto(a, "texto") {
                v.push(format!("--prompt={t}"));
            }
            v
        }
        (Tipo::Orca, "enviar") => {
            let mut v = p(&["terminal", "send", "--json", "--enter"]);
            v.push(format!("--terminal={}", alvo(a, "terminal")?));
            v.push(format!("--text={}", exigir(a, "texto")?));
            v
        }
        (Tipo::Orca, "fechar") => {
            let mut v = p(&["terminal", "close", "--json"]);
            v.push(format!("--terminal={}", alvo(a, "terminal")?));
            v
        }
        (_, outra) => {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "acao {outra:?} não existe aqui"
            )))
        }
    };
    Ok(Passo(v))
}

struct Rodada {
    codigo: Option<i32>,
    saida: String,
    erro: String,
}

async fn rodar(
    bin: &str,
    args: &[String],
    limite: Duration,
    ctx: &Contexto,
) -> Result<Rodada, ErroFerramenta> {
    let mut c = Command::new(bin);
    c.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut filho = c.spawn().map_err(|e| {
        ErroFerramenta::falhou(format!(
            "não deu para rodar {bin}: {e} (instale ou aponte a variável do binário)"
        ))
    })?;
    let mut out = filho.stdout.take().expect("stdout");
    let mut err = filho.stderr.take().expect("stderr");
    let ler = async {
        // Guarda só o começo e descarta o resto, para o processo nunca travar escrevendo.
        let saida = async {
            let mut o = Vec::new();
            let _ = (&mut out)
                .take(4 * MAX_SAIDA as u64)
                .read_to_end(&mut o)
                .await;
            let _ = tokio::io::copy(&mut out, &mut tokio::io::sink()).await;
            o
        };
        let erro = async {
            let mut e = Vec::new();
            let _ = (&mut err).take(MAX_SAIDA as u64).read_to_end(&mut e).await;
            let _ = tokio::io::copy(&mut err, &mut tokio::io::sink()).await;
            e
        };
        let (o, e) = tokio::join!(saida, erro);
        let st = filho.wait().await;
        (o, e, st)
    };
    tokio::select! {
        r = tokio::time::timeout(limite, ler) => match r {
            Ok((o, e, st)) => Ok(Rodada {
                codigo: st.ok().and_then(|s| s.code()),
                saida: String::from_utf8_lossy(&o).into_owned(),
                erro: String::from_utf8_lossy(&e).into_owned(),
            }),
            Err(_) => Err(ErroFerramenta::falhou(format!(
                "{bin} passou de {} s", limite.as_secs()
            ))),
        },
        _ = ctx.cancelar.cancelled() => Err(ErroFerramenta::falhou("cancelada")),
    }
}

fn cortar(t: &str) -> String {
    if t.chars().count() <= MAX_SAIDA {
        return t.to_string();
    }
    let n = t.chars().count();
    let fim: String = t.chars().skip(n - MAX_SAIDA).collect();
    format!("[início cortado: {n} caracteres]\n{fim}")
}

/// `orquestrador.<herdr|orca>.<ver|agir>`.
pub struct Orquestrador {
    tipo: Tipo,
    agir: bool,
    bin: String,
    perfil: Perfil,
}

fn esquema(tipo: Tipo, agir: bool) -> Value {
    let mut props = json!({
        "acao": {"type": "string", "enum": tipo.acoes(agir)},
        "segundos": {"type": "integer", "minimum": 1, "maximum": SEGUNDOS_MAX,
                     "description": "Espera máxima (padrão 120)"}
    });
    let mut extra = |k: &str, d: &str| {
        props[k] = json!({"type": "string", "maxLength": 200, "description": d});
    };
    match (tipo, agir) {
        (Tipo::Herdr, false) => {
            extra("alvo", "Agente (nome) ou painel (id) para ler/esperar");
            extra("workspace", "Filtra os painéis de um workspace");
            props["linhas"] = json!({"type": "integer", "minimum": 1, "maximum": 2000});
        }
        (Tipo::Herdr, true) => {
            extra("nome", "abrir: nome do agente novo (a-z, 0-9, - e _)");
            extra(
                "agente",
                "abrir: tipo do agente (claude, codex, gemini, opencode...)",
            );
            extra(
                "pasta",
                "abrir: pasta absoluta onde o agente trabalha (padrão: a da execução)",
            );
            extra("alvo", "pedir/fechar: agente (nome) ou painel (id)");
            props["texto"] = json!({"type": "string", "maxLength": 20000,
                "description": "pedir: o pedido para o agente"});
            props["esperar"] = json!({"type": "boolean",
                "description": "pedir: esperar o agente terminar ou travar (padrão true)"});
        }
        (Tipo::Orca, false) => {
            extra(
                "terminal",
                "ler/esperar: o terminal (handle de `terminais`)",
            );
            extra(
                "worktree",
                "terminais: seletor da worktree (id:, path:, branch: ou active)",
            );
        }
        (Tipo::Orca, true) => {
            extra("nome", "criar: nome da worktree nova");
            extra(
                "agente",
                "criar: agente que trabalha nela (claude, codex, ...)",
            );
            extra(
                "repo",
                "criar: repositório (id:<repoId>); padrão: o atual do Orca",
            );
            extra("terminal", "enviar/fechar: o terminal (handle)");
            props["texto"] = json!({"type": "string", "maxLength": 20000,
                "description": "criar: pedido inicial; enviar: texto para o terminal (com Enter)"});
        }
    }
    json!({"type": "object", "properties": props, "required": ["acao"],
           "additionalProperties": false})
}

impl Orquestrador {
    pub fn novo(tipo: Tipo, agir: bool, bin: String) -> Self {
        let nome = format!(
            "orquestrador.{}.{}",
            tipo.nome(),
            if agir { "agir" } else { "ver" }
        );
        let quem = match tipo {
            Tipo::Herdr => {
                "o herdr (multiplexador de terminal que roda agentes de código em painéis)"
            }
            Tipo::Orca => {
                "o Orca (app que roda agentes de código em paralelo, cada um numa worktree)"
            }
        };
        let descricao = if agir {
            format!(
                "Comanda {quem}: {}. Abre e fecha agentes e manda pedidos a eles; pede aprovação. \
                 O texto vai para um agente de código, que pode usar a rede.",
                match tipo {
                    Tipo::Herdr => "`abrir` (novo workspace com um agente numa pasta), `pedir` \
                                    (manda um pedido e espera o agente terminar ou travar), `fechar`",
                    Tipo::Orca => "`criar` (worktree nova com um agente e um pedido inicial), \
                                   `enviar` (texto para um terminal), `fechar` (fecha um terminal)",
                }
            )
        } else {
            format!(
                "Olha {quem} sem mudar nada: {}.",
                match tipo {
                    Tipo::Herdr =>
                        "`status`, `agentes` (estado de cada um: idle, working, \
                                    blocked, done), `paineis`, `ler` (a saída de um agente), \
                                    `esperar` (até o agente ficar idle, done ou blocked)",
                    Tipo::Orca =>
                        "`status`, `worktrees`, `terminais`, `ler` (a saída de um \
                                   terminal), `esperar` (até o terminal ficar parado)",
                }
            )
        };
        let mut perfil = Perfil::novo(
            nome,
            descricao,
            esquema(tipo, agir),
            if agir {
                Efeito::EscritaExterna
            } else {
                Efeito::Leitura
            },
        )
        .com_tempo_limite(Duration::from_secs(SEGUNDOS_MAX + 60));
        if agir {
            perfil = perfil
                .com_aprovacao_por_padrao(true)
                .com_envio_para_fora(true)
                .com_campos_sensiveis(&["texto"])
                .com_equivalencia(&[
                    "acao", "nome", "agente", "pasta", "alvo", "terminal", "repo",
                ]);
        }
        Orquestrador {
            tipo,
            agir,
            bin,
            perfil,
        }
    }

    async fn chamar(
        &self,
        args: &[String],
        limite: Duration,
        ctx: &Contexto,
    ) -> Result<Value, ErroFerramenta> {
        let r = rodar(&self.bin, args, limite, ctx).await?;
        if r.codigo != Some(0) {
            let msg = if r.erro.trim().is_empty() {
                r.saida.trim()
            } else {
                r.erro.trim()
            };
            return Err(ErroFerramenta::falhou(format!(
                "{} {} falhou: {}",
                self.tipo.nome(),
                args.iter().take(2).cloned().collect::<Vec<_>>().join(" "),
                cortar(msg)
            )));
        }
        let t = r.saida.trim();
        Ok(serde_json::from_str(t).unwrap_or_else(|_| Value::String(cortar(t))))
    }
}

#[async_trait]
impl Ferramenta for Orquestrador {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let acao = exigir(&a, "acao")?;
        if !self.tipo.acoes(self.agir).contains(&acao.as_str()) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "acao {acao:?}: use {}",
                self.tipo.acoes(self.agir).join(", ")
            )));
        }
        let dir = if self.tipo == Tipo::Herdr && acao == "abrir" {
            Some(pasta(&a, ctx)?)
        } else {
            None
        };
        let limite = Duration::from_secs(segundos(&a) + 30);
        let passo = montar(self.tipo, &acao, &a, dir.as_deref())?;
        ctx.avisar(format!("{} {}", self.tipo.nome(), acao));
        let mut v = self.chamar(&passo.0, limite, ctx).await?;
        if self.tipo == Tipo::Herdr && acao == "abrir" {
            // Segundo passo: o agente no painel raiz do workspace novo.
            let painel = v["result"]["root_pane"]["pane_id"]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| {
                    ErroFerramenta::falhou("o herdr não devolveu o painel do workspace novo")
                })?;
            let painel = seguro("painel", &painel)?;
            let nome = alvo(&a, "nome")?;
            let inicio = vec![
                "agent".into(),
                "start".into(),
                format!("--kind={}", alvo(&a, "agente")?),
                format!("--pane={painel}"),
                "--".into(),
                nome.clone(),
            ];
            ctx.avisar(format!("herdr: abrindo {nome}"));
            let agente = self.chamar(&inicio, limite, ctx).await?;
            v = json!({"workspace": v["result"]["workspace"], "painel": painel,
                       "agente": nome, "inicio": agente});
        }
        let texto = match &v {
            Value::String(s) => s.clone(),
            outro => serde_json::to_string_pretty(outro).unwrap_or_default(),
        };
        Ok(Saida {
            dados: Some(json!({"orquestrador": self.tipo.nome(), "acao": acao, "resultado": v})),
            ..Saida::texto(cortar(&texto))
        })
    }
}

/// As quatro ferramentas, com os binários de `ambiente`.
pub fn ferramentas(ambiente: &dyn Fn(&str) -> Option<String>) -> Vec<Arc<dyn Ferramenta>> {
    let mut v: Vec<Arc<dyn Ferramenta>> = Vec::new();
    for tipo in [Tipo::Herdr, Tipo::Orca] {
        let bin = ambiente(tipo.variavel())
            .filter(|b| !b.trim().is_empty())
            .unwrap_or_else(|| tipo.nome().to_string());
        v.push(Arc::new(Orquestrador::novo(tipo, false, bin.clone())));
        v.push(Arc::new(Orquestrador::novo(tipo, true, bin)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_livre_nunca_vira_opcao() {
        let a = json!({"acao": "pedir", "alvo": "rev", "texto": "--dangerously-skip-permissions"});
        let Passo(v) = montar(Tipo::Herdr, "pedir", &a, None).unwrap();
        let i = v.iter().position(|x| x == "--").unwrap();
        assert_eq!(&v[i + 1..], ["rev", "--dangerously-skip-permissions"]);
        let a = json!({"terminal": "t1", "texto": "--force"});
        let Passo(v) = montar(Tipo::Orca, "enviar", &a, None).unwrap();
        assert!(v.contains(&"--text=--force".to_string()), "{v:?}");
        // Alvo com cara de opção é recusado.
        let a = json!({"alvo": "--all"});
        assert!(montar(Tipo::Herdr, "fechar", &a, None).is_err());
        let a = json!({"nome": "x", "agente": "claude;rm"});
        assert!(montar(Tipo::Orca, "criar", &a, None).is_err());
    }

    #[test]
    fn acoes_ficam_separadas_entre_ver_e_agir() {
        let ver = Orquestrador::novo(Tipo::Orca, false, "orca".into());
        let agir = Orquestrador::novo(Tipo::Orca, true, "orca".into());
        assert_ne!(ver.perfil().aprovacao_por_padrao, Some(true));
        assert_eq!(agir.perfil().aprovacao_por_padrao, Some(true));
        assert!(agir.perfil().envia_para_fora);
        assert_eq!(agir.perfil().nome, "orquestrador.orca.agir");
    }
}
