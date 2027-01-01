//! As vozes Inês, Caio e Rafael, do loudr-1-turbo (LoudReader).
//!
//! As gravações são do CML-TTS (Inês) e do MLS (Caio e Rafael), as duas CC BY 4.0, com o crédito
//! no NOTICE. O modelo ocupa quase 3 GB de memória.

use std::path::Path;

use loudkit::{Engine, Options};

use super::{falhou, ErroVoz};
use crate::embeddings_onnx::ArquivoModelo;

pub const URL: &str = "https://huggingface.co/loudreader/loudr-1-turbo/resolve/27624590ec595822b9c2425b6c22c973dc6f7863";
pub const ARQUIVOS: [ArquivoModelo; 15] = [
    ArquivoModelo::igual(
        "loudr-1-turbo.safetensors",
        "430f4a5f0ab0805782e1570f635103b380e78e3ae89bb24cf94b0f2a413241a9",
        713_889_668,
    ),
    ArquivoModelo::igual(
        "manifest.json",
        "4474f3cca8eb5bed965c843edcd8a871c816ce146729ecfc5bf08b7110b920ad",
        7_441,
    ),
    ArquivoModelo::igual(
        "release.json",
        "e5cb78dcac06c876d6ccf9b99dc45c4def584282af4b21542266bfabd06513be",
        18_518,
    ),
    ArquivoModelo::igual(
        "tokenizer.json",
        "69632f47220a788a52ce2661d096453c5655e9bf25289d89a8d832c46ee07dbf",
        69_989,
    ),
    ArquivoModelo::igual(
        "voices/ines.safetensors",
        "110ef7292361c07d6311cf134426eed8a3427ef5cac9fd3ec89ba81f26d3e08b",
        165_536,
    ),
    ArquivoModelo::igual(
        "voices/caio.safetensors",
        "ec7d486a307d9eddc086057ea364ea85a889ced617d4c61ed87b68778cf402f6",
        165_536,
    ),
    ArquivoModelo::igual(
        "voices/rafael.safetensors",
        "8849e770875bc6297edb76b184df7feaf54151d0ccf71f7861bea78af0dc1e96",
        165_536,
    ),
    ArquivoModelo::igual(
        "onnx/export.json",
        "7494ac034bc24c3fce080c18f4d29adf70b93ad3df2d8a26e7a8bfe933b4155b",
        5_299,
    ),
    ArquivoModelo::igual(
        "onnx/flow_encoder.onnx",
        "126fee01af55a2cb03317a54e2ceb169b2a7fb149715aa1ddf035a86cca0340e",
        181_313_310,
    ),
    ArquivoModelo::igual(
        "onnx/flow_estimator.onnx",
        "39b865adfefeaec6098c9f6d9d572c8974cac66284dca2a4a0c698277432359c",
        286_119_949,
    ),
    ArquivoModelo::igual(
        "onnx/t3_cond.onnx",
        "078740548ad136d317a786a288bbf99cc4ef7fc81c96ac3c22a44160e2f6074b",
        68_368_775,
    ),
    ArquivoModelo::igual(
        "onnx/t3_head2.onnx",
        "e8172980f5ef4e7c3f728dccd765265642f8f4735fdb0d25409de92b918ade43",
        100_688_276,
    ),
    ArquivoModelo::igual(
        "onnx/t3_pair_step.onnx",
        "6efd7d0447fc26f4ae5857011c62b724b98222e764daeb95b5e8a320174b7b53",
        532_424_559,
    ),
    ArquivoModelo::igual(
        "onnx/t3_prefill.onnx",
        "7a326a3cb2b13a1768efc684c7b28b9aa29a69dee7e60a2ea5fdae1ebb20a8e7",
        469_502_017,
    ),
    ArquivoModelo::igual(
        "onnx/vocoder.onnx",
        "75bea322be7969df4764f71091ef36014384f6009f616c56c3c63ebecac1744a",
        84_330_676,
    ),
];

pub struct Loudr(Engine);

impl Loudr {
    /// A biblioteca do ONNX Runtime já tem de estar ligada.
    pub fn carregar(pasta: &Path) -> Result<Loudr, ErroVoz> {
        Engine::load(pasta).map(Loudr).map_err(falhou)
    }

    pub fn falar(&mut self, voz: &str, texto: &str) -> Result<Vec<f32>, ErroVoz> {
        let perfil = self.0.voice(voz).map_err(falhou)?;
        let opcoes = Options {
            language: Some("pt".into()),
            ..Options::default()
        };
        let fala = self.0.synthesize(texto, &perfil, &opcoes).map_err(falhou)?;
        if fala.hit_token_cap {
            tracing::warn!("voz: o loudr pode ter cortado o fim da frase");
        }
        Ok(fala.audio)
    }
}
