//! Codex CLI (27.10): `codex exec --json --sandbox <modo> --skip-git-repo-check "<tarefa>"`.
//!
//! Só leitura = `--sandbox read-only`; edição (com ou sem comandos) = `--sandbox
//! workspace-write`: o Codex lê pelo shell, então os comandos dele ficam presos no sandbox
//! do próprio Codex (sem rede, escrita só na pasta). Eventos lidos: `thread.started`
//! (sessão), `item.started`/`item.completed` (`agent_message`, `reasoning`,
//! `command_execution`, `file_change`, `mcp_tool_call`, `web_search`), `turn.completed`
//! (tokens), `turn.failed` e `error`.

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{
    rodar_jsonl, tarefa_segura, versao, AgenteExterno, Disponibilidade, EventoAgente, PedidoAgente,
    Permissoes, ResultadoAgente,
};

pub struct Codex {
    programa: String,
    casa: Option<PathBuf>,
}

impl Codex {
    pub fn novo(programa: &str, casa: Option<PathBuf>) -> Self {
        Codex {
            programa: programa.to_string(),
            casa,
        }
    }
}

pub fn sandbox(p: Permissoes) -> &'static str {
    match p {
        Permissoes::SoLeitura => "read-only",
        Permissoes::Edicao | Permissoes::EdicaoComComandos => "workspace-write",
    }
}

/// Os argumentos da linha de comando (separado para os testes).
pub fn argumentos(p: &PedidoAgente) -> Vec<String> {
    let mut a = vec![
        "exec".to_string(),
        "--json".into(),
        "--skip-git-repo-check".into(),
        "--sandbox".into(),
        sandbox(p.permissoes).into(),
    ];
    if let Some(m) = &p.modelo {
        a.push(format!("--model={m}"));
    }
    if let Some(s) = &p.retomar {
        a.push("resume".into());
        a.push(s.clone());
    }
    a.push(tarefa_segura(&p.tarefa));
    a
}

/// Uma linha do `--json` → eventos.
pub fn ler_linha(v: &Value) -> Vec<EventoAgente> {
    let s = |c: &Value| c.as_str().map(str::to_string);
    let item = &v["item"];
    let id = item["id"].as_str().unwrap_or("").to_string();
    match (v["type"].as_str(), item["type"].as_str()) {
        (Some("thread.started"), _) => vec![EventoAgente::Inicio {
            sessao: s(&v["thread_id"]),
            modelo: None,
        }],
        (Some("item.started"), Some("command_execution")) => vec![EventoAgente::Ferramenta {
            id,
            nome: "comando".into(),
            entrada: json!({"comando": item["command"]}),
        }],
        (Some("item.started"), Some("mcp_tool_call")) => vec![EventoAgente::Ferramenta {
            id,
            nome: format!(
                "mcp.{}.{}",
                item["server"].as_str().unwrap_or("?"),
                item["tool"].as_str().unwrap_or("?")
            ),
            entrada: item["arguments"].clone(),
        }],
        (Some("item.completed"), Some("agent_message")) => vec![EventoAgente::Texto {
            texto: item["text"].as_str().unwrap_or("").to_string(),
        }],
        (Some("item.completed"), Some("reasoning")) => vec![EventoAgente::Pensamento {
            texto: item["text"].as_str().unwrap_or("").to_string(),
        }],
        (Some("item.completed"), Some("command_execution")) => {
            vec![EventoAgente::ResultadoFerramenta {
                id,
                saida: item["aggregated_output"].as_str().unwrap_or("").to_string(),
                erro: item["exit_code"].as_i64().is_some_and(|c| c != 0)
                    || item["status"] == "failed",
            }]
        }
        (Some("item.completed"), Some("mcp_tool_call")) => {
            vec![EventoAgente::ResultadoFerramenta {
                id,
                saida: item["result"].to_string(),
                erro: item["status"] == "failed",
            }]
        }
        (Some("item.completed"), Some("file_change")) => vec![
            EventoAgente::Ferramenta {
                id: id.clone(),
                nome: "arquivos".into(),
                entrada: item["changes"].clone(),
            },
            EventoAgente::ResultadoFerramenta {
                id,
                saida: item["status"].as_str().unwrap_or("").to_string(),
                erro: item["status"] == "failed",
            },
        ],
        (Some("item.completed"), Some("web_search")) => vec![EventoAgente::Ferramenta {
            id,
            nome: "busca".into(),
            entrada: json!({"consulta": item["query"]}),
        }],
        (Some("turn.completed"), _) => vec![EventoAgente::Fim {
            resposta: None,
            sessao: None,
            custo_usd: None,
            tokens_entrada: v["usage"]["input_tokens"].as_u64(),
            tokens_saida: v["usage"]["output_tokens"].as_u64(),
            erro: None,
        }],
        (Some("turn.failed"), _) | (Some("error"), _) => vec![EventoAgente::Fim {
            resposta: None,
            sessao: None,
            custo_usd: None,
            tokens_entrada: None,
            tokens_saida: None,
            erro: Some(
                s(&v["error"]["message"])
                    .or_else(|| s(&v["message"]))
                    .unwrap_or_else(|| "erro sem detalhe".into()),
            ),
        }],
        _ => Vec::new(),
    }
}

#[async_trait]
impl AgenteExterno for Codex {
    fn nome(&self) -> &str {
        "codex"
    }

    fn titulo(&self) -> &str {
        "Codex CLI"
    }

    async fn disponivel(&self) -> Disponibilidade {
        match versao(&self.programa, &["--version"]).await {
            Ok(v) => {
                // `~/.codex/auth.json` existe depois do `codex login` (não é lido).
                let arquivo = self
                    .casa
                    .as_ref()
                    .map(|c| c.join(".codex").join("auth.json").is_file())
                    .unwrap_or(false);
                let chave = std::env::var_os("OPENAI_API_KEY").is_some();
                let logado = arquivo || chave;
                Disponibilidade {
                    nome: "codex".into(),
                    programa: self.programa.clone(),
                    instalado: true,
                    versao: Some(v),
                    logado: Some(logado),
                    detalhe: if logado {
                        "pronto".into()
                    } else {
                        "instalado, mas sem sinal de login".into()
                    },
                    como_resolver: (!logado).then(|| "rode `codex login`".into()),
                }
            }
            Err(e) => Disponibilidade {
                nome: "codex".into(),
                programa: self.programa.clone(),
                instalado: false,
                versao: None,
                logado: None,
                detalhe: format!("não encontrado ({e})"),
                como_resolver: Some(
                    "instale o Codex CLI (https://github.com/openai/codex) ou aponte \
                     ZYLOS_CODEX_BIN para o executável"
                        .into(),
                ),
            },
        }
    }

    async fn executar(
        &self,
        pedido: &PedidoAgente,
        eventos: mpsc::UnboundedSender<EventoAgente>,
        cancelar: CancellationToken,
    ) -> Result<ResultadoAgente, String> {
        let mut c = Command::new(&self.programa);
        zylos_acp::limpar_ambiente(&mut c, &["OPENAI_".into(), "CODEX_".into()]);
        c.args(argumentos(pedido)).current_dir(&pedido.pasta);
        rodar_jsonl(c, pedido.orcamento_tempo, cancelar, eventos, ler_linha).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn argumentos_por_permissao() {
        let mut p = PedidoAgente {
            tarefa: "-x".into(),
            pasta: ".".into(),
            permissoes: Permissoes::SoLeitura,
            orcamento_tempo: Duration::from_secs(1),
            modelo: None,
            retomar: None,
        };
        let a = argumentos(&p);
        assert!(a.windows(2).any(|w| w == ["--sandbox", "read-only"]));
        assert_eq!(a.last().unwrap(), " -x");
        p.permissoes = Permissoes::EdicaoComComandos;
        p.retomar = Some("t-1".into());
        let a = argumentos(&p);
        assert!(a.windows(2).any(|w| w == ["--sandbox", "workspace-write"]));
        assert!(a.windows(2).any(|w| w == ["resume", "t-1"]));
    }

    #[test]
    fn le_o_fluxo() {
        let linhas = [
            json!({"type":"thread.started","thread_id":"th-9"}),
            json!({"type":"turn.started"}),
            json!({"type":"item.started","item":{"id":"i1","type":"command_execution","command":"cargo test","status":"in_progress"}}),
            json!({"type":"item.completed","item":{"id":"i1","type":"command_execution","command":"cargo test","aggregated_output":"1 failed","exit_code":101,"status":"completed"}}),
            json!({"type":"item.completed","item":{"id":"i2","type":"file_change","changes":[{"path":"a.rs","kind":"update"}],"status":"completed"}}),
            json!({"type":"item.completed","item":{"id":"i3","type":"agent_message","text":"Corrigi o teste."}}),
            json!({"type":"turn.completed","usage":{"input_tokens":500,"cached_input_tokens":0,"output_tokens":40}}),
        ];
        let mut r = ResultadoAgente::default();
        let evs: Vec<_> = linhas.iter().flat_map(ler_linha).collect();
        for e in &evs {
            r.juntar(e);
        }
        assert_eq!(r.resposta, "Corrigi o teste.");
        assert_eq!(r.sessao.as_deref(), Some("th-9"));
        assert_eq!(r.tokens_saida, Some(40));
        assert!(evs.iter().any(
            |e| matches!(e, EventoAgente::ResultadoFerramenta { erro: true, saida, .. } if saida == "1 failed")
        ));
    }

    #[test]
    fn falha_do_turno() {
        let e = ler_linha(&json!({"type":"turn.failed","error":{"message":"sem créditos"}}));
        let mut r = ResultadoAgente::default();
        r.juntar(&e[0]);
        assert_eq!(r.erro.as_deref(), Some("sem créditos"));
    }
}
