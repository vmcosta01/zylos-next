//! SDK Rust fino da API `/api/v1/sandboxes` do gateway (F25.1f).
//!
//! ```no_run
//! # async fn f() -> Result<(), zylos_sandbox::cliente::ErroCliente> {
//! use zylos_sandbox::cliente::Cliente;
//! let c = Cliente::novo("http://127.0.0.1:8080", None);
//! let s = c.criar(serde_json::json!({"imagem": "python:3.12-slim", "portas": [8000]})).await?;
//! c.escrever(&s.id, "app.py", b"print('oi')").await?;
//! let r = c.exec(&s.id, "python app.py").await?;
//! assert_eq!(r.stdout.trim(), "oi");
//! c.apagar(&s.id).await?;
//! # Ok(()) }
//! ```

use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, thiserror::Error)]
pub enum ErroCliente {
    #[error("rede: {0}")]
    Rede(#[from] reqwest::Error),
    #[error("{status}: {detalhe}")]
    Api { status: u16, detalhe: String },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Porta {
    pub porta: u16,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sandbox {
    pub id: String,
    pub imagem: String,
    pub rede: bool,
    #[serde(default)]
    pub portas: Vec<Porta>,
    pub expira_em: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Saida {
    pub codigo: Option<i64>,
    pub stdout: String,
    pub stderr: String,
    pub ms: u64,
    pub tempo_esgotado: bool,
    pub segundo_plano: bool,
}

/// Cliente do gateway; `token` é um token pessoal (F16) quando o gateway tem login.
#[derive(Debug, Clone)]
pub struct Cliente {
    base: String,
    token: Option<String>,
    http: reqwest::Client,
}

impl Cliente {
    pub fn novo(gateway: &str, token: Option<String>) -> Self {
        Cliente {
            base: format!("{}/api/v1/sandboxes", gateway.trim_end_matches('/')),
            token,
            http: reqwest::Client::new(),
        }
    }

    fn com_token(&self, r: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.token {
            Some(t) => r.bearer_auth(t),
            None => r,
        }
    }

    async fn ok(r: reqwest::Response) -> Result<reqwest::Response, ErroCliente> {
        if r.status().is_success() {
            return Ok(r);
        }
        let status = r.status().as_u16();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        Err(ErroCliente::Api {
            status,
            detalhe: v["detail"].as_str().unwrap_or("erro").to_string(),
        })
    }

    async fn json<T: serde::de::DeserializeOwned>(
        &self,
        r: reqwest::RequestBuilder,
    ) -> Result<T, ErroCliente> {
        Ok(Self::ok(self.com_token(r).send().await?)
            .await?
            .json()
            .await?)
    }

    /// Cria um sandbox; `pedido` segue o corpo de `POST /sandboxes`.
    pub async fn criar(&self, pedido: Value) -> Result<Sandbox, ErroCliente> {
        self.json(self.http.post(&self.base).json(&pedido)).await
    }

    pub async fn listar(&self) -> Result<Vec<Sandbox>, ErroCliente> {
        let v: Value = self.json(self.http.get(&self.base)).await?;
        Ok(serde_json::from_value(v["sandboxes"].clone()).unwrap_or_default())
    }

    /// Roda e espera (prazo padrão do gateway, 60 s).
    pub async fn exec(&self, id: &str, comando: &str) -> Result<Saida, ErroCliente> {
        self.exec_com(id, json!({"comando": comando})).await
    }

    /// Roda com as opções de `POST /sandboxes/:id/exec` (`pasta`, `env`, `prazo_s`,
    /// `segundo_plano`).
    pub async fn exec_com(&self, id: &str, pedido: Value) -> Result<Saida, ErroCliente> {
        self.json(
            self.http
                .post(format!("{}/{id}/exec", self.base))
                .json(&pedido),
        )
        .await
    }

    pub async fn escrever(
        &self,
        id: &str,
        caminho: &str,
        conteudo: &[u8],
    ) -> Result<(), ErroCliente> {
        let r = self
            .http
            .put(format!("{}/{id}/arquivos", self.base))
            .query(&[("caminho", caminho)])
            .body(conteudo.to_vec());
        Self::ok(self.com_token(r).send().await?).await?;
        Ok(())
    }

    pub async fn ler(&self, id: &str, caminho: &str) -> Result<Vec<u8>, ErroCliente> {
        let r = self
            .http
            .get(format!("{}/{id}/arquivos", self.base))
            .query(&[("caminho", caminho)]);
        Ok(Self::ok(self.com_token(r).send().await?)
            .await?
            .bytes()
            .await?
            .to_vec())
    }

    /// Devolve o nome do instantâneo, para `criar(json!({"instantaneo": ...}))`.
    pub async fn instantaneo(&self, id: &str) -> Result<String, ErroCliente> {
        let v: Value = self
            .json(self.http.post(format!("{}/{id}/instantaneo", self.base)))
            .await?;
        Ok(v["instantaneo"].as_str().unwrap_or_default().to_string())
    }

    pub async fn apagar(&self, id: &str) -> Result<(), ErroCliente> {
        let r = self.http.delete(format!("{}/{id}", self.base));
        Self::ok(self.com_token(r).send().await?).await?;
        Ok(())
    }
}
