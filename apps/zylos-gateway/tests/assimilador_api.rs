//! F33.12 pela API: o portão aprova o plugin, abre o cartão na caixa única de aprovações, a
//! instalação é recusada enquanto o pedido está pendente e só acontece depois de aprovado.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use base64::Engine as _;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_approval::{ApprovalDecision, ApprovalStore};
use zylos_gateway::skills_api::{create_skills_router, SkillsState};

async fn post(app: &axum::Router, caminho: &str, corpo: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(caminho)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let mut req = req;
    // O middleware de autenticação põe a identidade; aqui, a pessoa local (dona de tudo).
    req.extensions_mut()
        .insert(zylos_gateway::identidade::Identidade::local());
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn plugin_aprovado_pelo_portao_so_instala_depois_da_aprovacao() {
    let dados = tempfile::tempdir().unwrap();
    let skills = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_SKILLS_DIR", skills.path());

    // Gravação já feita (a rota de gravar tem o próprio teste com Python).
    let rec = zylos_assimilator::selftest::gravacao_de_referencia();
    rec.salvar(&dados.path().join("assimilador/divisao"))
        .unwrap();

    let store = Arc::new(ApprovalStore::connect("sqlite::memory:").await.unwrap());
    store.run_migrations().await.unwrap();
    let app = create_skills_router(SkillsState::new(dados.path()).com_aprovacoes(store.clone()));

    let wasm = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/zylos-sandbox/tests/plugins/divisao.wasm"),
    )
    .unwrap();
    let (s, c) = post(
        &app,
        "/skills/divisao/assimilate/porte",
        json!({"wasm_base64": base64::engine::general_purpose::STANDARD.encode(&wasm)}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{c}");
    assert_eq!(c["aprovado"], true, "{c}");
    let id = c["aprovacao_id"]
        .as_str()
        .expect("abriu o cartão")
        .to_string();

    let pedido = store.get(&id).await.unwrap();
    assert_eq!(pedido.tool_name, "skills.instalar_plugin");
    assert_eq!(pedido.action_category, "deploy");
    assert!(pedido.summary.contains("só por PR"), "{}", pedido.summary);

    let (s, c) = post(
        &app,
        "/skills/divisao/assimilate/instalar",
        json!({"aprovacao_id": id}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "pendente não instala: {c}");
    assert!(!skills.path().join("plugins/divisao/plugin.wasm").exists());

    // Aprovação de outra skill não serve.
    let (s, _) = post(
        &app,
        "/skills/outra/assimilate/instalar",
        json!({"aprovacao_id": id}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    store
        .decide(&id, ApprovalDecision::AllowOnce, None)
        .await
        .unwrap();
    let (s, c) = post(
        &app,
        "/skills/divisao/assimilate/instalar",
        json!({"aprovacao_id": id}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    assert!(skills.path().join("plugins/divisao/plugin.wasm").exists());
    assert!(skills.path().join("plugins/divisao/PROMOCAO.md").exists());

    // Plugin errado: o portão recusa e nenhum cartão é aberto.
    let (s, c) = post(
        &app,
        "/skills/divisao/assimilate/porte",
        json!({"wasm_base64": base64::engine::general_purpose::STANDARD.encode(b"nao e wasm")}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{c}");

    // 358: um plugin de até 16 MB chega ao portão; passando disso, a recusa diz o motivo.
    let limite = 16 * 1024 * 1024;
    let com = |tamanho: usize| {
        let bytes = vec![0u8; tamanho];
        json!({"wasm_base64": base64::engine::general_purpose::STANDARD.encode(bytes)})
    };
    let porte = "/skills/divisao/assimilate/porte";
    let (s, c) = post(&app, porte, com(limite)).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{c}");
    let (s, c) = post(&app, porte, com(limite + 1)).await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE, "{c}");
    assert_eq!(c["error"], "plugin grande demais");
}
