//! F49.4: o convidado entra pelo link, espera, e só recebe sinalização depois que o dono
//! aprova. Servidor real em 127.0.0.1 com WebSockets de verdade.

use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
use tower::ServiceExt;
use zylos_gateway::identidade::Identidade;
use zylos_gateway::sala_api::{rotas_api, rotas_publicas, SalasApi};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

const SDP: &str = "v=0\r\na=fingerprint:sha-256 AA:BB\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\n";

fn app(api: &SalasApi) -> Router {
    let com_login = rotas_api(api.clone()).layer(axum::middleware::from_fn(
        |mut req: Request<Body>, next: axum::middleware::Next| async move {
            req.extensions_mut().insert(Identidade::local());
            next.run(req).await
        },
    ));
    Router::new()
        .nest("/api/v1", com_login)
        .merge(rotas_publicas(api.clone()))
}

async fn post(app: &Router, uri: &str) -> Value {
    let req = Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert!(resp.status().is_success(), "{uri}: {}", resp.status());
    let corpo = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&corpo).unwrap()
}

/// `(caminho do WebSocket, convite)` a partir de um link `/sala/<id>#convite=<token>`.
fn do_link(link: &Value) -> (String, String) {
    let (caminho, token) = link.as_str().unwrap().split_once("#convite=").unwrap();
    (format!("{caminho}/sinal"), token.to_string())
}

async fn entrar(porta: u16, link: &Value, nome: &str) -> Ws {
    let (_, convite) = do_link(link);
    let entrada = json!({ "tipo": "entrar", "convite": convite, "nome": nome });
    abrir(porta, link, entrada).await
}

async fn abrir(porta: u16, link: &Value, entrada: Value) -> Ws {
    let url = format!("ws://127.0.0.1:{porta}{}", do_link(link).0);
    let (mut ws, _) = tokio_tungstenite::connect_async(url).await.unwrap();
    ws.send(Message::Text(entrada.to_string())).await.unwrap();
    ws
}

/// F78.10: o passe que chega logo depois do `aprovado`.
async fn passe(ws: &mut Ws) -> Value {
    let msg = ws.next().await.unwrap().unwrap();
    let v: Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
    assert_eq!(v["tipo"], "passe", "{v}");
    v["passe"].clone()
}

async fn receber(ws: &mut Ws) -> Value {
    loop {
        let msg = tokio::time::timeout(Duration::from_secs(5), ws.next())
            .await
            .expect("sem mensagem em 5 s")
            .expect("conexão fechou")
            .unwrap();
        if let Message::Text(t) = msg {
            let v: Value = serde_json::from_str(&t).unwrap();
            // F49.12: o dono recebe os preços ao entrar; estes testes não olham custo.
            if v["tipo"] != "precos" && v["tipo"] != "passe" {
                return v;
            }
        }
    }
}

async fn mandar(ws: &mut Ws, v: Value) {
    ws.send(Message::Text(v.to_string())).await.unwrap();
}

#[tokio::test]
async fn convidado_so_recebe_sinal_depois_de_aprovado() {
    let api = SalasApi::default();
    let app = app(&api);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let servico = app
        .clone()
        .into_make_service_with_connect_info::<std::net::SocketAddr>();
    tokio::spawn(async move { axum::serve(ouvinte, servico).await });

    let sala = post(&app, "/api/v1/salas").await;
    let id_sala = sala["sala"].as_str().unwrap();
    let convite = post(&app, &format!("/api/v1/salas/{id_sala}/convites")).await;

    let mut dono = entrar(porta, &sala["link_dono"], "Dono").await;
    let aprovado = receber(&mut dono).await;
    assert_eq!(aprovado["tipo"], "aprovado");
    let id_dono = aprovado["voce"].as_str().unwrap().to_string();

    let mut cliente = entrar(porta, &convite["link"], "Cliente").await;
    assert_eq!(receber(&mut cliente).await["tipo"], "espera");
    let na_espera = receber(&mut dono).await;
    assert_eq!(na_espera["tipo"], "na_espera");
    let id_cliente = na_espera["id"].as_str().unwrap().to_string();

    // Na espera: não manda nem recebe oferta.
    mandar(
        &mut cliente,
        json!({ "tipo": "oferta", "para": id_dono, "sdp": SDP }),
    )
    .await;
    let recusa = receber(&mut cliente).await;
    assert_eq!(recusa["tipo"], "erro");
    assert!(recusa["mensagem"].as_str().unwrap().contains("aprovado"));
    mandar(
        &mut dono,
        json!({ "tipo": "oferta", "para": id_cliente, "sdp": SDP }),
    )
    .await;
    assert_eq!(receber(&mut dono).await["tipo"], "erro");

    mandar(&mut dono, json!({ "tipo": "aprovar", "id": id_cliente })).await;
    assert_eq!(receber(&mut dono).await["tipo"], "entrou");
    let aprovado = receber(&mut cliente).await;
    assert_eq!(aprovado["tipo"], "aprovado");
    assert_eq!(aprovado["participantes"][0]["id"], id_dono.as_str());
    let passe = passe(&mut cliente).await;

    mandar(
        &mut dono,
        json!({ "tipo": "oferta", "para": id_cliente, "sdp": SDP }),
    )
    .await;
    let oferta = receber(&mut cliente).await;
    assert_eq!(oferta["tipo"], "oferta");
    assert_eq!(oferta["de"], id_dono.as_str());

    // O mesmo convite (uso único) não entra de novo.
    let mut penetra = entrar(porta, &convite["link"], "Outro").await;
    let erro = receber(&mut penetra).await;
    assert_eq!(erro["tipo"], "erro");
    assert!(
        erro["mensagem"].as_str().unwrap().contains("máximo"),
        "{erro}"
    );

    drop(cliente);
    let saiu = receber(&mut dono).await;
    assert_eq!(saiu, json!({ "tipo": "saiu", "id": id_cliente }));

    // F78.10: com o passe ele volta direto, uma vez só.
    let voltar = json!({ "tipo": "voltar", "passe": passe });
    let mut cliente = abrir(porta, &convite["link"], voltar.clone()).await;
    assert_eq!(receber(&mut cliente).await["tipo"], "aprovado");
    let entrou = receber(&mut dono).await;
    assert_eq!(
        (&entrou["tipo"], &entrou["nome"]),
        (&json!("entrou"), &json!("Cliente"))
    );
    let mut copia = abrir(porta, &convite["link"], voltar).await;
    assert_eq!(receber(&mut copia).await["tipo"], "erro");
}

#[tokio::test]
async fn recusado_e_desconectado() {
    let api = SalasApi::default();
    let app = app(&api);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let servico = app.clone().into_make_service();
    tokio::spawn(async move { axum::serve(ouvinte, servico).await });

    let sala = post(&app, "/api/v1/salas").await;
    let id_sala = sala["sala"].as_str().unwrap();
    let convite = post(&app, &format!("/api/v1/salas/{id_sala}/convites")).await;
    let mut dono = entrar(porta, &sala["link_dono"], "Dono").await;
    receber(&mut dono).await;
    let mut cliente = entrar(porta, &convite["link"], "Cliente").await;
    receber(&mut cliente).await;
    let id_cliente = receber(&mut dono).await["id"].clone();

    mandar(&mut dono, json!({ "tipo": "recusar", "id": id_cliente })).await;
    assert_eq!(receber(&mut cliente).await["tipo"], "recusado");
    let fim = tokio::time::timeout(Duration::from_secs(5), cliente.next())
        .await
        .unwrap();
    assert!(
        matches!(fim, None | Some(Ok(Message::Close(_))) | Some(Err(_))),
        "{fim:?}"
    );
}

#[tokio::test]
async fn convite_para_sala_inexistente_ou_validade_absurda() {
    let api = SalasApi::default();
    let app = app(&api);
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/salas/naoexiste/convites")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);

    let sala = post(&app, "/api/v1/salas").await;
    let uri = format!("/api/v1/salas/{}/convites", sala["sala"].as_str().unwrap());
    let corpo = json!({ "validade_min": i64::MAX }).to_string();
    let req = Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(corpo))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(
        resp.status(),
        400,
        "validade absurda é recusada, sem derrubar o pedido"
    );
}

async fn post_corpo(app: &Router, uri: &str, corpo: Value) -> Value {
    let req = Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert!(resp.status().is_success(), "{uri}: {}", resp.status());
    let corpo = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&corpo).unwrap()
}

/// F49.18: numa sala cifrada o servidor só repassa as mensagens do grupo de chaves
/// e recusa o que precisaria ver ou ouvir a reunião.
#[tokio::test]
async fn sala_cifrada_repassa_grupo_e_recusa_gravar() {
    let api = SalasApi::default();
    let app = app(&api);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let servico = app
        .clone()
        .into_make_service_with_connect_info::<std::net::SocketAddr>();
    tokio::spawn(async move { axum::serve(ouvinte, servico).await });

    let sala = post_corpo(&app, "/api/v1/salas", json!({ "cifrada": true })).await;
    assert_eq!(sala["cifrada"], json!(true));
    let id = sala["sala"].as_str().unwrap();
    let convite = post(&app, &format!("/api/v1/salas/{id}/convites")).await;
    let mut dono = entrar(porta, &sala["link_dono"], "Dono").await;
    assert_eq!(receber(&mut dono).await["tipo"], "cifrada");
    let aprovado = receber(&mut dono).await;
    assert_eq!(aprovado["tipo"], "aprovado");
    let id_dono = aprovado["voce"].clone();
    let mut cliente = entrar(porta, &convite["link"], "Cliente").await;
    assert_eq!(receber(&mut cliente).await["tipo"], "espera");
    let na = receber(&mut dono).await;
    assert_eq!(na["tipo"], "na_espera");
    let id_cliente = na["id"].clone();
    mandar(&mut dono, json!({ "tipo": "aprovar", "id": id_cliente })).await;
    assert_eq!(receber(&mut dono).await["tipo"], "entrou");
    assert_eq!(receber(&mut cliente).await["tipo"], "cifrada");
    assert_eq!(receber(&mut cliente).await["tipo"], "aprovado");

    mandar(
        &mut cliente,
        json!({ "tipo": "mls", "para": id_dono, "dados": "QUJD" }),
    )
    .await;
    assert_eq!(
        receber(&mut dono).await,
        json!({ "tipo": "mls", "de": id_cliente, "dados": "QUJD" })
    );
    mandar(&mut dono, json!({ "tipo": "mls", "dados": "não é base64" })).await;
    assert_eq!(receber(&mut dono).await["tipo"], "erro");
    for pedido in ["pedir_gravacao", "gerar_ata"] {
        mandar(&mut dono, json!({ "tipo": pedido })).await;
        let erro = receber(&mut dono).await;
        assert_eq!(erro["tipo"], "erro", "{pedido}");
        assert!(
            erro["mensagem"].as_str().unwrap().contains("cifrada"),
            "{erro}"
        );
    }
}

/// F49.20: com o agente ligado, todos recebem o robô dele, inclusive quem entra depois.
#[tokio::test]
async fn o_agente_se_apresenta_a_quem_ja_esta_e_a_quem_chega() {
    let api = SalasApi::default();
    let app = app(&api);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let servico = app
        .clone()
        .into_make_service_with_connect_info::<std::net::SocketAddr>();
    tokio::spawn(async move { axum::serve(ouvinte, servico).await });

    let sala = post(&app, "/api/v1/salas").await;
    let id_sala = sala["sala"].as_str().unwrap();
    let convite = post(&app, &format!("/api/v1/salas/{id_sala}/convites")).await;
    let mut dono = entrar(porta, &sala["link_dono"], "Dono").await;
    assert_eq!(receber(&mut dono).await["tipo"], "aprovado");

    mandar(&mut dono, json!({ "tipo": "escuta", "ligada": true })).await;
    let ligada = json!({ "tipo": "escuta", "ligada": true });
    assert_eq!(receber(&mut dono).await, ligada);
    let agente = receber(&mut dono).await;
    assert_eq!(agente["tipo"], "agente_estado", "{agente}");
    assert_eq!(agente["pensando"], false);
    let id = |campo: &str| agente["robo"][campo].as_str().unwrap();
    assert!(zylos_contrato::robo::Robo::novo(id("forma"), id("cor")).is_some());

    let mut cliente = entrar(porta, &convite["link"], "Cliente").await;
    assert_eq!(receber(&mut cliente).await["tipo"], "espera");
    let id_cliente = receber(&mut dono).await["id"].clone();
    mandar(&mut dono, json!({ "tipo": "aprovar", "id": id_cliente })).await;
    assert_eq!(receber(&mut cliente).await["tipo"], "aprovado");
    assert_eq!(receber(&mut cliente).await, ligada);
    assert_eq!(receber(&mut cliente).await, agente);
}
