//! WebDriver pelo `tauri-driver`: abre o app de verdade e mexe na página do cockpit.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use fantoccini::elements::Element;
use fantoccini::{Client, ClientBuilder, Locator};
use serde_json::{json, Value};

pub const PORTA: u16 = 4444;

/// O `tauri-driver` rodando; cai junto com este valor.
pub struct Driver {
    filho: Child,
}

impl Drop for Driver {
    fn drop(&mut self) {
        let _ = self.filho.kill();
        let _ = self.filho.wait();
    }
}

impl Driver {
    /// Sobe o `tauri-driver` com o ambiente que o app vai herdar.
    pub fn subir(nativo: Option<&Path>, ambiente: &[(String, String)]) -> Result<Self> {
        let mut cmd = Command::new("tauri-driver");
        cmd.arg("--port").arg(PORTA.to_string());
        if let Some(n) = nativo {
            cmd.arg("--native-driver").arg(n);
        }
        cmd.envs(ambiente.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null());
        let filho = cmd
            .spawn()
            .context("não deu para rodar o tauri-driver (cargo install tauri-driver --locked)")?;
        let fim = Instant::now() + Duration::from_secs(20);
        while Instant::now() < fim {
            if std::net::TcpStream::connect(("127.0.0.1", PORTA)).is_ok() {
                return Ok(Self { filho });
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        bail!("o tauri-driver não abriu a porta {PORTA}")
    }
}

/// Abre o app numa sessão nova.
pub async fn sessao(app: &Path) -> Result<Client> {
    let mut caps = serde_json::Map::new();
    caps.insert("browserName".into(), json!("wry"));
    caps.insert(
        "tauri:options".into(),
        json!({ "application": app.to_string_lossy() }),
    );
    let c = ClientBuilder::rustls()
        .context("cliente WebDriver")?
        .capabilities(caps)
        .connect(&format!("http://127.0.0.1:{PORTA}"))
        .await
        .context("sessão WebDriver com o app")?;
    Ok(c)
}

/// Espera um elemento aparecer.
pub async fn esperar(c: &Client, css: &str, tempo: Duration) -> Result<Element> {
    c.wait()
        .at_most(tempo)
        .every(Duration::from_millis(200))
        .for_element(Locator::Css(css))
        .await
        .map_err(|e| anyhow!("não apareceu `{css}` em {tempo:?}: {e}"))
}

/// Algum elemento com o seletor existe agora?
pub async fn existe(c: &Client, css: &str) -> bool {
    c.find(Locator::Css(css)).await.is_ok()
}

/// Botão pelo texto.
pub async fn botao(c: &Client, texto: &str, tempo: Duration) -> Result<Element> {
    let xpath = format!("//button[normalize-space()='{texto}']");
    c.wait()
        .at_most(tempo)
        .every(Duration::from_millis(200))
        .for_element(Locator::XPath(&xpath))
        .await
        .map_err(|e| anyhow!("não apareceu o botão \"{texto}\" em {tempo:?}: {e}"))
}

/// Espera o texto aparecer dentro do elemento.
pub async fn esperar_texto(c: &Client, css: &str, contem: &str, tempo: Duration) -> Result<String> {
    let fim = Instant::now() + tempo;
    let mut ultimo = String::new();
    while Instant::now() < fim {
        if let Ok(e) = c.find(Locator::Css(css)).await {
            if let Ok(t) = e.text().await {
                if t.contains(contem) {
                    return Ok(t);
                }
                ultimo = t;
            }
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    bail!("`{css}` não mostrou \"{contem}\" em {tempo:?}; último texto: {ultimo:?}")
}

/// Roda JavaScript na página.
pub async fn js(c: &Client, script: &str) -> Result<Value> {
    c.execute(script, vec![])
        .await
        .map_err(|e| anyhow!("script falhou: {e}"))
}

/// Chama um comando do app pelo `invoke` do Tauri, sem esperar a resposta.
pub async fn invocar(c: &Client, comando: &str) -> Result<()> {
    js(
        c,
        &format!("window.__TAURI__.core.invoke('{comando}').catch(() => {{}}); return true;"),
    )
    .await
    .map(|_| ())
}

/// Escreve a mensagem no chat e manda. O campo é trocado por script com o evento `input`
/// (o `clear` do WebDriver não avisa o Leptos e o texto antigo ficava).
pub async fn perguntar(c: &Client, texto: &str) -> Result<()> {
    esperar(c, ".chat-textarea", Duration::from_secs(30)).await?;
    c.execute(
        "const t = document.querySelector('.chat-textarea'); t.focus(); t.value = arguments[0]; \
         t.dispatchEvent(new Event('input', {bubbles: true})); return true;",
        vec![json!(texto)],
    )
    .await
    .map_err(|e| anyhow!("escrever no chat: {e}"))?;
    let enviar = esperar(c, ".chat-send-btn", Duration::from_secs(5)).await?;
    enviar
        .click()
        .await
        .map_err(|e| anyhow!("botão de enviar: {e}"))?;
    Ok(())
}

/// Encerra a sessão sem reclamar se o app já fechou.
pub async fn largar(c: Client) {
    let _ = tokio::time::timeout(Duration::from_secs(15), c.close()).await;
}

/// O `msedgedriver` do Windows: o do argumento, o do `EDGEWEBDRIVER` do runner ou o do PATH.
pub fn driver_nativo(arg: Option<PathBuf>) -> Option<PathBuf> {
    arg.or_else(|| {
        let d = PathBuf::from(std::env::var_os("EDGEWEBDRIVER")?);
        let exe = d.join("msedgedriver.exe");
        Some(if exe.exists() { exe } else { d })
    })
}
