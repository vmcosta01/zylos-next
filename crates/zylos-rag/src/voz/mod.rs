//! A voz do zylos: texto em português vira áudio nesta máquina, sem rede e sem Python.
//!
//! - A voz é a Faber (`pt_BR-faber-medium`, do projeto Piper), treinada com gravações CC0. O
//!   modelo ONNX roda no `tract`, como os outros modelos locais desta crate.
//! - [`por_extenso`] troca números, dinheiro, datas e símbolos por palavras.
//! - [`fonemas`] pede os sons das palavras ao `espeak-ng`. Ele é GPL: fica sempre um programa
//!   separado, instalado pela pessoa, e os dados de pronúncia são baixados por ela
//!   ([`baixar`]). Nada de GPL entra no zylos.
//!
//! O grafo é partido em dois porque o tamanho do som depende das durações que o próprio modelo
//! calcula, e o tract não estica um eixo no meio da conta: a primeira parte dá duração, média e
//! desvio de cada som; aqui eles são esticados e recebem o ruído; a segunda parte dá o áudio.

pub mod fonemas;
mod leitura;
mod numeros;
pub mod por_extenso;

#[cfg(feature = "vozes")]
mod kitten;
#[cfg(feature = "vozes")]
pub mod locutor;
#[cfg(feature = "vozes")]
mod loudr;
#[cfg(feature = "vozes")]
mod onnx;
#[cfg(feature = "vozes")]
mod pokka;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tract_onnx::prelude::*;
use tract_onnx::tract_core::internal::{bail, format_err};

use crate::embeddings_onnx::{garantir_arquivos, pasta_modelos, ArquivoModelo};
use fonemas::{Espeak, Pedaco, Tabela};

/// Amostras por segundo da voz.
pub const TAXA: u32 = 22_050;
/// A taxa das outras seis.
#[cfg(feature = "vozes")]
const TAXA_NOVAS: u32 = 24_000;
/// Maior texto falado de uma vez, em caracteres (uns quatro minutos).
const MAX_TEXTO: usize = 4_000;
/// Canais entre as duas partes do modelo.
const CANAIS: usize = 192;
/// A atenção do modelo não aceita frase com menos sons que isto.
const MIN_SONS: usize = 16;
const MAX_QUADROS: usize = 5_000;
const RUIDO: f32 = 0.5;
/// Ruído, duração e ruído da duração: os valores com que a voz foi publicada.
const ESCALAS: [f32; 3] = [RUIDO, 1.0, 0.333];

const ID: &str = "voz-faber";
const URL_VOZ: &str = "https://huggingface.co/rhasspy/piper-voices/resolve/b35e8d70c72a6e090b48d2886a80bce91d8a9593/pt/pt_BR/faber/medium";
const ONNX: ArquivoModelo = ArquivoModelo {
    nome: "pt_BR-faber-medium.onnx",
    remoto: "pt_BR-faber-medium.onnx",
    sha256: "75e913eb463db0b6ac7ddf68d3e4c9ac19ace36dc3b710a81039b448352b8ffc",
    bytes: 63_221_984,
};
const CONFIG: ArquivoModelo = ArquivoModelo {
    nome: "pt_BR-faber-medium.onnx.json",
    remoto: "pt_BR-faber-medium.onnx.json",
    sha256: "6b6801319e5a70aa4d75c63343515f55d1cd671ecd1ac511586bc16216812261",
    bytes: 6_257,
};
/// A voz foi treinada com um dicionário mais novo que o da versão 1.52 do espeak-ng, então ele
/// vem do pacote do Piper, de onde saem só os arquivos de [`PRONUNCIA`].
const URL_PRONUNCIA: &str = "https://files.pythonhosted.org/packages/3e/01/8554117faaccb410c6010df0ab1f5e4ed0d754b1127a6d531b80cdfbb855";
const PACOTE: ArquivoModelo = ArquivoModelo {
    nome: "pronuncia.zip",
    remoto: "piper_tts-1.9.3-cp39-abi3-win_amd64.whl",
    sha256: "afa19c21053251dfbcacf803b8ec56c34c905a25b75b65e7a5216ac6d711bf7c",
    bytes: 34_805_038,
};
const PRONUNCIA: [&str; 7] = [
    "phontab",
    "phonindex",
    "phondata",
    "intonations",
    "pt_dict",
    "lang/roa/pt",
    "lang/roa/pt-BR",
];

/// Por que o zylos não falou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroVoz {
    /// Falta baixar ou instalar algo; o texto diz o quê.
    Falta(String),
    Falhou(String),
}

impl std::fmt::Display for ErroVoz {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroVoz::Falta(m) | ErroVoz::Falhou(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for ErroVoz {}

fn falhou(e: impl std::fmt::Display) -> ErroVoz {
    ErroVoz::Falhou(format!("a voz falhou: {e}"))
}

type Plano = Arc<TypedSimplePlan>;

/// A voz pronta para falar.
pub struct Voz {
    /// Sons → duração, média e desvio.
    texto: Plano,
    /// Quadros → áudio.
    som: Plano,
    tabela: Tabela,
    espeak: Espeak,
}

/// Onde ficam os arquivos da voz: `voz-faber`, na pasta dos modelos locais.
pub fn pasta(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    pasta_modelos(ambiente).join(ID)
}

/// O espeak-ng: `ZYLOS_ESPEAK`, senão o lugar onde o instalador do Windows o põe, senão o do PATH.
pub fn programa_espeak(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    if let Some(p) = ambiente("ZYLOS_ESPEAK").filter(|p| !p.trim().is_empty()) {
        return PathBuf::from(p.trim());
    }
    let instalado = Path::new(r"C:\Program Files\eSpeak NG\espeak-ng.exe");
    if cfg!(windows) && instalado.is_file() {
        return instalado.to_path_buf();
    }
    PathBuf::from("espeak-ng")
}

/// Os arquivos baixados estão na pasta?
pub fn presente(pasta: &Path) -> bool {
    pasta.join(ONNX.nome).is_file() && pasta.join(CONFIG.nome).is_file() && tem_pronuncia(pasta)
}

fn tem_pronuncia(pasta: &Path) -> bool {
    let dados = pasta.join("espeak-ng-data");
    PRONUNCIA.iter().all(|n| dados.join(n).is_file())
}

/// Baixa a voz (63 MB) e os dados de pronúncia (de um pacote de 35 MB), conferindo o SHA-256.
pub async fn baixar(pasta: &Path) -> Result<(), String> {
    garantir_arquivos(ID, pasta, URL_VOZ, true, &[ONNX, CONFIG]).await?;
    if tem_pronuncia(pasta) {
        return Ok(());
    }
    garantir_arquivos(ID, pasta, URL_PRONUNCIA, true, &[PACOTE]).await?;
    let pasta = pasta.to_path_buf();
    tokio::task::spawn_blocking(move || extrair_pronuncia(&pasta))
        .await
        .map_err(|e| e.to_string())?
}

fn extrair_pronuncia(pasta: &Path) -> Result<(), String> {
    let pacote = pasta.join(PACOTE.nome);
    let zip = std::fs::read(&pacote).map_err(|e| format!("{}: {e}", pacote.display()))?;
    for nome in PRONUNCIA {
        let conteudo =
            crate::formatos::arquivo_do_zip(&zip, &format!("piper_tts/espeak-ng-data/{nome}"))?;
        gravar(&pasta.join("espeak-ng-data").join(nome), &conteudo)?;
    }
    let _ = std::fs::remove_file(&pacote);
    Ok(())
}

/// Grava inteiro ou não grava: uma cópia pela metade nunca fica com o nome final.
fn gravar(destino: &Path, conteudo: &[u8]) -> Result<(), String> {
    let parcial = destino.with_extension("parcial");
    let gravar = || {
        if let Some(d) = destino.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&parcial, conteudo)?;
        std::fs::rename(&parcial, destino)
    };
    gravar().map_err(|e| format!("{}: {e}", destino.display()))
}

fn nao_baixada() -> ErroVoz {
    ErroVoz::Falta("esta voz ainda não foi baixada; baixe-a nas Preferências".into())
}

/// Metade dos núcleos: quem está usando o computador não pode sentir a voz.
fn nucleos() -> usize {
    let todos = std::thread::available_parallelism().map_or(1, |n| n.get());
    (todos / 2).clamp(1, 4)
}

impl Voz {
    /// Lê a voz de `pasta` (veja [`pasta`]). Leva perto de um segundo.
    pub fn carregar(pasta: &Path, programa: PathBuf) -> Result<Voz, ErroVoz> {
        if !presente(pasta) {
            return Err(nao_baixada());
        }
        let config = std::fs::read_to_string(pasta.join(CONFIG.nome)).map_err(falhou)?;
        let (texto, som) =
            preparar(&pasta.join(ONNX.nome)).map_err(|e| falhou(format!("{e:#}")))?;
        Ok(Voz {
            texto,
            som,
            tabela: Tabela::ler(&config).map_err(falhou)?,
            espeak: Espeak {
                programa,
                dados: Some(pasta.to_path_buf()),
            },
        })
    }

    /// Fala um texto comum em português: devolve um WAV mono de 16 bits. Bloqueia a thread.
    pub fn falar(&self, texto: &str) -> Result<Vec<u8>, ErroVoz> {
        let frases = fonemas::frases(cortar(&por_extenso::por_extenso(texto)));
        if frases.is_empty() {
            return Err(ErroVoz::Falhou("não há texto para falar".into()));
        }
        let silencio = vec![0f32; TAXA as usize / 5];
        let mut amostras: Vec<f32> = Vec::new();
        for lote in frases.chunks(nucleos()) {
            let sons: Vec<_> = std::thread::scope(|s| {
                let threads: Vec<_> = lote
                    .iter()
                    .map(|f| s.spawn(move || self.frase(f)))
                    .collect();
                threads
                    .into_iter()
                    .map(|t| t.join().unwrap_or_else(|_| Err(falhou("a conta parou"))))
                    .collect()
            });
            for som in sons {
                if !amostras.is_empty() {
                    amostras.extend_from_slice(&silencio);
                }
                amostras.extend(som?);
            }
        }
        Ok(wav(&amostras, TAXA))
    }

    fn frase(&self, frase: &[Pedaco]) -> Result<Vec<f32>, ErroVoz> {
        let sons = self.espeak.da_frase(frase)?;
        self.sintetizar(self.tabela.ids(&sons), ESCALAS)
            .map_err(|e| falhou(format!("{e:#}")))
    }

    fn sintetizar(&self, ids: Vec<i64>, escalas: [f32; 3]) -> TractResult<Vec<f32>> {
        let n = ids.len();
        let saidas = self.texto.run(tvec!(
            tract_ndarray::Array2::from_shape_vec((1, n), ids)?
                .into_tensor()
                .into(),
            tensor1(&[n as i64]).into(),
            tensor1(&escalas).into(),
        ))?;
        let [duracao, media, desvio] = &saidas[..] else {
            bail!("o modelo devolveu {} saídas", saidas.len());
        };
        if duracao.shape() != [1, 1, n]
            || media.shape() != [1, CANAIS, n]
            || desvio.shape() != [1, CANAIS, n]
        {
            bail!("o modelo devolveu tamanhos inesperados");
        }
        let duracao = duracao.to_plain_array_view::<f32>()?;
        if duracao.iter().any(|d| !(0.0..=500.0).contains(d)) {
            bail!("duração de som inválida");
        }
        let duracao: Vec<usize> = duracao.iter().map(|&d| d as usize).collect();
        let quadros: usize = duracao.iter().sum();
        if !(1..=MAX_QUADROS).contains(&quadros) {
            bail!("frase com {quadros} quadros");
        }
        let media = media.to_plain_array_view::<f32>()?;
        let desvio = desvio.to_plain_array_view::<f32>()?;
        let mut ruido = Ruido(1);
        let mut z = Vec::with_capacity(CANAIS * quadros);
        // As vistas têm a forma [1, CANAIS, n]: em ordem, um canal inteiro depois do outro.
        for (i, (m, d)) in media.iter().zip(desvio.iter()).enumerate() {
            for _ in 0..duracao[i % n] {
                z.push(m + ruido.normal() * d.exp() * escalas[0]);
            }
        }
        let saidas = self.som.run(tvec!(
            tract_ndarray::Array3::from_shape_vec((1, CANAIS, quadros), z)?
                .into_tensor()
                .into(),
            tract_ndarray::Array3::from_elem((1, 1, quadros), 1f32)
                .into_tensor()
                .into(),
        ))?;
        let som = saidas
            .first()
            .ok_or_else(|| format_err!("o modelo não devolveu som"))?;
        Ok(som.to_plain_array_view::<f32>()?.iter().copied().collect())
    }
}

/// Corta no último espaço antes de [`MAX_TEXTO`] caracteres.
fn cortar(texto: &str) -> &str {
    let Some((fim, _)) = texto.char_indices().nth(MAX_TEXTO) else {
        return texto;
    };
    let inicio = &texto[..fim];
    inicio
        .rfind(char::is_whitespace)
        .map_or(inicio, |i| &inicio[..i])
}

/// As duas partes do modelo, prontas para qualquer tamanho de frase.
fn preparar(onnx: &Path) -> TractResult<(Plano, Plano)> {
    // As formas gravadas no arquivo usam nomes que brigam com os tamanhos dados aqui.
    let inteiro = tract_onnx::onnx()
        .with_ignore_output_shapes(true)
        .with_ignore_value_info(true)
        .model_for_path(onnx)?;
    let minimo = format!("phonemes>={MIN_SONS}");

    let mut m = inteiro.clone();
    m.select_outputs_by_name(["/Ceil", "/enc_p/Split:0", "/enc_p/Split:1"])?;
    m.symbols.add_assertion(&minimo)?;
    let sons = m.symbols.sym("phonemes").to_dim();
    let texto = m
        .with_input_fact(0, i64::fact([1.to_dim(), sons]).into())?
        .with_input_fact(1, i64::fact([1]).into())?
        .with_input_fact(2, f32::fact([3]).into())?
        .into_optimized()?
        .into_runnable()?;

    let mut m = inteiro;
    m.select_outputs_by_name(["/Unsqueeze_11"])?;
    m.set_input_names(["/Add", "/Cast_2"])?;
    m.symbols.add_assertion(&minimo)?;
    m.symbols.add_assertion("quadros>=1")?;
    let quadros = m.symbols.sym("quadros").to_dim();
    let som = m
        .with_input_fact(
            0,
            f32::fact([1.to_dim(), CANAIS.to_dim(), quadros.clone()]).into(),
        )?
        .with_input_fact(1, f32::fact([1.to_dim(), 1.to_dim(), quadros]).into())?
        .into_optimized()?
        .into_runnable()?;
    Ok((texto, som))
}

/// Um WAV PCM mono de 16 bits, à taxa pedida.
fn wav(amostras: &[f32], taxa: u32) -> Vec<u8> {
    let bytes = (amostras.len() * 2) as u32;
    let mut s = Vec::with_capacity(44 + amostras.len() * 2);
    s.extend_from_slice(b"RIFF");
    s.extend_from_slice(&(36 + bytes).to_le_bytes());
    s.extend_from_slice(b"WAVEfmt ");
    s.extend_from_slice(&16u32.to_le_bytes());
    s.extend_from_slice(&1u16.to_le_bytes()); // PCM
    s.extend_from_slice(&1u16.to_le_bytes()); // mono
    s.extend_from_slice(&taxa.to_le_bytes());
    s.extend_from_slice(&(taxa * 2).to_le_bytes());
    s.extend_from_slice(&2u16.to_le_bytes());
    s.extend_from_slice(&16u16.to_le_bytes());
    s.extend_from_slice(b"data");
    s.extend_from_slice(&bytes.to_le_bytes());
    for a in amostras {
        // NaN vira 0 na conversão.
        s.extend_from_slice(&((a.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    s
}

/// Ruído normal com semente fixa (splitmix64 e Box-Muller). A duração de cada som ainda é sorteada
/// dentro do modelo, então o mesmo texto varia um pouco no ritmo, como na fala de gente.
struct Ruido(u64);

impl Ruido {
    /// Entre 0 (fora) e 1.
    fn uniforme(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (((z ^ (z >> 31)) >> 40) + 1) as f32 / (1u64 << 24) as f32
    }

    fn normal(&mut self) -> f32 {
        let raio = (-2.0 * self.uniforme().ln()).sqrt();
        raio * (std::f32::consts::TAU * self.uniforme()).cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_tem_cabecalho_e_limita_as_amostras() {
        let w = wav(&[0.0, 1.0, -2.0, f32::NAN], TAXA);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(u32::from_le_bytes([w[40], w[41], w[42], w[43]]), 8);
        let amostras: Vec<i16> = w[44..]
            .chunks(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        assert_eq!(amostras, [0, 32767, -32767, 0]);
    }

    #[test]
    fn sem_os_arquivos_diz_o_que_falta() {
        let d = tempfile::tempdir().unwrap();
        let Err(ErroVoz::Falta(m)) = Voz::carregar(d.path(), "espeak-ng".into()) else {
            panic!("devia faltar a voz");
        };
        assert!(m.contains("ainda não foi baixada"));
    }

    #[test]
    fn espeak_vem_do_ambiente() {
        let amb = |n: &str| (n == "ZYLOS_ESPEAK").then(|| " /opt/espeak ".to_string());
        assert_eq!(programa_espeak(&amb), PathBuf::from("/opt/espeak"));
    }

    #[test]
    fn corta_no_espaco_sem_partir_acento() {
        assert_eq!(cortar("olá mundo"), "olá mundo");
        let longo = "ção ".repeat(MAX_TEXTO);
        let c = cortar(&longo);
        assert!(c.chars().count() < MAX_TEXTO && c.ends_with("ção"));
        assert_eq!(
            cortar(&"é".repeat(MAX_TEXTO + 5)).chars().count(),
            MAX_TEXTO
        );
    }

    #[test]
    fn ruido_e_normal_e_repetivel() {
        let tira = || {
            let mut r = Ruido(1);
            (0..20_000).map(|_| r.normal()).collect::<Vec<_>>()
        };
        let v = tira();
        assert_eq!(v, tira());
        let media = v.iter().sum::<f32>() / v.len() as f32;
        let var = v.iter().map(|x| (x - media).powi(2)).sum::<f32>() / v.len() as f32;
        assert!(
            media.abs() < 0.03 && (var - 1.0).abs() < 0.05,
            "{media} {var}"
        );
    }
}
