//! F49.11: o agente da reunião responde por voz quando é chamado pelo nome.
//!
//! Com o agente do dono ouvindo (F49.7), a fala transcrita que chama o agente
//! ([`zylos_live_comm::agente_sala::chamado`], nome em `ZYLOS_SALA_AGENTE_NOME`, padrão
//! `zylos`) vai ao modelo do bot `ZYLOS_SALA_AGENTE_BOT` (sem ele, o da ata), com as últimas
//! falas como dado. A resposta curta vira áudio numa API de voz no formato OpenAI
//! (`POST {ZYLOS_FALA_URL}/audio/speech`, com `_MODELO` padrão `tts-1`, `_VOZ` padrão
//! `alloy` e `_CHAVE` opcional) e vai a todos na chamada como `{"tipo":"agente_fala",
//! "texto", "audio" (base64), "formato":"mp3"|"wav", "ms"}`. Sem `ZYLOS_FALA_URL`, quem fala é
//! a voz escolhida para o bot (F49.21, [`zylos_rag::voz`]), se alguma foi baixada; sem nenhuma,
//! vai só o texto.
//! Uma resposta por vez em cada sala.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use zylos_contrato::voz::{Programa, Timbre, TIMBRES};
use zylos_rag::voz::locutor::{self, Locutor};
use zylos_rag::voz::ErroVoz;

/// Maior áudio aceito da API de voz.
pub const MAX_AUDIO: usize = 2 * 1024 * 1024;
/// Prazo da API de voz.
pub const PRAZO_FALA: Duration = Duration::from_secs(20);
/// Prazo do modelo que responde.
pub const PRAZO_RESPOSTA: Duration = Duration::from_secs(30);

/// Transforma texto em áudio (mp3 ou wav). É aqui que se troca a voz.
#[async_trait]
pub trait Falador: Send + Sync {
    async fn falar(&self, texto: &str, timbre: Timbre) -> Result<Vec<u8>, String>;
}

/// O falador da sala: a API de `ZYLOS_FALA_URL`, senão a voz do zylos, se baixada.
pub fn falador_da_sala() -> Option<Arc<dyn Falador>> {
    match ConfigFala::do_ambiente() {
        Some(c) => Some(Arc::new(FaladorHttp::new(c))),
        None => voz_do_zylos(),
    }
}

/// O falador do painel, que lê as respostas dos bots: elas não saem desta máquina, então a API
/// de `ZYLOS_FALA_URL` só serve se for local.
pub fn falador_do_painel() -> Option<Arc<dyn Falador>> {
    match ConfigFala::do_ambiente().filter(ConfigFala::desta_maquina) {
        Some(c) => Some(Arc::new(FaladorHttp::new(c))),
        None => voz_do_zylos(),
    }
}

/// `wav` ou `mp3`, pelo começo do arquivo.
pub fn formato(audio: &[u8]) -> &'static str {
    if audio.starts_with(b"RIFF") {
        "wav"
    } else {
        "mp3"
    }
}

pub(crate) fn ambiente(nome: &str) -> Option<String> {
    std::env::var(nome).ok()
}

fn voz_do_zylos() -> Option<Arc<dyn Falador>> {
    TIMBRES
        .iter()
        .any(|t| locutor::presente(t.programa, &ambiente))
        .then(|| Arc::new(FaladorLocal) as Arc<dyn Falador>)
}

/// As vozes do zylos, sem rede. Se a voz do bot ainda não foi baixada, fala a primeira que já
/// foi (a Faber, se ela estiver aqui).
pub struct FaladorLocal;

/// Um programa de voz na memória: de 200 MB (Faber) a 2,7 GB (loudr).
struct Carregado {
    programa: Programa,
    locutor: Locutor,
    usado: Instant,
}

/// Carregados na primeira fala. A trava também põe as falas em fila: cada uma já usa metade dos
/// núcleos.
static CARREGADOS: Mutex<Vec<Carregado>> = Mutex::new(Vec::new());

/// Programa parado por este tempo sai da memória.
const PARADO: Duration = Duration::from_secs(10 * 60);

fn carregados() -> MutexGuard<'static, Vec<Carregado>> {
    CARREGADOS.lock().unwrap_or_else(|e| e.into_inner())
}

fn falar_local(texto: &str, timbre: Timbre) -> Result<Vec<u8>, ErroVoz> {
    let programa = timbre.programa;
    let mut carregados = carregados();
    // Sai da lista enquanto fala: se quebrar no meio, a próxima fala carrega de novo.
    let mut locutor = match carregados.iter().position(|c| c.programa == programa) {
        Some(i) => carregados.swap_remove(i).locutor,
        None => Locutor::carregar(programa, &ambiente)?,
    };
    let audio = locutor.falar(timbre, texto);
    carregados.push(Carregado {
        programa,
        locutor,
        usado: Instant::now(),
    });
    audio
}

#[async_trait]
impl Falador for FaladorLocal {
    async fn falar(&self, texto: &str, timbre: Timbre) -> Result<Vec<u8>, String> {
        let texto = texto.to_string();
        let audio = tokio::task::spawn_blocking(move || {
            let pronta = |t: &Timbre| locutor::presente(t.programa, &ambiente);
            let quem = std::iter::once(timbre).chain(TIMBRES).find(pronta);
            falar_local(&texto, quem.unwrap_or(timbre))
        })
        .await;
        tokio::spawn(async {
            tokio::time::sleep(PARADO).await;
            let soltar = || carregados().retain(|c| c.usado.elapsed() < PARADO);
            let _ = tokio::task::spawn_blocking(soltar).await;
        });
        audio.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
    }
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
    fn desta_maquina(&self) -> bool {
        reqwest::Url::parse(&self.url).is_ok_and(|u| match u.host_str() {
            Some("localhost") => true,
            Some(h) => h
                .trim_matches(['[', ']'])
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback()),
            None => false,
        })
    }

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
    /// A voz é a de `ZYLOS_FALA_VOZ`, a mesma para todos os bots.
    async fn falar(&self, texto: &str, _: Timbre) -> Result<Vec<u8>, String> {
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

    #[test]
    fn painel_so_usa_api_desta_maquina() {
        for (url, local) in [
            ("http://127.0.0.1:4011/v1", true),
            ("http://localhost:4011/v1", true),
            ("http://[::1]:4011/v1", true),
            ("https://api.exemplo.com/v1", false),
            ("http://127.0.0.1.exemplo.com/v1", false),
            ("http://192.168.0.9/v1", false),
        ] {
            let c = ConfigFala::de_valores(|n| (n == "ZYLOS_FALA_URL").then(|| url.into()));
            assert_eq!(c.unwrap().desta_maquina(), local, "{url}");
        }
    }

    #[test]
    fn formato_pelo_comeco_do_arquivo() {
        assert_eq!(formato(b"RIFF....WAVE"), "wav");
        assert_eq!(formato(b"ID3"), "mp3");
    }
}
