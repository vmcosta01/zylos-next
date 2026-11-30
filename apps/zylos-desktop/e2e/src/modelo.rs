//! Provedor falso no formato OpenAI, com um roteiro por palavra da pergunta.
//!
//! Ouve na porta do LM Studio (1234), que o Zylos já conhece como `lmstudio`; assim o
//! assistente inicial acha o provedor com o "Testar" de sempre, sem chave.
//!
//! Roteiro, pela última mensagem da pessoa:
//! - `falhe`: responde 500 em toda volta (a execução falha);
//! - `demore N`: espera N segundos e responde "Esperei N s." sem ferramenta;
//! - o resto: pede `matematica.calcular` com a conta da pergunta e, na volta seguinte,
//!   responde "Dá <resultado>.".

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde_json::{json, Value};

pub const PORTA: u16 = 1234;

/// Quantos pedidos de conversa chegaram (os testes conferem que o gateway falou com ele).
#[derive(Clone, Default)]
pub struct Contagem(pub Arc<AtomicU64>);

fn texto(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes
            .iter()
            .filter_map(|p| p["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

/// A conta que está na pergunta ("Quanto é 6 * 7?" → "6 * 7").
pub fn expressao(pergunta: &str) -> String {
    let e: String = pergunta
        .chars()
        .filter(|c| c.is_ascii_digit() || "+*/(). -".contains(*c))
        .collect();
    let e = e.trim().trim_end_matches('.').trim().to_string();
    if e.is_empty() {
        "1+1".into()
    } else {
        e
    }
}

/// Segundos de `demore N`.
pub fn demora(pergunta: &str) -> Option<u64> {
    let p = pergunta.to_lowercase();
    let resto = &p[p.find("demore")? + "demore".len()..];
    resto.split_whitespace().next()?.parse().ok()
}

/// O resultado que a ferramenta devolveu, sem o JSON em volta quando dá.
pub fn resultado(saida: &str) -> String {
    match serde_json::from_str::<Value>(saida) {
        Ok(v) => match v.get("resultado") {
            Some(Value::String(s)) => s.clone(),
            Some(r) => r.to_string(),
            None => saida.trim().to_string(),
        },
        Err(_) => saida.trim().to_string(),
    }
}

pub enum Resposta {
    Json(Value),
    Erro,
    Depois(Duration, Value),
}

fn conversa(conteudo: Value, ferramentas: Option<Value>, modelo: &Value) -> Value {
    let (msg, fim) = match ferramentas {
        Some(chamadas) => (
            json!({"role": "assistant", "content": null, "tool_calls": chamadas}),
            "tool_calls",
        ),
        None => (json!({"role": "assistant", "content": conteudo}), "stop"),
    };
    json!({
        "id": "falso", "object": "chat.completion", "created": 0,
        "model": modelo,
        "choices": [{"index": 0, "message": msg, "finish_reason": fim}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15},
    })
}

/// O que responder a um pedido de `/chat/completions`.
pub fn responder(pedido: &Value) -> Resposta {
    let vazio = Vec::new();
    let msgs = pedido["messages"].as_array().unwrap_or(&vazio);
    let modelo = pedido.get("model").cloned().unwrap_or_else(|| json!("m"));
    let pergunta = msgs
        .iter()
        .rev()
        .find(|m| m["role"] == "user")
        .map(texto)
        .unwrap_or_default();
    if pergunta.to_lowercase().contains("falhe") {
        return Resposta::Erro;
    }
    if let Some(s) = demora(&pergunta) {
        return Resposta::Depois(
            Duration::from_secs(s),
            conversa(json!(format!("Esperei {s} s.")), None, &modelo),
        );
    }
    let ultima = msgs.last().cloned().unwrap_or(Value::Null);
    if ultima["role"] == "tool" {
        let r = resultado(&texto(&ultima));
        return Resposta::Json(conversa(json!(format!("Dá {r}.")), None, &modelo));
    }
    let nomes: Vec<String> = pedido["tools"]
        .as_array()
        .map(|t| {
            t.iter()
                .filter_map(|f| f["function"]["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    // A sondagem do gateway ("chame a ferramenta eco") decide se as ferramentas vão no
    // formato nativo; responder com a chamada mantém o modo nativo.
    if nomes.len() == 1 && nomes[0] == "eco" {
        let args = json!({"texto": "ok"}).to_string();
        return Resposta::Json(conversa(
            Value::Null,
            Some(
                json!([{"id": "s1", "type": "function", "function": {"name": "eco", "arguments": args}}]),
            ),
            &modelo,
        ));
    }
    let Some(nome) = nomes.iter().find(|n| n.contains("calc")) else {
        return Resposta::Json(conversa(
            json!("Não tenho a ferramenta de conta."),
            None,
            &modelo,
        ));
    };
    let args = json!({"expressao": expressao(&pergunta)}).to_string();
    Resposta::Json(conversa(
        Value::Null,
        Some(
            json!([{"id": "c1", "type": "function", "function": {"name": nome, "arguments": args}}]),
        ),
        &modelo,
    ))
}

async fn atender(
    State(contagem): State<Contagem>,
    metodo: Method,
    uri: Uri,
    corpo: Bytes,
) -> Response {
    if metodo == Method::GET && uri.path().ends_with("/models") {
        return Json(json!({
            "object": "list",
            "data": [{"id": "falso-grande", "object": "model"}, {"id": "falso-mini", "object": "model"}],
        }))
        .into_response();
    }
    if metodo != Method::POST || !uri.path().ends_with("/chat/completions") {
        return StatusCode::NOT_FOUND.into_response();
    }
    contagem.0.fetch_add(1, Ordering::SeqCst);
    let pedido: Value = serde_json::from_slice(&corpo).unwrap_or(Value::Null);
    match responder(&pedido) {
        Resposta::Json(v) => Json(v).into_response(),
        Resposta::Erro => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": {"message": "falha de propósito do provedor falso"}})),
        )
            .into_response(),
        Resposta::Depois(t, v) => {
            tokio::time::sleep(t).await;
            Json(v).into_response()
        }
    }
}

/// Sobe o provedor em segundo plano.
pub async fn subir(porta: u16) -> anyhow::Result<Contagem> {
    let contagem = Contagem::default();
    let app = Router::new().fallback(atender).with_state(contagem.clone());
    let l = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], porta))).await?;
    tokio::spawn(async move {
        let _ = axum::serve(l, app).await;
    });
    Ok(contagem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pedido(msgs: Value) -> Value {
        json!({"model": "falso-grande", "messages": msgs, "tools": [
            {"type": "function", "function": {"name": "arquivos__ler"}},
            {"type": "function", "function": {"name": "matematica__calcular"}},
        ]})
    }

    #[test]
    fn conta_pede_a_ferramenta_e_depois_responde() {
        let Resposta::Json(v) = responder(&pedido(json!([
            {"role": "user", "content": "Quanto é 6 * 7?"}
        ]))) else {
            panic!("esperava JSON")
        };
        let c = &v["choices"][0]["message"]["tool_calls"][0]["function"];
        assert_eq!(c["name"], "matematica__calcular");
        assert_eq!(c["arguments"], r#"{"expressao":"6 * 7"}"#);

        let Resposta::Json(v) = responder(&pedido(json!([
            {"role": "user", "content": "Quanto é 6 * 7?"},
            {"role": "assistant", "content": null},
            {"role": "tool", "content": "{\"resultado\":42}"},
        ]))) else {
            panic!("esperava JSON")
        };
        assert_eq!(v["choices"][0]["message"]["content"], "Dá 42.");
    }

    #[test]
    fn sondagem_do_gateway_recebe_a_chamada() {
        let Resposta::Json(v) = responder(
            &json!({"messages": [{"role": "user", "content": "Chame a ferramenta eco"}],
            "tools": [{"type": "function", "function": {"name": "eco"}}]}),
        ) else {
            panic!("esperava JSON")
        };
        assert_eq!(
            v["choices"][0]["message"]["tool_calls"][0]["function"]["name"],
            "eco"
        );
    }

    #[test]
    fn falhe_e_demore() {
        assert!(matches!(
            responder(&pedido(json!([{"role": "user", "content": "Falhe agora"}]))),
            Resposta::Erro
        ));
        assert_eq!(demora("por favor demore 21 segundos"), Some(21));
        assert_eq!(demora("sem pressa"), None);
        assert_eq!(resultado("{\"resultado\":\"5\"}"), "5");
        assert_eq!(resultado("texto"), "texto");
    }
}
