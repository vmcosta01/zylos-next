//! `/api/v1/otimizacoes` e `/api/v1/skills/sugeridas` (F25.1e) contra um provedor falso.
//!
//! O provedor falso responde em maiúsculas só quando a instrução de sistema pede; o dataset
//! espera as respostas em maiúsculas. O propositor falso devolve uma variação inútil e uma
//! que pede maiúsculas. O teste confere a mecânica: a original perde, a variação certa é
//! escolhida no treino, ganha na validação, a explicação diz o que mudou e `aplicar` grava a
//! `ALMA.md` com cópia da anterior. A medida de verdade (+10 pontos com modelo real) fica no
//! benchmark do runner noturno.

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

async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let sistema = msgs
                .iter()
                .find(|m| m["role"] == "system")
                .and_then(|m| m["content"].as_str())
                .unwrap_or("")
                .to_string();
            let ultima = msgs.last().unwrap()["content"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let texto = if ultima.starts_with("Você melhora instruções") {
                assert!(ultima.contains("### Caso"), "o pedido traz os erros");
                json!({"variacoes": [
                    {"alma": "Você responde.\nSeja educado.", "mudanca": "educação"},
                    {"alma": "Você responde.\nResponda sempre em MAIÚSCULAS.", "mudanca": "formato em maiúsculas"}
                ]})
                .to_string()
            } else {
                let palavra = ultima.trim_start_matches("Repita: ").to_string();
                if sistema.contains("MAIÚSCULAS") {
                    palavra.to_uppercase()
                } else {
                    palavra
                }
            };
            Json(json!({
                "choices": [{"message": {"role": "assistant", "content": texto}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5}
            }))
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn otimizador_acha_a_variacao_que_ganha_e_aplica() {
    let (d, app) = montar().await;
    let palavras = [
        "casa", "bola", "gato", "rio", "sol", "mar", "pao", "luz", "flor", "vento",
    ];
    let casos: Vec<Value> = palavras
        .iter()
        .map(|p| json!({"entrada": format!("Repita: {p}"), "criterios": [{"tipo": "exato", "valor": p.to_uppercase()}]}))
        .collect();
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/datasets",
        Some(json!({"nome": "maiusculas", "casos": casos})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let ds = v["id"].as_str().unwrap().to_string();

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/otimizacoes",
        Some(json!({"bot": "eco", "dataset": ds, "rodadas": 2, "variacoes": 2})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["otimizacao_id"].as_str().unwrap().to_string();
    let mut x = Value::Null;
    for _ in 0..400 {
        x = pedir(
            &app,
            Method::GET,
            &format!("/api/v1/otimizacoes/{id}"),
            None,
        )
        .await
        .1;
        if x["estado"] != "rodando" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(x["estado"], "concluida", "{x}");
    assert_eq!(x["casos_treino"].as_array().unwrap().len(), 6);
    assert_eq!(x["casos_validacao"].as_array().unwrap().len(), 4);
    assert_eq!(x["original"]["pontos_treino"], 0.0);
    // A rodada 1 acha a variação certa (100 no treino) e para: não há mais o que ganhar.
    assert_eq!(x["candidatas"].as_array().unwrap().len(), 2);
    let melhor = x["melhor"].as_u64().unwrap() as usize;
    assert!(x["candidatas"][melhor]["alma"]
        .as_str()
        .unwrap()
        .contains("MAIÚSCULAS"));
    assert_eq!(x["validacao_original"], 0.0);
    assert_eq!(x["validacao_melhor"], 100.0);
    assert_eq!(x["ganho_pontos"], 100.0);
    let exp = x["explicacao"].as_str().unwrap();
    assert!(exp.contains("formato em maiúsculas"), "{exp}");
    assert!(exp.contains("+ Responda sempre em MAIÚSCULAS."), "{exp}");

    let (s, l) = pedir(&app, Method::GET, "/api/v1/otimizacoes", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(l["otimizacoes"][0]["ganho_pontos"], 100.0);

    let (s, r) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/otimizacoes/{id}/aplicar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let alma = std::fs::read_to_string(d.path().join("bots/eco/ALMA.md")).unwrap();
    assert!(alma.contains("MAIÚSCULAS"));
    let copia = r["copia_anterior"].as_str().unwrap();
    assert_eq!(
        std::fs::read_to_string(d.path().join("bots/eco").join(copia)).unwrap(),
        "Você responde."
    );
}

#[tokio::test]
async fn pedidos_ruins_e_skills_sugeridas() {
    let (_d, app) = montar().await;
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/otimizacoes",
        Some(json!({"bot": "eco", "dataset": "nao-existe"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = pedir(&app, Method::GET, "/api/v1/otimizacoes/xyz", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, v) = pedir(&app, Method::GET, "/api/v1/skills/sugeridas", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["sugestoes"], json!([]));
}
