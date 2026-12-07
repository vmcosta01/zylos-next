//! Grava a leitura de NIfTI do plugin `nifti` do Qwen-MM-Plugins (QwenLM, Apache-2.0) para o
//! lote 7 da F39.109: cabeçalho NIfTI-1/2 (.nii e .nii.gz), matriz afim, orientação, texto de
//! metadados, estatísticas de intensidade e os planos em tons de cinza do `render`. As entradas
//! visíveis (volumes pequenos feitos com o nibabel por um gerador) ficam em
//! `tests/fixtures/qwen_mm_nifti_leitor/entradas.json`. Precisa de `python3` com `pydantic`,
//! `numpy` e `nibabel`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_nifti_leitor
//! ```

use std::path::PathBuf;

use serde_json::Value;
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &["__init__.py", "env.py", "metadata.py", "nifti.py"];

fn main() {
    let pasta =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_nifti_leitor");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let texto = std::fs::read_to_string(pasta.join("entradas.json")).expect("entradas.json");
    let entradas: Vec<Value> = serde_json::from_str(&texto).expect("entradas.json válido");
    let mut op = OpcoesGravacao::nova("qwen_mm_nifti_leitor");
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
