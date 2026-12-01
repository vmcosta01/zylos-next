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

/// O gateway rodando numa pasta de dados temporária (some junto com o valor).
pub struct Gateway {
    pub url: String,
    _filho: Child,
    _dados: tempfile::TempDir,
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
        let porta = porta_livre()?;
        let log = std::fs::File::create(saida.join("gateway.log"))?;
        let filho = Command::new(binario)
            .current_dir(dados.path())
            .env("ZYLOS_LISTEN", format!("127.0.0.1:{porta}"))
            .env("ZYLOS_DADOS", dados.path())
            .env("ZYLOS_COCKPIT_DIR", "")
            .env("ZYLOS_SHUTDOWN_TIMEOUT_SECS", "2")
            .env_remove("ZYLOS_AUTH_SECRET")
            .env("RUST_LOG", "warn")
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .kill_on_drop(true)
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
            _dados: dados,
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
