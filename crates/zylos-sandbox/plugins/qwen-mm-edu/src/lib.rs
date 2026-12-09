//! Plugin `qwen-mm-edu` (F39.109): porte em Rust de partes puras de QwenLM/Qwen-MM-Plugins
//! (Apache-2.0, commit eea01615; ver NOTICE.md). Este arquivo foi modificado: reescrito em Rust
//! para o zylos. Entrada `{"funcao": ..., ...}`, saída `{"resultado": ...}`; a equivalência com o
//! Python original é conferida pelo portão do zylos-assimilator.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

mod checks_a;
mod checks_b;
mod checks_c;
mod checks_d;
mod checks_e;
mod dist;
#[path = "../../comum/py.rs"]
mod py;

use serde_json::{json, Map, Value};

struct Plugin;

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    match d.get("funcao").and_then(Value::as_str) {
        Some("check_asset_mirror") => checks_a::check_asset_mirror(d),
        Some("check_no_glass") => checks_a::check_no_glass(d),
        Some("check_animation_on_timeline") => checks_b::check_animation_on_timeline(d),
        Some("check_chromosome_example") => checks_b::check_chromosome_example(d),
        Some("check_katex_cjk") => checks_c::check_katex_cjk(d),
        Some("check_scene_coverage") => checks_c::check_scene_coverage(d),
        Some("check_caption_overflow") => checks_d::check_caption_overflow(d),
        Some("check_composition_format") => checks_d::check_composition_format(d),
        Some("check_svg_filter_bbox") => checks_e::check_svg_filter_bbox(d),
        Some("check_circuit_inventory") => checks_e::check_circuit_inventory(d),
        _ => Err(py::err(
            "FuncaoDesconhecidaError",
            format!(
                "função desconhecida: {}",
                d.get("funcao")
                    .map(py::repr_valor)
                    .unwrap_or_else(|| "None".into())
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
