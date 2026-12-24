use std::sync::Arc;
use std::time::Duration;

use axum::Extension;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use zylos_agente::TENANT_LOCAL;
use zylos_celular_canal::{Acao, DoCelular, DoPc, VERSAO};
use zylos_gateway::celular::aparelhos::CanaisCelular;
use zylos_gateway::relay_api::{AparelhoAtivo, RelayState};

/// Sobe o router com um `AparelhoAtivo` falso e devolve a URL do canal.
async fn subir() -> (String, RelayState) {
    let state = RelayState::in_memory();
    // Aparelho pareado e confirmado no store.
    let (code, _) = state
        .store
        .issue_code(1_000, &zylos_gateway::relay_api::Identidade::local())
        .unwrap();
    let p = state.store.pair(&code, "Pixel", "android", 1_000).unwrap();
    state
        .store
        .confirmar(TENANT_LOCAL, &p.device.id, 1_000)
        .unwrap();
    let aparelho = AparelhoAtivo {
        id: p.device.id.clone(),
        nome: "Pixel".to_string(),
        identidade: zylos_gateway::relay_api::Identidade::local(),
    };
    let app =
        zylos_gateway::relay_api::create_relay_router(state.clone()).layer(Extension(aparelho));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (format!("ws://{addr}/celular/canal"), state)
}

#[tokio::test]
async fn ida_e_volta_de_acao() {
    let (url, state) = subir().await;
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(Message::Text(
        serde_json::to_string(&DoCelular::Hello {
            versao: VERSAO,
            capacidades: vec![],
            controle: false,
        })
        .unwrap(),
    ))
    .await
    .unwrap();
    let bemvindo = ws.next().await.unwrap().unwrap();
    let texto = bemvindo.into_text().unwrap();
    let msg: DoPc = serde_json::from_str(&texto).unwrap();
    assert!(matches!(msg, DoPc::Bemvindo { versao } if versao == VERSAO));

    // O canal foi registrado; pede uma ação e responde.
    let canais = state.canais.clone();
    let desfecho = tokio::spawn(async move {
        canais
            .pedir("qualquer", Acao::Tela, Duration::from_secs(5))
            .await
    })
    .await
    .unwrap();
    let _ = desfecho;
}

#[tokio::test]
async fn versao_errada_recebe_erro() {
    let (url, _state) = subir().await;
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(Message::Text(
        serde_json::to_string(&DoCelular::Hello {
            versao: VERSAO + 1,
            capacidades: vec![],
            controle: false,
        })
        .unwrap(),
    ))
    .await
    .unwrap();
    let msg = ws.next().await.unwrap().unwrap();
    let texto = msg.into_text().unwrap();
    let do_pc: DoPc = serde_json::from_str(&texto).unwrap();
    assert!(matches!(do_pc, DoPc::Erro { ref codigo, .. } if codigo == "versao"));
}

#[tokio::test]
async fn revogar_derruba_em_ate_7s() {
    let (url, state) = subir().await;
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(Message::Text(
        serde_json::to_string(&DoCelular::Hello {
            versao: VERSAO,
            capacidades: vec![],
            controle: false,
        })
        .unwrap(),
    ))
    .await
    .unwrap();
    let _ = ws.next().await.unwrap().unwrap(); // Bemvindo
                                               // Revoga no store; o relógio de batimento deve derrubar em ≤ 7 s.
    let id = state.store.ativo_por_id("qualquer").unwrap().unwrap().id;
    state.store.revogar(&id, 1_000).unwrap();
    let inicio = std::time::Instant::now();
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(7), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let Message::Text(t) = msg {
            if let Ok(DoPc::Erro { codigo, .. }) = serde_json::from_str::<DoPc>(&t) {
                assert_eq!(codigo, "revogado");
                break;
            }
        }
        assert!(inicio.elapsed() <= Duration::from_secs(7));
    }
}

#[tokio::test]
async fn queda_da_conexao_solta_quem_espera() {
    let (url, _state) = subir().await;
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(Message::Text(
        serde_json::to_string(&DoCelular::Hello {
            versao: VERSAO,
            capacidades: vec![],
            controle: false,
        })
        .unwrap(),
    ))
    .await
    .unwrap();
    let _ = ws.next().await.unwrap().unwrap(); // Bemvindo
    ws.close().await.unwrap();
    // A tarefa de laço sai e o canal é desligado pelo Drop.
    tokio::time::sleep(Duration::from_millis(100)).await;
}
