//! Plugin `qwen-mm-shared` (F39.109): porte em Rust de partes puras de QwenLM/Qwen-MM-Plugins
//! (Apache-2.0, commit eea01615; ver NOTICE.md). Este arquivo foi modificado: reescrito em Rust
//! para o zylos. Entrada `{"funcao": ..., ...}`, saída `{"resultado": ...}`; a equivalência com o
//! Python original é conferida pelo portão do zylos-assimilator.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

#[path = "../../comum/py.rs"]
mod py;
mod imagem;
mod tempo;
mod grounding;

use serde_json::{json, Map, Value};

struct Plugin;

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    match d.get("funcao").and_then(Value::as_str) {
        Some("smart_resize") => imagem::smart_resize(d),
        Some("norm_to_pixel") => imagem::norm_to_pixel(d),
        Some("budget_to_pixels") => imagem::budget_to_pixels(d),
        Some("compute_dynamic_fps") => tempo::compute_dynamic_fps(d),
        Some("parse_time") => tempo::parse_time(d),
        Some("format_timestamp") => tempo::format_timestamp(d),
        Some("parse_grounding") => grounding::parse_grounding(d),
        _ => Err(py::err(
            "FuncaoDesconhecidaError",
            format!(
                "função desconhecida: {}",
                d.get("funcao").map(py::repr_valor).unwrap_or_else(|| "None".into())
            ),
        )),
    }
}

impl Guest for Plugin {
    fn chamar(entrada: String) -> Result<String, Erro> {
        let v: Value = serde_json::from_str(&entrada).map_err(|e| Erro {
            tipo: "JSONDecodeError".into(),
            mensagem: e.to_string(),
        })?;
        let Value::Object(d) = v else {
            return Err(Erro {
                tipo: "EntradaInvalidaError".into(),
                mensagem: "a entrada precisa ser um objeto".into(),
            });
        };
        rodar(&d)
            .map(|r| json!({ "resultado": r }).to_string())
            .map_err(|e| Erro {
                tipo: e.tipo,
                mensagem: e.mensagem,
            })
    }
}

export!(Plugin);
