//! Os processos de que o teste precisa: gateway, site do cockpit e `chromedriver`.

use std::net::SocketAddr;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use tokio::process::{Child, Command};

/// Uma porta livre agora (o SO escolhe).
pub fn porta_livre() -> Result<u16> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port())
}

async fn esperar_porta(porta: u16, tempo: Duration) -> bool {
    let fim = Instant::now() + tempo;
    while Instant::now() < fim {
        if tokio::net::TcpStream::connect(("127.0.0.1", porta))
            .await
            .is_ok()
        {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    false
}

/// O bot que o gateway do teste tem (modelo falso).
pub const BOT_DO_TESTE: &str = "calc";

/// Modelo falso no formato do OpenAI: na 1ª volta pede `matematica.calcular`; com o resultado
/// da ferramenta, responde em texto. Devolve a URL base.
async fn subir_modelo_falso() -> Result<String> {
    use axum::{routing::post, Json, Router};
    use serde_json::{json, Value};
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let ultima = c["messages"]
                .as_array()
                .and_then(|m| m.last())
                .cloned()
                .unwrap_or_default();
            if ultima["role"] == "tool" {
                return Json(json!({
                    "choices": [{"message": {"content": format!("Dá {}.", ultima["content"].as_str().unwrap_or("?"))}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 120, "completion_tokens": 8}
                }));
            }
            Json(json!({
                "choices": [{"message": {"content": null, "tool_calls": [{
                    "id": "c1", "type": "function",
                    "function": {"name": "matematica__calcular", "arguments": "{\"expressao\":\"17*23\"}"}
                }]}, "finish_reason": "tool_calls"}],
                "usage": {"prompt_tokens": 100, "completion_tokens": 12}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let end = l.local_addr()?;
    tokio::spawn(async move {
        let _ = axum::serve(l, app).await;
    });
    Ok(format!("http://{end}"))
}

/// O gateway com casa própria em `pasta`: nada vai para o `~/.zylos` de quem roda (execuções,
/// cofre, evidências e auditoria ficam ali). Espera `bots/`, `provedores.toml`, `hermes/` e
/// `projeto/` nessa pasta.
pub fn comando_do_gateway(binario: &Path, pasta: &Path, porta: u16) -> Command {
    let mut c = Command::new(binario);
    c.current_dir(pasta)
        .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
        .env("ZYLOS_DADOS", pasta)
        .env("HOME", pasta)
        .env("USERPROFILE", pasta)
        .env("ZYLOS_BOTS_DIR", pasta.join("bots"))
        .env("ZYLOS_PROVEDORES", pasta.join("provedores.toml"))
        .env("HERMES_HOME", pasta.join("hermes"))
        .env("ZYLOS_SHUTDOWN_TIMEOUT_SECS", "2")
        // O teste não roda código; sem isso o gateway baixaria e compilaria o Python
        // WASM (26 MB, build debug) na casa temporária a cada rodada, disputando CPU
        // com o Chrome.
        .env("ZYLOS_RUNTIMES_DOWNLOAD", "0")
        // A pasta dos gatilhos do teste de Preferências.
        .env("ZYLOS_PASTAS_APROVADAS", pasta.join("projeto"))
        // As 49 abas abrem no mesmo navegador (um só IP) e as consultas periódicas das
        // abas anteriores somam com a rajada da aba nova: com o limite padrão (100 por
        // segundo) uma aba chegou a levar 429 em tudo no CI.
        .env("ZYLOS_RATE_LIMIT_RPS", "1000")
        .env_remove("ZYLOS_AUTH_SECRET")
        .stdin(Stdio::null())
        .kill_on_drop(true);
    c
}

/// O gateway rodando numa pasta de dados temporária (some junto com o valor).
pub struct Gateway {
    pub url: String,
    _filho: Child,
    pub dados: tempfile::TempDir,
}

impl Gateway {
    pub async fn subir(binario: &Path, saida: &Path) -> Result<Self> {
        if !binario.exists() {
            bail!(
                "não achei o gateway em {}: rode `cargo build -p zylos-gateway`",
                binario.display()
            );
        }
        let dados = tempfile::tempdir()?;
        std::fs::create_dir_all(dados.path().join("data"))?;
        // Um bot de verdade com um modelo falso (OpenAI-compatível, aqui mesmo): as execuções
        // do teste geram passos, rastro e custo sem chave nem rede.
        let modelo = subir_modelo_falso().await?;
        std::fs::write(
            dados.path().join("provedores.toml"),
            format!(
                "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{modelo}/v1\"\n\
                 nome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
            ),
        )?;
        let hermes = dados.path().join("hermes");
        std::fs::create_dir_all(&hermes)?;
        std::fs::write(hermes.join(".env"), "FALSA_KEY=sk-falsa-navegador\n")?;
        let bot = dados.path().join("bots").join(BOT_DO_TESTE);
        std::fs::create_dir_all(&bot)?;
        std::fs::write(
            bot.join("bot.toml"),
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n",
        )?;
        std::fs::write(bot.join("ALMA.md"), "Bot do teste de navegador.")?;
        let projeto = dados.path().join("projeto");
        std::fs::create_dir_all(&projeto)?;
        let porta = porta_livre()?;
        let log = std::fs::File::create(saida.join("gateway.log"))?;
        let filho = comando_do_gateway(binario, dados.path(), porta)
            .env("ZYLOS_COCKPIT_DIR", "")
            .env("RUST_LOG", "warn")
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()
            .with_context(|| format!("rodar {}", binario.display()))?;
        let url = format!("http://127.0.0.1:{porta}");
        let http = reqwest::Client::new();
        let fim = Instant::now() + Duration::from_secs(90);
        loop {
            if let Ok(r) = http.get(format!("{url}/api/v1/health")).send().await {
                if r.status().is_success() {
                    break;
                }
            }
            if Instant::now() >= fim {
                bail!(
                    "o gateway não respondeu em 90 s (veja {}/gateway.log)",
                    saida.display()
                );
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        Ok(Self {
            url,
            _filho: filho,
            dados,
        })
    }
}

/// Serve o `dist/` do cockpit com o `index.html` apontando para o gateway; devolve a URL.
pub async fn subir_site(dist: &Path, gateway: &str) -> Result<String> {
    use axum::response::Html;
    use axum::routing::get;

    let original = std::fs::read_to_string(dist.join("index.html"))?;
    let marca = r#"<meta name="zylos-gateway-url" content="""#;
    if !original.contains(marca) {
        bail!("o index.html não tem o meta zylos-gateway-url");
    }
    let index = original.replacen(
        marca,
        &format!(r#"<meta name="zylos-gateway-url" content="{gateway}""#),
        1,
    );
    let pagina = move || {
        let index = index.clone();
        async move { Html(index) }
    };
    let app = axum::Router::new()
        .route("/", get(pagina.clone()))
        .route("/index.html", get(pagina))
        .fallback_service(tower_http::services::ServeDir::new(dist));
    let porta = porta_livre()?;
    let ouvinte = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], porta))).await?;
    tokio::spawn(async move {
        let _ = axum::serve(ouvinte, app).await;
    });
    // `localhost` (e não 127.0.0.1): é uma origem local que o gateway aceita no CORS e
    // diferente da do gateway, como no navegador de verdade.
    Ok(format!("http://localhost:{porta}/"))
}

/// O `chromedriver` rodando.
pub struct Chromedriver {
    pub porta: u16,
    _filho: Child,
}

impl Chromedriver {
    pub async fn subir(binario: &str) -> Result<Self> {
        let porta = porta_livre()?;
        let filho = Command::new(binario)
            .arg(format!("--port={porta}"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("rodar {binario} (instale o chromedriver do seu Chrome)"))?;
        if !esperar_porta(porta, Duration::from_secs(20)).await {
            bail!("o chromedriver não abriu a porta {porta}");
        }
        Ok(Self {
            porta,
            _filho: filho,
        })
    }
}
