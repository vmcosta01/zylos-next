//! F33 trilha C no gateway: índice do manifesto em 5 famílias, deriva sem erro novo e o SOAR
//! anexando ao incidente o documento operacional certo. Roda contra os documentos reais do
//! repositório (a pasta é achada subindo a partir do diretório do teste).

use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

fn app(d: &std::path::Path) -> Router {
    let cfg = Config {
        pasta_bots: d.join("bots"),
        arquivo_chaves: d.join(".env"),
        provedores_extra: None,
        tempo_limite: Duration::from_secs(30),
    };
    let st = ExecucoesState::novo(
        cfg,
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::com_nativas(),
    )
    .com_espacos(d.join("espacos"))
    .com_fluxos(d.join("fluxos"))
    .com_soar(d.join("soar"));
    Router::new()
        .nest("/api/v1", create_execucoes_router(st))
        .layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        ))
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(m)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(corpo.map(|c| c.to_string()).unwrap_or_default()))
                .unwrap(),
        )
        .await
        .unwrap();
    let s = r.status();
    let b = axum::body::to_bytes(r.into_body(), 1 << 26).await.unwrap();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn indice_deriva_e_documento_do_incidente() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());

    let (s, v) = pedir(&app, Method::GET, "/api/v1/manifesto/documentos", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let familias: Vec<&str> = v["familias"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["familia"].as_str().unwrap())
        .collect();
    assert_eq!(
        familias,
        [
            "operacionais",
            "memoria_do_projeto",
            "contratos",
            "plano_e_prova",
            "manifesto"
        ]
    );
    assert!(v["familias"][0]["total"].as_u64().unwrap() > 100);
    assert_eq!(v["obrigatorios_faltando"], json!([]));
    let docs = v["documentos"].as_array().unwrap();
    let prd = docs.iter().find(|x| x["caminho"] == "PRD.md").unwrap();
    assert_eq!(prd["familia"], "contratos");
    assert_eq!(prd["autonomia"], "pede_aprovacao");

    let (s, v) = pedir(&app, Method::GET, "/api/v1/manifesto/deriva", None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["documentos_auditados"].as_u64().unwrap() > 100);
    assert_eq!(v["novos"], json!([]), "deriva nova no repositório");

    let inc = json!({
        "titulo": "GitHub Actions falhou no CI",
        "categoria": "falha_ci",
        "origem": "github",
        "severidade": "alta"
    });
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/manifesto/sugerir",
        Some(json!({"incidente": inc})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let primeiro = v["sugestoes"][0]["caminho"].as_str().unwrap();
    assert_eq!(primeiro, "playbooks/soar/ci-falhou.json", "{v}");

    // O SOAR anexa as sugestões ao incidente.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/soar/events",
        Some(json!({"origem": "monitor", "titulo": "GitHub Actions falhou no CI", "categoria": "falha_ci"})),
    )
    .await;
    assert!(s.is_success(), "{s} {v}");
    let docs = v["documentos"].as_array().cloned().unwrap_or_default();
    assert!(
        docs.iter()
            .any(|x| x["caminho"] == "playbooks/soar/ci-falhou.json"),
        "{v}"
    );
    // E o incidente gravado também guarda as sugestões.
    let id = v["incidente_id"].as_str().unwrap();
    let (_, g) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/soar/events/{id}"),
        None,
    )
    .await;
    assert_eq!(g["documentos"], v["documentos"], "{g}");
}

#[tokio::test]
async fn corrigir_pede_incidente_e_teto_da_evolucao() {
    let d = tempfile::tempdir().unwrap();
    let app = app(d.path());
    // Sem incidente: 400.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/manifesto/corrigir",
        Some(json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    // Incidente que não existe neste tenant: 404.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/manifesto/corrigir",
        Some(json!({"incidente_id": "nao-existe"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    // Sem a evolução ligada o ciclo não chama modelo: 409, e nada roda.
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/manifesto/corrigir",
        Some(json!({"incidente": {"id": "i1", "titulo": "Backup falhou"}})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    assert!(v["erro"].as_str().unwrap().contains("teto diário"), "{v}");
}

/// F39.107 e F39.108: sem publicação a rota responde vazio; depois mostra quem espera e por quê.
#[tokio::test]
async fn publicacao_mostra_a_versao_e_quem_aguarda() {
    let d = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_DADOS", d.path());
    let app = app(d.path());
    let rota = "/api/v1/manifesto/publicacao";
    let vazio = json!({"versao": 0, "publicados": [], "aguardando": []});
    assert_eq!(
        pedir(&app, Method::GET, rota, None).await,
        (StatusCode::OK, vazio)
    );

    let origem = d.path().join("origem");
    std::fs::create_dir_all(&origem).unwrap();
    std::fs::write(origem.join("boa.md"), "ok").unwrap();
    std::fs::write(origem.join("vazia.md"), "").unwrap();
    zylos_documentos::publicacao::publicar(
        &origem,
        &d.path().join("publicado"),
        &|_| Vec::new(),
        &|_, _| Ok(()),
        chrono::Utc::now(),
    )
    .unwrap();
    let (_, v) = pedir(&app, Method::GET, rota, None).await;
    assert_eq!(
        (&v["versao"], &v["publicados"][0]["item"]),
        (&json!(1), &json!("boa.md"))
    );
    assert_eq!(v["aguardando"][0]["motivos"], json!(["está vazio"]));
}
