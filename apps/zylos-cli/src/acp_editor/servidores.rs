//! Os servidores MCP que o editor passa em `session/new` (27.24), conectados aqui, na máquina
//! do editor, com o cliente MCP do zylos.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::time::{timeout, Duration};
use tracing::warn;

use zylos_ferramentas::editor::PREFIXO_MCP;
use zylos_ferramentas::mcp::{ferramentas_do_servidor, nome_interno, ConfigServidor};
use zylos_ferramentas::{ErroFerramenta, Ferramenta};

/// Quanto cada servidor tem para abrir e listar as ferramentas.
const PRAZO: Duration = Duration::from_secs(20);

/// Converte um `mcpServers` do ACP v1 em `ConfigServidor`.
pub(super) fn config(v: &Value) -> Result<ConfigServidor, String> {
    let tipo = v.get("type").and_then(Value::as_str).unwrap_or("stdio");
    match tipo {
        "stdio" => config_stdio(v),
        "http" => config_http(v),
        "sse" => Err("servidor SSE não atendido".to_string()),
        outro => Err(format!("tipo de servidor desconhecido: {outro}")),
    }
}

fn config_stdio(v: &Value) -> Result<ConfigServidor, String> {
    let nome = nome_obrigatorio(v)?;
    let comando = v
        .get("command")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("servidor {nome} sem comando"))?;
    let args = lista_de_strings(v.get("args"))?;
    let env = mapa_de_pares(v.get("env"))?;
    let mapa = json!({
        "nome": format!("{PREFIXO_MCP}{}", nome_interno(&nome)),
        "comando": comando,
        "args": args,
        "env": env,
    });
    serde_json::from_value(mapa).map_err(|e| format!("servidor {nome}: {e}"))
}

fn config_http(v: &Value) -> Result<ConfigServidor, String> {
    let nome = nome_obrigatorio(v)?;
    let url = v
        .get("url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("servidor {nome} sem url"))?;
    let cabecalhos = mapa_de_pares(v.get("headers"))?;
    let mapa = json!({
        "nome": format!("{PREFIXO_MCP}{}", nome_interno(&nome)),
        "url": url,
        "cabecalhos": cabecalhos,
    });
    serde_json::from_value(mapa).map_err(|e| format!("servidor {nome}: {e}"))
}

fn nome_obrigatorio(v: &Value) -> Result<String, String> {
    v.get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "servidor sem nome".to_string())
}

fn lista_de_strings(v: Option<&Value>) -> Result<Vec<String>, String> {
    match v {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(itens)) => itens
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| "argumento não é texto".to_string())
            })
            .collect(),
        Some(_) => Err("args não é uma lista".to_string()),
    }
}

fn mapa_de_pares(v: Option<&Value>) -> Result<BTreeMap<String, String>, String> {
    match v {
        None | Some(Value::Null) => Ok(BTreeMap::new()),
        Some(Value::Array(itens)) => itens
            .iter()
            .map(|item| {
                let nome = item
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "par sem nome".to_string())?;
                let valor = item
                    .get("value")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "par sem valor".to_string())?;
                Ok((nome.to_string(), valor.to_string()))
            })
            .collect::<Result<_, String>>(),
        Some(_) => Err("esperava uma lista de pares".to_string()),
    }
}

/// Conecta todos os servidores ao mesmo tempo, com prazo de 20 s cada. O que falha só gera um
/// aviso, sem os valores de ambiente e cabeçalhos, que podem ser senhas; a sessão segue.
pub(super) async fn conectar(lista: &[Value]) -> Vec<Arc<dyn Ferramenta>> {
    let mut nomes = HashSet::new();
    let mut tarefas = vec![];
    for v in lista {
        let mut cfg = match config(v) {
            Ok(cfg) => cfg,
            Err(erro) => {
                warn!(%erro, "servidor MCP do editor recusado");
                continue;
            }
        };
        let base = cfg.nome.clone();
        let mut n = 1;
        while !nomes.insert(cfg.nome.clone()) {
            n += 1;
            cfg.nome = format!("{base}_{n}");
        }
        tarefas.push(tokio::spawn(async move {
            let feito = match timeout(PRAZO, ferramentas_do_servidor(&cfg)).await {
                Ok(r) => r,
                Err(_) => Err(ErroFerramenta::TempoEsgotado(PRAZO.as_secs_f64())),
            };
            match feito {
                Ok((_, ferramentas)) => ferramentas,
                Err(erro) => {
                    warn!(servidor = %cfg.nome, %erro, "servidor MCP do editor não conectou");
                    vec![]
                }
            }
        }));
    }
    let mut todas = vec![];
    for tarefa in tarefas {
        todas.extend(tarefa.await.unwrap_or_default());
    }
    todas
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn stdio_completo() {
        let v = json!({
            "name": "Meu Servidor",
            "command": "node",
            "args": ["server.js"],
            "env": [{"name": "TOKEN", "value": "segredo"}]
        });
        let cfg = config(&v).unwrap();
        assert_eq!(cfg.nome, "editor_meu_servidor");
        assert_eq!(cfg.comando.as_deref(), Some("node"));
        assert_eq!(cfg.args, vec!["server.js".to_string()]);
        assert_eq!(cfg.env.get("TOKEN").map(String::as_str), Some("segredo"));
    }

    #[test]
    fn http_com_cabecalhos() {
        let v = json!({
            "type": "http",
            "name": "api",
            "url": "https://exemplo.test/mcp",
            "headers": [{"name": "Authorization", "value": "Bearer x"}]
        });
        let cfg = config(&v).unwrap();
        assert_eq!(cfg.nome, "editor_api");
        assert_eq!(cfg.url.as_deref(), Some("https://exemplo.test/mcp"));
        assert_eq!(
            cfg.cabecalhos.get("Authorization").map(String::as_str),
            Some("Bearer x")
        );
    }

    #[test]
    fn sse_recusado() {
        let v = json!({"type": "sse", "name": "x", "url": "https://exemplo.test"});
        assert!(config(&v).is_err());
    }

    #[test]
    fn args_null_vale_vazio() {
        let v = json!({"name": "x", "command": "run", "args": null, "env": null});
        let cfg = config(&v).unwrap();
        assert!(cfg.args.is_empty());
        assert!(cfg.env.is_empty());
    }
}
