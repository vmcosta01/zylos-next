//! As vozes Grace e Thiago, do Kitten TTS 2 mini (KittenML, Apache-2.0).
//!
//! Este modelo aprendeu com a pronúncia do próprio espeak-ng, então aqui não valem os dados
//! baixados para a Faber.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ort::session::Session;
use ort::value::Tensor;

use super::fonemas::{sem_lingua, Espeak, Pedaco};
use super::{falhou, nucleos, ErroVoz};
use crate::embeddings_onnx::ArquivoModelo;

pub const URL: &str = "https://huggingface.co/KittenML/kitten-tts-2-mini/resolve/8e89ae2a718ee4bb893c67d67657e520e6112faf";
const ONNX: &str = "kitten_tts_2_mini.onnx";
const VOZES: &str = "voices_pt.npz";
const TABELA: &str = "vocab.json";
pub const ARQUIVOS: [ArquivoModelo; 3] = [
    ArquivoModelo::igual(
        ONNX,
        "fa821c1cdd8f7fbfdbd5d1cae0a767673871d62696b85af7db059a9bd26b42d2",
        82_711_386,
    ),
    ArquivoModelo::igual(
        VOZES,
        "83dc34bca3e2c454548d8d63cda7830aa22748cc1a0643fa5bdac445fe8f4f57",
        6_792_306,
    ),
    ArquivoModelo::igual(
        TABELA,
        "b007200ac2a7973ac25c509f8346815076b9d9f33758cb0bfe4de99e2f58f851",
        1_324,
    ),
];

/// Cada voz tem um estilo de 256 números para cada tamanho de frase, até 510 sons.
const LINHAS: usize = 510;
const ESTILO: usize = 256;
const FIM: i64 = 10;
/// 5 ms, para o corte não estalar.
const BORDA: usize = 120;

/// Os sons do espeak-ng que o modelo conhece por outro sinal. O `^` une os que são um só.
const TROCAS: [(&str, &str); 11] = [
    ("a^ɪ", "I"),
    ("a^ʊ", "W"),
    ("d^z", "ʣ"),
    ("d^ʒ", "ʤ"),
    ("e^ɪ", "A"),
    ("o^ʊ", "O"),
    ("ə^ʊ", "Q"),
    ("s^s", "S"),
    ("t^s", "ʦ"),
    ("t^ʃ", "ʧ"),
    ("ɔ^ɪ", "Y"),
];

pub struct Kitten {
    sessao: Session,
    espeak: Espeak,
    tabela: HashMap<char, i64>,
    vozes: Vec<u8>,
    /// O último estilo lido de `vozes`.
    estilo: Option<(String, Vec<f32>)>,
}

impl Kitten {
    /// A biblioteca do ONNX Runtime já tem de estar ligada.
    pub fn carregar(pasta: &Path, programa: PathBuf) -> Result<Kitten, ErroVoz> {
        let tabela = std::fs::read(pasta.join(TABELA)).map_err(falhou)?;
        let sessao = Session::builder()
            .map_err(falhou)?
            .with_intra_threads(nucleos())
            .map_err(falhou)?
            .commit_from_file(pasta.join(ONNX))
            .map_err(falhou)?;
        Ok(Kitten {
            sessao,
            espeak: Espeak {
                programa,
                dados: None,
            },
            tabela: serde_json::from_slice(&tabela).map_err(falhou)?,
            vozes: std::fs::read(pasta.join(VOZES)).map_err(falhou)?,
            estilo: None,
        })
    }

    pub fn falar(&mut self, voz: &str, frases: &[Vec<Pedaco>]) -> Result<Vec<f32>, ErroVoz> {
        let estilo = match self.estilo.take() {
            Some((nome, estilo)) if nome == voz => estilo,
            _ => crate::formatos::arquivo_do_zip(&self.vozes, &format!("{voz}.npy"))
                .and_then(|npy| ler_npy(&npy))
                .map_err(falhou)?,
        };
        let mut som = Vec::new();
        for (i, frase) in frases.iter().enumerate() {
            if i > 0 {
                som.resize(som.len() + super::TAXA_NOVAS as usize * 3 / 20, 0.0);
            }
            som.extend(self.frase(frase, &estilo, i == 0)?);
        }
        self.estilo = Some((voz.to_string(), estilo));
        Ok(som)
    }

    fn frase(
        &mut self,
        frase: &[Pedaco],
        estilo: &[f32],
        primeira: bool,
    ) -> Result<Vec<f32>, ErroVoz> {
        let mut sons = Vec::with_capacity(frase.len());
        for (texto, sinal) in frase {
            sons.push(format!("{}{sinal}", traduzir(&self.espeak.ligados(texto)?)));
        }
        let mut ids = vec![0];
        ids.extend(sons.join(" ").chars().filter_map(|c| self.tabela.get(&c)));
        ids.extend([FIM, 0]);
        let linha = estilo
            .as_chunks::<ESTILO>()
            .0
            .get(ids.len() - 1)
            .ok_or_else(|| falhou("frase longa demais"))?;
        let saidas = self
            .sessao
            .run(ort::inputs![
                "input_ids" => Tensor::from_array(([1, ids.len()], ids)).map_err(falhou)?,
                "style" => Tensor::from_array(([1, ESTILO], linha.to_vec())).map_err(falhou)?,
                "speed" => Tensor::from_array(([1], vec![1f32])).map_err(falhou)?,
            ])
            .map_err(falhou)?;
        let tensor = |nome: &str| {
            saidas
                .get(nome)
                .ok_or_else(|| falhou(format!("o modelo não devolveu {nome}")))
        };
        let (_, onda) = tensor("waveform")?
            .try_extract_tensor::<f32>()
            .map_err(falhou)?;
        let (_, duracoes) = tensor("durations")?
            .try_extract_tensor::<i64>()
            .map_err(falhou)?;
        Ok(aparar(onda, duracoes, primeira))
    }
}

/// Dos sinais do espeak-ng para os do modelo.
fn traduzir(sons: &str) -> String {
    let mut sons = sem_lingua(sons);
    for (de, para) in TROCAS {
        sons = sons.replace(de, para);
    }
    sons.chars()
        .filter(|c| !matches!(c, '^' | '-' | '\u{32a}' | '\u{329}' | '\u{30d}' | '\u{32f}'))
        .map(|c| match c {
            'ɭ' | 'ɫ' => 'l',
            'ɵ' => 'ø',
            'ε' => 'ɛ',
            'g' => 'ɡ',
            c => c,
        })
        .collect()
}

/// Um arquivo do numpy (versão 1) com `LINHAS` x `ESTILO` números de 32 bits.
fn ler_npy(npy: &[u8]) -> Result<Vec<f32>, String> {
    let cabecalho = match npy {
        [0x93, b'N', b'U', b'M', b'P', b'Y', 1, _, a, b, ..] => u16::from_le_bytes([*a, *b]),
        _ => return Err("arquivo de vozes num formato desconhecido".into()),
    };
    let dados = npy.get(10 + usize::from(cabecalho)..).unwrap_or_default();
    if dados.len() != LINHAS * ESTILO * 4 {
        return Err("arquivo de vozes com o tamanho errado".into());
    }
    Ok(dados
        .as_chunks()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect())
}

/// Tira o silêncio do fim, e o do começo quando não é a primeira frase, pela duração do primeiro
/// e do último som.
fn aparar(onda: &[f32], duracoes: &[i64], primeira: bool) -> Vec<f32> {
    let quadros = duracoes.iter().sum::<i64>().max(1) as f64;
    let por_quadro = (onda.len() as f64 / quadros).round().max(1.0) as usize;
    let sobra = |d: Option<&i64>| d.map_or(0, |d| (d - 1).max(0) as usize) * por_quadro;
    let inicio = if primeira { 0 } else { sobra(duracoes.first()) };
    let fim = onda.len().saturating_sub(sobra(duracoes.last()));
    let mut som = onda
        .get(inicio..fim)
        .filter(|s| s.len() > por_quadro)
        .unwrap_or(onda)
        .to_vec();
    let borda = BORDA.min(som.len() / 8);
    let peso = |i: usize| i as f32 / borda as f32;
    som.iter_mut()
        .take(borda)
        .enumerate()
        .for_each(|(i, a)| *a *= peso(i));
    som.iter_mut()
        .rev()
        .take(borda)
        .enumerate()
        .for_each(|(i, a)| *a *= peso(i));
    som
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traduz_os_sons_do_espeak() {
        assert_eq!(traduzir("bˈoŋ d^ʒˈiæ"), "bˈoŋ ʤˈiæ");
        assert_eq!(traduzir("vˈe^ɪŋsy a^ʊ t^ʃ-g(en)"), "vˈAŋsy W ʧɡ");
    }

    #[test]
    fn le_o_estilo_e_recusa_arquivo_curto() {
        let mut npy = b"\x93NUMPY\x01\x00\x04\x00{}  ".to_vec();
        for i in 0..LINHAS * ESTILO {
            npy.extend((i as f32).to_le_bytes());
        }
        let v = ler_npy(&npy).unwrap();
        assert_eq!((v.len(), v[257]), (LINHAS * ESTILO, 257.0));
        assert!(ler_npy(&npy[..npy.len() - 1]).is_err());
        assert!(ler_npy(b"\x93NUMPY").is_err());
    }

    #[test]
    fn apara_o_silencio_das_pontas() {
        let onda = vec![1f32; 1_000];
        assert_eq!(aparar(&onda, &[3, 4, 3], true).len(), 800);
        assert_eq!(aparar(&onda, &[3, 4, 3], false).len(), 600);
        // Um som só: não há o que tirar.
        assert_eq!(aparar(&onda, &[10], false).len(), 1_000);
        assert!(aparar(&[], &[], true).is_empty());
    }
}
