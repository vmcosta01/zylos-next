//! F70 contra um provedor falso: `GET /execucoes/:id/explicacao` e `POST /julgamentos`.
//!
//! O juiz falso cita o primeiro passo citável da janela, com o hash que leu no cabeçalho.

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

/// O bot responde "pronto"; quem recebe a gravação cercada faz o papel do juiz.
async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let ultima = msgs.last().unwrap()["content"].as_str().unwrap_or("");
            let texto = match citacao(ultima) {
                Some(_) if ultima.contains("copias/b.txt") => prova(ultima).to_string(),
                Some(citacao) => veredito(&citacao).to_string(),
                None => "pronto".to_string(),
            };
            Json(json!({
                "choices": [{"message": {"role": "assistant", "content": texto}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 100, "completion_tokens": 20}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// "[passo 1 | hash abc | pensamento]" vira {"passo": 1, "hash": "abc"}.
fn citacao(texto: &str) -> Option<Value> {
    let cabecalho = texto.lines().find(|l| l.contains(" | hash "))?;
    let mut partes = cabecalho.trim_start_matches("[passo ").split(" | ");
    let passo: u32 = partes.next()?.parse().ok()?;
    let hash = partes.next()?.trim_start_matches("hash ");
    Some(json!({"passo": passo, "hash": hash}))
}

/// A prova do juiz (96.6): o primeiro arquivo foi copiado, o segundo não.
fn prova(texto: &str) -> Value {
    let passo_2 = &texto[texto.find("[passo 2").unwrap()..];
    json!({"criterios": [
        {"criterio": "primeiro", "status": "apoiado", "motivo": "copiou", "citacoes": [citacao(texto)]},
        {"criterio": "segundo", "status": "refutado", "motivo": "deu erro", "citacoes": [citacao(passo_2)]},
    ]})
}

fn veredito(citacao: &Value) -> Value {
    let ids = [
        "fez-o-pedido",
        "resposta-bate-com-os-passos",
        "conferiu-antes-de-terminar",
    ];
    let criterios: Vec<Value> = ids
        .iter()
        .map(|id| json!({"criterio": id, "status": "apoiado", "motivo": "aparece no passo", "citacoes": [citacao]}))
        .collect();
    json!({"criterios": criterios})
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
async fn julga_uma_vez_e_depois_usa_o_guardado() {
    let (_d, app) = montar().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/eco/executar",
        Some(json!({"tarefa": "diga pronto"})),
    )
    .await;
    assert!(s.is_success(), "{s} {v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    for _ in 0..200 {
        let (_, e) = pedir(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if e["estado"] == "concluida" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    let (s, x) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/explicacao"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        x,
        json!({"concluiu": true, "nome": null, "diagnostico": null, "trapacas": [], "faltas": [], "faltas_texto": []})
    );

    let julgar = |extra: Value| {
        let mut corpo = json!({"execucoes": [id], "juiz": "eco"});
        corpo
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        corpo
    };
    let uri = "/api/v1/julgamentos";
    let estimar = julgar(json!({"so_estimar": true}));
    let (s, v) = pedir(&app, Method::POST, uri, Some(estimar.clone())).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["estimativa"]["a_julgar"], 1);
    assert_eq!(v["julgamentos"], json!([]));

    let (s, v) = pedir(&app, Method::POST, uri, Some(julgar(json!({})))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["julgamentos"][0]["conclusao"], "observado", "{v}");
    assert_eq!(v["julgamentos"][0]["tokens"], 240, "duas leituras");
    assert_eq!(v["taxa"], 1.0);

    let (_, v) = pedir(&app, Method::POST, uri, Some(julgar(json!({})))).await;
    assert_eq!(v["julgamentos"][0]["guardado"], true, "{v}");
    let (_, v) = pedir(&app, Method::POST, uri, Some(estimar)).await;
    assert_eq!(v["estimativa"]["guardados"], 1);

    let ruim = julgar(json!({"rubrica": "id = \"x\""}));
    let (s, _) = pedir(&app, Method::POST, uri, Some(ruim)).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let outra = json!({"execucoes": ["nao-existe"], "juiz": "eco"});
    let (s, _) = pedir(&app, Method::POST, uri, Some(outra)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
