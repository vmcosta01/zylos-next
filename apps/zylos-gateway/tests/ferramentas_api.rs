//! `/api/v1/ferramentas` e `/api/v1/mcp/servidores`.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_pensar::Config;

const SERVIDOR_PY: &str = r#"
import json, sys
for linha in sys.stdin:
    m = json.loads(linha)
    if "id" not in m:
        continue
    met = m["method"]
    if met == "initialize":
        r = {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}}
    elif met == "tools/list":
        r = {"tools": [{"name": "eco", "inputSchema": {"type": "object"}}]}
    else:
        r = {"content": [{"type": "text", "text": "ok"}]}
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
"#;

fn python() -> Option<String> {
    ["python3", "python"]
        .into_iter()
        .find(|p| {
            std::process::Command::new(p)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
        .map(str::to_string)
}

async fn pedir(app: &Router, m: Method, uri: &str, corpo: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(m).uri(uri);
    let body = match corpo {
        Some(c) => {
            b = b.header("content-type", "application/json");
            Body::from(c.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let s = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 1 << 22).await.unwrap();
    (s, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn lista_e_cadastra_mcp() {
    let d = tempfile::tempdir().unwrap();
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: None,
            tempo_limite: std::time::Duration::from_secs(5),
        },
        Default::default(),
        Registro::com_nativas(),
    )
    .com_arquivo_mcp(d.path().join("mcp.toml"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );

    let (s, v) = pedir(&app, Method::GET, "/api/v1/ferramentas", None).await;
    assert_eq!(s, StatusCode::OK);
    let nomes: Vec<&str> = v["ferramentas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["nome"].as_str().unwrap())
        .collect();
    assert!(nomes.contains(&"arquivos.escrever"));

    let (s, v) = pedir(&app, Method::GET, "/api/v1/mcp/servidores", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["servidores"], json!([]));

    let Some(py) = python() else { return };
    let script = d.path().join("srv.py");
    std::fs::write(&script, SERVIDOR_PY).unwrap();
    let (s, v) = pedir(
        &app,
        Method::POST,
        "/api/v1/mcp/servidores",
        Some(json!({
            "nome": "eco",
            "comando": py,
            "args": [script.to_string_lossy()],
            "env": {"SEGREDO": "nao-mostrar"},
            "efeito": "leitura"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["estado"]["ferramentas"], 1);

    let (_, v) = pedir(&app, Method::GET, "/api/v1/ferramentas", None).await;
    let eco = v["ferramentas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["nome"] == "mcp.eco.eco")
        .cloned()
        .unwrap();
    assert_eq!(eco["origem"], "mcp");
    assert_eq!(eco["efeito"], "leitura");

    let (_, v) = pedir(&app, Method::GET, "/api/v1/mcp/servidores", None).await;
    assert!(!v.to_string().contains("nao-mostrar"), "{v}");
    assert_eq!(v["servidores"][0]["env"], json!(["SEGREDO"]));
    assert_eq!(v["servidores"][0]["estado"]["conectado"], true);

    let (s, _) = pedir(
        &app,
        Method::POST,
        "/api/v1/mcp/servidores",
        Some(json!({"nome": "eco", "comando": "x"})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    let (s, _) = pedir(&app, Method::DELETE, "/api/v1/mcp/servidores/eco", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, v) = pedir(&app, Method::GET, "/api/v1/ferramentas", None).await;
    assert!(!v.to_string().contains("mcp.eco.eco"));
}
