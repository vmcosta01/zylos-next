//! `POST /api/v1/bots/:nome/executar` e `/execucoes` contra um provedor falso nesta máquina.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const CHAVE: &str = "sk-falsa-execucoes-77";

/// Responde: 1ª volta pede `matematica.calcular`; 2ª responde texto.
/// O caminho `/anota` pede `notas.anotar` (que não existe no gateway) e depois responde.
async fn subir_falso() -> String {
    let vez = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(
                |State(vez): State<Arc<AtomicUsize>>, Json(c): Json<Value>| async move {
                    let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
                    if ultima["role"] == "tool" {
                        return Json(json!({
                            "choices": [{"message": {"content": format!("Dá {}.", ultima["content"].as_str().unwrap())}, "finish_reason": "stop"}],
                            "usage": {"prompt_tokens": 100, "completion_tokens": 10}
                        }));
                    }
                    vez.fetch_add(1, Ordering::SeqCst);
                    Json(json!({
                        "choices": [{"message": {"content": null, "tool_calls": [{
                            "id": "c1", "type": "function",
                            "function": {"name": "matematica__calcular", "arguments": "{\"expressao\":\"(17*23)+sqrt(144)\"}"}
                        }]}, "finish_reason": "tool_calls"}],
                        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
                    }))
                },
            ),
        )
        .route(
            "/lento/chat/completions",
            post(|| async {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Json(json!({}))
            }),
        )
        .with_state(vez);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn roteador() -> (tempfile::TempDir, Router) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\n\n\
             [[provedor]]\nnome = \"lento\"\nlingua = \"openai_chat\"\nendereco = \"{end}/lento\"\nnome_chave = \"FALSA_KEY\"\n"
        ),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), format!("FALSA_KEY={CHAVE}\n")).unwrap();
    let bots = [
        (
            "calc",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n",
        ),
        (
            "cuidadoso",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n",
        ),
        ("mudo", "provedor = \"falso\"\nmodelo = \"m\"\n"),
        (
            "lerdo",
            "provedor = \"lento\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"*\"]\n",
        ),
    ];
    for (nome, toml) in bots {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "SEGREDO-DA-ALMA").unwrap();
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(60),
    };
    let precos = Precos::de_json(
        r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
    )
    .unwrap();
    let st = ExecucoesState::novo(cfg, precos, Registro::com_nativas())
        .com_espacos(d.path().join("espacos"));
    (
        d,
        Router::new().nest("/api/v1", create_execucoes_router(st)),
    )
}

async fn pedir(
    app: &Router,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(metodo).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header(header::CONTENT_TYPE, "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn esperar(app: &Router, id: &str, ate: impl Fn(&str) -> bool) -> Value {
    for _ in 0..200 {
        let (_, v) = pedir(app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if ate(v["estado"].as_str().unwrap_or("")) {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("a execução {id} não chegou ao estado esperado");
}

async fn executar(app: &Router, bot: &str, tarefa: &str) -> String {
    let (s, v) = pedir(
        app,
        Method::POST,
        &format!("/api/v1/bots/{bot}/executar"),
        Some(json!({ "tarefa": tarefa })),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    v["execucao_id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn executa_com_ferramenta_ate_o_fim() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "calc", "Quanto é (17*23)+sqrt(144)?").await;
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");
    assert_eq!(v["motivo_fim"], "resposta");
    assert_eq!(v["gasto"]["chamadas_ferramenta"], 1);
    // 200 entrada * 3/1e6 + 20 saída * 15/1e6
    let custo = v["gasto"]["custo_usd"].as_f64().unwrap();
    assert!((custo - 0.0009).abs() < 1e-9, "{custo}");
    let tudo = v.to_string();
    assert!(!tudo.contains("SEGREDO-DA-ALMA"), "a ALMA vazou");
    assert!(!tudo.contains(CHAVE), "a chave vazou");

    let (s, lista) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=calc", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(lista["execucoes"][0]["id"], id.as_str());
    let (_, vazia) = pedir(&app, Method::GET, "/api/v1/execucoes?bot=outro", None).await;
    assert_eq!(vazia["execucoes"], json!([]));
}

#[tokio::test]
async fn bot_sem_ferramentas_nao_ve_a_calculadora() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "mudo", "conta").await;
    let v = esperar(&app, &id, |e| e == "concluida").await;
    // O falso pediu a ferramenta; o bot não a tem, então o resultado é erro e o modelo responde.
    let msgs = v["mensagens"].as_array().unwrap();
    let r = msgs
        .iter()
        .find(|m| m["papel"] == "resultado_ferramenta")
        .unwrap();
    assert_eq!(r["erro"], true);
    assert!(r["partes"][0]["texto"]
        .as_str()
        .unwrap()
        .contains("desconhecida"));
}

#[tokio::test]
async fn aprovacao_pela_api() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "cuidadoso", "conta").await;
    let v = esperar(&app, &id, |e| e == "aguardando_aprovacao").await;
    assert_eq!(v["pendentes"][0]["nome"], "matematica.calcular");

    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true, "quem": "victor"})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let v = esperar(&app, &id, |e| e == "concluida").await;
    assert_eq!(v["resposta"], "Dá 403.");

    // Decidir de novo não vale.
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn cancelar_termina_rapido() {
    let (_d, app) = roteador().await;
    let id = executar(&app, "lerdo", "pensa devagar").await;
    esperar(&app, &id, |e| e == "rodando").await;
    let inicio = std::time::Instant::now();
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    esperar(&app, &id, |e| e == "cancelada").await;
    assert!(inicio.elapsed() < Duration::from_secs(2));
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/cancelar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn limites_do_pedido_so_apertam() {
    let (_d, app) = roteador().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/bots/calc/executar",
        Some(json!({"tarefa": "x", "limites": {"max_passos": 1}})),
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let id = v["execucao_id"].as_str().unwrap();
    let v = esperar(&app, id, |e| e == "falhou").await;
    assert_eq!(v["motivo_fim"], "limite_passos");
    assert_eq!(v["limites"]["max_passos"], 1);
}

#[tokio::test]
async fn cada_execucao_tem_seu_espaco() {
    let (d, _app) = roteador().await;
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(5),
        },
        Precos::default(),
        Registro::com_nativas(),
    )
    .com_espacos(d.path().join("espacos"));
    assert!(st
        .ferramentas
        .read()
        .unwrap()
        .perfil("arquivos.escrever")
        .is_some());
    assert_eq!(st.espacos, d.path().join("espacos"));
}
