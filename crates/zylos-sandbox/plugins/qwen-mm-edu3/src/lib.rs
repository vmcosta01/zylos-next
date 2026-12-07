//! Plugin `qwen-mm-edu3` (F39.109): porte em Rust de partes puras de QwenLM/Qwen-MM-Plugins
//! (Apache-2.0, commit eea01615; ver NOTICE.md). Este arquivo foi modificado: reescrito em Rust
//! para o zylos. Entrada `{"funcao": ..., ...}`, saída `{"resultado": ...}`; a equivalência com o
//! Python original é conferida pelo portão do zylos-assimilator.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

#[path = "../../qwen-mm-edu/src/dist.rs"]
mod dist;
#[path = "../../comum/py.rs"]
mod py;
mod html;
mod checks_a;
mod checks_b;
mod checks_c;
mod checks_d;
mod checks_e;
mod checks_f;
mod checks_g;
mod checks_h;

use serde_json::{json, Map, Value};

struct Plugin;

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    match d.get("funcao").and_then(Value::as_str) {
        Some("check_caption_position") => checks_a::check_caption_position(d),
        Some("check_caption_safe_zone") => checks_a::check_caption_safe_zone(d),
        Some("check_caption_size") => checks_a::check_caption_size(d),
        Some("check_cjk_font") => checks_b::check_cjk_font(d),
        Some("check_composition_root_id") => checks_b::check_composition_root_id(d),
        Some("check_frac_unrendered") => checks_b::check_frac_unrendered(d),
        Some("check_katex_escaping") => checks_c::check_katex_escaping(d),
        Some("check_no_hidden_content") => checks_c::check_no_hidden_content(d),
        Some("check_root_compositions") => checks_c::check_root_compositions(d),
        Some("check_scene_layout") => checks_d::check_scene_layout(d),
        Some("check_scene_overflow") => checks_d::check_scene_overflow(d),
        Some("check_svg_height_bound") => checks_e::check_svg_height_bound(d),
        Some("check_svg_label_overlap") => checks_f::check_svg_label_overlap(d),
        Some("check_svg_node_graph") => checks_g::check_svg_node_graph(d),
        Some("check_svg_transform_anim") => checks_h::check_svg_transform_anim(d),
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

/// fancy-regex com limite de backtracking alto: o `re` do Python não tem limite, e o
/// padrão (1 milhão de passos) devolveria Err em entradas longas, divergindo do original.
pub(crate) fn fancy(padrao: &str) -> Result<fancy_regex::Regex, fancy_regex::Error> {
    fancy_regex::RegexBuilder::new(padrao).backtrack_limit(1_000_000_000).build()
}
