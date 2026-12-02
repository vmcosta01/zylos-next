//! Canais (F11): o bot responde no Telegram usando ferramenta, e a aprovação passa pelo
//! próprio canal. Telegram e provedor são servidores falsos nesta máquina.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Method, Request, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::canais_api::{telegram, Telegram};
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
            if ultima["role"] == "tool" {
                return Json(json!({
                    "choices": [{"message": {"content": format!("Dá {}.", ultima["content"].as_str().unwrap())}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 2}
                }));
            }
            Json(json!({
                "choices": [{"message": {"content": null, "tool_calls": [{
                    "id": "c1", "type": "function",
                    "function": {"name": "matematica__calcular", "arguments": "{\"expressao\":\"(17*23)+sqrt(144)\"}"}
                }]}, "finish_reason": "tool_calls"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 2}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn estado(d: &std::path::Path, end: &str) -> ExecucoesState {
    std::fs::write(
        d.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for (nome, toml) in [
        ("calc", "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n"),
        (
            "cuidadoso",
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n",
        ),
    ] {
        let b = d.join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("bot.toml"), toml).unwrap();
        std::fs::write(b.join("ALMA.md"), "Você calcula.").unwrap();
    }
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: Some(d.join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.join("espacos"))
}

#[derive(Clone, Default)]
struct FalsoTg {
    fila: Arc<Mutex<VecDeque<Value>>>,
    enviadas: Arc<Mutex<Vec<Value>>>,
}

async fn subir_telegram(tg: FalsoTg) -> String {
    let app = Router::new()
        .route(
            "/botTOKEN/getUpdates",
            get(|State(tg): State<FalsoTg>| async move {
                tokio::time::sleep(Duration::from_millis(30)).await;
                let v: Vec<Value> = tg.fila.lock().unwrap().drain(..).collect();
                Json(json!({"ok": true, "result": v}))
            }),
        )
        .route(
            "/botTOKEN/sendMessage",
            post(
                |State(tg): State<FalsoTg>, Json(c): Json<Value>| async move {
                    tg.enviadas.lock().unwrap().push(c);
                    Json(json!({"ok": true}))
                },
            ),
        )
        .route(
            "/botTOKEN/sendChatAction",
            post(|| async { Json(json!({"ok": true})) }),
        )
        .route(
            "/botTOKEN/answerCallbackQuery",
            post(|| async { Json(json!({"ok": true})) }),
        )
        .with_state(tg);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn msg(id: i64, chat: i64, texto: &str) -> Value {
    json!({"update_id": id, "message": {"chat": {"id": chat}, "from": {"id": 7}, "text": texto}})
}

async fn esperar_envio(tg: &FalsoTg, n: usize) -> Vec<Value> {
    for _ in 0..200 {
        let v = tg.enviadas.lock().unwrap().clone();
        if v.len() >= n {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!(
        "o bot não respondeu no Telegram: {:?}",
        tg.enviadas.lock().unwrap()
    );
}

#[tokio::test]
async fn responde_no_telegram_usando_ferramenta_e_aprova_pelo_botao() {
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path(), &end);
    let falso = FalsoTg::default();
    let api = subir_telegram(falso.clone()).await;
    falso
        .fila
        .lock()
        .unwrap()
        .push_back(msg(1, 99, "oi de quem não pode"));
    falso
        .fila
        .lock()
        .unwrap()
        .push_back(msg(2, 42, "Quanto é (17*23)+sqrt(144)?"));
    telegram(
        st.clone(),
        Telegram {
            token: "TOKEN".into(),
            bot: "calc".into(),
            chats: Some(vec![42]),
            api: api.clone(),
        },
    );
    let v = esperar_envio(&falso, 1).await;
    assert_eq!(v[0]["chat_id"], 42);
    assert_eq!(v[0]["text"], "Dá 403.");
    assert!(
        v.iter().all(|m| m["chat_id"] != 99),
        "chat não liberado não recebe nada"
    );

    // Outro bot (outro token, outro servidor), que pede aprovação: os botões chegam e o
    // clique decide.
    let falso = FalsoTg::default();
    let api = subir_telegram(falso.clone()).await;
    telegram(
        st.clone(),
        Telegram {
            token: "TOKEN".into(),
            bot: "cuidadoso".into(),
            chats: Some(vec![43]),
            api,
        },
    );
    falso
        .fila
        .lock()
        .unwrap()
        .push_back(msg(3, 43, "Faça a conta"));
    let v = esperar_envio(&falso, 1).await;
    let pedido = v[0].clone();
    assert!(
        pedido["text"]
            .as_str()
            .unwrap()
            .contains("matematica.calcular"),
        "{pedido}"
    );
    let dado = pedido["reply_markup"]["inline_keyboard"][0][0]["callback_data"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(dado.starts_with("sim:"));
    falso.fila.lock().unwrap().push_back(json!({
        "update_id": 4,
        "callback_query": {"id": "q1", "data": dado, "from": {"id": 7}, "message": {"chat": {"id": 43}}}
    }));
    let v = esperar_envio(&falso, 2).await;
    assert_eq!(v[1]["chat_id"], 43);
    assert_eq!(v[1]["text"], "Dá 403.");
}

async fn pedir(app: &Router, uri: &str, segredo: &str, corpo: Value) -> (StatusCode, Value) {
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(uri)
                .header("content-type", "application/json")
                .header("x-zylos-segredo", segredo)
                .body(Body::from(corpo.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let s = r.status();
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn webhook_com_aprovacao_por_mensagem() {
    std::env::set_var("ZYLOS_CANAIS_SEGREDO", "segredo-de-teste-123");
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(estado(d.path(), &end)))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let uri = "/api/v1/canais/webhook/cuidadoso";
    let (s, _) = pedir(
        &app,
        uri,
        "errado",
        json!({"conversa": "c1", "texto": "oi"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let seg = "segredo-de-teste-123";
    let (s, v) = pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "c1", "texto": "faça a conta"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["respostas"][0]["tipo"], "aprovacao", "{v}");
    let (_, v) = pedir(&app, uri, seg, json!({"conversa": "c1", "texto": "talvez"})).await;
    assert!(
        v["respostas"][0]["texto"].as_str().unwrap().contains("sim"),
        "{v}"
    );
    let (_, v) = pedir(&app, uri, seg, json!({"conversa": "c1", "texto": "sim"})).await;
    assert_eq!(v["respostas"][0]["texto"], "Dá 403.", "{v}");
    // Recusar também funciona e a conversa segue.
    let (_, v) = pedir(&app, uri, seg, json!({"conversa": "c1", "texto": "outra"})).await;
    assert_eq!(v["respostas"][0]["tipo"], "aprovacao", "{v}");
    let (_, v) = pedir(&app, uri, seg, json!({"conversa": "c1", "texto": "não"})).await;
    assert_eq!(v["respostas"][0]["tipo"], "texto", "{v}");
}

/// F31 31.5: o cartão de um projeto chega ao Telegram com um botão por opção, e tocar
/// num botão responde o cartão no projeto.
#[tokio::test]
async fn cartao_do_projeto_chega_ao_telegram_e_o_botao_responde() {
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path(), &end).com_empresas(d.path().join("empresas"));
    let falso = FalsoTg::default();
    let api = subir_telegram(falso.clone()).await;
    telegram(
        st.clone(),
        Telegram {
            token: "TOKEN".into(),
            bot: "calc".into(),
            chats: Some(vec![44]),
            api,
        },
    );
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let api_json = |m: Method, uri: &str, corpo: Option<Value>| {
        let app = app.clone();
        let uri = uri.to_string();
        async move {
            let mut b = Request::builder().method(m).uri(uri);
            let body = match corpo {
                Some(c) => {
                    b = b.header("content-type", "application/json");
                    Body::from(c.to_string())
                }
                None => Body::empty(),
            };
            let r = app.oneshot(b.body(body).unwrap()).await.unwrap();
            let s = r.status();
            let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
            (
                s,
                serde_json::from_slice::<Value>(&b).unwrap_or(Value::Null),
            )
        }
    };
    let (s, v) = api_json(
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": "nome = \"loja\"\nmissao = \"Vender\"\n\n[[cargos]]\nid = \"chefe\"\ntitulo = \"Chefe\"\nbot = \"calc\"\n"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, c) = api_json(
        Method::POST,
        "/api/v1/projetos/loja/cartoes",
        Some(json!({
            "pergunta": "Baixar o preço?",
            "opcoes": [
                {"rotulo": "Sim", "consequencia": "Vende mais."},
                {"rotulo": "Não", "consequencia": "Mantém a margem."}
            ],
            "recomendada": 1,
            "motivo": "a margem já é baixa"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");

    let v = esperar_envio(&falso, 1).await;
    assert_eq!(v[0]["chat_id"], 44);
    let texto = v[0]["text"].as_str().unwrap();
    assert!(texto.contains("Projeto loja: Baixar o preço?"), "{texto}");
    assert!(texto.contains("Recomendada: Não"), "{texto}");
    let teclado = &v[0]["reply_markup"]["inline_keyboard"];
    assert_eq!(teclado[1][0]["text"], "★ Não");
    let dado = teclado[0][0]["callback_data"].as_str().unwrap().to_string();

    falso.fila.lock().unwrap().push_back(json!({
        "update_id": 10,
        "callback_query": {"id": "q9", "data": dado, "from": {"id": 7}, "message": {"chat": {"id": 44}}}
    }));
    let v = esperar_envio(&falso, 2).await;
    assert_eq!(v[1]["text"], "Anotado no projeto loja: \"Sim\".");
    let (_, v) = api_json(Method::GET, "/api/v1/projetos/loja/cartoes", None).await;
    assert_eq!(v["cartoes"][0]["escolha"]["opcao"], 0, "{v}");

    // O mesmo botão de novo: o cartão já foi respondido.
    falso.fila.lock().unwrap().push_back(json!({
        "update_id": 11,
        "callback_query": {"id": "q10", "data": dado, "from": {"id": 7}, "message": {"chat": {"id": 44}}}
    }));
    let v = esperar_envio(&falso, 3).await;
    let t = v[2]["text"].as_str().unwrap();
    assert!(
        t.starts_with("Não deu:") && t.contains("já foi decidido"),
        "{t}"
    );
}
