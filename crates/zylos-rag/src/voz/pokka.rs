//! A voz Pokka (bgub, Apache-2.0), de homem.
//!
//! O modelo usa o codificador de som Mimi, da Kyutai, e a voz vem de uma gravação do FLEURS-R:
//! os dois são CC BY 4.0, com o crédito no NOTICE.

use std::path::Path;

use pokka_core::{
    default_chunk_max_steps, short_chunk_silence_samples, ChunkAccumulator, GenParams,
    PokkaFrontend, Runtime, DEFAULT_FADE_SAMPLES,
};

use super::{falhou, ErroVoz};
use crate::embeddings_onnx::ArquivoModelo;

pub const URL: &str =
    "https://huggingface.co/bgub/pokka/resolve/1d01f1defb43f71f35869675f0dd00be3a366ed1/pokka-q8";
pub const ARQUIVOS: [ArquivoModelo; 7] = [
    ArquivoModelo::igual(
        "model.safetensors",
        "6283fb01fecf1e36088b493928cdfebee317fa2e717dec37798f9823c4264e90",
        486_576_568,
    ),
    ArquivoModelo::igual(
        "config.json",
        "183e9f4f1f28b9685738e921cbb7b7d7678fb9758fb85e503b3e94f42cc7807d",
        1_683,
    ),
    ArquivoModelo::igual(
        "frontend-pin.json",
        "a3079a793bba5eaf3c02d3e2b0283503d0d7a0dc83861bd37286e7e7d1cd40b1",
        22_034,
    ),
    ArquivoModelo::igual(
        "tokenizer-v5.json",
        "631b948cc618319785a833f1d210b2d4c4278e7a2690cc0d559578e771036b46",
        961_201,
    ),
    ArquivoModelo::igual(
        "voices/voices.json",
        "615dabde306764eafbd84afba8a6a74f51e4f7ad661e0b83fb7453d7155beb7d",
        25_971,
    ),
    ArquivoModelo::igual(
        "voices/ATTRIBUTION.md",
        "17b1ce618419fe2aa438b66138e4d65997b3bfd3c0bc01f5ea571c72f81e836a",
        7_961,
    ),
    ArquivoModelo::igual(
        "voices/presets/pt.safetensors",
        "aa40e47ef166b881b024610d92178f53052787a0915748ae0533231f1c4d0fee",
        8_624,
    ),
];

const LINGUA: &str = "pt";
const PAIS: Option<&str> = Some("pt-BR");
/// Maior pedaço, em sinais do modelo, e a semente: os valores do programa original.
const MAX_SINAIS: usize = 280;
const SEMENTE: u64 = 470;

pub struct Pokka {
    motor: Runtime,
    leitor: PokkaFrontend,
}

impl Pokka {
    pub fn carregar(pasta: &Path) -> Result<Pokka, ErroVoz> {
        Ok(Pokka {
            motor: Runtime::new(pasta, false, "cpu").map_err(falhou)?,
            leitor: PokkaFrontend::from_bundle_dir(pasta).map_err(falhou)?,
        })
    }

    pub fn falar(&self, texto: &str) -> Result<Vec<f32>, ErroVoz> {
        let (_, voz) = self.motor.resolve_voice(LINGUA, PAIS).map_err(falhou)?;
        let pedacos = self
            .leitor
            .split_text_for_tts(texto, LINGUA, PAIS, MAX_SINAIS);
        let ultimo = pedacos.len().saturating_sub(1);
        let mut som = ChunkAccumulator::new(DEFAULT_FADE_SAMPLES, None);
        for (i, (pedaco, fim_de_paragrafo)) in pedacos.into_iter().enumerate() {
            let ids = self.leitor.encode(LINGUA, &pedaco, PAIS);
            let parametros = GenParams {
                max_steps: default_chunk_max_steps(ids.len()),
                seed: SEMENTE + i as u64,
                ..GenParams::default()
            };
            let silencio = short_chunk_silence_samples(&pedaco, ids.len());
            let (onda, _) = self
                .motor
                .synthesize(&ids, voz, &parametros, silencio)
                .map_err(falhou)?;
            som.push_chunk(&onda, None, &[], fim_de_paragrafo, i == ultimo);
        }
        Ok(som.pcm)
    }
}
