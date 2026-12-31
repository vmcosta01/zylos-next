//! Claude Code (27.9): `claude -p "<tarefa>" --output-format stream-json --verbose`.
//!
//! As permissões viram `--permission-mode dontAsk` (nada fora da lista roda) com
//! `--allowedTools`: só leitura = `Read,Glob,Grep,LS`; edição soma `Edit,MultiEdit,Write,
//! NotebookEdit`; com comandos soma `Bash`. Cada linha do fluxo vira um [`EventoAgente`]:
//! `system/init` (sessão e modelo), `assistant` (texto, raciocínio, `tool_use`), `user`
//! (`tool_result`) e `result` (resposta final, custo, tokens, erro).

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::Value;
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::{
    rodar_jsonl, tarefa_segura, versao, AgenteExterno, Disponibilidade, EventoAgente, PedidoAgente,
    Permissoes, ResultadoAgente,
};

pub struct ClaudeCode {
    programa: String,
    casa: Option<PathBuf>,
}

impl ClaudeCode {
    pub fn novo(programa: &str, casa: Option<PathBuf>) -> Self {
        ClaudeCode {
            programa: programa.to_string(),
            casa,
        }
    }
}

/// Ferramentas do Claude Code liberadas para cada permissão.
pub fn ferramentas_liberadas(p: Permissoes) -> &'static str {
    match p {
        Permissoes::SoLeitura => "Read,Glob,Grep,LS",
        Permissoes::Edicao => "Read,Glob,Grep,LS,Edit,MultiEdit,Write,NotebookEdit",
        Permissoes::EdicaoComComandos => "Read,Glob,Grep,LS,Edit,MultiEdit,Write,NotebookEdit,Bash",
    }
}

/// Os argumentos da linha de comando (separado para os testes).
pub fn argumentos(p: &PedidoAgente) -> Vec<String> {
    let mut a = vec![
        "-p".to_string(),
        tarefa_segura(&p.tarefa),
        "--output-format".into(),
        "stream-json".into(),
        "--verbose".into(),
        "--permission-mode".into(),
        "dontAsk".into(),
        "--allowedTools".into(),
        ferramentas_liberadas(p.permissoes).into(),
    ];
    if let Some(m) = &p.modelo {
        a.push(format!("--model={m}"));
    }
    if let Some(s) = &p.retomar {
        a.push(format!("--resume={s}"));
    }
    a
}

fn texto_do_resultado(c: &Value) -> String {
    match c {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes
            .iter()
            .filter_map(|p| p["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Uma linha do `stream-json` → eventos.
pub fn ler_linha(v: &Value) -> Vec<EventoAgente> {
    let s = |c: &Value| c.as_str().map(str::to_string);
    match v["type"].as_str() {
        Some("system") if v["subtype"] == "init" => vec![EventoAgente::Inicio {
            sessao: s(&v["session_id"]),
            modelo: s(&v["model"]),
        }],
        Some("assistant") => v["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| match c["type"].as_str() {
                Some("text") => Some(EventoAgente::Texto {
                    texto: c["text"].as_str().unwrap_or("").to_string(),
                }),
                Some("thinking") => Some(EventoAgente::Pensamento {
                    texto: c["thinking"].as_str().unwrap_or("").to_string(),
                }),
                Some("tool_use") => Some(EventoAgente::Ferramenta {
                    id: c["id"].as_str().unwrap_or("").to_string(),
                    nome: c["name"].as_str().unwrap_or("?").to_string(),
                    entrada: c["input"].clone(),
                }),
                _ => None,
            })
            .collect(),
        Some("user") => v["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["type"] == "tool_result")
            .map(|c| EventoAgente::ResultadoFerramenta {
                id: c["tool_use_id"].as_str().unwrap_or("").to_string(),
                saida: texto_do_resultado(&c["content"]),
                erro: c["is_error"].as_bool().unwrap_or(false),
            })
            .collect(),
        Some("result") => {
            let erro = v["is_error"].as_bool().unwrap_or(false);
            let resposta = s(&v["result"]);
            vec![EventoAgente::Fim {
                resposta: if erro { None } else { resposta.clone() },
                sessao: s(&v["session_id"]),
                custo_usd: v["total_cost_usd"].as_f64(),
                tokens_entrada: v["usage"]["input_tokens"].as_u64(),
                tokens_saida: v["usage"]["output_tokens"].as_u64(),
                erro: erro.then(|| {
                    resposta
                        .filter(|r| !r.trim().is_empty())
                        .or_else(|| s(&v["subtype"]))
                        .unwrap_or_else(|| "erro sem detalhe".into())
                }),
            }]
        }
        _ => Vec::new(),
    }
}

#[async_trait]
impl AgenteExterno for ClaudeCode {
    fn nome(&self) -> &str {
        "claude"
    }

    fn titulo(&self) -> &str {
        "Claude Code"
    }

    async fn disponivel(&self) -> Disponibilidade {
        match versao(&self.programa, &["--version"]).await {
            Ok(v) => {
                // Sinal de login sem ler o conteúdo: o arquivo de credenciais existe (Linux e
                // Windows) ou há chave de API no ambiente. No macOS fica no Keychain: não dá
                // para saber.
                let arquivo = self
                    .casa
                    .as_ref()
                    .map(|c| c.join(".claude").join(".credentials.json").is_file())
                    .unwrap_or(false);
                let chave = std::env::var_os("ANTHROPIC_API_KEY").is_some();
                let logado = if arquivo || chave {
                    Some(true)
                } else if cfg!(target_os = "macos") {
                    None
                } else {
                    Some(false)
                };
                Disponibilidade {
                    nome: "claude".into(),
                    programa: self.programa.clone(),
                    instalado: true,
                    versao: Some(v),
                    logado,
                    detalhe: match logado {
                        Some(true) => "pronto".into(),
                        Some(false) => "instalado, mas sem sinal de login".into(),
                        None => "instalado (login não verificável aqui)".into(),
                    },
                    como_resolver: (logado == Some(false))
                        .then(|| "rode `claude` uma vez e faça login".into()),
                }
            }
            Err(e) => Disponibilidade {
                nome: "claude".into(),
                programa: self.programa.clone(),
                instalado: false,
                versao: None,
                logado: None,
                detalhe: format!("não encontrado ({e})"),
                como_resolver: Some(
                    "instale o Claude Code (https://docs.claude.com/claude-code) ou aponte \
                     ZYLOS_CLAUDE_BIN para o executável"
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
        zylos_acp::limpar_ambiente(&mut c, &["ANTHROPIC_".into(), "CLAUDE_".into()]);
        c.args(argumentos(pedido)).current_dir(&pedido.pasta);
        rodar_jsonl(c, pedido.orcamento_tempo, cancelar, eventos, ler_linha).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Duration;

    fn pedido(p: Permissoes) -> PedidoAgente {
        PedidoAgente {
            tarefa: "corrija".into(),
            pasta: ".".into(),
            permissoes: p,
            orcamento_tempo: Duration::from_secs(60),
            modelo: Some("sonnet".into()),
            retomar: Some("abc".into()),
        }
    }

    #[test]
    fn permissoes_viram_ferramentas() {
        let a = argumentos(&pedido(Permissoes::SoLeitura));
        let i = a.iter().position(|x| x == "--allowedTools").unwrap();
        assert_eq!(a[i + 1], "Read,Glob,Grep,LS");
        assert!(a.windows(2).any(|w| w == ["--permission-mode", "dontAsk"]));
        assert!(a.iter().any(|x| x == "--model=sonnet"));
        assert!(a.iter().any(|x| x == "--resume=abc"));
        let b = argumentos(&pedido(Permissoes::Edicao));
        assert!(!b.iter().any(|x| x.contains("Bash")));
        let c = argumentos(&pedido(Permissoes::EdicaoComComandos));
        assert!(c.iter().any(|x| x.ends_with(",Bash")));
    }

    #[test]
    fn le_o_fluxo() {
        let linhas = [
            json!({"type":"system","subtype":"init","session_id":"s-1","model":"claude-x","tools":["Read"]}),
            json!({"type":"assistant","message":{"content":[
                {"type":"thinking","thinking":"pensando"},
                {"type":"text","text":"Vou ler."},
                {"type":"tool_use","id":"t1","name":"Read","input":{"file_path":"a.rs"}}]}}),
            json!({"type":"user","message":{"content":[
                {"type":"tool_result","tool_use_id":"t1","content":[{"type":"text","text":"fn a(){}"}]}]}}),
            json!({"type":"result","subtype":"success","is_error":false,"result":"Pronto.",
                   "session_id":"s-1","total_cost_usd":0.0123,"usage":{"input_tokens":100,"output_tokens":20}}),
        ];
        let mut r = ResultadoAgente::default();
        let evs: Vec<_> = linhas.iter().flat_map(ler_linha).collect();
        for e in &evs {
            r.juntar(e);
        }
        assert_eq!(evs.len(), 6);
        assert_eq!(r.resposta, "Pronto.");
        assert_eq!(r.sessao.as_deref(), Some("s-1"));
        assert_eq!(r.modelo.as_deref(), Some("claude-x"));
        assert_eq!(r.custo_usd, Some(0.0123));
        assert_eq!(r.tokens_entrada, Some(100));
        assert!(
            matches!(&evs[4], EventoAgente::ResultadoFerramenta { saida, .. } if saida == "fn a(){}")
        );
    }

    #[test]
    fn resultado_com_erro() {
        let e = ler_linha(&json!({"type":"result","subtype":"error_max_turns","is_error":true}));
        let mut r = ResultadoAgente::default();
        r.juntar(&e[0]);
        assert_eq!(r.erro.as_deref(), Some("error_max_turns"));
    }
}
