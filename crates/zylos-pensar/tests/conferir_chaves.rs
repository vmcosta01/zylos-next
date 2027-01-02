//! 101.3: a conferência diária separa a chave que vale, a recusada e a que não deu para conferir.

use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use zylos_pensar::{conferir_chaves, Config, TesteChave};

#[tokio::test]
async fn separa_a_que_vale_a_recusada_e_a_sem_resposta() {
    let app = Router::new().route(
        "/v1/models",
        get(|h: HeaderMap| async move {
            if h["authorization"] == "Bearer chave-boa" {
                Ok(Json(serde_json::json!({"data": [{"id": "m"}]})))
            } else {
                Err(StatusCode::UNAUTHORIZED)
            }
        }),
    );
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(ouvinte, app).await });
    // Porta reservada e fechada: o serviço fora do ar.
    let fechada = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    let pasta = tempfile::tempdir().unwrap();
    let ficha = |nome: &str, porta: u16| {
        format!(
            "[[provedor]]\nnome = \"{nome}\"\nlingua = \"openai_chat\"\n\
             endereco = \"http://127.0.0.1:{porta}/v1\"\nnome_chave = \"{}_KEY\"\n\n",
            nome.to_uppercase()
        )
    };
    let fichas = pasta.path().join("provedores.toml");
    let texto = ["boa", "velha", "semchave"].map(|n| ficha(n, porta));
    std::fs::write(&fichas, texto.concat() + &ficha("fora", fechada)).unwrap();
    let mut cfg = Config::de(&|_| None);
    cfg.arquivo_chaves = pasta.path().join("chaves.env");
    cfg.provedores_extra = Some(fichas);

    let cofre = |n: &str| match n {
        "BOA_KEY" => Some("chave-boa".to_string()),
        "VELHA_KEY" | "FORA_KEY" => Some("chave-velha".to_string()),
        _ => None,
    };
    let r = conferir_chaves(
        &cfg,
        &zylos_pensar::reqwest::Client::new(),
        &|_| None,
        &cofre,
    )
    .await
    .unwrap();
    assert_eq!(r.len(), 3, "sem chave fica de fora: {r:?}");
    assert!(r
        .iter()
        .any(|t| matches!(t, TesteChave::Aceita { provedor } if provedor == "boa")));
    assert!(r.iter().any(
        |t| matches!(t, TesteChave::Recusada { provedor, status: 401, .. } if provedor == "velha")
    ));
    assert!(r
        .iter()
        .any(|t| matches!(t, TesteChave::NaoConferida { provedor, .. } if provedor == "fora")));
    assert!(!format!("{r:?}").contains("chave-velha"));
}
