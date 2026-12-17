//! F27.2 de ponta a ponta: o binário `zylos-gateway --mcp-stdio` fala MCP pela entrada e
//! saída padrão, sem abrir porta, e sai quando a entrada fecha. Na saída só vai protocolo.

use std::process::Stdio;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

#[tokio::test]
async fn binario_fala_mcp_pelo_stdio() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let mut filho = Command::new(env!("CARGO_BIN_EXE_zylos-gateway"))
        .args(["--mcp-stdio", "--ferramentas", "matematica.*"])
        .current_dir(p)
        .env("HOME", p)
        .env("USERPROFILE", p)
        .env("HERMES_HOME", p.join("hermes"))
        .env("ZYLOS_EXECUCOES_DB", p.join(".zylos").join("execucoes.db"))
        .env(
            "ZYLOS_MEMORY_DB",
            format!("sqlite:{}", p.join("memoria.db").display()),
        )
        // Porta ocupada de propósito: no modo stdio o gateway não pode tentar abri-la.
        .env("ZYLOS_LISTEN", "256.0.0.1:1")
        .env_remove("ZYLOS_AUTH_SECRET")
        .env("RUST_LOG", "info")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("o binário do gateway sobe");
    let mut entrada = filho.stdin.take().unwrap();
    let mut saida = BufReader::new(filho.stdout.take().unwrap()).lines();
    let erro = filho.stderr.take().unwrap();
    let log = tokio::spawn(async move {
        let mut l = BufReader::new(erro).lines();
        let mut tudo = String::new();
        while let Ok(Some(x)) = l.next_line().await {
            tudo.push_str(&x);
            tudo.push('\n');
        }
        tudo
    });

    for m in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18",
            "capabilities":{},"clientInfo":{"name":"teste-stdio","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"matematica.calcular",
            "arguments":{"expressao":"6*7"}}}),
    ] {
        entrada
            .write_all(format!("{m}\n").as_bytes())
            .await
            .unwrap();
    }
    entrada.flush().await.unwrap();

    let mut respostas = std::collections::HashMap::new();
    while respostas.len() < 3 {
        let linha = tokio::time::timeout(Duration::from_secs(120), saida.next_line())
            .await
            .expect("resposta a tempo")
            .unwrap()
            .unwrap_or_else(|| panic!("saída fechou cedo"));
        let v: Value = serde_json::from_str(&linha)
            .unwrap_or_else(|e| panic!("linha fora do protocolo na saída ({e}): {linha}"));
        if let Some(id) = v.get("id").and_then(Value::as_i64) {
            respostas.insert(id, v);
        }
    }
    assert_eq!(respostas[&1]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(respostas[&1]["result"]["serverInfo"]["name"], "zylos");
    let nomes: Vec<&str> = respostas[&2]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(nomes.contains(&"matematica.calcular"), "{nomes:?}");
    assert!(
        nomes.iter().all(|n| n.starts_with("matematica.")),
        "{nomes:?}"
    );
    let r = &respostas[&3]["result"];
    assert_eq!(r["isError"], false, "{r}");
    assert!(
        r["content"][0]["text"].as_str().unwrap().contains("42"),
        "{r}"
    );

    // A entrada fecha: o processo sai sozinho.
    drop(entrada);
    let st = tokio::time::timeout(Duration::from_secs(30), filho.wait())
        .await
        .expect("o gateway sai quando a entrada fecha")
        .unwrap();
    let log = log.await.unwrap();
    assert!(st.success(), "{st}: {log}");
}

/// Gateway embutido do `zylos-cli mcp`: com `ZYLOS_SAIR_COM_ENTRADA=1` ele sai quando o cano da
/// entrada fecha (a CLI morreu, até por sinal), em vez de ficar órfão ouvindo a porta.
#[tokio::test]
async fn embutido_sai_quando_a_cli_some() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let porta = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut filho = Command::new(env!("CARGO_BIN_EXE_zylos-gateway"))
        .current_dir(p)
        .env("HOME", p)
        .env("USERPROFILE", p)
        .env("HERMES_HOME", p.join("hermes"))
        .env("ZYLOS_EXECUCOES_DB", p.join(".zylos").join("execucoes.db"))
        .env(
            "ZYLOS_MEMORY_DB",
            format!("sqlite:{}", p.join("memoria.db").display()),
        )
        .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
        .env("ZYLOS_SAIR_COM_ENTRADA", "1")
        .env_remove("ZYLOS_AUTH_SECRET")
        .env("RUST_LOG", "warn")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    // Espera a porta abrir.
    let mut de_pe = false;
    for _ in 0..480 {
        if tokio::net::TcpStream::connect(("127.0.0.1", porta))
            .await
            .is_ok()
        {
            de_pe = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(de_pe, "o gateway não abriu a porta");
    drop(filho.stdin.take());
    let st = tokio::time::timeout(Duration::from_secs(30), filho.wait())
        .await
        .expect("o gateway sai quando a entrada fecha")
        .unwrap();
    assert!(st.success(), "{st}");
}

/// F61.16: com a configuração quebrada o binário não morre; responde MCP e diz o motivo.
#[tokio::test]
async fn sem_o_motor_o_binario_responde_o_motivo() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let cfg = p.join("ruim.toml");
    std::fs::write(&cfg, "isto não é toml [[[").unwrap();
    let mut filho = Command::new(env!("CARGO_BIN_EXE_zylos-gateway"))
        .arg("--mcp-stdio")
        .current_dir(p)
        .env("HOME", p)
        .env("USERPROFILE", p)
        .env("ZYLOS_CONFIG", &cfg)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("o binário do gateway sobe");
    let mut entrada = filho.stdin.take().unwrap();
    let mut saida = BufReader::new(filho.stdout.take().unwrap()).lines();
    async fn mandar(entrada: &mut tokio::process::ChildStdin, m: Value) {
        entrada
            .write_all(format!("{m}\n").as_bytes())
            .await
            .unwrap();
    }
    async fn ler(saida: &mut tokio::io::Lines<BufReader<tokio::process::ChildStdout>>) -> Value {
        let l = tokio::time::timeout(Duration::from_secs(60), saida.next_line())
            .await
            .expect("o servidor respondeu")
            .unwrap()
            .expect("uma linha");
        serde_json::from_str::<Value>(&l).unwrap()
    }
    // O MCP manda esperar a resposta do initialize antes do próximo pedido; mandando os dois
    // juntos, o servidor pode responder a chamada primeiro (visto no CI).
    mandar(
        &mut entrada,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18",
            "capabilities":{},"clientInfo":{"name":"t","version":"1"}}}),
    )
    .await;
    let init = ler(&mut saida).await;
    assert!(
        init["result"]["instructions"]
            .as_str()
            .unwrap_or("")
            .contains("ZYLOS_CONFIG"),
        "{init}"
    );
    mandar(
        &mut entrada,
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"matematica.calcular","arguments":{}}}),
    )
    .await;
    let r = ler(&mut saida).await;
    assert_eq!(r["id"], 2, "{r}");
    assert_eq!(r["result"]["isError"], true, "{r}");
    assert!(r["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("indisponível"));
    drop(entrada);
    let fim = tokio::time::timeout(Duration::from_secs(20), filho.wait())
        .await
        .expect("sai quando a entrada fecha")
        .unwrap();
    assert!(fim.success(), "{fim:?}");
}
