//! F56.14: a chave de um provedor é testada com uma chamada grátis (lista de modelos) antes de
//! ir para o cofre; chave errada é recusada na hora e nada é guardado.

mod mcp_comum;
use mcp_comum::*;

async fn guardar(app: &Router, uri: &str, valor: &str) -> (StatusCode, HeaderMap, Value) {
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "valor": valor }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let (s, cab) = (r.status(), r.headers().clone());
    let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
    (s, cab, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

async fn nomes_no_cofre(app: &Router) -> Vec<String> {
    let (_, v) = pedir(app, Method::GET, "/api/v1/cofre", None).await;
    v["chaves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["nome"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn chave_errada_e_recusada_e_nao_guardada() {
    let a = montar(local()).await;
    let (s, _, v) = guardar(&a.app, "/api/v1/cofre/FALSA_KEY", "sk-errada-123").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let msg = v["error"].as_str().unwrap();
    assert!(msg.contains("recusou") && msg.contains("401"), "{msg}");
    assert!(
        !msg.contains("sk-errada-123"),
        "a chave não volta na mensagem"
    );
    assert!(nomes_no_cofre(&a.app).await.is_empty());

    let (s, cab, _) = guardar(&a.app, "/api/v1/cofre/FALSA_KEY", CHAVE_BOA).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(cab["x-zylos-chave"], "aceita");
    assert_eq!(nomes_no_cofre(&a.app).await, vec!["FALSA_KEY".to_string()]);
}

#[tokio::test]
async fn chave_sem_provedor_ou_pulando_o_teste_e_guardada() {
    let a = montar(local()).await;
    let (s, cab, _) = guardar(&a.app, "/api/v1/cofre/TOKEN_DO_NOTION", "qualquer").await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(cab["x-zylos-chave"], "sem-teste");
    let (s, cab, _) = guardar(&a.app, "/api/v1/cofre/FALSA_KEY?testar=nao", "sk-errada").await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(cab["x-zylos-chave"], "sem-teste");
}
