//! 29.F1: o canal de ações do celular por um WebSocket de verdade.

use std::time::Duration;

use axum::Extension;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{timeout, Instant};
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use tokio_util::sync::CancellationToken;
use zylos_celular_canal::{Acao, Desfecho, DoCelular, DoPc, VERSAO};
use zylos_gateway::identidade::Identidade;
use zylos_gateway::relay_api::{agora, create_relay_router, RelayState};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Um gateway com um aparelho pareado; devolve o endereço do canal e o id dele.
async fn subir() -> (String, RelayState, String) {
    let st = RelayState::in_memory();
    let quem = Identidade::local();
    let (codigo, _) = st.store.issue_code(agora(), &quem).unwrap();
    let id = st
        .store
        .pair(&codigo, "Pixel", "android", agora())
        .unwrap()
        .device
        .id;
    st.store.confirmar(&quem.tenant, &id, agora()).unwrap();
    let ativo = st.store.ativo_por_id(&id, agora()).unwrap().unwrap();
    let app = create_relay_router(st.clone()).layer(Extension(ativo));
    (servir(app).await, st, id)
}

async fn servir(app: axum::Router) -> String {
    let ouvinte = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(ouvinte, app).await });
    format!("ws://{endereco}/celular/canal")
}

async fn mandar(ws: &mut Ws, m: &DoCelular) {
    let texto = serde_json::to_string(m).unwrap();
    ws.send(Message::Text(texto)).await.unwrap();
}

/// Próxima mensagem que não seja batimento; `None` = o PC fechou.
async fn ler(ws: &mut Ws) -> Option<DoPc> {
    loop {
        match timeout(Duration::from_secs(8), ws.next()).await.unwrap() {
            Some(Ok(Message::Text(t))) => match serde_json::from_str(&t).unwrap() {
                DoPc::Batimento => {}
                m => return Some(m),
            },
            Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
            Some(Ok(_)) => {}
        }
    }
}

fn hello(versao: u32) -> DoCelular {
    DoCelular::Hello {
        versao,
        capacidades: vec!["tela".into()],
        controle: true,
    }
}

async fn ligado(url: &str) -> Ws {
    let (mut ws, _) = connect_async(url).await.unwrap();
    mandar(&mut ws, &hello(VERSAO)).await;
    assert_eq!(ler(&mut ws).await, Some(DoPc::Bemvindo { versao: VERSAO }));
    ws
}

fn codigo(m: Option<DoPc>) -> String {
    match m {
        Some(DoPc::Erro { codigo, .. }) => codigo,
        outra => panic!("esperava Erro, veio {outra:?}"),
    }
}

fn pedir(st: &RelayState, id: &str) -> tokio::task::JoinHandle<Result<Desfecho, String>> {
    let (canais, id) = (st.canais.clone(), id.to_string());
    tokio::spawn(async move {
        let (tenant, prazo) = (Identidade::local().tenant, Duration::from_secs(20));
        let nunca = CancellationToken::new();
        canais
            .pedir(&tenant, &id, Acao::Tamanho, prazo, &nunca)
            .await
    })
}

#[tokio::test]
async fn acao_vai_e_volta() {
    let (url, st, id) = subir().await;
    let mut ws = ligado(&url).await;
    let pedido = pedir(&st, &id);
    let Some(DoPc::Acao { id: acao, .. }) = ler(&mut ws).await else {
        panic!("esperava a ação");
    };
    let desfecho = Desfecho::Feito {
        dados: json!({ "largura": 1080, "altura": 2400 }),
    };
    let resposta = DoCelular::Resultado {
        id: acao,
        desfecho: desfecho.clone(),
    };
    mandar(&mut ws, &resposta).await;
    assert_eq!(pedido.await.unwrap(), Ok(desfecho));
}

#[tokio::test]
async fn sem_hello_certo_nao_liga() {
    let (url, st, _) = subir().await;
    for (primeira, esperado) in [
        (hello(VERSAO + 1), "versao"),
        (DoCelular::Batimento, "hello"),
    ] {
        let (mut ws, _) = connect_async(&url).await.unwrap();
        mandar(&mut ws, &primeira).await;
        assert_eq!(codigo(ler(&mut ws).await), esperado);
        assert_eq!(ler(&mut ws).await, None);
    }
    assert!(st.canais.online(&Identidade::local().tenant).is_empty());
}

#[tokio::test]
async fn fora_da_porta_do_celular_a_rota_nao_existe() {
    let url = servir(create_relay_router(RelayState::in_memory())).await;
    let Err(Error::Http(r)) = connect_async(url).await else {
        panic!("o canal abriu sem aparelho");
    };
    assert_eq!(r.status(), 404);
}

#[tokio::test]
async fn revogar_no_banco_derruba_em_ate_7_s() {
    let (url, st, id) = subir().await;
    let mut ws = ligado(&url).await;
    // Só o banco: quem percebe é o relógio do canal, sem o aviso de `derrubar`.
    st.store.revoke(&Identidade::local().tenant, &id).unwrap();
    let inicio = Instant::now();
    assert_eq!(codigo(ler(&mut ws).await), "revogado");
    assert!(inicio.elapsed() <= Duration::from_secs(7));
}

#[tokio::test]
async fn revogar_com_aviso_derruba_na_hora() {
    let (url, st, id) = subir().await;
    let mut ws = ligado(&url).await;
    st.store.revoke(&Identidade::local().tenant, &id).unwrap();
    st.canais.derrubar(&id);
    let inicio = Instant::now();
    assert_eq!(codigo(ler(&mut ws).await), "revogado");
    assert!(inicio.elapsed() < Duration::from_secs(3));
}

#[tokio::test]
async fn mensagens_ruins_seguidas_ou_queda_soltam_quem_espera() {
    for cair in [false, true] {
        let (url, st, id) = subir().await;
        let mut ws = ligado(&url).await;
        let pedido = pedir(&st, &id);
        assert!(matches!(ler(&mut ws).await, Some(DoPc::Acao { .. })));
        if cair {
            drop(ws);
        } else {
            for _ in 0..5 {
                ws.send(Message::Text("{".into())).await.unwrap();
            }
        }
        let r = timeout(Duration::from_secs(5), pedido).await.unwrap();
        assert!(r.unwrap().is_err());
        assert!(st.canais.online(&Identidade::local().tenant).is_empty());
    }
}
