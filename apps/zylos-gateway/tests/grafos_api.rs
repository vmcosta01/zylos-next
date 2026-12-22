//! `/api/v1/grafos` (F25.1c) contra um provedor falso: reflexão em JSON com humano no meio,
//! um nó que roda um bot inteiro, memória de longo prazo entre threads e time-travel
//! (voltar a um checkpoint, editar o estado e seguir num ramo novo).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Sistema "Você é o crítico": aprova o rascunho que fala de "2"; o redator numera os
/// rascunhos; o bot inteiro (sem sistema próprio) devolve "eco: <pedido>" (sem dizer que fez: o juiz de objetivo do F32.3 recusaria).
async fn subir_falso() -> String {
    let n = Arc::new(AtomicUsize::new(0));
    let app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(c): Json<Value>| {
            let n = n.clone();
            async move {
                let msgs = c["messages"].as_array().unwrap();
                let sistema = msgs
                    .iter()
                    .find(|m| m["role"] == "system")
                    .and_then(|m| m["content"].as_str())
                    .unwrap_or("")
                    .to_string();
                let ultima = msgs.last().unwrap()["content"].as_str().unwrap_or("").to_string();
                let texto = if sistema.starts_with("Você é o crítico") {
                    if ultima.contains("rascunho 2") { "APROVADO".to_string() } else { "mais curto".to_string() }
                } else if sistema.starts_with("Você é o redator") {
                    format!("rascunho {} sobre {}", n.fetch_add(1, Ordering::SeqCst) + 1, ultima)
                } else {
                    // O pedido (a primeira fala): a nota do juiz de objetivo (F32.3) pode vir depois.
                    let pedido = msgs.iter().find(|m| m["role"] == "user").and_then(|m| m["content"].as_str()).unwrap_or("");
                    format!("eco: {pedido}")
                };
                Json(json!({
                    "choices": [{"message": {"role": "assistant", "content": texto}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5}
                }))
            }
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn montar() -> (tempfile::TempDir, Router) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    std::fs::write(
        p.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(p.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let b = p.join("bots").join("eco");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(b.join("bot.toml"), "provedor = \"falso\"\nmodelo = \"m\"\n").unwrap();
    std::fs::write(b.join("ALMA.md"), "Você responde.").unwrap();
    let cfg = Config {
        pasta_bots: p.join("bots"),
        arquivo_chaves: p.join(".env"),
        provedores_extra: Some(p.join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(p.join("espacos"))
    .com_avaliacoes(p.join("avaliacoes"));
    let app = Router::new().nest(
        "/api/v1",
        zylos_gateway::execucoes_api::create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    (d, app)
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header(header::CONTENT_TYPE, "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 24).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// Espera a thread parar de rodar e devolve o `GET` dela.
async fn esperar(app: &Router, g: &str, t: &str) -> Value {
    for _ in 0..200 {
        let (s, v) = pedir(
            app,
            Method::GET,
            &format!("/api/v1/grafos/{g}/threads/{t}"),
            None,
        )
        .await;
        if s == StatusCode::OK && v["rodando"] == false {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("a thread {t} não parou");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn grafo_em_json_com_humano_memoria_e_time_travel() {
    let (_d, app) = montar().await;
    let grafo = json!({
        "campos": {"rascunhos": "acrescentar"},
        "nos": {
            "recordar": {"tipo": "recordar", "espaco": "usuario/{usuario}", "consulta": "{tema}"},
            "escrever": {"tipo": "modelo", "bot": "eco", "sistema": "Você é o redator.", "prompt": "{tema}", "saida": "texto"},
            "guardar": {"tipo": "definir", "valores": {"rascunhos": "{texto}"}},
            "criticar": {"tipo": "modelo", "bot": "eco", "sistema": "Você é o crítico.", "prompt": "{texto}", "saida": "critica"},
            "aprovar": {"tipo": "humano", "pergunta": "Publicar \"{texto}\"?", "campo": "ok"},
            "publicar": {"tipo": "bot", "bot": "eco", "tarefa": "publique {texto}", "saida": "publicado"},
            "lembrar": {"tipo": "lembrar", "espaco": "usuario/{usuario}", "chave": "ultimo", "valor": "publicou sobre {tema}"}
        },
        "entrada": "recordar",
        "arestas": [
            {"de": "recordar", "para": "escrever"},
            {"de": "escrever", "para": "guardar"},
            {"de": "guardar", "para": "criticar"},
            {"de": "criticar", "se": [{"campo": "critica", "contem": "APROVADO", "para": "aprovar"}], "senao": "escrever"},
            {"de": "aprovar", "se": [{"campo": "ok", "igual": "sim", "para": "publicar"}], "senao": "fim"},
            {"de": "publicar", "para": "lembrar"},
            {"de": "lembrar", "para": "fim"}
        ]
    });
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/grafos",
        Some(json!({"nome": "reflexão", "grafo": grafo})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let g = v["id"].as_str().unwrap().to_string();

    // Grafo inválido é recusado com o motivo.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/grafos",
        Some(json!({"nome": "x", "grafo": {
        "nos": {"a": {"tipo": "definir", "valores": {}}}, "entrada": "a"}})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(v.to_string().contains("sem aresta"), "{v}");

    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/grafos/{g}/threads"),
        Some(json!({"thread": "t1", "entrada": {"tema": "grafos", "usuario": "ana"}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let v = esperar(&app, &g, "t1").await;
    assert_eq!(
        v["resumo"]["interrupcao"]["pergunta"], "Publicar \"rascunho 2 sobre grafos\"?",
        "{v}"
    );
    assert_eq!(
        v["estado"]["rascunhos"],
        json!(["rascunho 1 sobre grafos", "rascunho 2 sobre grafos"])
    );
    assert_eq!(v["estado"]["tokens_entrada"], 40);

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/grafos/{g}/threads/t1/retomar"),
        Some(json!({"resposta": "sim"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &g, "t1").await;
    assert_eq!(
        v["estado"]["publicado"], "eco: publique rascunho 2 sobre grafos",
        "{v}"
    );
    assert_eq!(v["resumo"]["proximos"], json!([]));

    // A memória ficou para a próxima thread (e aparece pela API).
    let (s, v) = pedir(
        &app,
        Method::GET,
        "/api/v1/grafos-memoria?espaco=usuario/ana&consulta=grafos",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["itens"][0]["valor"], "publicou sobre grafos", "{v}");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/grafos/{g}/threads"),
        Some(json!({"thread": "t2", "entrada": {"tema": "grafos", "usuario": "ana"}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &g, "t2").await;
    assert_eq!(
        v["estado"]["lembrancas"][0]["valor"], "publicou sobre grafos",
        "{v}"
    );

    // Time-travel: volta ao checkpoint de antes da primeira crítica, troca o texto e segue.
    let (s, h) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/grafos/{g}/threads/t1/historico"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let cps = h["checkpoints"].as_array().unwrap();
    let antes = cps
        .iter()
        .find(|c| c["proximos"] == json!(["criticar"]))
        .expect("checkpoint antes do crítico");
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/grafos/{g}/threads/t1/estado"),
        Some(json!({"checkpoint": antes["id"], "valores": {"texto": "rascunho 2 editado à mão"}})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let novo = v["checkpoint"]["id"].as_str().unwrap().to_string();
    assert_eq!(v["checkpoint"]["pai"], antes["id"]);
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/grafos/{g}/threads/t1/retomar"),
        Some(json!({"checkpoint": novo})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &g, "t1").await;
    assert_eq!(
        v["resumo"]["interrupcao"]["pergunta"], "Publicar \"rascunho 2 editado à mão\"?",
        "{v}"
    );
    let (_, h2) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/grafos/{g}/threads/t1/historico"),
        None,
    )
    .await;
    assert!(h2["checkpoints"].as_array().unwrap().len() > cps.len());

    let (s, v) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/grafos/{g}/threads"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["threads"].as_array().unwrap().len(), 2, "{v}");
    let (s, v) = pedir(&app, Method::GET, &format!("/api/v1/grafos/{g}"), None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["desenho"]["nos"].to_string().contains("criticar"), "{v}");
    let (s, _) = pedir(&app, Method::DELETE, &format!("/api/v1/grafos/{g}"), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/grafos/{g}/threads/t1"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
