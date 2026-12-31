//! Supervisão humana: a escolha da tela, gravada e lida pelo binário de verdade.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

struct Gateway {
    url: String,
    filho: Child,
}

impl Drop for Gateway {
    fn drop(&mut self) {
        let _ = self.filho.kill();
        let _ = self.filho.wait();
    }
}

fn porta_livre() -> std::io::Result<u16> {
    std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()
        .map(|a| a.port())
}

async fn subir(dados: &Path) -> Result<Gateway, Box<dyn std::error::Error>> {
    let porta = porta_livre()?;
    let binario = PathBuf::from(env!("CARGO_BIN_EXE_zylos-gateway"));
    let log = std::fs::File::create(dados.join("gateway.log"))?;
    let mut cmd = Command::new(binario);
    cmd.current_dir(dados)
        .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
        .env("ZYLOS_DADOS", dados)
        .env("ZYLOS_COCKPIT_DIR", "")
        .env("HOME", dados)
        .env("USERPROFILE", dados)
        .env("ZYLOS_BOTS_DIR", dados.join("bots"))
        .env("ZYLOS_PROVEDORES", dados.join("provedores.toml"))
        .env("ZYLOS_SHUTDOWN_TIMEOUT_SECS", "2")
        .env("ZYLOS_RUNTIMES_DOWNLOAD", "0")
        .env("ZYLOS_RATE_LIMIT_RPS", "1000")
        .env_remove("ZYLOS_AUTH_SECRET")
        .env("RUST_LOG", "warn")
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    let filho = Gateway {
        url: format!("http://127.0.0.1:{porta}"),
        filho: cmd.spawn()?,
    };
    let url = &filho.url;
    let http = reqwest::Client::new();
    let fim = Instant::now() + Duration::from_secs(90);
    loop {
        if let Ok(r) = http.get(format!("{url}/api/v1/health")).send().await {
            if r.status().is_success() {
                break;
            }
        }
        if Instant::now() >= fim {
            return Err("o gateway não respondeu em 90 s".into());
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    Ok(filho)
}

async fn get(url: &str) -> Value {
    let r = reqwest::get(format!("{url}/api/v1/supervisao"))
        .await
        .expect("GET");
    assert_eq!(r.status(), 200);
    r.json().await.expect("json")
}

async fn put(url: &str, corpo: Value) -> u16 {
    reqwest::Client::new()
        .put(format!("{url}/api/v1/supervisao"))
        .json(&corpo)
        .send()
        .await
        .expect("PUT")
        .status()
        .as_u16()
}

#[tokio::test]
async fn escolha_fica_guardada_e_nome_errado_e_recusado() {
    let dados = tempfile::TempDir::new().expect("pasta temporária");
    let bot = dados.path().join("bots").join("ana");
    std::fs::create_dir_all(&bot).expect("pasta do bot");
    std::fs::write(bot.join("bot.toml"), "nome = \"ana\"\n").expect("bot.toml");

    let g = subir(dados.path()).await.expect("subir");
    let v = get(&g.url).await;
    assert_eq!(
        v["supervisao"]["geral"]["supervisao"], true,
        "nasce com supervisão"
    );
    assert_eq!(v["passos"].as_array().map(Vec::len), Some(5));
    assert!(v["bots"]
        .as_array()
        .is_some_and(|b| b.contains(&json!("ana"))));

    let nova = json!({
        "geral": {"supervisao": false, "liberados": ["enviar"]},
        "bots": {"ana": {"supervisao": true}},
    });
    assert_eq!(put(&g.url, nova).await, 200);
    let desconhecido = json!({"bots": {"ninguem": {"supervisao": false}}});
    assert_eq!(put(&g.url, desconhecido).await, 400);
    let passo_errado = json!({"geral": {"supervisao": false, "liberados": ["tudo"]}});
    assert_eq!(put(&g.url, passo_errado).await, 422);
    drop(g);

    let g = subir(dados.path()).await.expect("subir de novo");
    let v = get(&g.url).await;
    assert_eq!(v["supervisao"]["geral"]["liberados"], json!(["enviar"]));
    assert_eq!(v["supervisao"]["bots"]["ana"]["supervisao"], true);
}
