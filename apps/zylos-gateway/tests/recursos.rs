//! 90.5: o que se liga na tela vale quando o gateway reabre, com o binário de verdade.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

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

async fn subir(dados: &Path, sistema: Option<&str>) -> Result<Gateway, Box<dyn std::error::Error>> {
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
        .stderr(log)
        .env_remove("ZYLOS_LEMBRANCA");
    if let Some(valor) = sistema {
        cmd.env("ZYLOS_LEMBRANCA", valor);
    }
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

async fn get_recursos(url: &str) -> Value {
    let r = reqwest::get(format!("{url}/api/v1/recursos"))
        .await
        .expect("GET /recursos");
    assert_eq!(r.status(), 200, "GET /recursos");
    r.json().await.expect("json de /recursos")
}

async fn put_recurso(url: &str, id: &str, ligado: bool) -> reqwest::Response {
    reqwest::Client::new()
        .put(format!("{url}/api/v1/recursos/{id}"))
        .json(&serde_json::json!({ "ligado": ligado }))
        .send()
        .await
        .expect("PUT /recursos")
}

fn achar<'a>(v: &'a Value, id: &str) -> &'a Value {
    v["recursos"]
        .as_array()
        .expect("recursos é lista")
        .iter()
        .find(|r| r["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("recurso {id} não veio"))
}

#[tokio::test]
async fn ligar_e_desligar_vale_na_reabertura() {
    let dados = tempfile::TempDir::new().expect("pasta temporária");
    let g = subir(dados.path(), None).await.expect("subir");
    let r = put_recurso(&g.url, "lembranca", true).await;
    assert_eq!(r.status(), 200, "PUT lembranca");
    let v = get_recursos(&g.url).await;
    let item = achar(&v, "lembranca");
    assert_eq!(item["ligado_agora"].as_bool(), Some(false));
    assert_eq!(item["ligado_depois"].as_bool(), Some(true));
    drop(g);
    let g = subir(dados.path(), None).await.expect("subir de novo");
    let v = get_recursos(&g.url).await;
    let item = achar(&v, "lembranca");
    assert_eq!(item["ligado_agora"].as_bool(), Some(true));
    assert!(item["travado_por"].is_null());
    let r = put_recurso(&g.url, "lembranca", false).await;
    assert_eq!(r.status(), 200, "PUT desligar");
    drop(g);
    let g = subir(dados.path(), None).await.expect("subir de novo");
    let v = get_recursos(&g.url).await;
    let item = achar(&v, "lembranca");
    assert_eq!(item["ligado_agora"].as_bool(), Some(false));
    assert_eq!(item["ligado_depois"].as_bool(), Some(false));
}

#[tokio::test]
async fn o_que_outra_tela_ligou_aparece_ligado() {
    let dados = tempfile::TempDir::new().expect("pasta temporária");
    let g = subir(dados.path(), None).await.expect("subir");
    let http = reqwest::Client::new();
    let ligado = |v: &Value, id: &str| achar(v, id)["ligado_agora"].as_bool();
    let v = get_recursos(&g.url).await;
    assert_eq!(ligado(&v, "limite-de-gasto"), Some(false));
    assert_eq!(ligado(&v, "resumo-da-manha"), Some(false));

    let cota = http.get(format!("{}/api/v1/cotas", g.url)).send().await;
    let cota: Value = cota.expect("GET cotas").json().await.expect("json");
    let tenant = cota["tenant"].as_str().expect("tenant");
    let r = http
        .put(format!("{}/api/v1/cotas/{tenant}", g.url))
        .json(&serde_json::json!({ "max_custo_diario_usd": 2.0 }))
        .send()
        .await
        .expect("PUT cotas");
    assert_eq!(r.status(), 200, "PUT cotas");
    std::fs::write(
        dados.path().join("ajustes.json"),
        r#"{"resumo_manha":{"ligado":true,"hora":"08:00"}}"#,
    )
    .expect("gravar ajustes");

    let v = get_recursos(&g.url).await;
    assert_eq!(ligado(&v, "limite-de-gasto"), Some(true));
    assert_eq!(ligado(&v, "resumo-da-manha"), Some(true));
}

#[tokio::test]
async fn o_que_a_tela_nao_pode_mudar_da_409() {
    let dados = tempfile::TempDir::new().expect("pasta temporária");
    let g = subir(dados.path(), Some("0")).await.expect("subir");
    let v = get_recursos(&g.url).await;
    let item = achar(&v, "lembranca");
    assert_eq!(item["travado_por"].as_str(), Some("ZYLOS_LEMBRANCA"));
    for (id, status) in [
        ("lembranca", 409),
        ("ver-a-tela", 409),
        ("decisor-em-sombra", 409),
        ("nao-existe", 404),
    ] {
        assert_eq!(put_recurso(&g.url, id, true).await.status(), status, "{id}");
    }
}
