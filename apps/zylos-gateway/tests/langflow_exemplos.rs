//! Os 27 projetos de exemplo do langflow 1.13.5 (`evals/langflow`, sem o código Python dos
//! componentes) importados pela API e rodados sem nenhum ajuste, com um modelo falso como
//! modelo padrão da instalação (F25.1b). Aceite do plano: dos 10 fluxos de começo da galeria,
//! 8 rodam.

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Os fluxos de começo da galeria do langflow (os que não dependem de serviço pago de fora).
const DEZ: [&str; 10] = [
    "basic-prompting",
    "simple-agent",
    "memory-chatbot",
    "blog-writer",
    "seo-keyword-generator",
    "twitter-thread-generator",
    "multi-agent-flow",
    "sequential-tasks-agents",
    "instagram-copywriter",
    "vector-store-rag",
];

async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let ultima = c["messages"]
                .as_array()
                .and_then(|m| m.last())
                .and_then(|m| m["content"].as_str())
                .unwrap_or("")
                .chars()
                .take(40)
                .collect::<String>();
            Json(json!({
                "choices": [{"message": {"content": format!("Resposta do modelo para: {ultima}")}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn pedir(app: &Router, metodo: Method, uri: &str, corpo: Option<Value>) -> (u16, Value) {
    let mut r = Request::builder().method(metodo).uri(uri);
    if corpo.is_some() {
        r = r.header(header::CONTENT_TYPE, "application/json");
    }
    let r = r
        .body(Body::from(corpo.map(|c| c.to_string()).unwrap_or_default()))
        .unwrap();
    let resp = app.clone().oneshot(r).await.unwrap();
    let s = resp.status().as_u16();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 24)
        .await
        .unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn exemplos_do_langflow_rodam_sem_ajuste() {
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("padrao = \"falso/m\"\n\n[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\nmodelo_padrao = \"m\"\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    std::fs::create_dir_all(d.path().join("bots")).unwrap();
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(30),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&|_| None),
    )
    .com_espacos(d.path().join("espacos"))
    .com_fluxos(d.path().join("fluxos"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );

    let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/langflow");
    let mut nomes: Vec<String> = std::fs::read_dir(&pasta)
        .unwrap()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".json")
                .map(str::to_string)
        })
        .collect();
    nomes.sort();
    assert_eq!(nomes.len(), 27);
    let mut rodaram = Vec::new();
    let mut relatorio = Vec::new();
    for nome in &nomes {
        let conteudo: Value = serde_json::from_str(
            &std::fs::read_to_string(pasta.join(format!("{nome}.json"))).unwrap(),
        )
        .unwrap();
        let id = nome.replace('-', "_");
        let (s, imp) = pedir(
            &app,
            Method::POST,
            "/api/v1/fluxos/importar",
            Some(json!({"conteudo": conteudo, "id": id})),
        )
        .await;
        if s != 201 {
            relatorio.push(format!("{nome}: não importou ({s}) {}", imp["problemas"]));
            continue;
        }
        let (_, r) = pedir(
            &app,
            Method::POST,
            &format!("/api/v1/fluxos/{id}/executar"),
            Some(json!({"entradas": "Explique o que é energia solar.", "esperar": true})),
        )
        .await;
        let situacao = r["situacao"].as_str().unwrap_or("?").to_string();
        let saida = r["saidas"]
            .as_object()
            .and_then(|o| o.values().next())
            .map(|v| v.to_string())
            .unwrap_or_default();
        let ok = situacao == "ok" && saida.contains("Resposta do modelo");
        relatorio.push(format!(
            "{nome}: {situacao}{}",
            if ok {
                String::new()
            } else {
                format!(" ({})", r["erro"].as_str().unwrap_or(&saida))
            }
        ));
        if ok {
            rodaram.push(nome.clone());
        }
    }
    eprintln!("{}", relatorio.join("\n"));
    let dez = DEZ
        .iter()
        .filter(|n| rodaram.iter().any(|r| r == *n))
        .count();
    eprintln!("dos 10: {dez}; dos 27: {}", rodaram.len());
    assert!(
        dez >= 8,
        "só {dez} dos 10 rodaram:\n{}",
        relatorio.join("\n")
    );
    // Guarda contra regressão: hoje rodam 23 dos 27 (os outros pedem busca na web ou documentos).
    assert!(
        rodaram.len() >= 23,
        "só {} dos 27:\n{}",
        rodaram.len(),
        relatorio.join("\n")
    );
    // Os bots foram criados com o modelo padrão e as ferramentas do agente.
    let simples = std::fs::read_to_string(
        d.path()
            .join("bots")
            .join("lf-simple-agent-agent-kxpbw")
            .join("bot.toml"),
    )
    .or_else(|_| {
        // O id do nó muda entre versões do langflow: acha o bot do agente do Simple Agent.
        std::fs::read_dir(d.path().join("bots"))
            .unwrap()
            .flatten()
            .find(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("lf-simple-agent-agent")
            })
            .map(|e| std::fs::read_to_string(e.path().join("bot.toml")).unwrap())
            .ok_or(())
    })
    .expect("bot do Simple Agent");
    assert!(simples.contains("provedor = \"padrao\""), "{simples}");
    assert!(
        simples.contains("web.buscar") && simples.contains("web.ler"),
        "{simples}"
    );
}
