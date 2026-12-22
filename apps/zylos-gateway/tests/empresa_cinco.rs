//! Aceite do F25.1h: uma empresa de 5 agentes, montada pelo catálogo ("contratar" num
//! clique), cumpre a meta da semana dentro do orçamento, sem intervenção além da aprovação,
//! e o relatório semanal mostra isso.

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

async fn subir_falso() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let pedido = msgs.last().unwrap()["content"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let texto = if pedido.contains("Quebre a meta") {
                json!([
                    {"titulo": "Levantar 3 fontes sobre energia solar", "cargo": "pesquisador"},
                    {"titulo": "Escrever o post", "cargo": "redator", "depende_de": [0]},
                    {"titulo": "Revisar o post", "cargo": "revisor", "depende_de": [1], "precisa_aprovacao": true},
                    {"titulo": "Adaptar para as redes", "cargo": "social-media", "depende_de": [2]}
                ])
                .to_string()
            } else if let Some(l) = pedido.lines().find(|l| l.starts_with("Tarefa #")) {
                format!("Feito: {l}")
            } else {
                "ok".to_string()
            };
            Json(json!({
                "choices": [{"message": {"content": texto}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 400, "completion_tokens": 60}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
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
async fn empresa_de_cinco_agentes_cumpre_a_meta_da_semana() {
    let end = subir_falso().await;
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
        Precos::de_json(
            r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
        )
        .unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.path().join("espacos"))
    .com_empresas(d.path().join("empresas"));
    let app = Router::new()
        .nest("/api/v1", create_execucoes_router(st.clone()))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ));

    // A empresa nasce com o diretor-geral, instalado do catálogo com o modelo padrão.
    let toml = "nome = \"blog\"\nmissao = \"Um post por semana\"\norcamento_mensal_usd = 0.5\n\n[[cargos]]\nid = \"ceo\"\ntitulo = \"Diretor-geral\"\nbot = \"ceo\"\n";
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({"toml": toml})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/personas/ceo/instalar",
        Some(json!({"provedor": "padrao"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    // Quatro contratações num clique cada: bot e cargo, abaixo do diretor.
    for (persona, cargo) in [
        ("pesquisador", None),
        ("redator", None),
        ("revisor-texto", Some("revisor")),
        ("social-media", None),
    ] {
        let mut corpo = json!({"persona": persona});
        if let Some(c) = cargo {
            corpo["cargo"] = json!(c);
        }
        let (s, v) = pedir(
            &app,
            Method::POST,
            "/api/v1/empresas/blog/contratar",
            Some(corpo),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        assert_eq!(v["bot_criado"], true, "{v}");
        let toml =
            std::fs::read_to_string(d.path().join("bots").join(persona).join("bot.toml")).unwrap();
        assert!(toml.contains("provedor = \"padrao\""), "{toml}");
    }
    let (_, e) = pedir(&app, Method::GET, "/api/v1/empresas/blog", None).await;
    let cargos = e["cargos"].as_array().unwrap();
    assert_eq!(cargos.len(), 5, "{e}");
    assert!(cargos[1..].iter().all(|c| c["chefe"] == "ceo"), "{e}");
    assert_eq!(e["bots_faltando"], json!([]));

    // A meta da semana: o diretor planeja, o pulso trabalha até a aprovação.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/blog/metas",
        Some(json!({"texto": "Publicar o post da semana sobre energia solar"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["tarefas"].as_array().unwrap().len(), 4, "{v}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/blog/pulso",
        Some(json!({"ate_acabar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["contagem"]["feita"], 2, "{v}");
    assert_eq!(v["contagem"]["aguardando"], 1, "{v}");

    // A única intervenção: aprovar a revisão. Depois o pulso termina a meta.
    let (_, q) = pedir(&app, Method::GET, "/api/v1/empresas/blog/quadro", None).await;
    let rev = q["tarefas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["situacao"] == "aguardando")
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    let (s, v) = pedir(
        &app,
        Method::POST,
        &format!("/api/v1/empresas/blog/tarefas/{rev}/decidir"),
        Some(json!({"aprovar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/blog/pulso",
        Some(json!({"ate_acabar": true})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["contagem"]["feita"], 4, "{v}");

    // O relatório da semana: meta cumprida, 4 feitas, gasto dentro do orçamento.
    let (s, r) = pedir(&app, Method::GET, "/api/v1/empresas/blog/relatorio", None).await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["metas"][0]["cumprida"], true, "{r}");
    assert_eq!(r["feitas"].as_array().unwrap().len(), 4, "{r}");
    let gasto = r["gasto_semana_usd"].as_f64().unwrap();
    assert!(gasto > 0.0 && gasto <= 0.5, "{gasto}");
    assert!(
        r["markdown"]
            .as_str()
            .unwrap()
            .contains("✅ Publicar o post"),
        "{r}"
    );
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/empresas/blog/relatorio?ate=ontem",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Na segunda de manhã o gateway grava o relatório da semana que passou (uma vez).
    let segunda = chrono::NaiveDate::from_ymd_opt(2026, 11, 30)
        .unwrap()
        .and_hms_opt(9, 0, 0)
        .unwrap();
    let domingo = segunda - chrono::Duration::days(1);
    assert!(zylos_gateway::empresas_api::gravar_relatorios_da_semana(&st, domingo).is_empty());
    assert_eq!(
        zylos_gateway::empresas_api::gravar_relatorios_da_semana(&st, segunda),
        vec!["blog".to_string()]
    );
    assert!(zylos_gateway::empresas_api::gravar_relatorios_da_semana(&st, segunda).is_empty());
    let (_, l) = pedir(&app, Method::GET, "/api/v1/empresas/blog/relatorios", None).await;
    assert_eq!(l["relatorios"].as_array().unwrap().len(), 1, "{l}");

    // Contratar a mesma persona de novo reaproveita o bot e numera o cargo.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/blog/contratar",
        Some(json!({"persona": "pesquisador"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["cargo"], "pesquisador-2");
    assert_eq!(v["bot_criado"], false);
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas/blog/contratar",
        Some(json!({"persona": "nao-existe"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
