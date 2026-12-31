//! 93.13: newsletter pelo Brevo contra um servidor simulado.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use zylos_ferramentas::http::{OpcoesHttp, Segredos};
use zylos_ferramentas::newsletter::{self, Brevo};
use zylos_ferramentas::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Saida};

type Chamada = (Method, String, String, Vec<u8>);

#[derive(Clone, Default)]
struct Servidor {
    chamadas: Arc<Mutex<Vec<Chamada>>>,
    falha_send: bool,
    segmento: bool,
    enviada: bool,
}

async fn responder(
    State(s): State<Servidor>,
    metodo: Method,
    uri: Uri,
    h: HeaderMap,
    corpo: Bytes,
) -> (StatusCode, Json<Value>) {
    let chave = h["api-key"].to_str().unwrap().to_string();
    let caminho = uri.path().to_string();
    {
        let mut c = s.chamadas.lock().unwrap();
        c.push((metodo.clone(), uri.to_string(), chave, corpo.to_vec()));
    }
    let ok = |v: Value| (StatusCode::OK, Json(v));
    match (metodo.as_str(), caminho.as_str()) {
        ("GET", "/v3/contacts/lists") => ok(json!({
            "count": 1,
            "lists": [{ "id": 1, "name": "Clientes", "totalSubscribers": 42,
                "contacts": [{ "email": "joana@x.com" }] }]
        })),
        ("GET", "/v3/contacts/lists/1") => ok(json!({
            "id": 1, "name": "Clientes", "totalSubscribers": 42, "totalBlacklisted": 2,
            "contacts": [{ "email": "joana@x.com" }]
        })),
        ("GET", "/v3/senders") => ok(json!({ "senders": [
            { "id": 7, "name": "Escritório", "email": "oi@exemplo.com", "active": true },
            { "id": 8, "name": "Velho", "email": "velho@exemplo.com", "active": false },
        ] })),
        ("GET", "/v3/emailCampaigns") => ok(json!({ "campaigns": [
            { "id": 99, "name": "Novembro", "subject": "Novembro", "status": "draft" },
        ] })),
        ("GET", "/v3/emailCampaigns/99") => ok(json!({
            "id": 99, "subject": "Novembro", "status": if s.enviada { "sent" } else { "draft" },
            "recipients": { "lists": [1], "segments": if s.segmento { json!([3]) } else { json!([]) } },
            "statistics": { "globalStats": {
                "sent": 0, "delivered": 0, "uniqueViews": 0, "uniqueClicks": 0,
                "unsubscriptions": 0, "hardBounces": 0, "softBounces": 0, "complaints": 0,
            } },
        })),
        ("POST", "/v3/emailCampaigns") => (StatusCode::CREATED, Json(json!({ "id": 99 }))),
        ("POST", "/v3/emailCampaigns/99/sendNow") if s.falha_send => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "code": "bad_gateway", "message": "fora do ar" })),
        ),
        ("POST", "/v3/emailCampaigns/99/sendNow") => (StatusCode::NO_CONTENT, Json(json!({}))),
        _ => panic!("rota inesperada: {metodo} {caminho}"),
    }
}

struct Mesa {
    pasta: tempfile::TempDir,
    servidor: Servidor,
    ferramentas: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    async fn nova(servidor: Servidor) -> Self {
        let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", porta.local_addr().unwrap());
        let app = Router::new()
            .fallback(responder)
            .with_state(servidor.clone());
        tokio::spawn(async move { axum::serve(porta, app).await });
        let ferramentas = newsletter::ferramentas(Brevo {
            api: format!("{url}/v3"),
            rede: OpcoesHttp {
                permitir_privados: true,
                ..Default::default()
            },
        });
        Mesa {
            pasta: tempfile::tempdir().unwrap(),
            servidor,
            ferramentas,
        }
    }

    fn ctx(&self) -> Contexto {
        Contexto {
            pasta_trabalho: Some(self.pasta.path().to_path_buf()),
            segredos: Segredos::de_pares(&[("BREVO_CHAVE", "segredo")]),
            ..Default::default()
        }
    }

    fn achar(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        self.ferramentas
            .iter()
            .find(|f| f.perfil().nome == nome)
            .unwrap()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<Saida, ErroFerramenta> {
        self.achar(nome).executar(a, &self.ctx()).await
    }

    fn send_now(&self) -> usize {
        self.servidor
            .chamadas
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.1.contains("sendNow"))
            .count()
    }
}

#[tokio::test]
async fn ler_sem_campanha_traz_listas_remetentes_e_campanhas() {
    let m = Mesa::nova(Servidor::default()).await;
    let s = m.rodar("newsletter.ler", json!({})).await.unwrap();
    let d = s.dados.as_ref().unwrap();
    assert_eq!(d["listas"][0]["id"], 1);
    assert_eq!(d["listas"][0]["pessoas"], 42);
    assert_eq!(d["remetentes"].as_array().unwrap().len(), 1);
    assert_eq!(d["remetentes"][0]["id"], 7);
    assert_eq!(d["ultimas_campanhas"][0]["id"], 99);
    assert!(!format!("{:?}", s.partes).contains("joana@x.com"));
}

#[tokio::test]
async fn ler_campanha_traz_numeros_sem_email() {
    let m = Mesa::nova(Servidor::default()).await;
    let s = m
        .rodar("newsletter.ler", json!({ "campanha": 99 }))
        .await
        .unwrap();
    let d = s.dados.as_ref().unwrap();
    assert_eq!(d["enviados"], 0);
    assert_eq!(d["abriram"], 0);
    assert!(!format!("{:?}", s.partes).contains("joana@x.com"));
}

#[tokio::test]
async fn montar_cria_rascunho_sem_enviar() {
    let m = Mesa::nova(Servidor::default()).await;
    let s = m
        .rodar(
            "newsletter.montar",
            json!({ "assunto": "Novembro", "html": "<p>oi</p>", "lista": 1, "remetente": 7 }),
        )
        .await
        .unwrap();
    assert_eq!(s.dados.unwrap()["id"], 99);
    assert_eq!(m.send_now(), 0);
}

#[tokio::test]
async fn enviar_com_dados_certos_chama_send_now_uma_vez() {
    let m = Mesa::nova(Servidor::default()).await;
    let a = json!({ "campanha": 99, "assunto": "Novembro", "lista": "Clientes", "pessoas": 42 });
    let f = m.achar("newsletter.enviar");
    assert!(f.perfil().aprovacao_obrigatoria && f.perfil().efeito == Efeito::Irreversivel);
    let sim = f
        .aprovacao_pelo_alvo(&a, &Cancelamento::default())
        .await
        .unwrap();
    assert!(sim.contains("42") && sim.contains("Clientes"));
    m.rodar("newsletter.enviar", a).await.unwrap();
    assert_eq!(m.send_now(), 1);
}

#[tokio::test]
async fn enviar_recusa_numero_errado() {
    let m = Mesa::nova(Servidor::default()).await;
    let e = m
        .rodar(
            "newsletter.enviar",
            json!({ "campanha": 99, "assunto": "Novembro", "lista": "Clientes", "pessoas": 41 }),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("42"), "{e}");
    assert_eq!(m.send_now(), 0);
}

#[tokio::test]
async fn enviar_recusa_assunto_trocado() {
    let m = Mesa::nova(Servidor::default()).await;
    let e = m
        .rodar(
            "newsletter.enviar",
            json!({ "campanha": 99, "assunto": "Dezembro", "lista": "Clientes", "pessoas": 42 }),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("Novembro"), "{e}");
    assert_eq!(m.send_now(), 0);
}

#[tokio::test]
async fn send_now_502_nao_e_repetivel() {
    let m = Mesa::nova(Servidor {
        falha_send: true,
        ..Default::default()
    })
    .await;
    let e = m
        .rodar(
            "newsletter.enviar",
            json!({ "campanha": 99, "assunto": "Novembro", "lista": "Clientes", "pessoas": 42 }),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(
            e,
            ErroFerramenta::Falhou {
                repetivel: false,
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(m.send_now(), 1);
}

#[tokio::test]
async fn segmento_e_campanha_ja_enviada_nao_saem() {
    for (servidor, motivo) in [
        (
            Servidor {
                segmento: true,
                ..Default::default()
            },
            "segmento",
        ),
        (
            Servidor {
                enviada: true,
                ..Default::default()
            },
            "rascunho",
        ),
    ] {
        let m = Mesa::nova(servidor).await;
        let e = m
            .rodar(
                "newsletter.enviar",
                json!({ "campanha": 99, "assunto": "Novembro", "lista": "Clientes", "pessoas": 42 }),
            )
            .await
            .unwrap_err();
        assert!(e.to_string().contains(motivo), "{e}");
        assert_eq!(m.send_now(), 0);
    }
}
