//! O que as provas com modelo de verdade têm em comum: subir o gateway com os bots de uma pasta,
//! fazer um pedido a um deles e esperar o fim.

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use axum::Router;
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

pub struct Bancada {
    http: reqwest::Client,
    url: String,
}

/// Cria o bot `nome` em `<pasta>/bots`.
pub fn criar_bot(pasta: &Path, nome: &str, toml: &str, alma: &str) -> Result<()> {
    let bot = pasta.join("bots").join(nome);
    std::fs::create_dir_all(&bot)?;
    std::fs::write(bot.join("bot.toml"), toml)?;
    std::fs::write(bot.join("ALMA.md"), alma)?;
    Ok(())
}

impl Bancada {
    /// Sobe o gateway com os bots de `<pasta>/bots`. `ambiente` vence as variáveis da máquina;
    /// `ZYLOS_BENCH_PROVEDORES` aponta um arquivo com outros provedores.
    pub async fn subir(pasta: &Path, ambiente: &[(&str, &str)]) -> Result<Self> {
        let amb = |k: &str| match ambiente.iter().find(|(nome, _)| *nome == k) {
            Some((_, valor)) => Some((*valor).to_string()),
            None => std::env::var(k).ok(),
        };
        let st = ExecucoesState::novo(
            Config {
                pasta_bots: pasta.join("bots"),
                arquivo_chaves: pasta.join(".env"),
                provedores_extra: std::env::var_os("ZYLOS_BENCH_PROVEDORES").map(Into::into),
                tempo_limite: Duration::from_secs(240),
            },
            Precos::de_json("{\"modelos\":{}}").map_err(anyhow::Error::msg)?,
            Registro::padrao_do_ambiente(&amb),
        )
        .com_espacos(pasta.join("espacos"));
        let app = Router::new().nest(
            "/api/v1",
            create_execucoes_router(st).layer(axum::middleware::from_fn(
                zylos_gateway::identidade::modo_local,
            )),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/api/v1", l.local_addr()?);
        tokio::spawn(async move { axum::serve(l, app).await });
        Ok(Self {
            http: reqwest::Client::builder().no_proxy().build()?,
            url,
        })
    }

    /// Pede `tarefa` ao bot, aprova o que ele pedir e devolve a execução no fim. Passado
    /// `limite`, cancela e devolve como estava.
    pub async fn executar(&self, bot: &str, tarefa: &str, limite: Duration) -> Result<Value> {
        let inicio = Instant::now();
        let r = self
            .postar(
                &format!("bots/{bot}/executar"),
                &json!({ "tarefa": tarefa }),
            )
            .await?;
        let id = r["execucao_id"]
            .as_str()
            .with_context(|| format!("não começou: {r}"))?;
        loop {
            let url = format!("{}/execucoes/{id}", self.url);
            let e: Value = self.http.get(url).send().await?.json().await?;
            match e["estado"].as_str() {
                Some("concluida" | "falhou" | "cancelada") => return Ok(e),
                Some("aguardando_aprovacao") => {
                    self.postar(
                        &format!("execucoes/{id}/decidir"),
                        &json!({"aprovar": true}),
                    )
                    .await?;
                }
                _ => {}
            }
            if inicio.elapsed() > limite {
                self.postar(&format!("execucoes/{id}/cancelar"), &json!({}))
                    .await?;
                return Ok(e);
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }

    async fn postar(&self, caminho: &str, corpo: &Value) -> Result<Value> {
        let url = format!("{}/{caminho}", self.url);
        let r = self.http.post(url).json(corpo).send().await?;
        Ok(r.json().await.unwrap_or(Value::Null))
    }
}
