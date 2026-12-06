//! Grava o comportamento dos checks de texto do `edu-agent` do Qwen-MM-Plugins (QwenLM,
//! Apache-2.0) para o lote 6 da F39.109: mais 15 scripts `check_*.py` de texto sobre os
//! arquivos de um projeto. As entradas visíveis ficam em
//! `tests/fixtures/qwen_mm_edu3/entradas.json`. Precisa de `python3`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_edu3
//! ```

use std::path::PathBuf;

use serde_json::Value;
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const CHECKS: &[&str] = &[
    "caption_position",
    "caption_safe_zone",
    "caption_size",
    "cjk_font",
    "composition_root_id",
    "frac_unrendered",
    "katex_escaping",
    "no_hidden_content",
    "root_compositions",
    "scene_layout",
    "scene_overflow",
    "svg_height_bound",
    "svg_label_overlap",
    "svg_node_graph",
    "svg_transform_anim",
];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_edu3");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    original = original.com_arquivo(pasta.join("original").join("_shared.py"));
    for nome in CHECKS {
        original = original.com_arquivo(pasta.join("original").join(format!("check_{nome}.py")));
    }
    let texto = std::fs::read_to_string(pasta.join("entradas.json")).expect("entradas.json");
    let entradas: Vec<Value> = serde_json::from_str(&texto).expect("entradas.json válido");
    let mut op = OpcoesGravacao::nova("qwen_mm_edu3");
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
