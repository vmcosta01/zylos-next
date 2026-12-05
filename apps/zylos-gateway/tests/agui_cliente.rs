//! AG-UI com o que o CopilotKit manda além da conversa (F25.1j): ferramentas que o cliente
//! executa (`tools`), estado compartilhado nos dois sentidos (`state`) e contexto da tela
//! (`context`), contra um provedor falso nesta máquina.

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn texto(m: &Value) -> String {
    m["content"].as_str().unwrap_or("").to_string()
}

/// O copiloto: chama `mudarCor` se a fala cita cor, a de estado se cita tema, responde com o
/// resultado da ferramenta, e senão repete o contexto e o estado que viu no sistema.
async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap().clone();
            let sistema = msgs
                .iter()
                .find(|m| m["role"] == "system")
                .map(texto)
                .unwrap_or_default();
            let ultima = msgs.last().unwrap().clone();
            let nomes: Vec<String> = c["tools"]
                .as_array()
                .map(|t| {
                    t.iter()
                        .filter_map(|f| f["function"]["name"].as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let fala = msgs
                .iter()
                .rev()
                .find(|m| m["role"] == "user")
                .map(texto)
                .unwrap_or_default();
            let chamar = |nome: &str, args: Value| {
                Json(json!({
                    "choices": [{"message": {"content": null, "tool_calls": [{
                        "id": "cc1", "type": "function",
                        "function": {"name": nome, "arguments": args.to_string()}
                    }]}, "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
            };
            let responder = |t: String| {
                Json(json!({
                    "choices": [{"message": {"content": t}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
            };
            if ultima["role"] == "tool" {
                return responder(format!("Feito: {}", texto(&ultima)));
            }
            if fala.contains("cor") {
                if let Some(n) = nomes.iter().find(|n| n.as_str() == "mudarCor") {
                    return chamar(n, json!({"cor": "azul"}));
                }
            }
            if fala.contains("tema") {
                if let Some(n) = nomes.iter().find(|n| n.ends_with("atualizar")) {
                    return chamar(n, json!({"mudancas": {"tema": "escuro"}}));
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
                            .to_string()
                    })
                    .unwrap_or_default()
            };
            responder(format!(
                "Contexto: {} | Estado: {}",
                depois("Contexto da tela (pagina): "),
                depois("Estado compartilhado com a tela: ")
            ))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn roteador() -> (tempfile::TempDir, Router) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let b = d.path().join("bots").join("copiloto");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n").unwrap();
    std::fs::write(b.join("ALMA.md"), "Você ajuda na tela.").unwrap();
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.path().join("espacos"));
    let app = Router::new().nest(
        "/api/v1",
        zylos_gateway::execucoes_api::create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    (d, app)
}

/// Os eventos do fluxo SSE de um `POST /agui/copiloto/run`.
async fn rodar(app: &Router, corpo: Value) -> Vec<Value> {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/agui/copiloto/run")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert!(r.status().is_success(), "{}", r.status());
    let bytes = tokio::time::timeout(
        Duration::from_secs(20),
        axum::body::to_bytes(r.into_body(), 1 << 22),
    )
    .await
    .expect("o fluxo não terminou")
    .unwrap();
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|l| l.strip_prefix("data:"))
        .filter_map(|d| serde_json::from_str(d.trim()).ok())
        .collect()
}

fn do_tipo<'a>(ev: &'a [Value], t: &str) -> Vec<&'a Value> {
    ev.iter().filter(|e| e["type"] == t).collect()
}

#[tokio::test]
async fn ferramenta_do_cliente_termina_a_execucao_e_o_resultado_continua() {
    let (_d, app) = roteador().await;
    let ferramenta = json!({
        "name": "mudarCor",
        "description": "Muda a cor do fundo da página.",
        "parameters": {"type": "object", "properties": {"cor": {"type": "string"}}, "required": ["cor"]}
    });
    let ev = rodar(
        &app,
        json!({
            "threadId": "t1", "runId": "r1", "state": {}, "context": [],
            "tools": [ferramenta],
            "messages": [{"id": "u1", "role": "user", "content": "Troque a cor do fundo"}],
            "forwardedProps": {}
        }),
    )
    .await;
    let inicio = do_tipo(&ev, "TOOL_CALL_START");
    assert_eq!(inicio.len(), 1, "{ev:?}");
    assert_eq!(inicio[0]["toolCallName"], "mudarCor");
    let args = do_tipo(&ev, "TOOL_CALL_ARGS")[0]["delta"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(serde_json::from_str::<Value>(&args).unwrap()["cor"], "azul");
    assert_eq!(do_tipo(&ev, "TOOL_CALL_END").len(), 1);
    // Nada de resultado do servidor: quem roda é o cliente.
    assert!(do_tipo(&ev, "TOOL_CALL_RESULT").is_empty());
    assert_eq!(ev.last().unwrap()["type"], "RUN_FINISHED");

    // O cliente rodou a ferramenta e manda o resultado no próximo pedido.
    let id = inicio[0]["toolCallId"].as_str().unwrap();
    let ev = rodar(
        &app,
        json!({
            "threadId": "t1", "runId": "r2", "state": {}, "context": [],
            "tools": [ferramenta],
            "messages": [
                {"id": "u1", "role": "user", "content": "Troque a cor do fundo"},
                {"id": "a1", "role": "assistant", "toolCalls": [{"id": id, "type": "function", "function": {"name": "mudarCor", "arguments": args}}]},
                {"id": "t1", "role": "tool", "toolCallId": id, "content": "fundo azul"}
            ],
            "forwardedProps": {}
        }),
    )
    .await;
    let textos: String = do_tipo(&ev, "TEXT_MESSAGE_CONTENT")
        .iter()
        .map(|e| e["delta"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(textos, "Feito: fundo azul");
    assert!(do_tipo(&ev, "TOOL_CALL_START").is_empty());
    assert_eq!(ev.last().unwrap()["type"], "RUN_FINISHED");
}

#[tokio::test]
async fn estado_compartilhado_vai_e_volta() {
    let (_d, app) = roteador().await;
    // O cliente manda o estado (com chaves do zylos de um snapshot antigo, que são ignoradas).
    let ev = rodar(
        &app,
        json!({
            "threadId": "t2", "runId": "s1",
            "state": {"tema": "claro", "itens": ["a"], "gasto": {"x": 1}},
            "context": [{"description": "pagina", "value": "carrinho"}],
            "tools": [],
            "messages": [{"id": "u1", "role": "user", "content": "O que você vê?"}],
            "forwardedProps": {}
        }),
    )
    .await;
    let foto = &do_tipo(&ev, "STATE_SNAPSHOT")[0]["snapshot"];
    assert_eq!(foto["tema"], "claro");
    assert_eq!(foto["itens"], json!(["a"]));
    assert_eq!(foto["bot"], "copiloto");
    assert_ne!(foto["gasto"], json!({"x": 1}));
    let textos: String = do_tipo(&ev, "TEXT_MESSAGE_CONTENT")
        .iter()
        .map(|e| e["delta"].as_str().unwrap_or(""))
        .collect();
    assert!(
        textos.starts_with("Contexto: carrinho | Estado: "),
        "{textos}"
    );
    assert!(textos.contains("\"tema\":\"claro\""), "{textos}");

    // O modelo muda o estado: sai um STATE_DELTA com a chave do cliente.
    let ev = rodar(
        &app,
        json!({
            "threadId": "t2", "runId": "s2",
            "state": {"tema": "claro"},
            "context": [], "tools": [],
            "messages": [{"id": "u1", "role": "user", "content": "Mude o tema"}],
            "forwardedProps": {}
        }),
    )
    .await;
    let delta = do_tipo(&ev, "STATE_DELTA")
        .into_iter()
        .find(|e| e["delta"][0]["path"] == "/tema")
        .unwrap_or_else(|| panic!("sem delta do tema: {ev:?}"));
    assert_eq!(delta["delta"][0]["value"], "escuro");
    assert_eq!(ev.last().unwrap()["type"], "RUN_FINISHED");

    // Sem estado no pedido, o modelo nem vê a ferramenta de estado.
    let ev = rodar(
        &app,
        json!({
            "runId": "s3",
            "messages": [{"id": "u1", "role": "user", "content": "Mude o tema"}]
        }),
    )
    .await;
    assert!(do_tipo(&ev, "TOOL_CALL_START").is_empty());
    assert!(!do_tipo(&ev, "STATE_DELTA")
        .iter()
        .any(|e| e["delta"][0]["path"] == "/tema"));
}
