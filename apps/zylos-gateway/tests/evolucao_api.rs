//! F33: rotas `/api/v1/evolucao/*` e o trecho de memória que entra no começo da execução.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::Value;
use tower::ServiceExt;
use zylos_evolucao::{Acao, Escrita, Mudanca, Nivel, Origem};
use zylos_gateway::evolucao_api::{self, EvolucaoGateway};

async fn pedir(
    app: &Router,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(metodo).uri(uri);
    let body = match corpo {
        Some(v) => {
            b = b.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let resp = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let st = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 22)
        .await
        .unwrap();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn app(evo: Option<Arc<EvolucaoGateway>>) -> Router {
    Router::new().nest(
        "/api/v1",
        evolucao_api::router(evo).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    )
}

fn memoria(texto: &str) -> Mudanca {
    Mudanca {
        origem: Origem::automatica("revisor-memoria"),
        motivo: "Revisor guarda memória".into(),
        acao: None,
        escritas: vec![Escrita::texto(
            zylos_evolucao::memoria::caminho("local"),
            format!("# Memórias\n\n- [correcao] {texto} (2026-12-02)\n"),
        )],
    }
}

#[tokio::test]
async fn desligada_responde_503() {
    let (st, _) = pedir(&app(None), Method::GET, "/api/v1/evolucao/resumo", None).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn memoria_entra_no_prompt_aparece_no_resumo_e_volta_atras() {
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(EvolucaoGateway::abrir(casa.path(), Nivel::Sozinho, None).unwrap());
    evo.ev
        .propor(
            Acao::MemoriaPropria,
            memoria("A pessoa usa vírgula decimal"),
        )
        .await
        .unwrap();
    let trecho = evolucao_api::trecho_de_memoria(&evo, "local").unwrap();
    assert!(trecho.contains("A pessoa usa vírgula decimal"));
    assert!(evolucao_api::trecho_de_memoria(&evo, "outro").is_none());

    let a = app(Some(evo.clone()));
    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/resumo", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["resumo"]["sozinhas"].as_array().unwrap().len(), 1);
    assert!(v["markdown"].as_str().unwrap().contains("Fiz sozinho"));

    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/historico?limite=5", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["commits"].as_array().unwrap().len(), 2);

    // Sem corpo: desfaz tudo que mudou sozinho hoje.
    let (st, v) = pedir(&a, Method::POST, "/api/v1/evolucao/desfazer", None).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["desfeitos"].as_array().unwrap().len(), 1);
    assert!(evolucao_api::trecho_de_memoria(&evo, "local").is_none());
}

#[tokio::test]
async fn proposta_aprovada_e_rejeitada_pelas_rotas() {
    let casa = tempfile::tempdir().unwrap();
    let evo = Arc::new(EvolucaoGateway::abrir(casa.path(), Nivel::Observar, None).unwrap());
    let a = app(Some(evo.clone()));
    let d1 = evo
        .ev
        .propor(Acao::MemoriaPropria, memoria("A pessoa prefere tabelas"))
        .await
        .unwrap();
    let zylos_evolucao::Desfecho::Pendente { proposta: p1 } = d1 else {
        panic!("nível 0 devia propor");
    };
    let (st, v) = pedir(&a, Method::GET, "/api/v1/evolucao/propostas", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["propostas"][0]["estado"], "pendente");

    let (st, v) = pedir(
        &a,
        Method::POST,
        &format!("/api/v1/evolucao/propostas/{p1}/aprovar"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["desfecho"]["tipo"], "aplicada");
    assert!(evolucao_api::trecho_de_memoria(&evo, "local").is_some());

    let (st, _) = pedir(
        &a,
        Method::POST,
        &format!("/api/v1/evolucao/propostas/{p1}/rejeitar"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = pedir(
        &a,
        Method::POST,
        "/api/v1/evolucao/propostas/nao-e-uuid/aprovar",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
