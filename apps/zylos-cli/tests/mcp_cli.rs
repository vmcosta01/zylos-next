//! F27.2 de ponta a ponta com o binário `zylos-cli mcp`: um cliente MCP em Rust sobe a CLI
//! e conversa pelo stdio. Cobre os três caminhos de achar o gateway: o anunciado em
//! `~/.zylos/gateway.json`, o embutido (sobe `zylos-gateway` sozinho e ele sai junto) e o
//! `--autonomo` (`zylos-gateway --mcp-stdio`).

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};

/// O `zylos-gateway` do mesmo `target/`; compila se ainda não existe.
fn binario_gateway() -> PathBuf {
    let cli = PathBuf::from(env!("CARGO_BIN_EXE_zylos-cli"));
    let gw = cli
        .with_file_name("zylos-gateway")
        .with_extension(std::env::consts::EXE_EXTENSION);
    if !gw.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let st = std::process::Command::new(cargo)
            .args(["build", "-p", "zylos-gateway", "--bin", "zylos-gateway"])
            .status()
            .expect("cargo build do gateway");
        assert!(st.success(), "não compilei o zylos-gateway");
    }
    assert!(gw.exists(), "sem {}", gw.display());
    gw
}

fn cli(home: &Path, args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .arg("mcp")
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("HERMES_HOME", home.join("hermes"))
        .env("ZYLOS_GATEWAY_BIN", binario_gateway())
        // A pasta de dados é a da casa de teste, não a que o cargo define.
        .env_remove("ZYLOS_DADOS")
        .env_remove("ZYLOS_GATEWAY_URL")
        .env_remove("ZYLOS_AUTH_SECRET")
        .env_remove("ZYLOS_TOKEN")
        .env("RUST_LOG", "warn")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("zylos-cli sobe")
}

/// Manda as mensagens, lê até ter as respostas de `ids`, fecha a entrada e espera sair.
/// Devolve as respostas e o stderr. Toda linha do stdout tem de ser JSON-RPC.
async fn conversar(mut filho: Child, msgs: &[Value], ids: &[i64]) -> (Vec<Value>, String) {
    let mut entrada = filho.stdin.take().unwrap();
    let mut saida = BufReader::new(filho.stdout.take().unwrap()).lines();
    let erro = filho.stderr.take().unwrap();
    let log = tokio::spawn(async move {
        let mut l = BufReader::new(erro).lines();
        let mut t = String::new();
        while let Ok(Some(x)) = l.next_line().await {
            t.push_str(&x);
            t.push('\n');
        }
        t
    });
    for m in msgs {
        entrada
            .write_all(format!("{m}\n").as_bytes())
            .await
            .unwrap();
    }
    entrada.flush().await.unwrap();
    let mut respostas = Vec::new();
    while !ids
        .iter()
        .all(|i| respostas.iter().any(|r: &Value| r["id"] == json!(i)))
    {
        let linha = tokio::time::timeout(Duration::from_secs(120), saida.next_line())
            .await
            .expect("resposta a tempo")
            .unwrap()
            .unwrap_or_else(|| panic!("a saída fechou antes das respostas"));
        let v: Value = serde_json::from_str(&linha)
            .unwrap_or_else(|e| panic!("linha fora do protocolo no stdout ({e}): {linha}"));
        assert_eq!(v["jsonrpc"], "2.0", "{v}");
        respostas.push(v);
    }
    drop(entrada);
    let st = tokio::time::timeout(Duration::from_secs(30), filho.wait())
        .await
        .expect("a CLI sai quando a entrada fecha")
        .unwrap();
    let log = log.await.unwrap();
    assert!(st.success(), "{st}: {log}");
    (respostas, log)
}

fn inicio() -> Value {
    json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18",
        "capabilities":{},"clientInfo":{"name":"teste-cli","version":"1"}}})
}

fn por_id(v: &[Value], id: i64) -> Value {
    v.iter().find(|m| m["id"] == json!(id)).cloned().unwrap()
}

#[derive(Default)]
struct Visto {
    pedidos: Vec<(String, Option<String>)>,
    apagadas: usize,
}

#[tokio::test]
async fn usa_o_gateway_anunciado() {
    let visto = Arc::new(Mutex::new(Visto::default()));
    let v2 = visto.clone();
    let app = axum::Router::new()
        .route("/api/v1/health", get(|| async { "ok" }))
        .route(
            "/api/v1/mcp",
            post(move |cab: HeaderMap, corpo: String| {
                let v = v2.clone();
                async move {
                    let m: Value = serde_json::from_str(&corpo).unwrap();
                    let metodo = m["method"].as_str().unwrap_or("").to_string();
                    let sessao = cab
                        .get("mcp-session-id")
                        .map(|s| s.to_str().unwrap().to_string());
                    v.lock().unwrap().pedidos.push((metodo.clone(), sessao));
                    let r: Response = match metodo.as_str() {
                        "initialize" => {
                            let mut r = axum::Json(json!({"jsonrpc":"2.0","id":m["id"],
                                "result":{"protocolVersion":"2025-06-18","serverInfo":{"name":"falso"}}}))
                            .into_response();
                            r.headers_mut()
                                .insert("mcp-session-id", "sessao-1".parse().unwrap());
                            r
                        }
                        "tools/list" => axum::Json(
                            json!({"jsonrpc":"2.0","id":m["id"],"result":{"tools":[{"name":"x"}]}}),
                        )
                        .into_response(),
                        _ => StatusCode::ACCEPTED.into_response(),
                    };
                    r
                }
            })
            .delete({
                let v = visto.clone();
                move || {
                    let v = v.clone();
                    async move {
                        v.lock().unwrap().apagadas += 1;
                        StatusCode::NO_CONTENT
                    }
                }
            }),
        );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = l.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join(".zylos")).unwrap();
    std::fs::write(
        d.path().join(".zylos").join("gateway.json"),
        json!({"porta": porta, "host": "127.0.0.1"}).to_string(),
    )
    .unwrap();
    let (r, log) = conversar(
        cli(d.path(), &[]),
        &[
            inicio(),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        ],
        &[1, 2],
    )
    .await;
    assert_eq!(
        por_id(&r, 1)["result"]["serverInfo"]["name"],
        "falso",
        "{log}"
    );
    assert_eq!(por_id(&r, 2)["result"]["tools"][0]["name"], "x");
    let v = visto.lock().unwrap();
    // Depois do initialize, toda mensagem leva a sessão; no fim, a sessão é apagada.
    assert!(v
        .pedidos
        .iter()
        .filter(|(m, _)| m != "initialize")
        .all(|(_, s)| s.as_deref() == Some("sessao-1")));
    assert_eq!(v.apagadas, 1);
    assert!(!log.contains("embutido"), "não devia subir gateway: {log}");
}

/// Sem gateway nenhum: a CLI sobe o embutido, as chamadas rodam nele e, quando a CLI sai,
/// ele sai junto.
#[tokio::test]
async fn sobe_o_embutido_e_ele_sai_junto() {
    let d = tempfile::tempdir().unwrap();
    // Gateway explícito que não responde: força o embutido sem depender da porta 3000.
    let morta = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let url = format!("http://127.0.0.1:{morta}");
    let (r, log) = conversar(
        cli(
            d.path(),
            &["--gateway-url", &url, "--ferramentas", "matematica.*"],
        ),
        &[
            inicio(),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"matematica.calcular",
                "arguments":{"expressao":"6*7"}}}),
        ],
        &[1, 2, 3],
    )
    .await;
    assert_eq!(
        por_id(&r, 1)["result"]["serverInfo"]["name"],
        "zylos",
        "{log}"
    );
    let nomes: Vec<String> = por_id(&r, 2)["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_string))
        .collect();
    assert!(
        nomes.iter().all(|n| n.starts_with("matematica.")),
        "{nomes:?}"
    );
    let c = por_id(&r, 3);
    assert_eq!(c["result"]["isError"], false, "{c}");
    assert!(c["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("42"));
    // O embutido anunciou a porta no stderr; depois que a CLI saiu, ninguém mais ouve lá.
    let embutido = log
        .lines()
        .find_map(|l| l.split("gateway embutido em ").nth(1))
        .unwrap_or_else(|| panic!("a CLI não subiu o embutido: {log}"))
        .trim()
        .trim_start_matches("http://")
        .to_string();
    let mut fechou = false;
    for _ in 0..60 {
        if tokio::net::TcpStream::connect(&embutido).await.is_err() {
            fechou = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(fechou, "o gateway embutido em {embutido} ficou de pé");
}

#[tokio::test]
async fn autonomo_roda_o_motor_sem_gateway() {
    let d = tempfile::tempdir().unwrap();
    let (r, log) = conversar(
        cli(d.path(), &["--autonomo", "--ferramentas", "matematica.*"]),
        &[
            inicio(),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"matematica.calcular",
                "arguments":{"expressao":"2+2"}}}),
        ],
        &[1, 2],
    )
    .await;
    assert_eq!(
        por_id(&r, 1)["result"]["serverInfo"]["name"],
        "zylos",
        "{log}"
    );
    assert!(por_id(&r, 2)["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains('4'));
    assert!(!log.contains("embutido"), "{log}");
}
