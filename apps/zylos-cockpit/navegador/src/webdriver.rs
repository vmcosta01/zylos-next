//! Cliente WebDriver mínimo (W3C, JSON por HTTP) para o `chromedriver`.
//!
//! Só o que o teste de navegador usa: abrir sessão, navegar, achar e clicar, rodar script,
//! capturar a tela e ler os logs do Chrome (`browser` = console, `performance` = rede).

use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};

const CHAVE_ELEMENTO: &str = "element-6066-11e4-a52e-4f735466cecf";

#[derive(Clone)]
pub struct Sessao {
    http: reqwest::Client,
    base: String,
}

pub struct Elemento {
    s: Sessao,
    id: String,
}

async fn pedir(
    http: &reqwest::Client,
    metodo: reqwest::Method,
    url: &str,
    corpo: Option<Value>,
) -> Result<Value> {
    let mut r = http.request(metodo, url);
    if let Some(c) = corpo {
        r = r.json(&c);
    }
    let v: Value = r
        .send()
        .await
        .with_context(|| format!("WebDriver {url}"))?
        .json()
        .await
        .with_context(|| format!("resposta do WebDriver {url}"))?;
    if let Some(e) = v["value"]["error"].as_str() {
        bail!(
            "{e}: {}",
            v["value"]["message"]
                .as_str()
                .unwrap_or("")
                .lines()
                .next()
                .unwrap_or("")
        );
    }
    Ok(v["value"].clone())
}

impl Sessao {
    /// Abre uma sessão do Chrome sem janela, com os logs de console e de rede ligados.
    pub async fn abrir(porta_driver: u16, chrome: Option<&str>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()?;
        let mut opcoes = json!({
            "args": [
                "--headless=new",
                "--no-sandbox",
                "--disable-gpu",
                "--disable-dev-shm-usage",
                "--window-size=1440,900",
                "--lang=pt-BR",
            ],
        });
        if let Some(c) = chrome {
            opcoes["binary"] = json!(c);
        }
        let caps = json!({"capabilities": {"alwaysMatch": {
            "browserName": "chrome",
            "goog:chromeOptions": opcoes,
            "goog:loggingPrefs": { "browser": "ALL", "performance": "ALL" },
        }}});
        let url = format!("http://127.0.0.1:{porta_driver}/session");
        let v = pedir(&http, reqwest::Method::POST, &url, Some(caps))
            .await
            .context("sessão do chromedriver")?;
        let id = v["sessionId"]
            .as_str()
            .context("o chromedriver não devolveu a sessão")?;
        Ok(Self {
            http,
            base: format!("http://127.0.0.1:{porta_driver}/session/{id}"),
        })
    }

    async fn post(&self, caminho: &str, corpo: Value) -> Result<Value> {
        pedir(
            &self.http,
            reqwest::Method::POST,
            &format!("{}{caminho}", self.base),
            Some(corpo),
        )
        .await
    }

    async fn get(&self, caminho: &str) -> Result<Value> {
        pedir(
            &self.http,
            reqwest::Method::GET,
            &format!("{}{caminho}", self.base),
            None,
        )
        .await
    }

    pub async fn ir(&self, url: &str) -> Result<()> {
        self.post("/url", json!({ "url": url })).await.map(|_| ())
    }

    pub async fn achar(&self, css: &str) -> Result<Elemento> {
        let v = self
            .post("/element", json!({"using": "css selector", "value": css}))
            .await?;
        let id = v[CHAVE_ELEMENTO]
            .as_str()
            .context("resposta sem o elemento")?
            .to_string();
        Ok(Elemento {
            s: self.clone(),
            id,
        })
    }

    /// Espera o seletor aparecer.
    pub async fn esperar(&self, css: &str, tempo: Duration) -> Result<Elemento> {
        let fim = Instant::now() + tempo;
        loop {
            match self.achar(css).await {
                Ok(e) => return Ok(e),
                Err(e) if Instant::now() >= fim => {
                    return Err(anyhow!("não apareceu `{css}` em {tempo:?}: {e}"))
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(150)).await,
            }
        }
    }

    /// Roda JavaScript na página (`arguments[i]` são os `args`).
    pub async fn script(&self, js: &str, args: Vec<Value>) -> Result<Value> {
        self.post("/execute/sync", json!({"script": js, "args": args}))
            .await
    }

    /// Roda um script assíncrono (o último argumento é o callback de retorno).
    pub async fn script_async(&self, js: &str, args: Vec<Value>) -> Result<Value> {
        self.post("/execute/async", json!({"script": js, "args": args}))
            .await
    }

    /// Aperta e solta uma tecla no elemento com foco (`\u{E004}` = Tab, `\u{E007}` = Enter).
    /// Mais de uma é uma combinação: `\u{E009}k` = Ctrl+K.
    pub async fn tecla(&self, teclas: &str) -> Result<()> {
        let passo = |tipo, t: char| json!({"type": tipo, "value": t.to_string()});
        let aperta = teclas.chars().map(|t| passo("keyDown", t));
        let solta = teclas.chars().rev().map(|t| passo("keyUp", t));
        let passos: Vec<Value> = aperta.chain(solta).collect();
        self.post(
            "/actions",
            json!({"actions": [{"type": "key", "id": "teclado", "actions": passos}]}),
        )
        .await
        .map(|_| ())
    }

    /// Comando do DevTools do Chrome (`goog/cdp/execute`), como `Emulation.setCPUThrottlingRate`.
    pub async fn cdp(&self, comando: &str, parametros: Value) -> Result<Value> {
        self.post(
            "/goog/cdp/execute",
            json!({"cmd": comando, "params": parametros}),
        )
        .await
    }

    pub async fn tela(&self) -> Result<Vec<u8>> {
        use base64::Engine;
        let v = self.get("/screenshot").await?;
        Ok(base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap_or(""))?)
    }

    /// Entradas do log `browser` (console) ou `performance` (rede) desde a última leitura.
    pub async fn log(&self, tipo: &str) -> Result<Vec<Value>> {
        let v = self.post("/se/log", json!({ "type": tipo })).await?;
        Ok(v.as_array().cloned().unwrap_or_default())
    }

    pub async fn fechar(&self) {
        let _ = pedir(&self.http, reqwest::Method::DELETE, &self.base, None).await;
    }
}

impl Elemento {
    pub async fn escrever(&self, texto: &str) -> Result<()> {
        self.s
            .post(
                &format!("/element/{}/value", self.id),
                json!({ "text": texto }),
            )
            .await
            .map(|_| ())
    }

    pub async fn clicar(&self) -> Result<()> {
        self.s
            .post(&format!("/element/{}/click", self.id), json!({}))
            .await
            .map(|_| ())
    }
}
