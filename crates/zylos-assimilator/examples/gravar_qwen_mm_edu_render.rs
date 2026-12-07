//! Grava o comportamento dos checks do `edu-agent` do Qwen-MM-Plugins (QwenLM, Apache-2.0)
//! que medem a página renderizada no Chrome (F39.109, lote 9): scene_fit, render_overlap,
//! smooth_curve_render e circuit_closed. O adaptador troca o driver Node pela medição dada na
//! entrada (gravada antes com Chrome de verdade), então a gravação cobre a lógica Python em
//! volta da medição. Entradas em `tests/fixtures/qwen_mm_edu_render/entradas.json`. Precisa
//! de `python3`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_edu_render
//! ```

use std::path::PathBuf;

use serde_json::Value;
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &[
    "_shared.py",
    "_render.py",
    "env_config.py",
    "check_scene_fit.py",
    "check_render_overlap.py",
    "check_smooth_curve_render.py",
    "check_circuit_closed.py",
];

fn main() {
    let pasta =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_edu_render");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let texto = std::fs::read_to_string(pasta.join("entradas.json")).expect("entradas.json");
    let entradas: Vec<Value> = serde_json::from_str(&texto).expect("entradas.json válido");
    let mut op = OpcoesGravacao::nova("qwen_mm_edu_render");
    op.fuzz = 400;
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
