//! Plugin `qwen-mm-nifti` (F39.109): porte em Rust de partes puras de QwenLM/Qwen-MM-Plugins
//! (Apache-2.0, commit eea01615; ver NOTICE.md). Este arquivo foi modificado: reescrito em Rust
//! para o zylos. Entrada `{"funcao": ..., ...}`, saída `{"resultado": ...}`; a equivalência com o
//! Python original é conferida pelo portão do zylos-assimilator.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

#[path = "../../comum/py.rs"]
mod py;
mod afim;
mod cabecalho;
mod arrayprint;
mod fatias;
mod intensidade;
mod leitor;
mod orientacao;
mod render;
mod texto;
mod voxels;

use serde_json::{json, Map, Value};

struct Plugin;

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    if d.contains_key("limite_exato") || d.contains_key("max_amostras") {
        render::limites(d)?;
    }
    match d.get("funcao").and_then(Value::as_str) {
        Some("resolve_slice_indices") => fatias::resolve_slice_indices(d),
        Some("sample_stride") => fatias::passo_amostragem(d),
        Some("parse_volumes") => fatias::parse_volumes(d),
        Some("resolve_intensity") => intensidade::resolve_intensity(d),
        Some("intensity_text") => intensidade::intensity_text(d),
        Some("format_number") => intensidade::format_number(d),
        Some("metadados") => render::metadados(d),
        Some("render") => render::render(d),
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
