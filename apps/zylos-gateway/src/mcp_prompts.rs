//! Prompts dos servidores MCP como comandos com barra (F37.16, parte 2).
//!
//! `/mcp__<servidor>__<prompt> argumentos` no chat vira a tarefa com o texto que o servidor
//! devolve em `prompts/get`. `GET /api/v1/mcp/prompts` lista os comandos para o cockpit.
//! Os servidores do `mcp.toml` são desta máquina: só o tenant da instalação os usa.
//!
//! Argumentos: `nome=valor` (valor com espaço entre aspas) vão para o argumento com esse
//! nome; o que não tiver `=` vai inteiro para o primeiro argumento do prompt.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Map, Value};
use zylos_ferramentas::mcp::ClienteMcp;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Prefixo dos comandos de prompt MCP.
pub const PREFIXO: &str = "/mcp__";
const TEMPO: Duration = Duration::from_secs(20);

/// `/mcp__srv__prompt resto` → (srv, prompt, resto).
pub fn separar(tarefa: &str) -> Option<(String, String, String)> {
    let t = tarefa.trim_start();
    let resto = t.strip_prefix(PREFIXO)?;
    let (cmd, args) = match resto.find(char::is_whitespace) {
        Some(i) => (&resto[..i], resto[i..].trim()),
        None => (resto, ""),
    };
    let (srv, prompt) = cmd.split_once("__")?;
    if srv.is_empty() || prompt.is_empty() {
        return None;
    }
    Some((srv.to_string(), prompt.to_string(), args.to_string()))
}

/// Argumentos do texto para os nomes que o prompt declara (`nomes` na ordem do servidor).
pub fn argumentos(texto: &str, nomes: &[String]) -> Map<String, Value> {
    let mut m = Map::new();
    let mut solto = Vec::new();
    let mut resto = texto.trim();
    while !resto.is_empty() {
        let (palavra, depois) = proxima(resto);
        match palavra.split_once('=') {
            Some((k, v)) if nomes.iter().any(|n| n == k) => {
                m.insert(k.to_string(), json!(v.trim_matches('"')));
            }
            _ => solto.push(palavra),
        }
        resto = depois.trim_start();
    }
    if !solto.is_empty() {
        if let Some(primeiro) = nomes.iter().find(|n| !m.contains_key(*n)) {
            m.insert(primeiro.clone(), json!(solto.join(" ")));
        }
    }
    m
}

/// Próxima palavra. Aspas só contam logo depois de `nome=` (`tom="bem curto"`): aspas soltas
/// ou sem fechar não engolem o resto do texto.
fn proxima(s: &str) -> (String, &str) {
    let fim_simples = s.find(char::is_whitespace).unwrap_or(s.len());
    if let Some(eq) = s[..fim_simples].find('=') {
        if s[eq + 1..].starts_with('"') {
            if let Some(f) = s[eq + 2..].find('"') {
                let fim = eq + 2 + f + 1;
                return (s[..fim].to_string(), &s[fim..]);
            }
        }
    }
    (s[..fim_simples].to_string(), &s[fim_simples..])
}

fn clientes(st: &ExecucoesState) -> Vec<Arc<ClienteMcp>> {
    st.mcp
        .read()
        .map(|m| m.clientes.clone())
        .unwrap_or_default()
}

async fn prompts_de(c: &ClienteMcp) -> Vec<Value> {
    match tokio::time::timeout(TEMPO, c.pedir("prompts/list", json!({}))).await {
        Ok(Ok(r)) => r["prompts"].as_array().cloned().unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Se a tarefa é um prompt MCP, troca pelo texto do prompt; senão devolve como veio.
pub async fn expandir(
    st: &ExecucoesState,
    quem: &Identidade,
    tarefa: String,
) -> Result<String, String> {
    let Some((srv, prompt, args)) = separar(&tarefa) else {
        return Ok(tarefa);
    };
    if !crate::identidade::eh_tenant_da_instalacao(&quem.tenant) {
        return Err(
            "os prompts MCP são dos servidores desta máquina; só o tenant da instalação os usa"
                .into(),
        );
    }
    let Some(c) = clientes(st).into_iter().find(|c| c.nome == srv) else {
        return Err(format!("não há servidor MCP conectado chamado {srv:?}"));
    };
    let declarado = prompts_de(&c)
        .await
        .into_iter()
        .find(|p| p["name"].as_str() == Some(prompt.as_str()))
        .ok_or_else(|| format!("o servidor {srv} não tem o prompt {prompt:?}"))?;
    let nomes: Vec<String> = declarado["arguments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["name"].as_str().map(str::to_string))
        .collect();
    let a = argumentos(&args, &nomes);
    let faltam: Vec<&str> = declarado["arguments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| x["required"].as_bool() == Some(true))
        .filter_map(|x| x["name"].as_str())
        .filter(|n| !a.contains_key(*n))
        .collect();
    if !faltam.is_empty() {
        return Err(format!(
            "o prompt {prompt} pede: {} (use nome=valor)",
            faltam.join(", ")
        ));
    }
    let r = tokio::time::timeout(
        TEMPO,
        c.pedir("prompts/get", json!({"name": prompt, "arguments": a})),
    )
    .await
    .map_err(|_| format!("o servidor {srv} não respondeu o prompt"))?
    .map_err(|e| e.to_string())?;
    let texto = zylos_ferramentas::mcp::texto_do_prompt(&r);
    if texto.trim().is_empty() {
        return Err(format!("o prompt {prompt} veio vazio"));
    }
    Ok(texto)
}

/// `GET /api/v1/mcp/prompts`: os prompts dos servidores conectados, como comandos.
pub async fn get_prompts(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    if !crate::identidade::eh_tenant_da_instalacao(&quem.tenant) {
        return Json(json!({ "comandos": [] })).into_response();
    }
    let cs = clientes(&st);
    // Os servidores são consultados juntos: um lento não soma o tempo dos outros.
    let listas = futures_util::future::join_all(cs.iter().map(|c| prompts_de(c))).await;
    let mut v = Vec::new();
    for (c, lista) in cs.iter().zip(listas) {
        for p in lista {
            let Some(nome) = p["name"].as_str() else {
                continue;
            };
            let args: Vec<String> = p["arguments"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a["name"].as_str().map(|n| format!("[{n}]")))
                .collect();
            v.push(json!({
                "nome": format!("mcp__{}__{nome}", c.nome),
                "descricao": p["description"].as_str().unwrap_or(""),
                "argumentos": (!args.is_empty()).then(|| args.join(" ")),
                "origem": "mcp",
            }));
        }
    }
    Json(json!({ "comandos": v })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_o_comando() {
        assert_eq!(
            separar("/mcp__git__resumo  ramo=main extra"),
            Some(("git".into(), "resumo".into(), "ramo=main extra".into()))
        );
        assert_eq!(
            separar("/mcp__git__x"),
            Some(("git".into(), "x".into(), "".into()))
        );
        assert_eq!(separar("/mcp__git"), None);
        assert_eq!(separar("/revisao"), None);
        assert_eq!(separar("texto /mcp__a__b"), None);
    }

    #[test]
    fn argumentos_por_nome_e_o_resto_no_primeiro() {
        let nomes = vec!["tema".to_string(), "tom".to_string()];
        let a = argumentos(r#"tom="bem curto" fila de merge"#, &nomes);
        assert_eq!(a["tom"], "bem curto");
        assert_eq!(a["tema"], "fila de merge");
        let a = argumentos("outro=1", &nomes);
        assert_eq!(a["tema"], "outro=1");
        assert!(argumentos("", &nomes).is_empty());
        // Aspas soltas ou sem fechar não engolem o resto.
        let a = argumentos(r#"tom="sem fim tema"#, &nomes);
        assert_eq!(a["tom"], "sem");
        assert_eq!(a["tema"], "fim tema");
        let a = argumentos(r#"diga "oi" tom=seco"#, &nomes);
        assert_eq!(a["tom"], "seco");
        assert_eq!(a["tema"], "diga \"oi\"");
    }
}
