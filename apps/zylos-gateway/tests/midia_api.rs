//! `/api/v1/midia` (93.1): o teto por dia que a tela mostra e muda.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::{Extension, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::ExecucoesState;
use zylos_gateway::identidade::{Identidade, Papel};
use zylos_gateway::midia_api::rotas;
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

async fn chamar(app: &Router, papel: Papel, corpo: Option<Value>) -> (StatusCode, Value) {
    let quem = Identidade {
        papeis: vec![papel],
        ..Identidade::local()
    };
    let pedido = match corpo {
        Some(c) => Request::put("/midia")
            .header("content-type", "application/json")
            .body(Body::from(c.to_string())),
        None => Request::get("/midia").body(Body::empty()),
    };
    let app = app.clone().layer(Extension(quem));
    let r = app.oneshot(pedido.unwrap()).await.unwrap();
    let status = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 16).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn todos_veem_o_teto_e_so_quem_administra_muda() {
    let casa = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_DADOS", casa.path());
    let cfg = Config {
        pasta_bots: casa.path().join("bots"),
        arquivo_chaves: casa.path().join(".env"),
        provedores_extra: None,
        tempo_limite: std::time::Duration::from_secs(5),
    };
    let st = ExecucoesState::novo(cfg, Precos::default(), Registro::novo());
    let app = rotas().with_state(st);

    let (s, v) = chamar(&app, Papel::Leitor, None).await;
    assert_eq!(
        (s, &v["teto_usd"], &v["gasto_usd"]),
        (StatusCode::OK, &json!(1.0), &json!(0.0))
    );

    let novo = json!({ "teto_usd": 2.5 });
    let (s, _) = chamar(&app, Papel::Operador, Some(novo.clone())).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, v) = chamar(&app, Papel::Admin, Some(novo)).await;
    assert_eq!((s, &v["teto_usd"]), (StatusCode::OK, &json!(2.5)));

    let (s, _) = chamar(&app, Papel::Admin, Some(json!({ "teto_usd": 1000 }))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, v) = chamar(&app, Papel::Leitor, None).await;
    assert_eq!(v["teto_usd"], 2.5);
}
