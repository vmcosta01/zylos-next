//! 93.8: a casa contra um Home Assistant simulado.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::http::Segredos;
use zylos_ferramentas::{casa, Cancelamento, Contexto, Ferramenta};

type Ordens = Arc<Mutex<Vec<(String, Value)>>>;

fn estados() -> Value {
    json!([
        { "entity_id": "light.sala", "state": "off", "attributes": { "friendly_name": "Luz do salão" } },
        { "entity_id": "lock.frente", "state": "locked", "attributes": { "friendly_name": "Frente" } },
        { "entity_id": "cover.carro", "state": "closed", "attributes": { "friendly_name": "Carro", "device_class": "garage" } },
        { "entity_id": "cover.quarto", "state": "closed", "attributes": { "friendly_name": "Persiana", "device_class": "blind" } },
        { "entity_id": "switch.rele_2", "state": "off", "attributes": { "friendly_name": "Portão da rua" } },
        { "entity_id": "scene.chegada", "state": "on", "attributes": { "friendly_name": "Cheguei" } },
        { "entity_id": "camera.rua", "state": "idle", "attributes": {
            "friendly_name": "Câmera", "access_token": "segredo-da-camera",
            "entity_picture": "/api/camera_proxy/camera.rua?token=segredo-da-camera" } },
    ])
}

async fn responder(
    State(ordens): State<Ordens>,
    metodo: Method,
    uri: Uri,
    corpo: String,
) -> (StatusCode, Json<Value>) {
    let caminho = uri.path();
    if metodo == Method::POST {
        let v: Value = serde_json::from_str(&corpo).unwrap();
        let mudou = json!([{ "entity_id": v["entity_id"], "state": "on" }]);
        ordens.lock().unwrap().push((caminho.into(), v));
        return (StatusCode::OK, Json(mudou));
    }
    if caminho == "/api/states" {
        return (StatusCode::OK, Json(estados()));
    }
    let id = caminho.trim_start_matches("/api/states/");
    match estados()
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entity_id"] == id)
    {
        Some(e) => (StatusCode::OK, Json(e.clone())),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Entity not found." })),
        ),
    }
}

struct Mesa {
    endereco: String,
    ordens: Ordens,
    ferramentas: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    async fn nova() -> Self {
        let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = format!("http://{}", porta.local_addr().unwrap());
        let ordens = Ordens::default();
        let app = Router::new().fallback(responder).with_state(ordens.clone());
        tokio::spawn(async move { axum::serve(porta, app).await });
        Mesa {
            endereco,
            ordens,
            ferramentas: casa::ferramentas(),
        }
    }

    fn achar(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        self.ferramentas
            .iter()
            .find(|f| f.perfil().nome == nome)
            .unwrap()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<String, String> {
        let ctx = Contexto {
            segredos: Segredos::de_pares(&[
                ("CASA_ENDERECO", self.endereco.as_str()),
                ("CASA_CHAVE", "chave"),
            ]),
            ..Default::default()
        };
        match self.achar(nome).executar(a, &ctx).await {
            Ok(s) => Ok(format!("{:?}", s.partes)),
            Err(e) => Err(e.to_string()),
        }
    }

    fn feitas(&self) -> Vec<(String, Value)> {
        self.ordens.lock().unwrap().clone()
    }
}

#[tokio::test]
async fn ler_acha_sem_acento_e_nunca_mostra_a_chave_da_camera() {
    let m = Mesa::nova().await;
    let r = m
        .rodar("casa.ler", json!({ "busca": "SALAO" }))
        .await
        .unwrap();
    assert!(
        r.contains("light.sala") && !r.contains("lock.frente"),
        "{r}"
    );
    let r = m
        .rodar("casa.ler", json!({ "tipo": "lock" }))
        .await
        .unwrap();
    assert!(
        r.contains("lock.frente") && !r.contains("light.sala"),
        "{r}"
    );
    for a in [json!({}), json!({ "entidade": "camera.rua" })] {
        let r = m.rodar("casa.ler", a).await.unwrap();
        assert!(
            r.contains("camera.rua") && !r.contains("segredo-da-camera"),
            "{r}"
        );
    }
}

#[tokio::test]
async fn acionar_manda_o_servico_certo() {
    let m = Mesa::nova().await;
    let f = m.achar("casa.acionar");
    assert!(!f.perfil().aprovacao_obrigatoria);
    let a =
        json!({ "entidade": "light.sala", "nome": "Luz do salão", "acao": "ligar", "valor": 40 });
    let sim = f.aprovacao_pelo_alvo(&a, &Cancelamento::default()).await;
    assert_eq!(sim.unwrap(), "Ligar \"Luz do salão\" (light.sala)");
    m.rodar("casa.acionar", a).await.unwrap();
    m.rodar(
        "casa.acionar",
        json!({ "entidade": "cover.quarto", "nome": "Persiana", "acao": "abrir" }),
    )
    .await
    .unwrap();
    assert_eq!(
        m.feitas(),
        [
            (
                "/api/services/light/turn_on".to_string(),
                json!({ "entity_id": "light.sala", "brightness_pct": 40.0 })
            ),
            (
                "/api/services/cover/open_cover".to_string(),
                json!({ "entity_id": "cover.quarto" })
            ),
        ]
    );
}

#[tokio::test]
async fn o_que_abre_a_casa_so_anda_por_acesso() {
    let m = Mesa::nova().await;
    let acesso = m.achar("casa.acesso").perfil();
    assert!(acesso.aprovacao_obrigatoria);
    for (entidade, nome, acao) in [
        ("lock.frente", "Frente", "destrancar"),
        ("cover.carro", "Carro", "abrir"),
        ("switch.rele_2", "Portão da rua", "ligar"),
        ("scene.chegada", "Cheguei", "ligar"),
    ] {
        let a = json!({ "entidade": entidade, "nome": nome, "acao": acao });
        let antes = m.feitas().len();
        let e = m.rodar("casa.acionar", a.clone()).await.unwrap_err();
        assert!(e.contains("casa.acesso"), "{e}");
        assert_eq!(m.feitas().len(), antes);
        m.rodar("casa.acesso", a).await.unwrap();
        assert_eq!(m.feitas().len(), antes + 1);
    }
}

#[tokio::test]
async fn nome_trocado_e_acao_que_nao_existe_nao_fazem_nada() {
    let m = Mesa::nova().await;
    let e = m
        .rodar(
            "casa.acesso",
            json!({ "entidade": "lock.frente", "nome": "Luz do salão", "acao": "abrir" }),
        )
        .await
        .unwrap_err();
    assert!(e.contains("se chama \"Frente\""), "{e}");
    let e = m
        .rodar(
            "casa.acionar",
            json!({ "entidade": "light.sala", "nome": "Luz do salão", "acao": "abrir" }),
        )
        .await
        .unwrap_err();
    assert!(e.contains("ligar, desligar"), "{e}");
    assert!(m.feitas().is_empty());
}

#[tokio::test]
async fn a_chave_nao_sai_de_casa_sem_https() {
    let mut m = Mesa::nova().await;
    m.endereco = "http://casa.exemplo.com:8123".into();
    let e = m.rodar("casa.ler", json!({})).await.unwrap_err();
    assert!(e.contains("https"), "{e}");
}
