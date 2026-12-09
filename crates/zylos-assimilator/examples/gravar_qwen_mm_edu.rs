//! Grava o comportamento dos checks de texto do `edu-agent` do Qwen-MM-Plugins (QwenLM,
//! Apache-2.0) para o lote 5 da F39.109: scripts `check_*.py` que só aplicam expressões
//! regulares sobre os arquivos de um projeto. As entradas visíveis ficam em
//! `tests/fixtures/qwen_mm_edu/entradas.json`. Precisa de `python3`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_edu
//! ```

use std::path::PathBuf;

use serde_json::Value;
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const CHECKS: &[&str] = &[
    "asset_mirror",
    "no_glass",
    "animation_on_timeline",
    "chromosome_example",
    "katex_cjk",
    "scene_coverage",
    "caption_overflow",
    "composition_format",
    "svg_filter_bbox",
    "circuit_inventory",
];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_edu");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    original = original.com_arquivo(pasta.join("original").join("_shared.py"));
    for nome in CHECKS {
        original = original.com_arquivo(pasta.join("original").join(format!("check_{nome}.py")));
    }
    let texto = std::fs::read_to_string(pasta.join("entradas.json")).expect("entradas.json");
    let entradas: Vec<Value> = serde_json::from_str(&texto).expect("entradas.json válido");
    let mut op = OpcoesGravacao::nova("qwen_mm_edu");
    op.fuzz = 800;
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
