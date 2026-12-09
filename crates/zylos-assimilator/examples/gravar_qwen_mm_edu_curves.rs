//! Grava o comportamento de `check_curves_rendered` do `edu-agent` do Qwen-MM-Plugins (QwenLM,
//! Apache-2.0), o check que procura no vídeo renderizado as curvas que a página deveria desenhar
//! (F39.109, lote 9c). O adaptador troca o driver Node pela medição dada na entrada e o ffmpeg
//! pelos quadros dados (gravados antes com Chrome, Node e ffmpeg de verdade), então a gravação
//! cobre a lógica Python em volta. Entradas em `tests/fixtures/qwen_mm_edu_curves/entradas.json`.
//! Precisa de `python3` com pydantic:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_edu_curves
//! ```

use std::path::PathBuf;

use serde_json::Value;
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &["_render.py", "env_config.py", "check_curves_rendered.py"];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_edu_curves");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let texto = std::fs::read_to_string(pasta.join("entradas.json")).expect("entradas.json");
    let entradas: Vec<Value> = serde_json::from_str(&texto).expect("entradas.json válido");
    let mut op = OpcoesGravacao::nova("qwen_mm_edu_curves");
    op.fuzz = 100;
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
