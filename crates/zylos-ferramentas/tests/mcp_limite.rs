//! 93.12: o Buffer simulado. Agendar pede o sim dizendo a rede e a hora; o limite do plano vira
//! aviso.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use std::sync::Arc;
use zylos_ferramentas::conectores::achar;
use zylos_ferramentas::mcp::{ferramentas_do_servidor, ConfigServidor};
use zylos_ferramentas::{Cancelamento, Contexto, ErroFerramenta, Ferramenta, Saida};

async fn buffer(Json(v): Json<Value>) -> Response {
    let Some(id) = v.get("id") else {
        return StatusCode::ACCEPTED.into_response();
    };
    let texto =
        |t: String, erro: bool| json!({"isError": erro, "content": [{"type": "text", "text": t}]});
    let args = &v["params"]["arguments"];
    let r = match (v["method"].as_str(), v["params"]["name"].as_str()) {
        (Some("initialize"), _) => json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "buffer", "version": "1"}
        }),
        (Some("tools/list"), _) => json!({"tools": [
            {"name": "list_channels", "annotations": {"readOnlyHint": true}},
            {"name": "create_post", "annotations": {"readOnlyHint": false}}
        ]}),
        (_, Some("list_channels")) => texto(
            json!({"channels": [{"id": "c1", "service": "instagram", "displayName": "Escritório"}]})
                .to_string(),
            false,
        ),
        (_, Some("create_post")) => match args["text"].as_str() {
            Some("fila cheia") => texto(
                "LimitReachedError: 10 scheduled posts on the Free plan".into(),
                true,
            ),
            Some("texto longo") => texto("text exceeds the character limit".into(), true),
            Some(t @ ("mês" | "minuto")) => {
                let espera = if t == "mês" { "86400" } else { "5" };
                return (StatusCode::TOO_MANY_REQUESTS, [("Retry-After", espera)]).into_response();
            }
            _ => texto(json!({"id": "p1", "status": "scheduled"}).to_string(), false),
        },
        _ => json!({}),
    };
    Json(json!({"jsonrpc": "2.0", "id": id, "result": r})).into_response()
}

async fn conectar() -> Vec<Arc<dyn Ferramenta>> {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/mcp", l.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(l, Router::new().route("/mcp", post(buffer)))
            .await
            .unwrap()
    });
    let cfg = ConfigServidor {
        url: Some(url),
        ..achar("buffer").unwrap().servidor()
    };
    ferramentas_do_servidor(&cfg).await.unwrap().1
}

fn qual<'a>(fs: &'a [Arc<dyn Ferramenta>], nome: &str) -> &'a Arc<dyn Ferramenta> {
    fs.iter()
        .find(|f| f.perfil().nome == format!("mcp.buffer.{nome}"))
        .unwrap()
}

async fn publicar(fs: &[Arc<dyn Ferramenta>], texto: &str) -> Result<Saida, ErroFerramenta> {
    let a = json!({"channelId": "c1", "schedulingType": "automatic", "text": texto});
    qual(fs, "create_post")
        .executar(a, &Contexto::default())
        .await
}

fn lido(s: Result<Saida, ErroFerramenta>) -> String {
    match s.unwrap().partes.remove(0) {
        zylos_pensar::conversa::Parte::Texto { texto } => texto,
        p => panic!("{p:?}"),
    }
}

#[tokio::test]
async fn agendar_pede_o_sim_com_a_rede_e_a_hora() {
    let fs = conectar().await;
    let (listar, criar) = (qual(&fs, "list_channels"), qual(&fs, "create_post"));
    assert!(!listar.perfil().aprovacao_obrigatoria);
    assert!(criar.perfil().aprovacao_obrigatoria);

    let hora = "2027-01-05T12:00:00Z";
    let pedido = json!({
        "channelId": "c1", "schedulingType": "automatic", "mode": "customScheduled",
        "dueAt": hora, "text": "Bom dia"
    });
    let motivo = |a: Value| async move {
        criar
            .aprovacao_pelo_alvo(&a, &Cancelamento::new())
            .await
            .unwrap()
    };
    let antes = motivo(pedido.clone()).await;
    assert!(antes.contains("ainda não mostrou"), "{antes}");

    listar
        .executar(json!({}), &Contexto::default())
        .await
        .unwrap();
    let depois = motivo(pedido).await;
    let local = chrono::DateTime::parse_from_rfc3339(hora)
        .unwrap()
        .with_timezone(&chrono::Local)
        .format("%d/%m/%Y às %H:%M")
        .to_string();
    assert!(
        depois.contains("instagram, Escritório") && depois.contains(&local),
        "{depois}"
    );
    publicar(&fs, "Bom dia").await.unwrap();
}

#[tokio::test]
async fn limite_do_plano_vira_aviso() {
    let fs = conectar().await;
    for t in ["fila cheia", "mês"] {
        let s = lido(publicar(&fs, t).await);
        assert!(s.contains("limite do plano"), "{t}: {s}");
    }
    let s = lido(publicar(&fs, "mês").await);
    assert!(s.contains("86400 segundos"), "{s}");
}

#[tokio::test]
async fn erro_que_nao_e_limite_continua_erro() {
    let fs = conectar().await;
    assert!(publicar(&fs, "texto longo").await.is_err());
    let curto = publicar(&fs, "minuto").await.unwrap_err();
    assert!(
        matches!(
            curto,
            ErroFerramenta::Falhou {
                repetivel: true,
                ..
            }
        ),
        "{curto}"
    );
}
