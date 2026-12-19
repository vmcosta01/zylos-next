//! 63.3 — prova de vida contra provedores falsos nesta máquina: quem repete a palavra-senha
//! está vivo; quem só responde 200, redireciona ou recusa, não.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::{extract::Json, routing::post, Router};
use serde_json::{json, Value};
use zylos_pensar::chaves::Segredo;
use zylos_pensar::prova_vida::{provar, Prova};
use zylos_pensar::provedores::{Lingua, Provedor};

const CHAVE: &str = "sk-falsa-0123456789";

/// Repete a última palavra da pergunta (a senha).
async fn eco(Json(c): Json<Value>) -> Json<Value> {
    let p = c["messages"][0]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let senha = p.split_whitespace().last().unwrap_or("").to_string();
    Json(json!({"choices": [{"message": {"content": senha}}]}))
}

/// Modelo que pensa: a senha só sai no raciocínio.
async fn pensa(Json(c): Json<Value>) -> Json<Value> {
    let p = c["messages"][0]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let senha = p.split_whitespace().last().unwrap_or("").to_string();
    Json(
        json!({"choices": [{"message": {"content": null, "reasoning_content": format!("devo dizer {senha}")}}]}),
    )
}

/// Responde 200 com qualquer coisa (o caso da chave revogada que "passa" na lista).
async fn surdo() -> Json<Value> {
    Json(json!({"choices": [{"message": {"content": "Olá!"}}]}))
}

async fn recusa() -> (axum::http::StatusCode, String) {
    let corpo = format!(
        "{}detalhe no fim: chave {CHAVE} revogada",
        "explicação longa. ".repeat(100)
    );
    (axum::http::StatusCode::UNAUTHORIZED, corpo)
}

async fn subir(desvios: Arc<AtomicUsize>) -> String {
    let destino = Router::new().route(
        "/v1/chat/completions",
        post(move || {
            let d = desvios.clone();
            async move {
                d.fetch_add(1, Ordering::SeqCst);
                eco(Json(json!({}))).await
            }
        }),
    );
    let l2 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let outro = format!("http://127.0.0.1:{}", l2.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l2, destino).await.unwrap() });

    let alvo = format!("{outro}/v1/chat/completions");
    let app = Router::new()
        .route("/eco/chat/completions", post(eco))
        .route("/pensa/chat/completions", post(pensa))
        .route("/surdo/chat/completions", post(surdo))
        .route("/recusa/chat/completions", post(recusa))
        .route(
            "/desvia/chat/completions",
            post(move || {
                let alvo = alvo.clone();
                async move {
                    (
                        axum::http::StatusCode::TEMPORARY_REDIRECT,
                        [(axum::http::header::LOCATION, alvo)],
                    )
                }
            }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn prova(base: &str, caminho: &str) -> Prova {
    let p = Provedor::novo(
        "falso",
        Lingua::OpenaiChat,
        &format!("{base}/{caminho}"),
        Some("X"),
    );
    provar(&p, "m-1", &Segredo::de_fora(CHAVE), Duration::from_secs(5))
        .await
        .unwrap()
}

#[tokio::test]
async fn so_quem_repete_a_senha_esta_vivo() {
    let desvios = Arc::new(AtomicUsize::new(0));
    let base = subir(desvios.clone()).await;

    assert!(matches!(
        prova(&base, "eco").await,
        Prova::Viva {
            so_no_raciocinio: false,
            ..
        }
    ));
    assert!(matches!(
        prova(&base, "pensa").await,
        Prova::Viva {
            so_no_raciocinio: true,
            ..
        }
    ));
    assert!(matches!(prova(&base, "surdo").await, Prova::SemEco { .. }));

    match prova(&base, "recusa").await {
        Prova::Recusou { status, corpo } => {
            assert_eq!(status, 401);
            assert!(corpo.len() > 1000, "corpo inteiro, não só um trecho");
            assert!(corpo.contains("detalhe no fim"));
            assert!(!corpo.contains(CHAVE));
        }
        outro => panic!("esperava Recusou, veio {outro:?}"),
    }

    assert_eq!(
        prova(&base, "desvia").await,
        Prova::Redirecionou { status: 307 }
    );
    assert_eq!(
        desvios.load(Ordering::SeqCst),
        0,
        "a chave não pode seguir o desvio"
    );
}
