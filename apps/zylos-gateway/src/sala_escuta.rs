//! F49.7: o agente que ouve a reunião e transcreve cada fala, dizendo quem falou.
//!
//! O SFU ([`crate::sala_sfu`]) entrega os pacotes Opus de cada pessoa; aqui eles viram
//! áudio de 16 kHz (decodificador Opus em Rust puro), são cortados em falas pela energia
//! do som (fim depois de [`SILENCIO_FIM_MS`] de silêncio ou em [`FALA_MAX_MS`]) e cada fala
//! vai a um [`Transcritor`]. O padrão é um provedor no formato OpenAI
//! (`POST {url}/audio/transcriptions`), configurado por `ZYLOS_TRANSCRICAO_*`.
//!
//! Só o dono da sala liga e desliga o agente (decisão do Victor, 2026-12-16), à parte do
//! aceite para gravar (F49.5); todos na chamada veem quando ele está ouvindo.

use std::collections::HashMap;
use std::sync::Arc;

use opus_decoder::OpusDecoder;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use crate::sala_sfu::PacoteDeAudio;

/// Taxa do áudio entregue ao transcritor.
pub const TAXA: u32 = 16_000;
/// Silêncio que encerra uma fala.
pub const SILENCIO_FIM_MS: u32 = 700;
/// Fala mais longa antes de cortar (mantém a transcrição perto do tempo real).
pub const FALA_MAX_MS: u32 = 15_000;
/// Falas com menos voz que isso são ruído (tosse, clique) e não vão ao transcritor.
pub const VOZ_MIN_MS: u32 = 300;
/// Som guardado de antes da voz: o começo de uma palavra é baixo ("Zylos") e ficava de fora.
const ANTES_MS: u32 = 300;
/// Energia (RMS em amostras de 16 bits) a partir da qual o quadro conta como voz.
pub const LIMIAR_VOZ: f64 = 500.0;

fn ms(amostras: usize) -> u32 {
    u32::try_from(amostras as u64 * 1000 / u64::from(TAXA)).unwrap_or(u32::MAX)
}

/// Junta os quadros de uma pessoa e devolve cada fala completa.
#[derive(Debug, Default)]
pub struct Cortador {
    fala: Vec<i16>,
    /// Os últimos [`ANTES_MS`] de silêncio.
    antes: Vec<i16>,
    voz_ms: u32,
    silencio_ms: u32,
    /// Já foi avisado que a pessoa está falando (F102).
    avisou: bool,
}

impl Cortador {
    /// Recebe um quadro decodificado; devolve a fala quando ela termina.
    pub fn empurrar(&mut self, quadro: &[i16]) -> Option<Vec<i16>> {
        if quadro.is_empty() {
            return None;
        }
        let soma: f64 = quadro.iter().map(|&a| f64::from(a) * f64::from(a)).sum();
        let voz = (soma / quadro.len() as f64).sqrt() >= LIMIAR_VOZ;
        let dur = ms(quadro.len());
        if self.fala.is_empty() {
            if !voz {
                self.antes.extend_from_slice(quadro);
                let sobra = self
                    .antes
                    .len()
                    .saturating_sub((TAXA * ANTES_MS / 1000) as usize);
                self.antes.drain(..sobra);
                return None;
            }
            self.fala = std::mem::take(&mut self.antes);
        }
        self.fala.extend_from_slice(quadro);
        if voz {
            self.voz_ms += dur;
            self.silencio_ms = 0;
        } else {
            self.silencio_ms += dur;
        }
        if self.silencio_ms >= SILENCIO_FIM_MS || ms(self.fala.len()) >= FALA_MAX_MS {
            return self.encerrar();
        }
        None
    }

    /// A pessoa começou mesmo a falar? `true` uma vez por fala, antes de ela terminar.
    pub fn comecou_a_falar(&mut self) -> bool {
        !self.avisou && self.voz_ms >= VOZ_MIN_MS && {
            self.avisou = true;
            true
        }
    }

    /// Encerra a fala em curso (a pessoa saiu); `None` se era só ruído.
    pub fn encerrar(&mut self) -> Option<Vec<i16>> {
        let fala = std::mem::take(&mut self.fala);
        let voz = std::mem::take(&mut self.voz_ms);
        self.silencio_ms = 0;
        self.avisou = false;
        (voz >= VOZ_MIN_MS).then_some(fala)
    }
}

/// WAV PCM 16 bits, mono, 16 kHz.
pub fn wav(pcm: &[i16]) -> Vec<u8> {
    let dados = u32::try_from(pcm.len() * 2).unwrap_or(u32::MAX);
    let mut w = Vec::with_capacity(44 + pcm.len() * 2);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + dados).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&TAXA.to_le_bytes());
    w.extend_from_slice(&(TAXA * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&dados.to_le_bytes());
    for a in pcm {
        w.extend_from_slice(&a.to_le_bytes());
    }
    w
}

/// Transforma uma fala (WAV) em texto.
#[async_trait::async_trait]
pub trait Transcritor: Send + Sync {
    async fn transcrever(&self, wav: Vec<u8>) -> Result<String, String>;
}

/// Provedor no formato OpenAI (`/audio/transcriptions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigTranscricao {
    /// Base da API, ex.: `https://api.openai.com/v1`.
    pub url: String,
    pub modelo: String,
    /// Idioma da fala (ISO 639-1).
    pub idioma: String,
    pub chave: Option<String>,
}

impl ConfigTranscricao {
    /// `ZYLOS_TRANSCRICAO_URL` liga; `_MODELO` (padrão `whisper-1`), `_IDIOMA` (padrão
    /// `pt`) e `_CHAVE` são opcionais.
    pub fn do_ambiente() -> Option<Self> {
        Self::de_valores(|n| std::env::var(n).ok())
    }

    fn de_valores(ler: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let url = ler("ZYLOS_TRANSCRICAO_URL")?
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
            modelo: ou("ZYLOS_TRANSCRICAO_MODELO", "whisper-1"),
            idioma: ou("ZYLOS_TRANSCRICAO_IDIOMA", "pt"),
            chave: ler("ZYLOS_TRANSCRICAO_CHAVE").filter(|c| !c.trim().is_empty()),
        })
    }
}

pub struct TranscritorHttp {
    cfg: ConfigTranscricao,
    cliente: reqwest::Client,
}

impl TranscritorHttp {
    pub fn new(cfg: ConfigTranscricao) -> Self {
        let cliente = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap_or_default();
        Self { cfg, cliente }
    }
}

/// F54.3: toda saída com dados da pessoa (aqui, a fala) passa pelo recibo antes do envio.
fn recibo_de_saida(url: &str, corpo: &[u8], chave: &str) -> Result<(), String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let destino = Destino::de_url(TipoDestino::ProvedorIa, url);
    let consentimento = Consentimento::Configuracao {
        chave: chave.into(),
    };
    recibo::registrar(&destino, corpo, consentimento)
        .map(|_| ())
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))
}

#[async_trait::async_trait]
impl Transcritor for TranscritorHttp {
    async fn transcrever(&self, wav: Vec<u8>) -> Result<String, String> {
        recibo_de_saida(&self.cfg.url, &wav, "ZYLOS_TRANSCRICAO_URL")?;
        let arquivo = reqwest::multipart::Part::bytes(wav)
            .file_name("fala.wav")
            .mime_str("audio/wav")
            .map_err(|e| e.to_string())?;
        let form = reqwest::multipart::Form::new()
            .part("file", arquivo)
            .text("model", self.cfg.modelo.clone())
            .text("language", self.cfg.idioma.clone())
            .text("response_format", "json");
        let mut pedido = self
            .cliente
            .post(format!("{}/audio/transcriptions", self.cfg.url))
            .multipart(form);
        if let Some(chave) = &self.cfg.chave {
            pedido = pedido.bearer_auth(chave);
        }
        let resposta = pedido.send().await.map_err(|e| e.to_string())?;
        let status = resposta.status();
        if !status.is_success() {
            return Err(format!("transcrição falhou: HTTP {status}"));
        }
        let corpo: serde_json::Value = resposta.json().await.map_err(|e| e.to_string())?;
        corpo
            .get("text")
            .and_then(|t| t.as_str())
            .map(|t| t.trim().to_string())
            .ok_or_else(|| "resposta sem `text`".to_string())
    }
}

/// O que alguém disse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fala {
    /// Id da pessoa na sala.
    pub pessoa: String,
    pub texto: String,
}

/// Decodificador e cortador de uma pessoa.
struct Voz {
    decodificador: OpusDecoder,
    cortador: Cortador,
}

/// Transcrições em andamento ao mesmo tempo, por sala.
pub const TRANSCRICOES_SIMULTANEAS: usize = 2;

/// Ouve os pacotes da sala até o SFU fechar o canal; cada fala transcrita vai a `saida`.
/// `liberada` é conferido logo antes de mandar a fala ao transcritor: se o dono desligou, o
/// áudio que ainda estava na fila não sai do servidor. Um pacote vazio avisa que a pessoa
/// saiu: a fala em curso dela fecha e o estado dela é apagado. `ao_falar` vem quando alguém
/// começa a falar, bem antes da transcrição.
pub fn ouvir(
    mut pacotes: UnboundedReceiver<PacoteDeAudio>,
    transcritor: Arc<dyn Transcritor>,
    liberada: Arc<dyn Fn() -> bool + Send + Sync>,
    ao_falar: Arc<dyn Fn() + Send + Sync>,
    saida: UnboundedSender<Fala>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let vagas = Arc::new(tokio::sync::Semaphore::new(TRANSCRICOES_SIMULTANEAS));
        let mut vozes: HashMap<String, Voz> = HashMap::new();
        // 120 ms a 16 kHz: o maior quadro Opus.
        let mut pcm = vec![0i16; 1920];
        while let Some(p) = pacotes.recv().await {
            let fala = if p.opus.is_empty() {
                vozes
                    .remove(&p.pessoa)
                    .and_then(|mut v| v.cortador.encerrar())
            } else {
                let voz = match vozes.entry(p.pessoa.clone()) {
                    std::collections::hash_map::Entry::Occupied(v) => v.into_mut(),
                    std::collections::hash_map::Entry::Vacant(v) => {
                        let Ok(decodificador) = OpusDecoder::new(TAXA, 1) else {
                            return;
                        };
                        v.insert(Voz {
                            decodificador,
                            cortador: Cortador::default(),
                        })
                    }
                };
                let Ok(n) = voz.decodificador.decode(&p.opus, &mut pcm, false) else {
                    continue;
                };
                let fala = voz.cortador.empurrar(&pcm[..n]);
                if voz.cortador.comecou_a_falar() && liberada() {
                    ao_falar();
                }
                fala
            };
            let Some(fala) = fala else {
                continue;
            };
            if !liberada() {
                continue;
            }
            let Ok(vaga) = vagas.clone().acquire_owned().await else {
                return;
            };
            let (transcritor, saida, pessoa) = (transcritor.clone(), saida.clone(), p.pessoa);
            tokio::spawn(async move {
                let _vaga = vaga;
                match transcritor.transcrever(wav(&fala)).await {
                    Ok(texto) if !texto.is_empty() => {
                        let _ = saida.send(Fala { pessoa, texto });
                    }
                    Ok(_) => {}
                    Err(e) => tracing::warn!("sala: {e}"),
                }
            });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ms` milissegundos de tom (voz) ou de silêncio, em quadros de 20 ms.
    fn quadros(ms: u32, voz: bool) -> Vec<Vec<i16>> {
        let amostras = (TAXA / 50) as usize;
        (0..ms / 20)
            .map(|_| {
                (0..amostras)
                    .map(|i| {
                        if voz {
                            if i % 16 < 8 {
                                3000
                            } else {
                                -3000
                            }
                        } else {
                            10
                        }
                    })
                    .collect()
            })
            .collect()
    }

    fn falas(seq: &[(u32, bool)]) -> Vec<u32> {
        let mut c = Cortador::default();
        let mut saida = Vec::new();
        for &(dur, voz) in seq {
            for q in quadros(dur, voz) {
                if let Some(f) = c.empurrar(&q) {
                    saida.push(ms(f.len()));
                }
            }
        }
        if let Some(f) = c.encerrar() {
            saida.push(ms(f.len()));
        }
        saida
    }

    #[test]
    fn corta_falas_pelo_silencio() {
        // 1 s de voz, pausa longa, 0,5 s de voz.
        let f = falas(&[(500, false), (1000, true), (900, false), (500, true)]);
        // Cada uma leva junto o silêncio guardado: 300 ms antes da 1ª e os 200 que sobraram.
        assert_eq!(f, vec![300 + 1000 + SILENCIO_FIM_MS, 200 + 500]);
    }

    #[test]
    fn pausa_curta_nao_corta() {
        let f = falas(&[(600, true), (300, false), (600, true), (800, false)]);
        assert_eq!(f, vec![600 + 300 + 600 + SILENCIO_FIM_MS]);
    }

    #[test]
    fn ruido_curto_e_silencio_nao_viram_fala() {
        assert!(falas(&[(2000, false)]).is_empty());
        assert!(falas(&[(100, true), (800, false)]).is_empty());
    }

    #[test]
    fn fala_longa_e_cortada_no_maximo() {
        let f = falas(&[(FALA_MAX_MS + 2000, true)]);
        assert_eq!(f, vec![FALA_MAX_MS, 2000]);
    }

    #[test]
    fn wav_tem_cabecalho_certo() {
        let w = wav(&[1, -1, 2]);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes([w[24], w[25], w[26], w[27]]), TAXA);
        assert_eq!(u32::from_le_bytes([w[40], w[41], w[42], w[43]]), 6);
        assert_eq!(w.len(), 50);
    }

    #[test]
    fn configuracao_do_ambiente() {
        let cfg = |pares: &[(&str, &str)]| {
            let m: HashMap<String, String> = pares
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            ConfigTranscricao::de_valores(|n| m.get(n).cloned())
        };
        assert_eq!(cfg(&[]), None);
        assert_eq!(cfg(&[("ZYLOS_TRANSCRICAO_URL", "ftp://x")]), None);
        assert_eq!(
            cfg(&[("ZYLOS_TRANSCRICAO_URL", "https://api.exemplo/v1/")]),
            Some(ConfigTranscricao {
                url: "https://api.exemplo/v1".into(),
                modelo: "whisper-1".into(),
                idioma: "pt".into(),
                chave: None,
            })
        );
    }
}
