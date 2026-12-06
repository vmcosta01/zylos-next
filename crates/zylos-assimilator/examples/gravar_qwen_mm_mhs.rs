//! Grava o comportamento das regras puras do protocolo MHS (hardware) do Qwen-MM-Plugins
//! (QwenLM, Apache-2.0) para o lote 4 da F39.109: normalização de dispositivos, checagem de
//! leitura e escrita (existe → direção → limites → confirmação), blocos de resultado e
//! configuração de adaptadores. Precisa de `python3` com `pydantic` e `msgpack`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_mhs
//! ```

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &[
    "__init__.py",
    "env.py",
    "content.py",
    "protocol.py",
    "config.py",
    "http_client.py",
];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_mhs");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let mut op = OpcoesGravacao::nova("qwen_mm_mhs");
    op.fuzz = 220;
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
    for raw in [
        json!({"device_id": " cam-1 ", "device_type": "camera", "state": "online", "summary": "Câmera da bancada",
               "tags": ["lab", 3, "visão"], "capabilities": ["snapshot", null, "zoom"]}),
        json!({"device_id": "", "state": "x"}),
        json!({"device_id": 7}),
        json!(["não", "é", "mapa"]),
        json!({"device_id": "forno", "tags": "quente", "capabilities": {"a": 1}, "summary": 12}),
    ] {
        v.push(json!({"funcao": "normalize_device_summary", "raw": raw, "adapter": "lab"}));
    }
    let meta = json!({
        "device_type": "oven", "manufacturer": "ACME", "model": "F-1", "serial_number": "123",
        "firmware": "1.0", "location": "bancada 2", "description": "Forno de teste",
        "documentation_url": "https://exemplo.local/forno", "state": "online", "tags": ["calor"],
        "capabilities": [
            "temperature",
            {"name": " set_temperature ", "direction": "write", "description": "Alvo", "unit": "C",
             "value_type": "float", "params": {"t": {"type": "number"}}, "requires_confirm": false},
            {"name": "door", "direction": "both", "requires_confirm": true},
            {"name": "status", "direction": "read"},
            {"name": "", "direction": "read"},
            {"name": "weird", "direction": "sideways", "params": [1]},
            42
        ],
        "safety_limits": [
            {"parameter": "t", "min": 20, "max": 250, "unit": "C", "description": "faixa segura"},
            {"parameter": "rampa", "max": 10.5, "hard": false},
            {"parameter": " ", "max": 1},
            {"parameter": "x", "min": true, "max": "9"},
            "lixo"
        ]
    });
    v.push(json!({"funcao": "normalize_meta", "raw": meta, "id": "lab/forno"}));
    v.push(json!({"funcao": "normalize_meta", "raw": "texto", "id": "lab/forno"}));
    v.push(json!({"funcao": "normalize_meta", "raw": {}, "id": "lab/vazio"}));
    for cap in ["temperature", "set_temperature", "nada", "door"] {
        v.push(json!({"funcao": "check_read", "meta": meta, "id": "lab/forno", "capability": cap}));
    }
    v.push(json!({"funcao": "check_read", "meta": {}, "id": "lab/vazio", "capability": "x"}));
    for (cap, params, confirm) in [
        ("set_temperature", json!({"t": 100}), false),
        ("set_temperature", json!({"t": 300}), true),
        ("set_temperature", json!({"t": 19.5}), false),
        ("set_temperature", json!({"t": "300"}), false),
        ("set_temperature", json!({"t": true}), false),
        ("set_temperature", json!({"rampa": 12}), false),
        ("set_temperature", json!({"rampa": 12}), true),
        ("set_temperature", json!({"x": 1000}), false),
        ("door", json!({}), false),
        ("door", json!({}), true),
        ("status", json!({}), true),
        ("inexistente", json!({}), true),
    ] {
        v.push(json!({"funcao": "check_write", "meta": meta, "id": "lab/forno", "capability": cap, "params": params, "confirm": confirm}));
    }
    for p in [
        json!({"ok": true}),
        json!({"ok": false}),
        json!({"ok": "sim"}),
        json!({}),
    ] {
        v.push(json!({"funcao": "command_accepted", "payload": p, "where": "write lab/forno"}));
    }
    for x in [
        json!(100),
        json!(100.0),
        json!(10.5),
        json!(-0.0),
        json!(1e20),
        json!(1e-7),
    ] {
        v.push(json!({"funcao": "format_number", "valor": x}));
    }
    for raw in [
        json!(null),
        json!([{"type": "text", "text": "olá"}, {"type": "text", "text": 5},
               {"type": "value", "name": "temp", "value": 21.5, "unit": "C"},
               {"type": "value", "value": [1, {"a": null, "b": true}], "unit": ""},
               {"type": "value", "name": "s", "value": "x'y"},
               {"type": "image", "path": "/nao/existe.png", "mimeType": "text/plain"},
               {"type": "image", "data": "abc"},
               {"type": "image"},
               {"type": "video", "x": 1.5},
               "solto", 3, null]),
        json!({"type": "text"}),
        json!("blocos"),
    ] {
        v.push(json!({"funcao": "to_content_blocks", "raw": raw, "where": "read lab/forno temp"}));
    }
    for raw in [
        json!({"name": " lab ", "url": " https://hw.local:8443/ "}),
        json!({"name": "lab", "url": "http://h", "timeout": 30, "base_path": "/x/y/", "auth": {"token_env": " MHS_TOKEN "}}),
        json!({"name": "a/b", "url": "http://h"}),
        json!({"name": "lab", "url": "ftp://h"}),
        json!({"name": "lab", "url": "http://"}),
        json!({"name": "lab", "url": "http://h", "timeout": 0}),
        json!({"name": "lab", "url": "http://h", "timeout": true}),
        json!({"name": "lab", "url": "http://h", "base_path": "///"}),
        json!({"name": "lab", "url": "http://h", "base_path": 5}),
        json!({"name": "lab", "url": "http://h", "auth": {"type": "basic"}}),
        json!({"name": "lab", "url": "http://h", "auth": {"token_env": ""}}),
        json!({"name": "lab", "url": "http://h", "auth": "x"}),
        json!({"name": "", "url": "http://h"}),
        json!(["lista"]),
    ] {
        v.push(json!({"funcao": "parse_adapter", "raw": raw, "index": 2}));
    }
    for s in ["cam-1", "a b/c?d#e", "ação✓", "~_.-", ""] {
        v.push(json!({"funcao": "segment", "valor": s}));
    }
    v.push(json!({"funcao": "nenhuma"}));
    v
}
