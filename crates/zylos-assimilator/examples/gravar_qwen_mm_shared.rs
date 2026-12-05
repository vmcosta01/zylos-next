//! Grava o comportamento das funções puras de `shared` do Qwen-MM-Plugins (QwenLM, Apache-2.0)
//! para o lote 1 da F39.109. Precisa de `python3` com `pydantic`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_shared
//! ```
//!
//! Grava em `tests/fixtures/qwen_mm_shared/gravacao/` (recording.json e heldout.json).

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_shared");
    let entradas = entradas();
    let mut original = ComandoOriginal::novo("python3", &["adaptador.py"])
        .com_arquivo(pasta.join("adaptador.py"))
        .com_arquivo(pasta.join("original/grounding/grounding.py"));
    for nome in ["__init__.py", "env.py", "image.py", "video.py", "syscmd.py"] {
        original = original.com_arquivo(pasta.join("original/shared").join(nome));
    }
    let mut op = OpcoesGravacao::nova("qwen_mm_shared");
    op.fuzz = 160;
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

/// Entradas visíveis: quem porta vê estas e os resultados; o fuzz sai delas e fica escondido.
pub fn entradas() -> Vec<Value> {
    let mut v = Vec::new();
    for (h, w, min, max) in [
        (1080, 1920, 262144, 1048576),
        (1920, 1080, 262144, 2097152),
        (10, 10, 262144, 262144),
        (5000, 20, 262144, 1048576),
        (20, 5000, 262144, 262144),
        (1, 100000, 1024, 4096),
        (777, 333, 81920, 81920),
        (480, 640, 1048576, 262144),
        (512, 512, 1024, 1000),
    ] {
        v.push(json!({"funcao": "smart_resize", "height": h, "width": w, "min_pixels": min, "max_pixels": max}));
    }
    v.push(json!({"funcao": "smart_resize", "height": 300, "width": 400, "min_pixels": 1000, "max_pixels": 50000, "factor": 14}));
    v.push(json!({"funcao": "smart_resize", "height": 300, "width": 400, "min_pixels": 1000, "max_pixels": 50000, "factor": 0}));
    v.push(json!({"funcao": "smart_resize", "height": "300", "width": 400, "min_pixels": 1, "max_pixels": 2}));
    for (b, w, h) in [
        (json!([0, 0, 1000, 1000]), 1920, 1080),
        (json!([125, 375, 625, 875]), 333, 77),
        (json!([5, 5, 15, 15]), 100, 100),
        (json!([1, 2, 3]), 100, 100),
    ] {
        v.push(json!({"funcao": "norm_to_pixel", "bbox": b, "img_w": w, "img_h": h}));
    }
    for (b, t) in [
        ("small", "imagem"),
        ("normal", "imagem"),
        ("large", "video"),
        ("enorme", "video"),
        ("small", "audio"),
    ] {
        v.push(json!({"funcao": "budget_to_pixels", "budget": b, "tipo": t}));
    }
    for (d, n, mi, ma, df) in [
        (60.0, 30.0, 2, 64, 2.0),
        (1.5, 24.0, 2, 64, 2.0),
        (0.0, 30.0, 2, 64, 2.0),
        (3600.5, 29.97, 2, 768, 2.0),
        (10.0, 0.0, 2, 8, 2.0),
        (0.1, 5.0, 2, 64, 2.0),
    ] {
        v.push(json!({"funcao": "compute_dynamic_fps", "duration": d, "native_fps": n, "min_frames": mi, "max_frames": ma, "default_fps": df}));
    }
    for p in [
        json!(12),
        json!(3.5),
        json!(null),
        json!("90"),
        json!("1:30"),
        json!("1:02:03.5"),
        json!("12.3s"),
        json!(" 4:05 s"),
        json!("1:2:3:4"),
        json!("abc"),
        json!(true),
    ] {
        v.push(json!({"funcao": "parse_time", "valor": p}));
    }
    for (s, m) in [
        (12.34, 30.0),
        (59.96, 120.0),
        (3599.95, 4000.0),
        (75.25, 75.0),
        (0.04, 10.0),
        (-1.25, 100.0),
    ] {
        v.push(json!({"funcao": "format_timestamp", "seconds": s, "max_seconds": m}));
    }
    for t in [
        "[{\"label\": \"gato\", \"bbox_2d\": [10, 20, 500, 600]}]",
        "```json\n[{\"name\": \"carro\", \"bbox\": [0, 0, 1000, 1000]}, {\"label\": \"x\", \"bbox\": [1, 2]}]\n```",
        "{\"detections\": [{\"object\": \"pessoa\", \"box\": [100.7, 200, 300, 400.2]}]}",
        "<ref>gato</ref><box>(10,20),(500,600)</box><ref>cão</ref><box>( 1 , 2 ),( 3 , 4 )</box><box>(5,6),(7,8)</box>",
        "nada aqui",
        "[]",
        "{\"results\": \"não é lista\"}",
    ] {
        v.push(json!({"funcao": "parse_grounding", "texto": t, "img_w": 640, "img_h": 480}));
    }
    v.push(json!({"funcao": "desconhecida"}));
    v
}
