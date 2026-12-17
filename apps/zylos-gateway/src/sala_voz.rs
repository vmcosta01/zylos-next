//! F49.11: o agente da reunião responde por voz quando é chamado pelo nome.
//!
//! Com o agente do dono ouvindo (F49.7), a fala transcrita que chama o agente
//! ([`zylos_live_comm::agente_sala::chamado`], nome em `ZYLOS_SALA_AGENTE_NOME`, padrão
//! `zylos`) vai ao modelo do bot `ZYLOS_SALA_AGENTE_BOT` (sem ele, o da ata), com as últimas
//! falas como dado. A resposta curta vira áudio numa API de voz no formato OpenAI
//! (`POST {ZYLOS_FALA_URL}/audio/speech`, com `_MODELO` padrão `tts-1`, `_VOZ` padrão
//! `alloy` e `_CHAVE` opcional) e vai a todos na chamada como `{"tipo":"agente_fala",
//! "texto", "audio" (base64), "formato":"mp3", "ms"}`. Sem a API de voz, vai só o texto.
//! Uma resposta por vez em cada sala.

use std::time::Duration;

use async_trait::async_trait;

/// Maior áudio aceito da API de voz.
pub const MAX_AUDIO: usize = 2 * 1024 * 1024;
/// Prazo da API de voz.
pub const PRAZO_FALA: Duration = Duration::from_secs(20);
/// Prazo do modelo que responde.
pub const PRAZO_RESPOSTA: Duration = Duration::from_secs(30);

/// Transforma texto em áudio (mp3).
#[async_trait]
pub trait Falador: Send + Sync {
    async fn falar(&self, texto: &str) -> Result<Vec<u8>, String>;
}

/// Onde fica a API de voz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigFala {
    /// Base da API, ex.: `https://api.openai.com/v1`.
    pub url: String,
    pub modelo: String,
    pub voz: String,
    pub chave: Option<String>,
}

impl ConfigFala {
    /// `ZYLOS_FALA_URL` liga; o resto é opcional.
    pub fn do_ambiente() -> Option<Self> {
        Self::de_valores(|n| std::env::var(n).ok())
    }

    fn de_valores(ler: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let url = ler("ZYLOS_FALA_URL")?
            .trim()
            .trim_end_matches('/')
            .to_string();
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return None;
        }
        let ou = |n: &str, padrao: &str| {
            ler(n)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| padrao.to_string())
        };
        Some(Self {
            url,
            modelo: ou("ZYLOS_FALA_MODELO", "tts-1"),
            voz: ou("ZYLOS_FALA_VOZ", "alloy"),
            chave: ler("ZYLOS_FALA_CHAVE").filter(|c| !c.trim().is_empty()),
        })
    }
}

/// Nome que chama o agente (`ZYLOS_SALA_AGENTE_NOME`, padrão `zylos`).
pub fn nome_do_agente() -> String {
    crate::bots_api::ambiente("ZYLOS_SALA_AGENTE_NOME")
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "zylos".to_string())
}

/// Bot que responde (`ZYLOS_SALA_AGENTE_BOT`, senão o da ata).
pub fn bot_do_agente() -> Option<String> {
    ["ZYLOS_SALA_AGENTE_BOT", "ZYLOS_SALA_ATA_BOT"]
        .iter()
        .find_map(|n| crate::bots_api::ambiente(n))
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty())
}

/// API de voz no formato OpenAI.
pub struct FaladorHttp {
    cfg: ConfigFala,
    cliente: reqwest::Client,
}

impl FaladorHttp {
    pub fn new(cfg: ConfigFala) -> Self {
        let cliente = reqwest::Client::builder()
            .timeout(PRAZO_FALA)
            .build()
            .unwrap_or_default();
        Self { cfg, cliente }
    }
}

#[async_trait]
impl Falador for FaladorHttp {
    async fn falar(&self, texto: &str) -> Result<Vec<u8>, String> {
        let corpo = serde_json::json!({
            "model": self.cfg.modelo,
            "voice": self.cfg.voz,
            "input": texto,
            "response_format": "mp3",
        });
        let saida = serde_json::to_vec(&corpo).map_err(|e| e.to_string())?;
        zylos_egress::recibo::registrar(
            &zylos_egress::recibo::Destino::de_url(
                zylos_egress::recibo::TipoDestino::ProvedorIa,
                &self.cfg.url,
            ),
            &saida,
            zylos_egress::recibo::Consentimento::Configuracao {
                chave: "ZYLOS_FALA_URL".into(),
            },
        )
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
        let mut req = self
            .cliente
            .post(format!("{}/audio/speech", self.cfg.url))
            .json(&corpo);
        if let Some(c) = &self.cfg.chave {
            req = req.bearer_auth(c);
        }
        let mut resp = req.send().await.map_err(|e| e.without_url().to_string())?;
        if !resp.status().is_success() {
            return Err(format!("a API de voz respondeu {}", resp.status()));
        }
        let mut audio = Vec::new();
        while let Some(pedaco) = resp
            .chunk()
            .await
            .map_err(|e| e.without_url().to_string())?
        {
            if audio.len() + pedaco.len() > MAX_AUDIO {
                return Err("áudio grande demais".into());
            }
            audio.extend_from_slice(&pedaco);
        }
        if audio.is_empty() {
            return Err("a API de voz não mandou áudio".into());
        }
        Ok(audio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_da_fala() {
        assert!(ConfigFala::de_valores(|_| None).is_none());
        assert!(
            ConfigFala::de_valores(|n| (n == "ZYLOS_FALA_URL").then(|| "ftp://x".into())).is_none()
        );
        let c = ConfigFala::de_valores(|n| match n {
            "ZYLOS_FALA_URL" => Some("http://127.0.0.1:4011/v1/".into()),
            "ZYLOS_FALA_VOZ" => Some(" nova ".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(c.url, "http://127.0.0.1:4011/v1");
        assert_eq!(c.voz, "nova");
        assert_eq!(c.modelo, "tts-1");
        assert_eq!(c.chave, None);
    }
}
