//! `POST /api/v1/projetos` (31.13): o formulário cria o projeto e instala os bots que faltam.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn montar() -> (tempfile::TempDir, Router) {
    let d = tempfile::tempdir().unwrap();
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(5),
    };
    let precos = Precos::de_json(r#"{"modelos": {}}"#).unwrap();
    let st = ExecucoesState::novo(cfg, precos, Registro::com_nativas())
        .com_espacos(d.path().join("espacos"))
        .com_empresas(d.path().join("empresas"));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    (d, app)
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn cria_o_projeto_e_instala_a_equipe() {
    let (d, app) = montar();
    let corpo = json!({
        "titulo": "Ação de Cobrança",
        "objetivo": "Receber o que devem",
        "equipe": ["pesquisador", "pesquisador"],
    });
    let (s, v) = pedir(&app, Method::POST, "/api/v1/projetos", Some(corpo.clone())).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(
        v,
        json!({"nome": "acao-de-cobranca", "bots_criados": ["gerente-projetos", "pesquisador"]})
    );
    for bot in ["gerente-projetos", "pesquisador"] {
        assert!(d.path().join("bots").join(bot).join("bot.toml").is_file());
    }
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos/acao-de-cobranca", None).await;
    assert_eq!(v["coordenador"], "gerente-projetos");
    assert_eq!(v["projeto"]["missao"], "Receber o que devem");
    let (_, lista) = pedir(&app, Method::GET, "/api/v1/projetos", None).await;
    assert!(
        lista.to_string().contains("Ação de Cobrança"),
        "a lista leva o nome como a pessoa escreveu: {lista}"
    );
    let cargos = v["projeto"]["cargos"].as_array().unwrap();
    assert_eq!(cargos.len(), 2);
    assert_eq!(cargos[0]["id"], "coordenador");
    assert_eq!(cargos[1]["chefe"], "coordenador");

    let (s, _) = pedir(&app, Method::POST, "/api/v1/projetos", Some(corpo)).await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn pedido_errado_nao_cria_nada() {
    let (d, app) = montar();
    for corpo in [
        json!({"titulo": "!!!", "objetivo": "x"}),
        json!({"titulo": "Site", "objetivo": " "}),
        json!({"titulo": "Site", "objetivo": "x", "equipe": ["../fora"]}),
        json!({"titulo": "Site", "objetivo": "x", "equipe": ["ninguem"]}),
        json!({"titulo": "Site", "objetivo": "x", "pastas": ["/nao/existe"]}),
        json!({"titulo": "Site", "objetivo": "x", "orcamento_mensal_usd": -1}),
    ] {
        let (s, v) = pedir(&app, Method::POST, "/api/v1/projetos", Some(corpo.clone())).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{corpo}: {v}");
    }
    assert!(!d.path().join("bots").exists());
    let (_, v) = pedir(&app, Method::GET, "/api/v1/projetos", None).await;
    assert_eq!(v, json!({"projetos": []}));
}

#[tokio::test]
async fn sem_modelo_padrao_o_chat_diz_o_que_falta() {
    // Defeito 223: só "HTTP 422" não diz a quem não programa o que fazer.
    let (_d, app) = montar();
    let corpo = json!({"titulo": "Site", "objetivo": "Vender"});
    let (s, v) = pedir(&app, Method::POST, "/api/v1/projetos", Some(corpo)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let uri = "/api/v1/projetos/site/chat";
    let (s, v) = pedir(&app, Method::POST, uri, Some(json!({"texto": "oi"}))).await;
    assert!(s.is_success(), "{v}");
    let mut chat = String::new();
    for _ in 0..200 {
        chat = pedir(&app, Method::GET, uri, None).await.1.to_string();
        if chat.contains("Pedido não atendido") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        chat.contains(
            "O coordenador não começou: falta escolher o modelo de IA que os bots usam. \
             Abra Preferências, escolha um em Modelo padrão e tente de novo."
        ),
        "{chat}"
    );
    // O pedido é tentado três vezes; a pessoa lê o motivo uma vez só e o fim.
    assert!(chat.contains("Pedido não atendido"), "{chat}");
    assert_eq!(
        chat.matches("O coordenador não começou").count(),
        1,
        "{chat}"
    );
}
