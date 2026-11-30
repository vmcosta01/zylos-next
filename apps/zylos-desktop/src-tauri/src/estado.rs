//! Estado do app (F19.A2): nada de `Mutex` global.
//!
//! Cada peça tem a sua sincronização e nenhum lock fica preso durante uma chamada de rede:
//! o gateway tem o próprio controle ([`GatewayControle`]), a configuração fica num
//! `std::sync::RwLock` lido e escrito em trechos curtos e o cliente HTTP é clonável.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use serde::Serialize;

use crate::config::{Caminhos, ConfigDesktop};
use crate::gateway::{Fase, GatewayControle};

pub struct AppState {
    pub gateway: Arc<GatewayControle>,
    /// Pendências e execuções rodando, vindas de `/eventos/painel`.
    pub ouvinte: Arc<crate::eventos::Ouvinte>,
    pub http: reqwest::Client,
    pub config: Arc<RwLock<ConfigDesktop>>,
    pub caminhos: Caminhos,
    /// Token que o cockpit usa no gateway remoto (F16.6). `None` no embutido.
    pub token: Option<String>,
}

/// Resumo para a barra de status e a bandeja.
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub saudavel: bool,
    pub fase: Fase,
    pub url: String,
    pub embutido: bool,
    pub versao_desktop: &'static str,
    pub versao_gateway: Option<String>,
    pub pid: Option<u32>,
    pub segundos_no_ar: u64,
}

pub fn cliente_http() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        // Gateway local: sem proxy do sistema no meio do caminho para 127.0.0.1.
        .no_proxy()
        .build()
        .expect("cliente HTTP")
}

impl AppState {
    pub fn config(&self) -> ConfigDesktop {
        self.config
            .read()
            .map(|c| c.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    /// Troca a configuração e grava no disco.
    pub fn salvar_config(&self, nova: ConfigDesktop) -> std::io::Result<()> {
        nova.salvar(&self.caminhos.config)?;
        *self.config.write().unwrap_or_else(|e| e.into_inner()) = nova;
        Ok(())
    }

    /// Pergunta ao gateway como ele está. Sem lock nenhum: vários pedidos ao mesmo tempo
    /// esperam juntos o gateway responder, não um depois do outro.
    pub async fn status(&self) -> Status {
        let s = self.gateway.situacao();
        let mut req = self.http.get(format!("{}/api/v1/health", s.url));
        if let Some(t) = &self.token {
            req = req.bearer_auth(t);
        }
        let saude: Option<serde_json::Value> = match req.send().await {
            Ok(r) if r.status().is_success() => r.json().await.ok(),
            _ => None,
        };
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Status {
            saudavel: saude.is_some(),
            versao_gateway: saude
                .as_ref()
                .and_then(|v| v["version"].as_str().map(str::to_string)),
            fase: s.fase,
            url: s.url,
            embutido: s.embutido,
            versao_desktop: env!("CARGO_PKG_VERSION"),
            pid: s.pid,
            segundos_no_ar: s.pronto_desde.map(|t| agora.saturating_sub(t)).unwrap_or(0),
        }
    }
}
