//! F16 (auditoria): a conexão CRDT aberta cai quando o JWT deixa de valer (logout).

use futures_util::StreamExt;
use std::time::Duration;
use zylos_auth::tokens::CreateTokenRequest;
use zylos_auth::{TokenConfig, TokenService};
use zylos_gateway::crdt_sync::{create_crdt_sync_router, CrdtSyncState};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn logout_derruba_a_conexao_crdt_aberta() {
    let svc = TokenService::new(TokenConfig {
        secret: "segredo-de-teste-crdt-0123456789abcdef".into(),
        ..TokenConfig::default()
    })
    .unwrap();
    let state = CrdtSyncState::new(None)
        .with_token_service(Some(svc.clone()))
        .with_revalidacao(Duration::from_millis(50));
    let app = axum::Router::new().nest(
        "/api/v1",
        create_crdt_sync_router(state).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

    let tok = svc
        .create_token(&CreateTokenRequest {
            user_id: "ana".into(),
            tenant_id: "local".into(),
            roles: vec!["admin".into()],
            name: None,
        })
        .unwrap()
        .access_token;
    let (mut ws, _) = tokio_tungstenite::connect_async(format!(
        "ws://{addr}/api/v1/crdt/sync/doc?access_token={tok}"
    ))
    .await
    .unwrap();
    // Aberta: sem fechar sozinha enquanto o token vale.
    let cedo = tokio::time::timeout(Duration::from_millis(300), async {
        loop {
            match ws.next().await {
                Some(Ok(tokio_tungstenite::tungstenite::Message::Close(_))) | None => break,
                _ => {}
            }
        }
    })
    .await;
    assert!(cedo.is_err(), "a conexão caiu com o token valendo");
    svc.revoke_token(&tok).unwrap();
    let fim = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            match ws.next().await {
                Some(Ok(tokio_tungstenite::tungstenite::Message::Close(_)))
                | None
                | Some(Err(_)) => break,
                _ => {}
            }
        }
    })
    .await;
    assert!(fim.is_ok(), "a conexão seguiu aberta depois do logout");
}
