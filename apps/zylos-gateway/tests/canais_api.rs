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
use zylos_gateway::canais_api::{receber, telegram, Telegram};
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// O resultado da ferramenta sem a linha do recibo (F35.1), como o modelo falso o repete.
fn sem_recibo(t: &str) -> &str {
    t.split("\nrecibo zylos: ").next().unwrap_or(t)
}

async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
            if ultima["role"] == "tool" {
                return Json(json!({
                    "choices": [{"message": {"content": format!("Dá {}.", sem_recibo(ultima["content"].as_str().unwrap()))}, "finish_reason": "stop"}],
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
    .com_vinculos(zylos_gateway::vinculos::em(d.join("vinculos.db")))
}

/// Um código de vínculo da pessoa do modo local (F15 15.8).
fn codigo(st: &ExecucoesState) -> String {
    st.seguranca
        .vinculos
        .codigo(&zylos_gateway::identidade::Identidade::local())
        .unwrap()
        .0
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
            // 106.2: nenhuma mensagem sai com prévia de link.
            for m in &v {
                assert_eq!(m["link_preview_options"]["is_disabled"], true, "{m}");
            }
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
    // Sem vínculo, nada roda: a resposta explica como vincular.
    let v = esperar_envio(&falso, 1).await;
    assert_eq!(v[0]["chat_id"], 42);
    assert!(
        v[0]["text"].as_str().unwrap().contains("/vincular"),
        "{v:?}"
    );
    falso
        .fila
        .lock()
        .unwrap()
        .push_back(msg(3, 42, "/vincular ERRADO99"));
    let v = esperar_envio(&falso, 2).await;
    assert!(v[1]["text"].as_str().unwrap().contains("errado"), "{v:?}");
    let c = codigo(&st);
    falso
        .fila
        .lock()
        .unwrap()
        .push_back(msg(4, 42, &format!("/vincular {c}")));
    let v = esperar_envio(&falso, 3).await;
    assert!(
        v[2]["text"].as_str().unwrap().contains("local:dono"),
        "{v:?}"
    );
    falso
        .fila
        .lock()
        .unwrap()
        .push_back(msg(5, 42, "Quanto é (17*23)+sqrt(144)?"));
    let v = esperar_envio(&falso, 4).await;
    assert_eq!(v[3]["text"], "Dá 403.");
    // F61.3: a resposta final leva o botão "✓ Lida"; apertar tira a marca de não lida.
    let dado = v[3]["reply_markup"]["inline_keyboard"][0][0]["callback_data"]
        .as_str()
        .expect("botão Lida na resposta final")
        .to_string();
    assert!(dado.starts_with("lida:"), "{dado}");
    let id = dado.trim_start_matches("lida:").to_string();
    // O Telegram falso anota o envio antes de responder; a marca de entregue vem depois da resposta.
    for _ in 0..200 {
        if zylos_gateway::nao_lidas::a_entregar_na_conversa("telegram", "42").is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(
        zylos_gateway::nao_lidas::a_entregar_na_conversa("telegram", "42").is_none(),
        "entregue: o entregador não manda de novo"
    );
    let botao = |n: i64| json!({"update_id": n, "callback_query": {"id": format!("q{n}"), "data": dado, "from": {"id": 7}, "message": {"chat": {"id": 42}}}});
    falso.fila.lock().unwrap().push_back(botao(50));
    let v = esperar_envio(&falso, 5).await;
    assert_eq!(v[4]["text"], "Marcada como lida.", "{v:?}");
    falso.fila.lock().unwrap().push_back(botao(51));
    let v = esperar_envio(&falso, 6).await;
    assert_eq!(
        v[5]["text"], "Nada a marcar: já estava lida ou não é sua.",
        "{v:?}"
    );
    assert!(!id.is_empty());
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
        .push_back(msg(6, 43, "Faça a conta"));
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
    let clique = |id: i64, de: i64| {
        json!({
            "update_id": id,
            "callback_query": {"id": format!("q{id}"), "data": dado, "from": {"id": de}, "message": {"chat": {"id": 43}}}
        })
    };
    // Outra pessoa no mesmo chat, sem vínculo, aperta o botão: não decide.
    falso.fila.lock().unwrap().push_back(clique(7, 8));
    let v = esperar_envio(&falso, 2).await;
    assert!(
        v[1]["text"].as_str().unwrap().contains("/vincular"),
        "{v:?}"
    );
    // A pessoa vinculada aperta: decide, como `local:dono`.
    falso.fila.lock().unwrap().push_back(clique(8, 7));
    let v = esperar_envio(&falso, 3).await;
    assert_eq!(v[2]["chat_id"], 43);
    assert_eq!(v[2]["text"], "Dá 403.");
    // O botão leva o id do pedido (72.14); a execução é a única que este bot tem.
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/execucoes?bot=cuidadoso")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let b = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    let lista: Value = serde_json::from_slice(&b).unwrap();
    let id = lista["execucoes"][0]["id"].as_str().unwrap();
    let r = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/execucoes/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let b = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    let corpo = String::from_utf8_lossy(&b);
    assert!(corpo.contains("local:dono"), "quem decidiu fica registrado");
    assert!(!corpo.contains("telegram:7"), "{corpo}");
    // O mesmo botão de novo (mensagem antiga): já não decide nada.
    falso.fila.lock().unwrap().push_back(clique(9, 7));
    let v = esperar_envio(&falso, 4).await;
    assert!(
        v[3]["text"]
            .as_str()
            .unwrap()
            .contains("pedido que já passou"),
        "{v:?}"
    );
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
    let st = estado(d.path(), &end);
    let c = codigo(&st);
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st))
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
    let (_, v) = pedir(&app, uri, seg, json!({"conversa": "c1", "texto": "oi"})).await;
    assert!(
        v["respostas"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("/vincular"),
        "{v}"
    );
    let (_, v) = pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "c1", "texto": format!("/vincular {c}")}),
    )
    .await;
    assert!(
        v["respostas"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("local:dono"),
        "{v}"
    );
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

/// F34.15: o webhook que se diz `telegram` não alcança a conversa (nem a aprovação) do
/// Telegram de verdade, nem herda o vínculo dela.
#[tokio::test]
async fn webhook_nao_se_passa_pelo_telegram() {
    std::env::set_var("ZYLOS_CANAIS_SEGREDO", "segredo-de-teste-123");
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path(), &end);
    let vincular = format!("/vincular {}", codigo(&st));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let no_telegram = |texto: String| {
        let st = st.clone();
        async move { receber(&st, "telegram", "c1", "cuidadoso", "7", &texto).await }
    };
    no_telegram(vincular).await;
    let r = json!(no_telegram("faça a conta".into()).await);
    assert_eq!(r[0]["tipo"], "aprovacao", "{r}");

    let uri = "/api/v1/canais/webhook/cuidadoso";
    let seg = "segredo-de-teste-123";
    let (_, v) = pedir(
        &app,
        uri,
        seg,
        json!({"canal": "telegram", "conversa": "c1", "quem": "7", "texto": "sim"}),
    )
    .await;
    assert!(
        v["respostas"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("/vincular"),
        "{v}"
    );
    let r = json!(no_telegram("sim".into()).await);
    assert_eq!(r[0]["texto"], "Dá 403.", "a aprovação continuava à espera");

    let (s, _) = pedir(
        &app,
        uri,
        seg,
        json!({"canal": "x".repeat(33), "conversa": "c1", "texto": "oi"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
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

/// F31 31.6: com a pessoa fora, o que esperou no projeto vira um resumo no Telegram
/// depois que os avisos param de chegar, e o mesmo aviso não vai duas vezes.
#[tokio::test]
async fn resumo_de_quem_esta_fora_vai_para_o_telegram() {
    std::env::set_var("ZYLOS_RESUMO_QUIETO_MIN", "10");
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
            chats: Some(vec![45]),
            api,
        },
    );
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/empresas")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"toml": "nome = \"obra\"\nmissao = \"x\"\n\n[[cargos]]\nid = \"chefe\"\ntitulo = \"Chefe\"\nbot = \"fantasma\"\n"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::CREATED);
    // Um despertar vencido de um coordenador sem bot gera um aviso de falha.
    std::fs::write(
        d.path().join("empresas/obra/agenda.json"),
        json!({"proximo_id": 1, "despertares": [{
            "id": 1, "quando": "2026-01-01T00:00:00Z", "motivo": "medir a parede", "dono": "voce",
            "criado_em": "2026-01-01T00:00:00Z"
        }]})
        .to_string(),
    )
    .unwrap();
    let agora = chrono::Utc::now();
    zylos_gateway::coordenador::relogio(&st, agora).await;
    let avisos = d.path().join("empresas/obra/avisos.json");
    for _ in 0..200 {
        if std::fs::read_to_string(&avisos).is_ok_and(|a| a.contains("medir a parede")) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    // Ainda não ficou quieto: nada no Telegram.
    zylos_gateway::coordenador::relogio(&st, agora).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(falso.enviadas.lock().unwrap().is_empty());
    // Dez minutos sem aviso novo: o resumo vai.
    let depois = agora + chrono::Duration::minutes(11);
    zylos_gateway::coordenador::relogio(&st, depois).await;
    let v = esperar_envio(&falso, 1).await;
    let t = v[0]["text"].as_str().unwrap();
    assert_eq!(v[0]["chat_id"], 45);
    assert!(t.starts_with("Projeto obra"), "{t}");
    assert!(t.contains("medir a parede"), "{t}");
    // E não repete.
    zylos_gateway::coordenador::relogio(&st, depois).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(falso.enviadas.lock().unwrap().len(), 1);
}

/// F35.10: a segunda mensagem chega 0,3 s depois da primeira, enquanto o modelo ainda pensa
/// nela. A primeira é cancelada sem responder; a segunda responde já vendo as duas. Com 5 ms, a
/// primeira ainda está sendo preparada (defeito 117).
#[tokio::test]
async fn mensagem_nova_cancela_a_anterior_e_sai_uma_resposta_so() {
    std::env::set_var("ZYLOS_CANAIS_SEGREDO", "segredo-de-teste-123");
    let modelo = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let usuarios: Vec<String> = msgs
                .iter()
                .filter(|m| m["role"] == "user")
                .map(|m| m["content"].to_string())
                .collect();
            let tem_segunda = usuarios.iter().any(|u| u.contains("segunda"));
            if !tem_segunda {
                // A primeira demora: dá tempo de a segunda chegar.
                tokio::time::sleep(Duration::from_secs(8)).await;
            }
            Json(json!({
                "choices": [{"message": {"content": format!("vi {} mensagens", usuarios.len())}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 2}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, modelo).await.unwrap() });
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path(), &end);
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let uri = "/api/v1/canais/webhook/calc";
    let seg = "segredo-de-teste-123";
    for (conversa, intervalo) in [("p1", 300), ("p2", 5)] {
        let c = codigo(&st);
        pedir(
            &app,
            uri,
            seg,
            json!({"conversa": conversa, "texto": format!("/vincular {c}")}),
        )
        .await;
        let inicio = std::time::Instant::now();
        let app1 = app.clone();
        let primeira = tokio::spawn(async move {
            pedir(
                &app1,
                uri,
                seg,
                json!({"conversa": conversa, "texto": "primeira: me ajude"}),
            )
            .await
        });
        tokio::time::sleep(Duration::from_millis(intervalo)).await;
        let (_, v2) = pedir(
            &app,
            uri,
            seg,
            json!({"conversa": conversa, "texto": "segunda: na verdade, outra coisa"}),
        )
        .await;
        let (_, v1) = primeira.await.unwrap();
        assert_eq!(
            v1["respostas"],
            json!([]),
            "a primeira não deve responder: {v1}"
        );
        assert_eq!(v2["respostas"].as_array().unwrap().len(), 1, "{v2}");
        assert_eq!(v2["respostas"][0]["texto"], "vi 2 mensagens", "{v2}");
        assert!(
            inicio.elapsed() < Duration::from_secs(5),
            "a segunda esperou a primeira terminar: {:?}",
            inicio.elapsed()
        );
    }
    // Um pedido com barra depois de uma mensagem comum não se cancela sozinho.
    let barra = json!({"conversa": "p2", "texto": "/plano segunda etapa"});
    let (_, v) = pedir(&app, uri, seg, barra).await;
    let resposta = v["respostas"][0]["texto"].as_str().unwrap_or_default();
    assert!(resposta.starts_with("vi "), "{v}");
}

/// F61.15: `/acordar pc` no canal e `POST /api/v1/acordar` mandam o pacote mágico ao
/// computador configurado; nome desconhecido não manda nada.
#[tokio::test]
async fn acordar_o_pc_pelo_canal_e_pela_api() {
    std::env::set_var("ZYLOS_CANAIS_SEGREDO", "segredo-de-teste-123");
    let udp = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let porta = udp.local_addr().unwrap().port();
    std::env::set_var(
        "ZYLOS_ACORDAR",
        format!("pc=AA:BB:CC:DD:EE:FF@127.0.0.1:{porta}"),
    );
    let end = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path(), &end);
    let c = codigo(&st);
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let (uri, seg) = ("/api/v1/canais/webhook/calc", "segredo-de-teste-123");
    let texto = |v: &Value| {
        v["respostas"][0]["texto"]
            .as_str()
            .unwrap_or("")
            .to_string()
    };
    // Sem vínculo, nada é mandado.
    let (_, v) = pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "w1", "texto": "/acordar pc"}),
    )
    .await;
    assert!(texto(&v).contains("/vincular"), "{v}");
    pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "w1", "texto": format!("/vincular {c}")}),
    )
    .await;
    let (_, v) = pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "w1", "texto": "/acordar outro"}),
    )
    .await;
    assert!(texto(&v).contains("Não conheço"), "{v}");
    assert!(texto(&v).contains("pc"), "{v}");
    let (_, v) = pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "w1", "texto": "/acordar"}),
    )
    .await;
    assert!(texto(&v).contains("Configurados: pc"), "{v}");
    let mut buf = [0u8; 200];
    assert!(
        tokio::time::timeout(Duration::from_millis(200), udp.recv(&mut buf))
            .await
            .is_err(),
        "nome desconhecido não pode mandar pacote"
    );
    let (_, v) = pedir(
        &app,
        uri,
        seg,
        json!({"conversa": "w1", "texto": "/acordar pc"}),
    )
    .await;
    assert!(texto(&v).contains("enviado"), "{v}");
    let n = tokio::time::timeout(Duration::from_secs(2), udp.recv(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(n, 102);
    assert_eq!(&buf[..6], &[0xFF; 6]);
    assert_eq!(&buf[6..12], &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    // Pela API.
    let (s, v) = pedir(&app, "/api/v1/acordar", "", json!({"alvo": "pc"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["enviado"], true);
    let (s, _) = pedir(&app, "/api/v1/acordar", "", json!({"alvo": "nada"})).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/acordar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let b = axum::body::to_bytes(r.into_body(), 1 << 16).await.unwrap();
    let v: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(v["alvos"], json!(["pc"]));
}

/// F89.12: "anota isso" no Telegram vai para o caderno sem chamar modelo, e a mesma mensagem
/// entregue de novo pelo Telegram não anota duas vezes.
#[tokio::test]
async fn anota_isso_no_telegram_vai_para_o_caderno_uma_vez() {
    let d = tempfile::tempdir().unwrap();
    // Não há modelo neste endereço: se o recado fosse para o bot, a resposta seria um erro.
    let st = estado(d.path(), "http://127.0.0.1:9").com_cadernos(d.path().join("cerebro"));
    let falso = FalsoTg::default();
    let api = subir_telegram(falso.clone()).await;
    telegram(
        st.clone(),
        Telegram {
            token: "TOKEN".into(),
            bot: "calc".into(),
            chats: Some(vec![46]),
            api,
        },
    );
    let mandar = |m: Value| falso.fila.lock().unwrap().push_back(m);
    mandar(msg(1, 46, &format!("/vincular {}", codigo(&st))));
    esperar_envio(&falso, 1).await;

    let recado = msg(2, 46, "anota aí: trocar o toner da impressora");
    mandar(recado.clone());
    let v = esperar_envio(&falso, 2).await;
    let texto = v[1]["text"].as_str().unwrap();
    assert!(texto.contains("caixa de entrada"), "{texto}");

    mandar(recado);
    // A resposta a uma mensagem: "isso" é o texto respondido.
    mandar(json!({"update_id": 3, "message": {
        "chat": {"id": 46}, "from": {"id": 7}, "text": "anota isso",
        "reply_to_message": {"text": "o fornecedor do café mudou"},
    }}));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    let mut textos = Vec::new();
    for _ in 0..200 {
        let pedido = Request::builder()
            .uri("/api/v1/cerebro/caixa")
            .body(Body::empty())
            .unwrap();
        let r = app.clone().oneshot(pedido).await.unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let caixa: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
        textos = caixa
            .iter()
            .map(|r| r["texto"].as_str().unwrap().to_string())
            .collect();
        if textos.len() > 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    textos.sort();
    assert_eq!(
        textos,
        ["o fornecedor do café mudou", "trocar o toner da impressora"]
    );
}

/// F39.39/F39.40: o padrão de uma conversa de canal muda o modelo dela, o conflito é recusado ao
/// salvar e a tela mostra de onde veio o valor.
#[tokio::test]
async fn padrao_do_canal_troca_o_modelo_e_conflito_nao_salva() {
    std::env::set_var("ZYLOS_CANAIS_SEGREDO", "segredo-de-teste-123");
    let modelo = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            Json(json!({
                "choices": [{"message": {"content": format!("sou {}", c["model"])}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 2}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, modelo).await.unwrap() });
    let d = tempfile::tempdir().unwrap();
    let st = estado(d.path(), &end);
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    // Só esta conversa: os outros testes dividem a pasta de dados.
    let conversa = format!("padrao-{}", std::process::id());
    let canal = format!("webhook:{conversa}");
    let salvar = |modelo: Option<&str>, raciocinio: Option<&str>| {
        let corpo =
            json!({"camada": "canal", "nome": canal, "modelo": modelo, "raciocinio": raciocinio});
        let pedido = Request::builder()
            .method(Method::PUT)
            .uri("/api/v1/configuracao")
            .header("content-type", "application/json")
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let app = app.clone();
        async move {
            let r = app.oneshot(pedido).await.unwrap();
            let s = r.status();
            let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
            (s, String::from_utf8_lossy(&b).into_owned())
        }
    };
    for (modelo, raciocinio, motivo) in [
        (Some("sumido/x"), None, "sumido/x não pode ser usado"),
        (None, Some("turbo"), "muito_alto"),
    ] {
        let (s, corpo) = salvar(modelo, raciocinio).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{corpo}");
        assert!(corpo.contains(motivo), "{corpo}");
    }
    let (s, corpo) = salvar(Some("falso/do-canal"), None).await;
    assert_eq!(s, StatusCode::OK, "{corpo}");

    let (uri, seg) = ("/api/v1/canais/webhook/calc", "segredo-de-teste-123");
    let vincular = format!("/vincular {}", codigo(&st));
    pedir(
        &app,
        uri,
        seg,
        json!({"conversa": conversa, "texto": vincular}),
    )
    .await;
    let oi = json!({"conversa": conversa, "texto": "qual é o seu modelo?"});
    let (_, v) = pedir(&app, uri, seg, oi.clone()).await;
    assert_eq!(v["respostas"][0]["texto"], "sou \"do-canal\"", "{v}");

    let pedido = Request::builder()
        .uri(format!("/api/v1/configuracao?bot=calc&canal={canal}"))
        .body(Body::empty())
        .unwrap();
    let r = app.clone().oneshot(pedido).await.unwrap();
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    let v: Value = serde_json::from_slice(&b).unwrap();
    let origem = &v["bots"][0]["origem"]["modelo"];
    assert_eq!(origem["valor"], "falso/do-canal", "{v}");
    assert_eq!(origem["camada"], "canal", "{v}");

    // Sem modelo nem raciocínio, o padrão sai e a conversa volta ao modelo do bot.
    let (s, corpo) = salvar(None, None).await;
    assert_eq!(s, StatusCode::OK, "{corpo}");
    let (_, v) = pedir(&app, uri, seg, oi).await;
    assert_eq!(v["respostas"][0]["texto"], "sou \"m\"", "{v}");
}
