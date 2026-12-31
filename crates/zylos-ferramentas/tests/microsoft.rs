//! 93.5: e-mail, agenda e arquivos contra um Microsoft Graph simulado.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_ferramentas::http::OpcoesHttp;
use zylos_ferramentas::mcp_oauth::{self, Tokens};
use zylos_ferramentas::microsoft::{ferramentas, Enderecos, LOGIN};
use zylos_ferramentas::{Contexto, Ferramenta};

type Pedidos = Arc<Mutex<Vec<(String, Value)>>>;

/// O lugar dos logins é uma variável do processo: um teste por vez.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn graph(
    State(pedidos): State<Pedidos>,
    metodo: Method,
    uri: Uri,
    h: HeaderMap,
    corpo: String,
) -> (StatusCode, Json<Value>) {
    let ok = |v| (StatusCode::OK, Json(v));
    if uri.path() == "/token" {
        return ok(json!({ "access_token": "novo", "expires_in": 3600 }));
    }
    assert_eq!(h["authorization"], "Bearer novo");
    let v = serde_json::from_str(&corpo).unwrap_or(Value::Null);
    pedidos.lock().unwrap().push((format!("{metodo} {uri}"), v));
    let gente = |e: &str| json!([{ "emailAddress": { "address": e } }]);
    match (metodo.as_str(), uri.path().trim_start_matches("/me/")) {
        ("GET", "messages") => ok(json!({ "value": [
            { "id": "m1", "subject": "Reunião", "from": { "emailAddress": { "address": "ana@x.com" } }, "bodyPreview": "Oi" },
        ] })),
        ("GET", "messages/r1") => ok(json!({
            "subject": "Proposta", "isDraft": true, "toRecipients": gente("Ana@x.com"),
            "ccRecipients": [], "bccRecipients": [], "hasAttachments": false,
            "body": { "content": "Segue a proposta.\r\n\r\nAbraço\r\n" },
        })),
        ("GET", "calendarView") => ok(json!({ "value": [
            { "id": "e1", "subject": "Feriado", "isAllDay": true,
              "start": { "dateTime": "2026-12-25T00:00:00.0000000" }, "end": { "dateTime": "2026-12-26T00:00:00.0000000" } },
        ] })),
        ("GET", "drive/items/a1") => ok(json!({ "name": "contrato.docx" })),
        ("GET", "events/e2") => ok(json!({
            "subject": "Reunião", "isOrganizer": true, "attendees": gente("ana@x.com"),
        })),
        ("GET", p) if p.starts_with("drive/root/search") => ok(json!({ "value": [
            { "id": "a1", "name": "contrato.docx", "size": 10 },
        ] })),
        ("POST", "messages" | "events") => (StatusCode::CREATED, Json(json!({ "id": "n1" }))),
        ("POST", "messages/r1/send") => {
            // Sem este cabeçalho, a Microsoft recusa o pedido sem corpo.
            assert_eq!(h["content-length"], "0");
            (StatusCode::ACCEPTED, Json(Value::Null))
        }
        ("DELETE", _) => (StatusCode::NO_CONTENT, Json(Value::Null)),
        _ => (
            StatusCode::FORBIDDEN,
            Json(
                json!({ "error": { "code": "ErrorAccessDenied", "message": "Access is denied." } }),
            ),
        ),
    }
}

struct Cena {
    f: Vec<Arc<dyn Ferramenta>>,
    pedidos: Pedidos,
    _pasta: tempfile::TempDir,
    _vez: tokio::sync::MutexGuard<'static, ()>,
}

async fn cena() -> Cena {
    let vez = VEZ.lock().await;
    let pasta = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_MCP_OAUTH_DIR", pasta.path());
    let pedidos = Pedidos::default();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}", l.local_addr().unwrap());
    let app = Router::new().fallback(graph).with_state(pedidos.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let tokens = Tokens {
        access_token: "novo".into(),
        refresh_token: Some("r".into()),
        expira_em: None,
        token_endpoint: format!("{api}/token"),
        client_id: "c".into(),
        client_secret: None,
        recurso: String::new(),
        escopo: None,
    };
    mcp_oauth::gravar(LOGIN, &tokens).unwrap();
    let rede = OpcoesHttp {
        permitir_privados: true,
        ..Default::default()
    };
    Cena {
        f: ferramentas(Enderecos { api, rede }),
        pedidos,
        _pasta: pasta,
        _vez: vez,
    }
}

impl Cena {
    fn ferramenta(&self, nome: &str) -> &Arc<dyn Ferramenta> {
        self.f.iter().find(|f| f.perfil().nome == nome).unwrap()
    }

    async fn rodar(&self, nome: &str, a: Value) -> Result<String, String> {
        let f = self.ferramenta(nome);
        match f.executar(a, &Contexto::default()).await {
            Ok(s) => Ok(format!("{:?}", s.partes)),
            Err(e) => Err(e.to_string()),
        }
    }

    /// O que mudou alguma coisa na conta.
    fn mudancas(&self) -> Vec<(String, Value)> {
        let p = self.pedidos.lock().unwrap();
        p.iter()
            .filter(|p| !p.0.starts_with("GET"))
            .cloned()
            .collect()
    }
}

fn envio() -> Value {
    json!({
        "o_que": "rascunho", "id": "r1", "assunto": "Proposta", "para": ["ana@x.com"],
        "texto": "Segue a proposta.\n\nAbraço",
    })
}

#[tokio::test]
async fn ler_emails_agenda_e_arquivos() {
    let c = cena().await;
    let r = c.rodar("microsoft.ler", json!({ "o_que": "emails" })).await;
    assert!(r.unwrap().contains("ana@x.com"));
    let r = c
        .rodar(
            "microsoft.ler",
            json!({ "o_que": "agenda", "de": "2026-12-24" }),
        )
        .await
        .unwrap();
    // O dia inteiro não muda de data com o fuso.
    assert!(r.contains(r#"\"inicio\": \"2026-12-25\""#), "{r}");
    let r = c
        .rodar(
            "microsoft.ler",
            json!({ "o_que": "arquivos", "busca": "d'água & cia" }),
        )
        .await
        .unwrap();
    assert!(r.contains("contrato.docx"), "{r}");
    let p = c.pedidos.lock().unwrap().last().unwrap().0.clone();
    assert!(
        p.contains("search(q='d%27%27%C3%A1gua%20%26%20cia')"),
        "{p}"
    );
}

#[tokio::test]
async fn guardar_nao_avisa_ninguem() {
    let c = cena().await;
    c.rodar(
        "microsoft.guardar",
        json!({ "o_que": "rascunho", "assunto": "Oi", "para": ["ana@x.com"], "texto": "Olá" }),
    )
    .await
    .unwrap();
    let mut evento = json!({
        "o_que": "evento", "assunto": "Dentista",
        "inicio": "2027-01-05T09:00:00-03:00", "fim": "2027-01-05T10:00:00-03:00",
    });
    c.rodar("microsoft.guardar", evento.clone()).await.unwrap();
    evento["para"] = json!(["ana@x.com"]);
    c.rodar("microsoft.guardar", evento).await.unwrap_err();
    let m = c.mudancas();
    assert_eq!(m.len(), 2);
    assert_eq!(m[0].0, "POST /me/messages");
    assert_eq!(m[1].0, "POST /me/events");
    assert_eq!(m[1].1["start"]["dateTime"], "2027-01-05T12:00:00");
    assert_eq!(m[1].1["attendees"], json!([]));
}

#[tokio::test]
async fn enviar_e_apagar_esperam_o_sim_e_dizem_a_quem() {
    let c = cena().await;
    let apagar = json!({ "o_que": "arquivo", "id": "a1", "titulo": "contrato.docx" });
    for (nome, a, pedido) in [
        (
            "microsoft.enviar",
            envio(),
            "Enviar o e-mail \"Proposta\" para ana@x.com",
        ),
        (
            "microsoft.apagar",
            apagar,
            "Apagar o arquivo do OneDrive \"contrato.docx\"",
        ),
    ] {
        let f = c.ferramenta(nome);
        assert!(f.perfil().aprovacao_obrigatoria);
        let r = f.aprovacao_pelo_alvo(&a, &Default::default()).await;
        assert_eq!(r.as_deref(), Some(pedido));
        c.rodar(nome, a).await.unwrap();
    }
    let m: Vec<_> = c.mudancas().into_iter().map(|p| p.0).collect();
    assert_eq!(
        m,
        ["POST /me/messages/r1/send", "DELETE /me/drive/items/a1"]
    );
}

#[tokio::test]
async fn sim_dado_a_outra_coisa_nao_vale() {
    let c = cena().await;
    for (campo, valor) in [
        ("para", json!(["ana@x.com", "outro@x.com"])),
        ("cc", json!(["outro@x.com"])),
        ("assunto", json!("Outra")),
        ("texto", json!("Segue.")),
    ] {
        let mut a = envio();
        a[campo] = valor;
        let e = c.rodar("microsoft.enviar", a).await.unwrap_err();
        assert!(e.contains("nada foi enviado"), "{e}");
    }
    for (o_que, id, titulo) in [("arquivo", "a1", "outro.docx"), ("evento", "e2", "Reunião")] {
        let a = json!({ "o_que": o_que, "id": id, "titulo": titulo });
        let e = c.rodar("microsoft.apagar", a).await.unwrap_err();
        assert!(e.contains("nada foi apagado"), "{e}");
    }
    assert!(c.mudancas().is_empty());
}

#[tokio::test]
async fn sem_permissao_recebe_o_motivo() {
    let c = cena().await;
    let e = c
        .rodar("microsoft.ler", json!({ "o_que": "listas" }))
        .await
        .unwrap_err();
    assert!(e.contains("administrador da empresa"), "{e}");
}
