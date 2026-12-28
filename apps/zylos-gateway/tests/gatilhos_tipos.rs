//! F34.12: cada tipo de gatilho, do acontecimento real até o pedido chegar ao modelo, e o
//! arquivo vigiado em menos de 2 s. O "de tempos em tempos" depende do relógio (de 5 em 5 min
//! no mínimo) e fica no teste de `gatilhos_api`; o do GitHub está em `gatilhos_tela.rs`.

mod gatilhos_comum;

use std::time::Duration;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use gatilhos_comum::{montar, pedir, servir};
use serde_json::{json, Value};
use zylos_ferramentas::mcp::{ClienteMcp, ConfigServidor};
use zylos_ferramentas::{fundo, Contexto};

const REGRAS: &str = r#"
[[gatilho]]
id = "nota"
quando = { arquivo = "notas/*.md" }
bot = "forte"
prompt = "Mudou o arquivo {arquivo}"

[[gatilho]]
id = "minuto"
quando = { horario = "* * * * *" }
bot = "forte"
prompt = "Chegou a hora marcada"

[[gatilho]]
id = "alerta"
quando = { webhook = true }
bot = "barato"
prompt = "Outro sistema chamou: {corpo}"

[[gatilho]]
id = "depois"
quando = { bot_terminou = "barato" }
bot = "plantao"
prompt = "O outro bot acabou: {resultado}"

[[gatilho]]
id = "fim"
quando = { processo_terminou = "compilar" }
bot = "forte"
prompt = "O comando acabou: {resultado}"

[[gatilho]]
id = "linha"
quando = { processo_escreveu = { comando = "compilar", texto = "pronto" } }
bot = "forte"
prompt = "O comando escreveu: {linha}"

[[gatilho]]
id = "agenda"
quando = { mcp = { servidor = "agenda", evento = "resources/updated" } }
bot = "forte"
prompt = "O conector avisou: {dados}"
"#;

/// Um servidor MCP que, no meio de uma chamada, avisa que um recurso mudou.
async fn conector(Json(m): Json<Value>) -> Response {
    let resultado = match m["method"].as_str().unwrap_or_default() {
        "initialize" => json!({
            "protocolVersion": "2025-06-18", "capabilities": {"tools": {}},
            "serverInfo": {"name": "agenda", "version": "1"},
        }),
        "tools/list" => json!({"tools": [{"name": "olhar", "inputSchema": {"type": "object"}}]}),
        "tools/call" => json!({"content": [{"type": "text", "text": "ok"}]}),
        _ => return StatusCode::ACCEPTED.into_response(),
    };
    let resposta = json!({"jsonrpc": "2.0", "id": m["id"], "result": resultado});
    if m["method"] != "tools/call" {
        return Json(resposta).into_response();
    }
    let aviso = json!({
        "jsonrpc": "2.0", "method": "notifications/resources/updated",
        "params": {"uri": "agenda://hoje"},
    });
    let fluxo = format!("data: {aviso}\n\ndata: {resposta}\n\n");
    ([("content-type", "text/event-stream")], fluxo).into_response()
}

fn comando() -> tokio::process::Command {
    let (programa, opcao) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let mut c = tokio::process::Command::new(programa);
    c.args([opcao, "echo pronto"]);
    c
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cada_tipo_acorda_o_bot() {
    let d = tempfile::tempdir().unwrap();
    let (app, st, pedidos) = montar(d.path()).await;
    let projeto = d.path().join("projeto");
    std::fs::create_dir_all(projeto.join("notas")).unwrap();
    std::fs::write(projeto.join("notas/a.md"), "um").unwrap();
    std::fs::write(projeto.join(".zylos/gatilhos.toml"), REGRAS).unwrap();
    zylos_gateway::gatilhos_api::ligar(st);

    pedidos.esperar("Chegou a hora marcada").await;

    // A vigia da pasta já está de pé quando a primeira batida, que soltou o horário, passou.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(pedidos.com("Mudou o arquivo"), 0);
    std::fs::write(projeto.join("notas/a.md"), "dois").unwrap();
    let demora = pedidos.esperar("Mudou o arquivo").await;
    assert!(demora < Duration::from_secs(2), "demorou {demora:?}");
    assert_eq!(pedidos.com("notas/a.md"), 1);

    let (_, v) = pedir(&app, "GET", "/api/v1/gatilhos", Value::Null).await;
    let endereco = v["webhook"].as_str().unwrap().replace("<id>", "alerta");
    let (s, _) = pedir(&app, "POST", &endereco, json!("disco cheio")).await;
    assert_eq!(s, StatusCode::ACCEPTED);
    pedidos.esperar("disco cheio").await;
    // O bot do webhook terminou, e isso acorda o outro.
    pedidos.esperar("O outro bot acabou").await;

    let ctx = Contexto {
        id_execucao: "e1".into(),
        ..Default::default()
    };
    fundo::iniciar(comando(), "compilar tudo", &ctx, Duration::from_secs(30)).unwrap();
    pedidos.esperar("O comando escreveu").await;
    pedidos.esperar("O comando acabou").await;

    let url = servir(Router::new().route("/mcp", post(conector))).await;
    let cfg = ConfigServidor {
        nome: "agenda".into(),
        url: Some(format!("{url}/mcp")),
        ligado: true,
        ..Default::default()
    };
    let cliente = ClienteMcp::conectar(&cfg).await.unwrap();
    cliente.chamar("olhar", json!({})).await.unwrap();
    pedidos.esperar("agenda://hoje").await;
}
