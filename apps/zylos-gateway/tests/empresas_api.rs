//! `/api/v1/empresas`, `/personas` e `/enxame` contra um provedor falso nesta máquina.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

/// Responde conforme o pedido: plano do chefe, trabalho, juiz, debate ou votação.
async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let pedido = msgs.last().unwrap()["content"].as_str().unwrap_or_default().to_string();
            let texto = if pedido.contains("Quebre a meta") {
                json!([
                    {"titulo": "Pesquisar o tema", "cargo": "pesquisador"},
                    {"titulo": "Escrever o rascunho", "cargo": "redator", "depende_de": [0]},
                    {"titulo": "Revisar e publicar", "cargo": "revisor", "depende_de": [1], "precisa_aprovacao": true}
                ])
                .to_string()
            } else if pedido.contains("Você é o juiz. Pergunta") {
                "{\"escolha\": 2, \"motivo\": \"mais precisa\"}".to_string()
            } else if pedido.contains("juiz de um debate") {
                "Conclusão: os dois lados têm razão em parte.".to_string()
            } else if pedido.contains("Debate sobre") {
                "Meu argumento.".to_string()
            } else if let Some(l) = pedido.lines().find(|l| l.starts_with("Tarefa #")) {
                let dep = if pedido.contains("Resultado da tarefa") { " (com base no anterior)" } else { "" };
                format!("Feito: {l}{dep}")
            } else if c["model"] == "m2" {
                "400".to_string()
            } else {
                "403".to_string()
            };
            Json(json!({
                "choices": [{"message": {"content": texto}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 100, "completion_tokens": 10}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn montar() -> (tempfile::TempDir, ExecucoesState, Router) {
    let end = subir_falso().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{end}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    for (nome, modelo) in [
        ("editor", "m"),
        ("pesquisador", "m"),
        ("redator", "m"),
        ("revisor", "m"),
        ("outro", "m2"),
    ] {
        let b = d.path().join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            b.join("bot.toml"),
            format!("provedor = \"falso\"\nmodelo = \"{modelo}\"\n"),
        )
        .unwrap();
        std::fs::write(b.join("ALMA.md"), format!("Você é {nome}.")).unwrap();
    }
    let cfg = Config {
        pasta_bots: d.path().join("bots"),
        arquivo_chaves: d.path().join(".env"),
        provedores_extra: Some(d.path().join("provedores.toml")),
        tempo_limite: Duration::from_secs(30),
    };
    let precos = Precos::de_json(
        r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0},
                        "m2": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
    )
    .unwrap();
    let st = ExecucoesState::novo(cfg, precos, Registro::com_nativas())
        .com_espacos(d.path().join("espacos"))
        .com_empresas(d.path().join("empresas"));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));
    (d, st, app)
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

const REDACAO: &str = r#"
nome = "redacao"
missao = "Publicar um post técnico por semana"
orcamento_mensal_usd = 1.0

[[cargos]]
id = "editor"
titulo = "Editor-chefe"
bot = "editor"

[[cargos]]
id = "pesquisador"
titulo = "Pesquisador"
bot = "pesquisador"
chefe = "editor"

[[cargos]]
id = "redator"
titulo = "Redator"
bot = "redator"
chefe = "editor"

[[cargos]]
id = "revisor"
titulo = "Revisor"
bot = "revisor"
chefe = "editor"
"#;

#[tokio::test]
async fn meta_vira_tarefas_que_os_cargos_fazem_ate_a_aprovacao() {
    let (_d, _st, app) = montar().await;
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": REDACAO})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["bots_faltando"], json!([]));
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": REDACAO})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // O chefe quebra a meta em 3 tarefas encadeadas.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/redacao/metas",
        Some(json!({"texto": "post sobre Rust async"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let tarefas = v["tarefas"].as_array().unwrap();
    assert_eq!(tarefas.len(), 3);
    assert_eq!(tarefas[1]["depende_de"], json!([tarefas[0]["id"]]));

    // A redação espera a pesquisa.
    let id_red = tarefas[1]["id"].as_u64().unwrap();
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{id_red}/trabalhar"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // O pulso roda até não haver mais tarefa pronta.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/redacao/pulso",
        Some(json!({"ate_acabar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["trabalhadas"].as_array().unwrap().len(), 3, "{v}");
    assert_eq!(v["contagem"]["feita"], 2, "{v}");
    assert_eq!(v["contagem"]["aguardando"], 1, "{v}");

    let (_, q) = pedir(&app, Method::GET, "/api/v1/empresas/redacao/quadro", None).await;
    let red = q["tarefas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == id_red)
        .unwrap();
    assert!(
        red["resultado"]
            .as_str()
            .unwrap()
            .contains("com base no anterior"),
        "{red}"
    );
    assert!(red["custo_usd"].as_f64().unwrap() > 0.0);
    assert!(q["gastos"]["total"].as_f64().unwrap() > 0.0, "{q}");
    assert_eq!(q["organograma"]["filhos"].as_array().unwrap().len(), 3);

    // A publicação só conta depois da aprovação.
    let rev = tarefas[2]["id"].as_u64().unwrap();
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{rev}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["situacao"], "feita");
    let (s, _) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{rev}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn orcamento_do_cargo_corta() {
    let (_d, _st, app) = montar().await;
    let toml = REDACAO.replace(
        "id = \"redator\"\ntitulo = \"Redator\"",
        "id = \"redator\"\norcamento_mensal_usd = 0.0001\ntitulo = \"Redator\"",
    );
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": toml})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let mut ids = vec![];
    for t in ["um", "dois"] {
        let (s, v) = pedir(
            &app,
            Method::POST,
            "/api/v1/empresas/redacao/tarefas",
            Some(json!({"titulo": t, "cargo": "redator"})),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        ids.push(v["id"].as_u64().unwrap());
    }
    let (_, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{}/trabalhar", ids[0]),
        None,
    )
    .await;
    assert!(v["custo_usd"].as_f64().unwrap() > 0.0, "{v}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/redacao/tarefas/{}/trabalhar", ids[1]),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED, "{v}");
    assert!(
        v["detail"].as_str().unwrap_or_default().contains("redator"),
        "{v}"
    );

    // Empresa inválida não grava.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(
            json!({"nome": "x", "cargos": [{"id": "a", "titulo": "A", "bot": "a", "chefe": "b"}]}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
}

#[tokio::test]
async fn personas_votacao_e_debate() {
    let (d, _st, app) = montar().await;
    let (_, v) = pedir(&app, Method::GET, "/api/v1/personas", None).await;
    assert!(v["personas"].as_array().unwrap().len() >= 30);
    let (_, v) = pedir(&app, Method::GET, "/api/v1/personas/revisor-codigo", None).await;
    assert!(v["alma"].as_str().unwrap().contains("Revisor de código"));
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/personas/seo/instalar",
        Some(json!({"nome": "meu-seo", "provedor": "falso", "modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert!(d.path().join("bots/meu-seo/ALMA.md").exists());
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/personas/seo/instalar",
        Some(json!({"nome": "meu-seo", "provedor": "falso", "modelo": "m"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Maioria: dois dizem 403, um diz 400.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/votacao",
        Some(json!({"bots": ["redator", "outro", "revisor"], "pergunta": "Quanto é 17*23+12?"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["metodo"], "maioria");
    assert_eq!(v["vencedora"]["resposta"], "403");
    assert_eq!(v["vencedora"]["votos"], 2);

    // Juiz escolhe a 2ª.
    let (_, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/votacao",
        Some(json!({"bots": ["redator", "outro"], "pergunta": "Quanto?", "juiz": "editor"})),
    )
    .await;
    assert_eq!(v["metodo"], "juiz", "{v}");
    assert_eq!(v["vencedora"]["bot"], "outro");
    assert_eq!(v["vencedora"]["motivo"], "mais precisa");

    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/enxame/debate",
        Some(json!({
            "tema": "monolito ou microsserviços",
            "a": {"bot": "redator", "lado": "monolito"},
            "b": {"bot": "revisor", "lado": "microsserviços"},
            "juiz": "editor", "rodadas": 2
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["falas"].as_array().unwrap().len(), 4);
    assert!(v["conclusao"].as_str().unwrap().starts_with("Conclusão"));
}
