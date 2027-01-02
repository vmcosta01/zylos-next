use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use tinyasr::{Event, Files, Models, Options, Session, Transcription, Word, DEFAULT_BEAM};

use crate::valores::{arrumar, tem_valor};
use crate::Erro;

/// Taxa de amostragem do áudio, em Hz.
pub const TAXA: u32 = tinyasr::SAMPLE_RATE;
/// Limiar de confiança: média abaixo disso é duvidosa.
pub const LIMIAR: f64 = -0.9;
/// Nome do arquivo do modelo de fala.
pub const ASR: &str = "en-es-it-pt.tzf.gz";
/// Nome do arquivo do modelo de detecção de voz.
pub const VAD: &str = "silero_vad.onnx.gz";

/// Um trecho transcrito, com tempos em milissegundos.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Trecho {
    pub ini_ms: u64,
    pub fim_ms: u64,
    pub texto: String,
    pub confianca: Option<f64>,
    pub duvidoso: bool,
}

/// Aviso enviado pela transcrição ao vivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    Final {
        texto: String,
        duvidoso: bool,
    },
    Provisorio {
        texto: String,
    },
    /// Só em [`AoVivo::conversar`]: a voz no microfone começou ou parou, antes de virar texto.
    Voz {
        falando: bool,
    },
    Fim,
    Erro {
        mensagem: String,
    },
}

/// Motor de fala carregado a partir dos modelos.
pub struct Motor {
    modelos: Models,
}

/// Transcrição ao vivo, dona da sessão numa thread própria.
pub struct AoVivo {
    enviar: SyncSender<Vec<i16>>,
}

/// Converte bytes em amostras i16 little-endian, ignorando byte sobrando.
pub fn pcm16(bytes: &[u8]) -> Vec<i16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| i16::from_le_bytes(*p))
        .collect()
}

/// Converte amostras i16 em f32, de -1 a 1.
pub fn para_f32(amostras: &[i16]) -> Vec<f32> {
    amostras.iter().map(|&a| a as f32 / 32768.0).collect()
}

/// Monta o texto das palavras, respeitando `join`, e arruma o resultado.
fn montar_texto(palavras: &[Word]) -> String {
    let mut texto = String::new();
    for (i, p) in palavras.iter().enumerate() {
        if i > 0 && !p.join {
            texto.push(' ');
        }
        texto.push_str(&p.text);
    }
    arrumar(&texto).trim().to_string()
}

/// Média do `lp` das palavras com letra ou dígito; None se não houver nenhuma.
fn media_confianca(palavras: &[Word]) -> Option<f64> {
    let mut soma = 0.0f64;
    let mut n = 0usize;
    for p in palavras {
        if p.text.chars().any(|c| c.is_alphanumeric()) {
            soma += p.lp as f64;
            n += 1;
        }
    }
    if n == 0 {
        None
    } else {
        Some(soma / n as f64)
    }
}

/// Decide se o trecho é duvidoso: sem confiança, média abaixo do limiar,
/// ou o texto inteiro arrumado tem valor.
fn eh_duvidoso(texto: &str, confianca: Option<f64>) -> bool {
    match confianca {
        None => true,
        Some(m) => m < LIMIAR || tem_valor(texto),
    }
}

/// Monta um `Trecho` a partir das palavras; None se o texto ficar vazio.
fn trecho_de(palavras: &[Word]) -> Option<Trecho> {
    let texto = montar_texto(palavras);
    if texto.is_empty() {
        return None;
    }
    let confianca = media_confianca(palavras);
    let duvidoso = eh_duvidoso(&texto, confianca);
    let ini_ms = palavras
        .first()
        .map(|p| (p.start * 1000.0).max(0.0) as u64)
        .unwrap_or(0);
    let fim_ms = palavras
        .last()
        .map(|p| (p.end * 1000.0).max(0.0) as u64)
        .unwrap_or(0);
    Some(Trecho {
        ini_ms,
        fim_ms,
        texto,
        confianca,
        duvidoso,
    })
}

impl Motor {
    /// Carrega os modelos `.gz` da pasta, descompactando na memória.
    pub fn carregar(pasta: &Path) -> Result<Motor, Erro> {
        let ler = |nome: &str| -> Result<Vec<u8>, Erro> {
            let caminho = pasta.join(nome);
            let arq = File::open(&caminho).map_err(|_| {
                Erro::Falta(
                    "o modelo de fala ainda não foi baixado; rode `zylos fala baixar`".to_string(),
                )
            })?;
            let mut dec = GzDecoder::new(BufReader::new(arq));
            let mut bytes = Vec::new();
            dec.read_to_end(&mut bytes)
                .map_err(|e| Erro::Falhou(e.to_string()))?;
            Ok(bytes)
        };
        let asr = ler(ASR)?;
        let vad = ler(VAD)?;
        let mut modelos = Models::load(Files {
            asr: &asr,
            vad: &vad,
        })
        .map_err(|e| Erro::Falhou(e.to_string()))?;
        let nucleos = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let metade = (nucleos / 2).clamp(1, 4);
        modelos.set_threads(metade);
        Ok(Motor { modelos })
    }

    /// Transcreve o fluxo de blocos, conferindo `parar` a cada bloco e a cada trecho.
    pub fn transcrever(
        &self,
        mut pcm: impl Iterator<Item = Result<Vec<f32>, Erro>>,
        parar: &dyn Fn() -> bool,
    ) -> Result<Vec<Trecho>, Erro> {
        let mut transcricao =
            Transcription::new(&self.modelos, "pt", DEFAULT_BEAM).map_err(Erro::Falhou)?;
        let mut trechos = Vec::new();
        loop {
            let bloco = pcm.next().transpose()?;
            match &bloco {
                Some(b) => transcricao.push(b),
                None => transcricao.finish(),
            }
            loop {
                if parar() {
                    return Err(Erro::Cancelado);
                }
                let Some(palavras) = transcricao.next() else {
                    break;
                };
                trechos.extend(trecho_de(&palavras));
            }
            if bloco.is_none() {
                return Ok(trechos);
            }
        }
    }
}

/// Traduz os eventos do reconhecedor em avisos, sem repetir provisório vazio.
struct Tradutor<F> {
    avisar: F,
    /// Há um provisório com texto na tela de quem ouve.
    provisorio: bool,
}

impl<F: Fn(Aviso) -> bool> Tradutor<F> {
    /// Falso quando quem ouve foi embora.
    fn tratar(&mut self, eventos: Vec<Event>) -> bool {
        eventos.into_iter().all(|e| self.um(e))
    }

    fn um(&mut self, evento: Event) -> bool {
        match evento {
            Event::Commit(palavras) => {
                let Some(t) = trecho_de(&palavras) else {
                    return true;
                };
                self.provisorio = false;
                (self.avisar)(Aviso::Final {
                    texto: t.texto,
                    duvidoso: t.duvidoso,
                })
            }
            Event::Partial { mut open, tail } => {
                open.extend(tail);
                let texto = montar_texto(&open);
                let havia = std::mem::replace(&mut self.provisorio, !texto.is_empty());
                (texto.is_empty() && !havia) || (self.avisar)(Aviso::Provisorio { texto })
            }
            Event::Replace(_) | Event::Eou { .. } => true,
        }
    }
}

impl AoVivo {
    /// Abre a transcrição ao vivo numa thread "zylos-ouvir".
    pub fn abrir(
        motor: Arc<Motor>,
        avisar: impl Fn(Aviso) -> bool + Send + 'static,
    ) -> Result<AoVivo, Erro> {
        Self::comecar(motor, avisar, false)
    }

    /// Como [`AoVivo::abrir`], e avisa também quando há voz no microfone ([`Aviso::Voz`]).
    pub fn conversar(
        motor: Arc<Motor>,
        avisar: impl Fn(Aviso) -> bool + Send + 'static,
    ) -> Result<AoVivo, Erro> {
        Self::comecar(motor, avisar, true)
    }

    fn comecar(
        motor: Arc<Motor>,
        avisar: impl Fn(Aviso) -> bool + Send + 'static,
        avisar_voz: bool,
    ) -> Result<AoVivo, Erro> {
        let (enviar, receber) = sync_channel::<Vec<i16>>(100);
        thread::Builder::new()
            .name("zylos-ouvir".to_string())
            .spawn(move || {
                let inicio = Instant::now();
                let opcoes = Options {
                    clock: Some(Box::new(move || inicio.elapsed().as_secs_f64())),
                    low_cpu: true,
                    ..Options::default()
                };
                // A sessão empresta o motor, então nasce e morre aqui dentro.
                let mut sessao = match Session::new(&motor.modelos, "pt", opcoes) {
                    Ok(s) => s,
                    Err(mensagem) => {
                        avisar(Aviso::Erro { mensagem });
                        return;
                    }
                };
                let mut tradutor = Tradutor {
                    avisar,
                    provisorio: false,
                };
                let mut falando = false;
                while let Ok(bloco) = receber.recv() {
                    let eventos = sessao.push(&para_f32(&bloco));
                    let mudou = std::mem::replace(&mut falando, sessao.voz()) != falando;
                    if avisar_voz && mudou && !(tradutor.avisar)(Aviso::Voz { falando }) {
                        return;
                    }
                    if !tradutor.tratar(eventos) {
                        return;
                    }
                }
                if tradutor.tratar(sessao.finish()) {
                    (tradutor.avisar)(Aviso::Fim);
                }
            })
            .map_err(|e| Erro::Falhou(e.to_string()))?;
        Ok(AoVivo { enviar })
    }

    /// Empurra um bloco de áudio; false se o canal estiver cheio ou fechado.
    pub fn empurrar(&self, pcm: Vec<i16>) -> bool {
        self.enviar.try_send(pcm).is_ok()
    }
}

/// Lê um WAV PCM 16 bits mono 16 kHz e entrega blocos de até 1 segundo.
pub fn ler_wav16(caminho: &Path) -> Result<impl Iterator<Item = Result<Vec<f32>, Erro>>, Erro> {
    let arq = File::open(caminho).map_err(|e| Erro::Falhou(e.to_string()))?;
    let mut leitor = BufReader::new(arq);
    let mut cabecalho = [0u8; 12];
    leitor
        .read_exact(&mut cabecalho)
        .map_err(|e| Erro::Falhou(e.to_string()))?;
    if &cabecalho[0..4] != b"RIFF" || &cabecalho[8..12] != b"WAVE" {
        return Err(Erro::Falhou("não é um arquivo WAV".to_string()));
    }
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data_tam: Option<u64> = None;
    loop {
        let mut id = [0u8; 4];
        match leitor.read_exact(&mut id) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(Erro::Falhou(e.to_string())),
        }
        let mut tam_b = [0u8; 4];
        leitor
            .read_exact(&mut tam_b)
            .map_err(|e| Erro::Falhou(e.to_string()))?;
        let tam = u32::from_le_bytes(tam_b) as u64;
        if &id == b"fmt " {
            let mut buf = [0u8; 16];
            leitor
                .read_exact(&mut buf)
                .map_err(|e| Erro::Falhou(e.to_string()))?;
            let audio_fmt = u16::from_le_bytes([buf[0], buf[1]]);
            let canais = u16::from_le_bytes([buf[2], buf[3]]);
            let taxa = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
            let bits = u16::from_le_bytes([buf[14], buf[15]]);
            fmt = Some((audio_fmt, canais, taxa, bits));
            let extra = tam.saturating_sub(16);
            leitor
                .seek(SeekFrom::Current((extra + extra % 2) as i64))
                .map_err(|e| Erro::Falhou(e.to_string()))?;
        } else if &id == b"data" {
            data_tam = Some(u64::from(u32::from_le_bytes(tam_b)));
            break;
        } else {
            let pulado = tam + (tam % 2);
            leitor
                .seek(SeekFrom::Current(pulado as i64))
                .map_err(|e| Erro::Falhou(e.to_string()))?;
        }
    }
    let (audio_fmt, canais, taxa, bits) = match fmt {
        Some(f) => f,
        None => return Err(Erro::Falhou("WAV sem bloco fmt".to_string())),
    };
    if audio_fmt != 1 {
        return Err(Erro::Falhou(format!(
            "formato de áudio {audio_fmt} não é PCM (16 bits)"
        )));
    }
    if canais != 1 {
        return Err(Erro::Falhou(format!(
            "WAV com {canais} canais, esperado mono"
        )));
    }
    if taxa != TAXA {
        return Err(Erro::Falhou(format!(
            "taxa de {taxa} Hz, esperado {TAXA} Hz"
        )));
    }
    if bits != 16 {
        return Err(Erro::Falhou(format!(
            "amostras de {bits} bits, esperado 16 bits"
        )));
    }
    let tamanho = match data_tam {
        // Gravação interrompida ou feita por um cano: o tamanho não foi escrito.
        Some(0 | 0xFFFF_FFFF) => u64::MAX,
        Some(t) => t,
        None => return Err(Erro::Falhou("WAV sem bloco data".to_string())),
    };
    let mut dados = leitor.take(tamanho);
    let mut acabou = false;
    Ok(std::iter::from_fn(move || {
        if acabou {
            return None;
        }
        let mut bytes = Vec::new();
        // Lê o segundo inteiro mesmo quando o arquivo entrega aos pedaços.
        match dados
            .by_ref()
            .take(u64::from(TAXA) * 2)
            .read_to_end(&mut bytes)
        {
            Ok(n) if n < 2 => None,
            Ok(_) => Some(Ok(para_f32(&pcm16(&bytes)))),
            Err(e) => {
                acabou = true;
                Some(Err(Erro::Falhou(e.to_string())))
            }
        }
    }))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    fn palavra(texto: &str, lp: f32) -> Word {
        Word {
            text: texto.to_string(),
            start: 0.0,
            end: 1.0,
            join: false,
            lp,
        }
    }

    #[test]
    fn texto_com_join_e_media() {
        let palavras = vec![
            Word {
                text: "ola".to_string(),
                start: 0.0,
                end: 0.5,
                join: false,
                lp: -0.2,
            },
            Word {
                text: "mundo".to_string(),
                start: 0.5,
                end: 1.0,
                join: true,
                lp: -0.4,
            },
        ];
        let t = trecho_de(&palavras).unwrap();
        assert_eq!(t.texto, "olamundo");
        assert!((t.confianca.unwrap() + 0.3).abs() < 1e-6);
        assert!(!t.duvidoso);
    }

    #[test]
    fn valor_em_duas_palavras() {
        let palavras = vec![palavra("real 48750,00", -0.1), palavra("reais", -0.1)];
        let t = trecho_de(&palavras).unwrap();
        assert_eq!(t.texto, "R$ 48.750,00");
        assert!(t.duvidoso);
    }

    #[test]
    fn certeza_baixa_duvidosa() {
        let palavras = vec![palavra("palavra", -1.5)];
        let t = trecho_de(&palavras).unwrap();
        assert!(t.duvidoso);
    }

    #[test]
    fn so_pontuacao_duvidoso() {
        let palavras = vec![palavra("...", -0.1)];
        let t = trecho_de(&palavras).unwrap();
        assert_eq!(t.confianca, None);
        assert!(t.duvidoso);
    }

    #[test]
    fn pcm16_com_sobra() {
        let amostras = pcm16(&[0x00, 0x80, 0xFF, 0x7F, 0xAA]);
        assert_eq!(amostras, vec![-32768, 32767]);
    }

    fn wav_bytes(extra: Option<&[u8]>, data_tam: u32, amostras: &[i16], taxa: u32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(b"WAVE");
        b.extend_from_slice(b"fmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&taxa.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        if let Some(e) = extra {
            b.extend_from_slice(b"JUNK");
            b.extend_from_slice(&(e.len() as u32).to_le_bytes());
            b.extend_from_slice(e);
            if e.len() % 2 == 1 {
                b.push(0);
            }
        }
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data_tam.to_le_bytes());
        for &a in amostras {
            b.extend_from_slice(&a.to_le_bytes());
        }
        b
    }

    #[test]
    fn wav_com_bloco_extra_impar() {
        let dir = tempdir().unwrap();
        let caminho = dir.path().join("a.wav");
        let mut arq = File::create(&caminho).unwrap();
        arq.write_all(&wav_bytes(Some(&[1, 2, 3]), 4, &[1000, -1000], 16_000))
            .unwrap();
        let mut it = ler_wav16(&caminho).unwrap();
        let bloco = it.next().unwrap().unwrap();
        assert_eq!(bloco.len(), 2);
        assert_eq!(bloco[0], 1000.0 / 32768.0);
        assert_eq!(bloco[1], -1000.0 / 32768.0);
        assert!(it.next().is_none());
    }

    #[test]
    fn wav_data_infinito() {
        let dir = tempdir().unwrap();
        let caminho = dir.path().join("a.wav");
        let mut arq = File::create(&caminho).unwrap();
        arq.write_all(&wav_bytes(None, 0xFFFF_FFFF, &[500, 600], 16_000))
            .unwrap();
        let mut it = ler_wav16(&caminho).unwrap();
        let bloco = it.next().unwrap().unwrap();
        assert_eq!(bloco.len(), 2);
        assert!(it.next().is_none());
    }

    #[test]
    fn recusa_44100() {
        let dir = tempdir().unwrap();
        let caminho = dir.path().join("a.wav");
        let mut arq = File::create(&caminho).unwrap();
        arq.write_all(&wav_bytes(None, 4, &[1, 2], 44_100)).unwrap();
        assert!(ler_wav16(&caminho).is_err());
    }

    #[test]
    fn pasta_vazia_falta() {
        let dir = tempdir().unwrap();
        let erro = Motor::carregar(dir.path()).err();
        assert!(matches!(erro, Some(Erro::Falta(_))));
    }

    #[test]
    fn provisorio_vazio_so_apaga_o_que_estava_na_tela() {
        let ditos = std::cell::RefCell::new(Vec::new());
        let mut t = Tradutor {
            avisar: |a| {
                ditos.borrow_mut().push(a);
                true
            },
            provisorio: false,
        };
        let parcial = |ws: Vec<Word>| Event::Partial {
            open: ws,
            tail: Vec::new(),
        };
        t.tratar(vec![
            parcial(Vec::new()),
            parcial(vec![palavra("bom", -0.1)]),
            parcial(Vec::new()),
            parcial(Vec::new()),
            Event::Commit(vec![palavra("bom dia", -0.1)]),
        ]);
        let provisorio = |t: &str| Aviso::Provisorio { texto: t.into() };
        assert_eq!(
            ditos.into_inner(),
            vec![
                provisorio("bom"),
                provisorio(""),
                Aviso::Final {
                    texto: "bom dia".into(),
                    duvidoso: false
                }
            ]
        );
    }

    #[test]
    fn aviso_json() {
        let a = Aviso::Final {
            texto: "oi".to_string(),
            duvidoso: false,
        };
        let json = serde_json::to_string(&a).unwrap();
        assert!(json.contains("\"tipo\":\"final\""));
        let de_volta: Aviso = serde_json::from_str(&json).unwrap();
        assert_eq!(de_volta, a);
    }
}
