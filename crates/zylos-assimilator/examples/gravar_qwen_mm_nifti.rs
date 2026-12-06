//! Grava o comportamento das partes puras do plugin `nifti` do Qwen-MM-Plugins (QwenLM,
//! Apache-2.0) para o lote 3 da F39.109: escolha de fatias, passo de amostragem, faixa de
//! volumes 4D, janela de intensidade e o texto de configuração. Precisa de `python3` com
//! `pydantic` e `numpy`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_nifti
//! ```

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &["__init__.py", "env.py", "metadata.py", "nifti.py"];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_nifti");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let mut op = OpcoesGravacao::nova("qwen_mm_nifti");
    op.fuzz = 200;
    let rec = record(&original, &entradas(), &op).expect("gravação");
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

fn entradas() -> Vec<Value> {
    let mut v = Vec::new();
    for (n, opts) in [
        (100, json!({})),
        (5, json!({"num_slices": 7})),
        (256, json!({"num_slices": 20})),
        (1, json!({"num_slices": 1})),
        (64, json!({"num_slices": 21})),
        (64, json!({"num_slices": true})),
        (64, json!({"num_slices": 2.0})),
        (100, json!({"slice_indices": [5, 5, 99, 0]})),
        (100, json!({"slice_indices": [100]})),
        (100, json!({"slice_indices": []})),
        (100, json!({"slice_indices": [1, "2"]})),
        (
            100,
            json!({"slice_indices": [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]}),
        ),
        (100, json!({"slice_positions": [0, 0.5, 1]})),
        (11, json!({"slice_positions": [0.25, 0.75, 0.05, 0.95]})),
        (100, json!({"slice_positions": [1.5]})),
        (100, json!({"slice_positions": "0.5"})),
        (100, json!({"slice_positions": [0.1], "slice_indices": [1]})),
    ] {
        v.push(json!({"funcao": "resolve_slice_indices", "axis_size": n, "opts": opts}));
    }
    for s in [
        json!([10, 10, 10]),
        json!([512, 512, 300]),
        json!([1000, 1000, 1]),
        json!([101, 99, 100]),
        json!([2048, 2048, 2048]),
    ] {
        v.push(json!({"funcao": "sample_stride", "shape": s}));
    }
    for (vol, t) in [
        (json!("1"), 5),
        (json!("1-3,2"), 5),
        (json!(" 4 , 1 - 2 "), 4),
        (json!("3-1"), 5),
        (json!("0"), 5),
        (json!("1--2"), 5),
        (json!("1,,2"), 5),
        (json!(""), 5),
        (json!(7), 5),
        (json!("x"), 5),
        (json!("6"), 5),
    ] {
        v.push(json!({"funcao": "parse_volumes", "volumes": vol, "total": t}));
    }
    let est = json!({"method": "exact", "sample_count": 5, "voxel_count": 5, "stride": 1, "observed_min": 1.0, "observed_max": 100.0});
    for (vals, opts) in [
        (json!([1, 2, 3, 4, 100]), json!({})),
        (
            json!([0.5, -3, 7.25, 1e6, 2]),
            json!({"percentile_low": 5, "percentile_high": 95}),
        ),
        (json!([]), json!({})),
        (
            json!([3]),
            json!({"percentile_low": 0, "percentile_high": 100}),
        ),
        (
            json!([1, 2]),
            json!({"percentile_low": 50, "percentile_high": 50}),
        ),
        (json!([1, 2]), json!({"percentile_low": "abc"})),
        (json!([1, 2]), json!({"window_center": 40})),
        (json!([1, 2]), json!({"window_preset": "ct_lung"})),
        (
            json!([1]),
            json!({"intensity_mode": "window", "window_center": 40, "window_width": 80}),
        ),
        (
            json!([1]),
            json!({"intensity_mode": "window", "window_center": "40", "window_width": -1}),
        ),
        (
            json!([1]),
            json!({"intensity_mode": "window", "window_center": 40}),
        ),
        (
            json!([1]),
            json!({"intensity_mode": "window", "window_center": 1, "window_width": 2, "window_preset": "ct_bone"}),
        ),
        (
            json!([1]),
            json!({"intensity_mode": "preset", "window_preset": "ct_bone"}),
        ),
        (
            json!([1]),
            json!({"intensity_mode": "preset", "window_preset": "mri"}),
        ),
        (
            json!([1]),
            json!({"intensity_mode": "preset", "window_preset": "ct_brain", "window_width": 3}),
        ),
        (json!([1]), json!({"intensity_mode": "outro"})),
    ] {
        v.push(json!({"funcao": "resolve_intensity", "valores": vals, "estatisticas": est, "opts": opts}));
    }
    let base = json!({"method": "exact", "sample_count": 1000, "voxel_count": 1000, "stride": 1,
                      "observed_min": -1024.0, "observed_max": 3071.0});
    let mut auto = base.clone();
    auto["mode"] = json!("auto_volume");
    auto["percentiles"] = json!([1.0, 99.0]);
    auto["low"] = json!(-1000.5);
    auto["high"] = json!(2500.123456789);
    let mut janela = base.clone();
    janela["mode"] = json!("window");
    janela["method"] = json!("sampled");
    janela["center"] = json!(40.0);
    janela["width"] = json!(80.0);
    janela["low"] = json!(0.0);
    janela["high"] = json!(80.0);
    let mut preset = base.clone();
    preset["mode"] = json!("preset");
    preset["preset"] = json!("ct_lung");
    preset["center"] = json!(-600.0);
    preset["width"] = json!(1500.0);
    preset["low"] = json!(-1350.0);
    preset["high"] = json!(150.0);
    preset["observed_min"] = Value::Null;
    let mut degenerado = auto.clone();
    degenerado["low"] = json!(0.0);
    degenerado["high"] = json!(0.0);
    degenerado["fallback"] = json!("no finite voxels");
    for (c, n, r) in [
        (auto, 3, json!(null)),
        (janela, 5, json!(2)),
        (preset, 4, json!(4)),
        (degenerado, 1, json!(0)),
    ] {
        v.push(json!({"funcao": "intensity_text", "config": c, "slices": n, "retornadas": r}));
    }
    for x in [
        json!(null),
        json!(0),
        json!(1.5),
        json!(123456789.0),
        json!(-0.000012345678),
        json!(1e-5),
        json!(100000),
        json!(1234567),
        json!(0.1),
    ] {
        v.push(json!({"funcao": "format_number", "valor": x}));
    }
    v.push(json!({"funcao": "nenhuma"}));
    v
}
