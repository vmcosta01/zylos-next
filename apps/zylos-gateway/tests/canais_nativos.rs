//! Canais nativos e roteador (F25.1k): o Discord responde usando ferramenta, o WhatsApp
//! também, pedido sem assinatura não passa, e a queda simulada de um provedor não interrompe
//! a execução de um bot com `[modelos] rotear`. Discord, Meta e provedores são servidores
//! falsos nesta máquina.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{header, Method, Request, StatusCode};
use axum::routing::{patch, post};
use axum::{Json, Router};
use ed25519_dalek::{Signer, SigningKey};
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::Sha256;
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::canais_nativos::{chave_de_hex, Discord, Nativos, WhatsApp};
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Modelo que chama a calculadora e depois responde com o resultado.
async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let ultima = c["messages"].as_array().unwrap().last().unwrap().clone();
            if ultima["role"] == "tool" {
                return Json(json!({
                    "choices": [{"message": {"content": format!("Dá {}.", ultima["content"].as_str().unwrap().split("\nrecibo zylos: ").next().unwrap_or_default())}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 2}
                }));
            }
            let nome = c["tools"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["function"]["name"].as_str())
                .find(|n| n.ends_with("calcular"))
                .unwrap_or("matematica__calcular")
                .to_string();
            Json(json!({
                "choices": [{"message": {"content": null, "tool_calls": [{
                    "id": "c1", "type": "function",
                    "function": {"name": nome, "arguments": "{\"expressao\":\"17*23\"}"}
                }]}, "finish_reason": "tool_calls"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 2}
            }))
        }),
    );
    servir(app).await
}

/// Provedor fora do ar: sempre 503.
async fn subir_caido() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|| async { (StatusCode::SERVICE_UNAVAILABLE, "fora do ar") }),
    );
    servir(app).await
}

async fn servir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

type Recebidos = Arc<Mutex<Vec<(String, Value)>>>;

/// Discord e Graph falsos: guardam cada pedido (caminho, corpo).
async fn subir_destino() -> (String, Recebidos) {
    let r: Recebidos = Arc::default();
    async fn guardar(
        State(r): State<Recebidos>,
        uri: axum::http::Uri,
        Json(c): Json<Value>,
    ) -> Json<Value> {
        r.lock().unwrap().push((uri.path().to_string(), c));
        Json(json!({"id": "1"}))
    }
    let app = Router::new()
        .route("/webhooks/:app/:token/messages/@original", patch(guardar))
        .route("/webhooks/:app/:token", post(guardar))
        .route("/:numero/messages", post(guardar))
        .with_state(r.clone());
    (servir(app).await, r)
}

fn estado(d: &std::path::Path, provedores: &[(&str, &str)], nativos: Nativos) -> ExecucoesState {
    let mut toml = String::new();
    for (nome, end) in provedores {
        toml.push_str(&format!("[[provedor]]\nnome = \"{nome}\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n"));
    }
    std::fs::write(d.join("provedores.toml"), toml).unwrap();
    std::fs::write(d.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for (nome, toml) in [
        ("calc", "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n"),
        (
            "roteado",
            "provedor = \"caido\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[modelos]\nreserva = [\"falso/m\"]\nrotear = \"ordem\"\n",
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
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.join("espacos"))
    .com_canais_nativos(nativos)
    .com_vinculos(zylos_gateway::vinculos::em(d.join("vinculos.db")));
    // F15 15.8: as contas dos testes já estão vinculadas à pessoa do modo local.
    for (canal, usuario) in [("discord", "u7"), ("whatsapp", "5511999")] {
        let (c, _) = st
            .seguranca
            .vinculos
            .codigo(&zylos_gateway::identidade::Identidade::local())
            .unwrap();
        st.seguranca
            .vinculos
            .vincular(&c, canal, usuario)
            .unwrap()
            .unwrap();
    }
    st
}

fn app(st: ExecucoesState) -> Router {
    Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    )
}

async fn esperar(r: &Recebidos, n: usize) -> Vec<(String, Value)> {
    for _ in 0..400 {
        let v = r.lock().unwrap().clone();
        if v.len() >= n {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("nada chegou: {:?}", r.lock().unwrap());
}

async fn enviar(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let r = app.clone().oneshot(req).await.unwrap();
    let s = r.status();
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn discord_responde_usando_ferramenta() {
    let modelo = subir_modelo().await;
    let (destino, recebidos) = subir_destino().await;
    let k = SigningKey::from_bytes(&[9u8; 32]);
    let dc = Discord {
        chave_publica: chave_de_hex(&hex::encode(k.verifying_key().to_bytes())).unwrap(),
        app_id: "app1".into(),
        bot: "calc".into(),
        usuarios: Some(["u7".to_string()].into()),
        api: destino.clone(),
        token_bot: None,
    };
    let d = tempfile::tempdir().unwrap();
    let app = app(estado(
        d.path(),
        &[("falso", &modelo)],
        Nativos::novo(Some(dc), None),
    ));

    let assinado = |corpo: &Value, ts: i64| {
        let c = corpo.to_string();
        let mut msg = ts.to_string().into_bytes();
        msg.extend_from_slice(c.as_bytes());
        Request::builder()
            .method(Method::POST)
            .uri("/api/v1/canais/discord")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-signature-timestamp", ts.to_string())
            .header("x-signature-ed25519", hex::encode(k.sign(&msg).to_bytes()))
            .body(Body::from(c))
            .unwrap()
    };
    let agora = chrono::Utc::now().timestamp();

    // PING assinado → PONG.
    let (s, v) = enviar(&app, assinado(&json!({"type": 1}), agora)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["type"], 1);

    // Sem assinatura, assinatura de outro corpo e pedido velho: 401.
    let sem = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/canais/discord")
        .body(Body::from("{\"type\":1}"))
        .unwrap();
    assert_eq!(enviar(&app, sem).await.0, StatusCode::UNAUTHORIZED);
    let mut trocado = assinado(&json!({"type": 1}), agora);
    *trocado.body_mut() = Body::from("{\"type\":2}");
    assert_eq!(enviar(&app, trocado).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        enviar(&app, assinado(&json!({"type": 1}), agora - 3600))
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );

    // Quem não está na lista recebe aviso só para ele, sem rodar nada.
    let comando = |quem: &str| {
        json!({
            "type": 2, "token": "tok1", "channel_id": "c1",
            "member": {"user": {"id": quem}},
            "data": {"name": "zylos", "options": [{"name": "texto", "value": "Quanto é 17*23?"}]}
        })
    };
    let (_, v) = enviar(&app, assinado(&comando("intruso"), agora)).await;
    assert_eq!(v["type"], 4);
    assert_eq!(v["data"]["flags"], 64);

    // Comando de barra: "pensando" na hora, e a resposta com a ferramenta edita a mensagem.
    let (s, v) = enviar(&app, assinado(&comando("u7"), agora)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["type"], 5);
    let r = esperar(&recebidos, 1).await;
    assert_eq!(r[0].0, "/webhooks/app1/tok1/messages/@original");
    assert_eq!(r[0].1["content"], "Dá 391.", "{r:?}");
}

#[tokio::test]
async fn whatsapp_verifica_e_responde_usando_ferramenta() {
    let modelo = subir_modelo().await;
    let (destino, recebidos) = subir_destino().await;
    let wa = WhatsApp {
        token: "tok-wa".into(),
        segredo_app: "segredo-do-app".into(),
        verificar: "verifica-123".into(),
        bot: "calc".into(),
        numeros: None,
        api: destino,
    };
    let d = tempfile::tempdir().unwrap();
    let app = app(estado(
        d.path(),
        &[("falso", &modelo)],
        Nativos::novo(None, Some(wa)),
    ));

    // Verificação do webhook.
    let get = |token: &str| {
        Request::builder()
            .uri(format!("/api/v1/canais/whatsapp?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=42"))
            .body(Body::empty())
            .unwrap()
    };
    let r = app.clone().oneshot(get("verifica-123")).await.unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let b = axum::body::to_bytes(r.into_body(), 1024).await.unwrap();
    assert_eq!(&b[..], b"42");
    assert_eq!(enviar(&app, get("errado")).await.0, StatusCode::FORBIDDEN);

    let corpo = json!({"entry": [{"changes": [{"value": {
        "metadata": {"phone_number_id": "555"},
        "messages": [{"id": "wamid.1", "from": "5511999", "type": "text", "text": {"body": "Quanto é 17*23?"}}]
    }}]}]})
    .to_string();
    let post = |assinatura: String| {
        Request::builder()
            .method(Method::POST)
            .uri("/api/v1/canais/whatsapp")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-hub-signature-256", assinatura)
            .body(Body::from(corpo.clone()))
            .unwrap()
    };
    assert_eq!(
        enviar(&app, post("sha256=00".into())).await.0,
        StatusCode::UNAUTHORIZED
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(b"segredo-do-app").unwrap();
    mac.update(corpo.as_bytes());
    let sig = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    assert_eq!(enviar(&app, post(sig.clone())).await.0, StatusCode::OK);
    // A Meta reenvia: a mesma mensagem não roda duas vezes.
    assert_eq!(enviar(&app, post(sig)).await.0, StatusCode::OK);

    let r = esperar(&recebidos, 1).await;
    assert_eq!(r[0].0, "/555/messages");
    assert_eq!(r[0].1["to"], "5511999");
    assert_eq!(r[0].1["text"]["body"], "Dá 391.");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(recebidos.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn queda_de_provedor_nao_interrompe_com_roteador() {
    let modelo = subir_modelo().await;
    let caido = subir_caido().await;
    let d = tempfile::tempdir().unwrap();
    let app = app(estado(
        d.path(),
        &[("falso", &modelo), ("caido", &caido)],
        Nativos::default(),
    ));
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/bots/roteado/executar")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"tarefa": "Quanto é 17*23?"}).to_string()))
        .unwrap();
    let (s, v) = enviar(&app, req).await;
    assert!(s.is_success(), "{s} {v}");
    let id = v["execucao_id"].as_str().unwrap().to_string();
    let mut e = Value::Null;
    for _ in 0..400 {
        if e["estado"] == "concluida" || e["estado"] == "falhou" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
        let r = Request::builder()
            .uri(format!("/api/v1/execucoes/{id}"))
            .body(Body::empty())
            .unwrap();
        e = enviar(&app, r).await.1;
    }
    assert_eq!(e["estado"], "concluida", "{e}");
    assert_eq!(e["resposta"], "Dá 391.");

    // A telemetria mostra o provedor que caiu e o que respondeu.
    let r = Request::builder()
        .uri("/api/v1/modelos/telemetria")
        .body(Body::empty())
        .unwrap();
    let (s, t) = enviar(&app, r).await;
    assert_eq!(s, StatusCode::OK, "{t}");
    let modelos = t["modelos"].as_array().unwrap();
    let achar = |p: &str| {
        modelos
            .iter()
            .find(|m| m["modelo"].as_str().unwrap_or("").starts_with(p))
            .unwrap_or_else(|| panic!("sem {p}: {t}"))
            .clone()
    };
    assert!(achar("caido")["quedas"].as_u64().unwrap() >= 1, "{t}");
    assert!(achar("falso")["respostas"].as_u64().unwrap() >= 1, "{t}");
}
