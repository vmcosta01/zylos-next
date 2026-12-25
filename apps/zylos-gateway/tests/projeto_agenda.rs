//! Agenda do projeto (A3): pulso de cargo e despertar aparecem na lista; cancelar
//! o despertar tira o item e o segundo DELETE dá 404.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_empresa::Loja;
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

const SITE: &str = r#"
nome = "site"
missao = "Manter o site no ar"
instrucoes = "Responda em português."

[[cargos]]
id = "coordenador"
titulo = "Coordenador"
bot = "coordenador"
pulso = "0 8 * * 1-5"
"#;

#[tokio::test]
async fn agenda_lista_pulso_e_despertar_e_cancela() {
    let (d, app) = montar();
    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/empresas",
        Some(json!({ "toml": SITE })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    let loja = Loja::nova(d.path().join("empresas"));
    let mut agenda = loja.agenda("site");
    let agora = chrono::Utc::now();
    let id = agenda
        .marcar(&agora.to_rfc3339(), "Revisar o site", "local", agora)
        .unwrap();
    loja.gravar_agenda("site", &agenda).unwrap();

    let (s, corpo) = pedir(&app, Method::GET, "/api/v1/projetos/site/agenda", None).await;
    assert_eq!(s, StatusCode::OK);
    // O retorno já venceu, então vem antes do próximo pulso.
    let despertar = &corpo["itens"][0];
    assert_eq!(despertar["tipo"], "despertar");
    assert_eq!(despertar["titulo"], "Revisar o site");
    assert_eq!(despertar["pode_cancelar"], true);
    let pulso = &corpo["itens"][1];
    assert_eq!(pulso["tipo"], "pulso");
    assert_eq!(pulso["repete"], "0 8 * * 1-5");
    assert!(pulso["quando"].is_string());
    assert_eq!(corpo["itens"].as_array().unwrap().len(), 2);

    let uri = format!("/api/v1/projetos/site/agenda/{id}");
    let (s, corpo) = pedir(&app, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(corpo["cancelado"], id);

    let (s, _) = pedir(&app, Method::DELETE, &uri, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
