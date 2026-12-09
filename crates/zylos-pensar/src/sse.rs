//! Respostas em stream (SSE) do `/chat/completions` compatível com OpenAI.
//!
//! Por que existe: provedores atrás do Cloudflare (a GhostCLI, por exemplo) cortam com 502
//! a ligação que fica ~100 s sem mandar nenhum byte. Sem stream, o primeiro byte só chega
//! quando a resposta inteira está pronta, então toda resposta que passa de ~100 s morre.
//! Com `stream: true` os pedaços chegam desde o começo e a ligação não fica parada.
//!
//! O laço do agente continua lendo a resposta inteira de uma vez: [`juntar_sse_openai`]
//! remonta os pedaços no mesmo JSON que a resposta sem stream teria.

use serde_json::{json, Map, Value};

/// Junta o corpo SSE inteiro no formato da resposta sem stream
/// (`choices[0].message` + `finish_reason` + `usage`).
pub fn juntar_sse_openai(texto: &str) -> Result<Value, String> {
    let mut conteudo = String::new();
    let mut raciocinio = String::new();
    let mut ferramentas: Vec<(u64, Map<String, Value>, String)> = Vec::new();
    let mut fim: Option<Value> = None;
    let mut uso: Option<Value> = None;
    let mut algum = false;

    for linha in texto.lines() {
        let linha = linha.trim_end_matches('\r');
        let Some(dado) = linha.strip_prefix("data:") else {
            continue; // linha vazia, comentário (`:`), `event:`, `id:`
        };
        let dado = dado.trim();
        if dado.is_empty() {
            continue;
        }
        if dado == "[DONE]" {
            break;
        }
        let v: Value =
            serde_json::from_str(dado).map_err(|e| format!("pedaço do stream não é JSON: {e}"))?;
        if let Some(erro) = v.get("error").filter(|e| !e.is_null()) {
            let msg = erro["message"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| erro.to_string());
            return Err(msg);
        }
        algum = true;
        if let Some(u) = v.get("usage").filter(|u| u.is_object()) {
            uso = Some(u.clone());
        }
        let Some(escolhas) = v["choices"].as_array() else {
            continue;
        };
        for c in escolhas {
            if c["index"].as_u64().unwrap_or(0) != 0 {
                continue;
            }
            if let Some(f) = c.get("finish_reason").filter(|f| !f.is_null()) {
                fim = Some(f.clone());
            }
            let d = &c["delta"];
            if let Some(t) = d["content"].as_str() {
                conteudo.push_str(t);
            }
            if let Some(t) = d["reasoning_content"]
                .as_str()
                .or_else(|| d["reasoning"].as_str())
            {
                raciocinio.push_str(t);
            }
            for t in d["tool_calls"].as_array().into_iter().flatten() {
                let i = t["index"].as_u64().unwrap_or(0);
                let pos = match ferramentas.iter().position(|(j, _, _)| *j == i) {
                    Some(p) => p,
                    None => {
                        ferramentas.push((i, Map::new(), String::new()));
                        ferramentas.len() - 1
                    }
                };
                let (_, campos, args) = &mut ferramentas[pos];
                if let Some(id) = t["id"].as_str().filter(|s| !s.is_empty()) {
                    campos.entry("id").or_insert_with(|| json!(id));
                }
                if let Some(n) = t["function"]["name"].as_str().filter(|s| !s.is_empty()) {
                    campos.entry("name").or_insert_with(|| json!(n));
                }
                if let Some(a) = t["function"]["arguments"].as_str() {
                    args.push_str(a);
                }
            }
        }
    }
    if !algum {
        return Err("resposta em stream vazia".into());
    }

    let mut msg = json!({"role": "assistant", "content": conteudo});
    if !raciocinio.is_empty() {
        msg["reasoning_content"] = json!(raciocinio);
    }
    if !ferramentas.is_empty() {
        ferramentas.sort_by_key(|(i, _, _)| *i);
        let lista: Vec<Value> = ferramentas
            .into_iter()
            .map(|(_, campos, args)| {
                json!({
                    "id": campos.get("id").cloned().unwrap_or(Value::Null),
                    "type": "function",
                    "function": {
                        "name": campos.get("name").cloned().unwrap_or(Value::Null),
                        "arguments": args,
                    }
                })
            })
            .collect();
        msg["tool_calls"] = Value::Array(lista);
    }
    let mut v = json!({
        "choices": [{"index": 0, "message": msg, "finish_reason": fim.unwrap_or(Value::Null)}]
    });
    if let Some(u) = uso {
        v["usage"] = u;
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_e_raciocinio() {
        let s = ": ping\r\n\r\ndata: {\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"pen\"}}]}\r\n\r\n\
                 data:{\"choices\":[{\"index\":0,\"delta\":{\"reasoning_content\":\"sei\",\"content\":\"Ol\"}}]}\n\n\
                 data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"á\"},\"finish_reason\":\"stop\"}]}\n\n\
                 data: [DONE]\n\n";
        let v = juntar_sse_openai(s).unwrap();
        assert_eq!(v["choices"][0]["message"]["content"], "Olá");
        assert_eq!(v["choices"][0]["message"]["reasoning_content"], "pensei");
        assert_eq!(v["choices"][0]["finish_reason"], "stop");
        assert!(v.get("usage").is_none());
    }

    #[test]
    fn ferramentas_em_pedacos_e_uso_no_fim() {
        let s = r#"data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":1,"id":"b","function":{"name":"ler","arguments":"{\"c"}}]}}]}

data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"a","function":{"name":"listar","arguments":""}}]}}]}

data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":1,"function":{"arguments":"\":1}"}}]}}]}

data: {"choices":[{"index":0,"delta":{},"finish_reason":"tool_calls"}]}

data: {"choices":[],"usage":{"prompt_tokens":10,"completion_tokens":5}}

data: [DONE]
"#;
        let v = juntar_sse_openai(s).unwrap();
        let tc = &v["choices"][0]["message"]["tool_calls"];
        assert_eq!(tc[0]["id"], "a");
        assert_eq!(tc[0]["function"]["name"], "listar");
        assert_eq!(tc[1]["function"]["arguments"], "{\"c\":1}");
        assert_eq!(v["choices"][0]["finish_reason"], "tool_calls");
        assert_eq!(v["usage"]["completion_tokens"], 5);
        // E o leitor de sempre entende o resultado.
        let r =
            crate::conversa::extrair_conversa(crate::provedores::Lingua::OpenaiChat, &v).unwrap();
        assert_eq!(r.chamadas.len(), 2);
        assert_eq!(r.chamadas[1].argumentos["c"], 1);
    }

    #[test]
    fn erro_no_meio_e_vazio() {
        let s = "data: {\"error\":{\"message\":\"sobrecarga\"}}\n\n";
        assert_eq!(juntar_sse_openai(s).unwrap_err(), "sobrecarga");
        assert!(juntar_sse_openai(": só comentário\n\ndata: [DONE]\n").is_err());
        assert!(juntar_sse_openai("data: {quebrado\n").is_err());
    }
}
