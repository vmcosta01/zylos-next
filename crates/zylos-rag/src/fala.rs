//! Os modelos de fala para texto (F97): onde ficam e como se baixam.
//!
//! Vêm do repositório do TinyASR, numa versão fixa. O reconhecedor foi treinado com o YODAS
//! (CC BY 3.0); o Silero VAD, que separa voz de silêncio, é MIT.

use std::path::{Path, PathBuf};

use crate::embeddings_onnx::{garantir_arquivos, pasta_modelos, ArquivoModelo};

const ID: &str = "fala-tinyasr";
const URL_BASE: &str = "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models";

const ARQUIVOS: &[ArquivoModelo] = &[
    ArquivoModelo {
        nome: "en-es-it-pt.tzf.gz",
        remoto: "en-es-it-pt.tzf.gz",
        sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
        bytes: 32_201_841,
    },
    ArquivoModelo {
        nome: "silero_vad.onnx.gz",
        remoto: "silero_vad.onnx.gz",
        sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
        bytes: 1_936_861,
    },
];

/// `fala-tinyasr`, na pasta dos modelos locais.
pub fn pasta(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    pasta_modelos(ambiente).join(ID)
}

/// Os dois arquivos estão lá, inteiros? Só o tamanho: o SHA-256 é conferido em [`baixar`].
pub fn presente(pasta: &Path) -> bool {
    ARQUIVOS.iter().all(|arquivo| {
        std::fs::metadata(pasta.join(arquivo.nome))
            .map(|meta| meta.len() == arquivo.bytes)
            .unwrap_or(false)
    })
}

/// Baixa o que falta (34 MB) e confere o SHA-256.
pub async fn baixar(pasta: &Path) -> Result<(), String> {
    garantir_arquivos(ID, pasta, URL_BASE, true, ARQUIVOS).await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn presente_e_falso_com_arquivo_truncado() {
        let pasta = tempfile::tempdir().expect("cria pasta temporária");
        let caminho = pasta.path().join("en-es-it-pt.tzf.gz");
        std::fs::write(&caminho, b"curto").expect("escreve arquivo truncado");
        assert!(!presente(pasta.path()));
    }
}
