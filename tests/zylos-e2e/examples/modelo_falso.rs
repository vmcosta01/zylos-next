//! Um provedor no formato OpenAI que segue sempre o mesmo roteiro e conta o que recebe
//! (substitui `docs/benchmarks/scripts/modelo_falso.py`; regra 7, tudo em Rust).
//!
//! 1ª volta: pede a ferramenta de conta (a primeira cujo nome tem "calc") com a expressão da
//! pergunta. 2ª volta: responde "Dá <resultado>.". Assim os dois agentes do benchmark fazem
//! exatamente o mesmo trabalho, e a diferença de tempo e de tokens é do framework.
//!
//! Papéis (F25.1c, `bench_grafo`): uma instrução de sistema com `[papel:NOME]` troca o roteiro
//! pelo do papel (`redator`, `critico`, `planejador`, `executor`, `resumidor`, `supervisor`,
//! `pesquisador`, `escritor`); assim os 5 exemplos do LangGraph rodam iguais nos dois lados.
//!
//! `GET .../models` lista `falso-grande` e `falso-mini`; outro `GET` devolve pedidos, caracteres e tokens estimados (caracteres / 4)
//! recebidos. `POST .../reset` zera. `--atraso-ms N` simula a latência do provedor.
//!
//! Os caracteres são contados sobre `{"messages": ..., "tools": ...}` escrito como o
//! `json.dumps` do Python escreve (`", "` e `": "`, sem escapar acentos), para que os números
//! continuem comparáveis com os publicados em `docs/benchmarks/README.md`.
//!
//! `cargo run --release -p zylos-e2e --example modelo_falso -- [porta] [--atraso-ms N]`

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde_json::{json, Value};

#[derive(Default, Clone, Copy)]
struct Contagem {
    pedidos: u64,
    caracteres_entrada: u64,
    tokens_entrada_estimados: u64,
}

#[derive(Clone)]
struct Estado {
    contagem: Arc<Mutex<Contagem>>,
    atraso: Duration,
}

/// Formata como o `json.dumps(..., ensure_ascii=False)` do Python: `", "` entre itens e
/// `": "` entre chave e valor.
struct ComoPython;

impl serde_json::ser::Formatter for ComoPython {
    fn begin_array_value<W: ?Sized + std::io::Write>(
        &mut self,
        w: &mut W,
        primeiro: bool,
    ) -> std::io::Result<()> {
        if primeiro {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }

    fn begin_object_key<W: ?Sized + std::io::Write>(
        &mut self,
        w: &mut W,
        primeiro: bool,
    ) -> std::io::Result<()> {
        if primeiro {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }

    fn begin_object_value<W: ?Sized + std::io::Write>(&mut self, w: &mut W) -> std::io::Result<()> {
        w.write_all(b": ")
    }
}

fn como_python(v: &Value) -> String {
    let mut saida = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut saida, ComoPython);
    serde::Serialize::serialize(v, &mut ser).expect("JSON em memória");
    String::from_utf8(saida).expect("serde_json escreve UTF-8")
}

/// O resultado sem a linha "recibo zylos: r-..." que o agente acrescenta (F35.1).
fn sem_recibo(t: &str) -> String {
    t.lines()
        .filter(|l| !l.trim_start().starts_with("recibo zylos: "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Texto de uma mensagem: `content` em texto ou a junção das partes `{"text": ...}`.
fn texto(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes.iter().filter_map(|p| p["text"].as_str()).collect(),
        _ => String::new(),
    }
}

/// A conta escrita na pergunta: só dígitos, operadores, parênteses, ponto e espaço.
fn expressao(pergunta: &str) -> String {
    let e: String = pergunta
        .chars()
        .filter(|c| c.is_ascii_digit() || "+*/(). -".contains(*c))
        .collect();
    let e = e.trim().trim_end_matches('.').trim();
    if e.is_empty() {
        "1+1".into()
    } else {
        e.to_string()
    }
}

/// A resposta de um papel (veja o começo do arquivo), ou `None` sem `[papel:...]`.
fn por_papel(msgs: &[Value]) -> Option<String> {
    let sistema = msgs.iter().find(|m| m["role"] == "system").map(texto)?;
    let ini = sistema.find("[papel:")? + "[papel:".len();
    let papel = sistema[ini..].split(']').next()?.trim().to_string();
    let conversa: Vec<String> = msgs
        .iter()
        .filter(|m| m["role"] != "system")
        .map(texto)
        .collect();
    let tudo = conversa.join("\n");
    let ultima = conversa.last().cloned().unwrap_or_default();
    Some(match papel.as_str() {
        "redator" if tudo.contains("Encurte") => "rascunho 2".into(),
        "redator" => "rascunho 1".into(),
        "critico" if ultima.contains("rascunho 2") => "APROVADO".into(),
        "critico" => "Encurte.".into(),
        "planejador" => "buscar dados\ncalcular média\nescrever resumo".into(),
        "executor" => {
            let passo = ultima.rsplit("Passo: ").next().unwrap_or("").trim();
            format!("feito: {passo}")
        }
        "resumidor" => format!("resumo de {} passos", tudo.matches("feito: ").count()),
        "supervisor" if !tudo.contains("resultado de pesquisador") => "pesquisador".into(),
        "supervisor" if !tudo.contains("resultado de escritor") => "escritor".into(),
        "supervisor" => "FIM".into(),
        "pesquisador" | "escritor" => format!("resultado de {papel}"),
        _ => return None,
    })
}

/// O copiloto (`[papel:copiloto]`, F25.1j): usa as ferramentas do cliente AG-UI e o estado
/// compartilhado. Pede `mudarCor` quando a fala cita cor, a de estado quando cita tema, e
/// senão responde com o contexto e o estado que viu no prompt de sistema.
fn copiloto(msgs: &[Value], ferramentas: &Value) -> Option<Value> {
    let sistema = msgs.iter().find(|m| m["role"] == "system").map(texto)?;
    if !sistema.contains("[papel:copiloto]") {
        return None;
    }
    let ultima = msgs.last().cloned().unwrap_or(Value::Null);
    if ultima["role"] == "tool" {
        return Some(
            json!({"role": "assistant", "content": format!("Feito: {}", texto(&ultima).trim())}),
        );
    }
    let fala = msgs
        .iter()
        .rev()
        .find(|m| m["role"] == "user")
        .map(texto)
        .unwrap_or_default();
    let nomes: Vec<String> = ferramentas
        .as_array()
        .map(|t| {
            t.iter()
                .filter_map(|f| f["function"]["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let chamar = |nome: &str, args: Value| {
        json!({"role": "assistant", "content": null, "tool_calls": [{
            "id": "cc1", "type": "function",
            "function": {"name": nome, "arguments": args.to_string()},
        }]})
    };
    if fala.contains("cor") {
        if let Some(n) = nomes.iter().find(|n| n.as_str() == "mudarCor") {
            return Some(chamar(n, json!({"cor": "azul"})));
        }
    }
    if fala.contains("calcule") {
        if let Some(n) = nomes.iter().find(|n| n.ends_with("calcular")) {
            return Some(chamar(n, json!({"expressao": "2+2"})));
        }
    }
    if fala.contains("pergunte") {
        if let Some(n) = nomes.iter().find(|n| n.ends_with("perguntar")) {
            return Some(chamar(
                n,
                json!({"pergunta": "Qual cor?", "opcoes": ["azul", "verde"]}),
            ));
        }
    }
    if fala.contains("tema") {
        if let Some(n) = nomes.iter().find(|n| n.ends_with("atualizar")) {
            return Some(chamar(n, json!({"mudancas": {"tema": "escuro"}})));
        }
    }
    let depois = |marca: &str| {
        sistema
            .find(marca)
            .map(|i| {
                sistema[i + marca.len()..]
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };
    Some(json!({"role": "assistant", "content": format!(
        "Contexto: {} | Estado: {}",
        depois("Contexto da tela (pagina): "),
        depois("Estado compartilhado com a tela: ")
    )}))
}

/// A resposta do roteiro para um pedido de `/chat/completions`.
fn responder(pedido: &Value, agora: u64) -> (Value, usize) {
    let vazio = Vec::new();
    let msgs = pedido["messages"].as_array().unwrap_or(&vazio);
    let ferramentas = pedido.get("tools").cloned().unwrap_or_else(|| json!([]));
    // O que conta é o que vai para o modelo: mensagens e esquemas de ferramentas.
    let entrada = como_python(&json!({"messages": msgs, "tools": ferramentas}))
        .chars()
        .count();
    let uso = json!({
        "prompt_tokens": entrada / 4,
        "completion_tokens": 8,
        "total_tokens": entrada / 4 + 8,
    });
    let ultima = msgs.last().cloned().unwrap_or(Value::Null);
    let (msg, fim) = if let Some(m) = copiloto(msgs, &ferramentas) {
        let fim = if m["tool_calls"].is_array() {
            "tool_calls"
        } else {
            "stop"
        };
        (m, fim)
    } else if let Some(t) = por_papel(msgs) {
        (json!({"role": "assistant", "content": t}), "stop")
    } else if ultima["role"] == "tool" {
        (
            json!({"role": "assistant", "content": format!("Dá {}.", sem_recibo(&texto(&ultima)).trim())}),
            "stop",
        )
    } else {
        let pergunta = msgs
            .iter()
            .find(|m| m["role"] == "user")
            .map(texto)
            .unwrap_or_default();
        let nomes: Vec<&str> = ferramentas
            .as_array()
            .map(|t| {
                t.iter()
                    .filter_map(|f| f["function"]["name"].as_str())
                    .collect()
            })
            .unwrap_or_default();
        let nome = nomes
            .iter()
            .find(|n| n.contains("calc"))
            .or(nomes.first())
            .copied()
            .unwrap_or("calcular");
        (
            json!({"role": "assistant", "content": null, "tool_calls": [{
                "id": "c1", "type": "function",
                "function": {
                    "name": nome,
                    "arguments": como_python(&json!({"expressao": expressao(&pergunta)})),
                },
            }]}),
            "tool_calls",
        )
    };
    (
        json!({
            "id": "falso", "object": "chat.completion", "created": agora,
            "model": pedido.get("model").cloned().unwrap_or_else(|| json!("m")),
            "choices": [{"index": 0, "message": msg, "finish_reason": fim}],
            "usage": uso,
        }),
        entrada,
    )
}

async fn atender(State(e): State<Estado>, metodo: Method, uri: Uri, corpo: Bytes) -> Response {
    let ler = |e: &Estado| *e.contagem.lock().unwrap_or_else(|p| p.into_inner());
    // Lista de modelos no formato da OpenAI (o "Testar" do assistente inicial usa).
    if metodo == Method::GET && uri.path().ends_with("/models") {
        return Json(json!({
            "object": "list",
            "data": [
                {"id": "falso-grande", "object": "model"},
                {"id": "falso-mini", "object": "model"},
            ],
        }))
        .into_response();
    }
    if metodo == Method::GET {
        let c = ler(&e);
        return Json(json!({
            "pedidos": c.pedidos,
            "caracteres_entrada": c.caracteres_entrada,
            "tokens_entrada_estimados": c.tokens_entrada_estimados,
        }))
        .into_response();
    }
    if metodo != Method::POST {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    if uri.path().ends_with("/reset") {
        *e.contagem.lock().unwrap_or_else(|p| p.into_inner()) = Contagem::default();
        return Json(json!({"ok": true})).into_response();
    }
    let pedido: Value = if corpo.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice(&corpo) {
            Ok(v) => v,
            Err(err) => {
                return (StatusCode::BAD_REQUEST, format!("JSON inválido: {err}")).into_response()
            }
        }
    };
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (resposta, entrada) = responder(&pedido, agora);
    // `ZYLOS_FALSO_GUARDAR=arquivo` guarda o último pedido (para ver de onde vêm os tokens).
    if let Ok(arq) = std::env::var("ZYLOS_FALSO_GUARDAR") {
        let _ = std::fs::write(
            arq,
            serde_json::to_string_pretty(&pedido).unwrap_or_default(),
        );
    }
    {
        let mut c = e.contagem.lock().unwrap_or_else(|p| p.into_inner());
        c.pedidos += 1;
        c.caracteres_entrada += entrada as u64;
        c.tokens_entrada_estimados += (entrada / 4) as u64;
    }
    if !e.atraso.is_zero() {
        tokio::time::sleep(e.atraso).await;
    }
    Json(resposta).into_response()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut atraso = Duration::ZERO;
    if let Some(i) = args.iter().position(|a| a == "--atraso-ms") {
        let ms: f64 = args
            .get(i + 1)
            .ok_or_else(|| anyhow::anyhow!("--atraso-ms precisa de um número"))?
            .parse()?;
        atraso = Duration::from_secs_f64(ms / 1000.0);
        args.drain(i..i + 2);
    }
    let porta: u16 = match args.first() {
        Some(p) => p.parse()?,
        None => 8766,
    };
    let estado = Estado {
        contagem: Arc::default(),
        atraso,
    };
    let app = Router::new().fallback(atender).with_state(estado);
    let end = SocketAddr::from(([127, 0, 0, 1], porta));
    let ouvinte = tokio::net::TcpListener::bind(end).await?;
    eprintln!(
        "modelo falso em http://{end}/v1 (atraso {} ms)",
        atraso.as_millis()
    );
    axum::serve(ouvinte, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primeira_volta_pede_a_ferramenta_de_conta() {
        let pedido = json!({
            "model": "x",
            "messages": [{"role": "user", "content": "Quanto é 17 * 23?"}],
            "tools": [
                {"type": "function", "function": {"name": "outra"}},
                {"type": "function", "function": {"name": "calcular"}}
            ]
        });
        let (r, n) = responder(&pedido, 0);
        let chamada = &r["choices"][0]["message"]["tool_calls"][0]["function"];
        assert_eq!(chamada["name"], "calcular");
        assert_eq!(chamada["arguments"], r#"{"expressao": "17 * 23"}"#);
        assert_eq!(r["choices"][0]["finish_reason"], "tool_calls");
        assert_eq!(r["model"], "x");
        // Mesma conta do Python: len(json.dumps({"messages": ..., "tools": ...},
        // ensure_ascii=False)).
        let esperado = r#"{"messages": [{"role": "user", "content": "Quanto é 17 * 23?"}], "tools": [{"type": "function", "function": {"name": "outra"}}, {"type": "function", "function": {"name": "calcular"}}]}"#;
        // serde_json ordena as chaves; o tamanho não muda.
        assert_eq!(n, esperado.chars().count());
        assert_eq!(r["usage"]["prompt_tokens"], n / 4);
    }

    #[test]
    fn segunda_volta_responde_com_o_resultado() {
        let pedido = json!({"messages": [
            {"role": "user", "content": "Quanto é 2+2?"},
            {"role": "tool", "content": [{"type": "text", "text": " 4 "}]}
        ]});
        let (r, _) = responder(&pedido, 0);
        assert_eq!(r["choices"][0]["message"]["content"], "Dá 4.");
        assert_eq!(r["choices"][0]["finish_reason"], "stop");
        assert_eq!(r["model"], "m");
    }

    #[test]
    fn expressao_da_pergunta() {
        assert_eq!(expressao("Quanto é 17 * 23?"), "17 * 23");
        assert_eq!(expressao("Some (1+2)/3."), "(1+2)/3");
        assert_eq!(expressao("nada"), "1+1");
    }
}
