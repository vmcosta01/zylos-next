//! Grava o comportamento das partes puras do omni-video2note do Qwen-MM-Plugins (QwenLM,
//! Apache-2.0) para o lote 8 da F39.109: evidência e JSON recuperado da resposta do modelo,
//! normalização do entendimento do vídeo, documento de reserva, esquemas, tempos de amostragem
//! de quadros, métricas de duplicata e rótulos do PDF. Rede, ffmpeg, Pillow e disco ficam no
//! zylos. Precisa de `python3` com `pydantic`, `openai` e `docstring_parser`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_video2note
//! ```
//!
//! As entradas ficam em `entradas.jsonl` (uma por linha) ao lado do adaptador.

use std::path::PathBuf;

use serde_json::Value;
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &[
    "shared_init.py",
    "api_omni.py",
    "api_openai.py",
    "dashscope_upload.py",
    "env.py",
    "syscmd.py",
    "video.py",
    "schemas.py",
    "note_builder.py",
    "model_gateway.py",
    "media.py",
    "frame_selection.py",
    "image_quality.py",
    "rendering.py",
    "config.py",
    "omni_client.py",
    "artifacts.py",
];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_video2note");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let entradas: Vec<Value> = std::fs::read_to_string(pasta.join("entradas.jsonl"))
        .expect("entradas.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("linha de entradas.jsonl"))
        .collect();
    let mut op = OpcoesGravacao::nova("qwen_mm_video2note");
    op.fuzz = 300;
    let rec = record(&original, &entradas, &op).expect("gravação");
    let destino = pasta.join("gravacao");
    rec.salvar(&destino).expect("salvar");
    println!(
        "{} casos, {} de fuzz, {} instáveis, fingerprint {} → {}",
        rec.cases.len(),
        rec.heldout.len(),
        rec.instaveis.len(),
        rec.fingerprint,
        destino.display()
    );
}
