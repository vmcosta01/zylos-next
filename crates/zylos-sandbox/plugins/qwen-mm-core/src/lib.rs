//! Plugin `qwen-mm-core` (F39.109): porte em Rust de partes puras de QwenLM/Qwen-MM-Plugins
//! (Apache-2.0, commit eea01615; ver NOTICE.md). Este arquivo foi modificado: reescrito em Rust
//! para o zylos. Entrada `{"funcao": ..., ...}`, saída `{"resultado": ...}`; a equivalência com o
//! Python original é conferida pelo portão do zylos-assimilator.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

#[path = "../../comum/py.rs"]
mod py;
mod midia;
mod midia_aux;
mod textos;

use serde_json::{json, Map, Value};

struct Plugin;

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    match d.get("funcao").and_then(Value::as_str) {
        Some("media_info") => midia::media_info(d),
        Some("parse_srt") => textos::parse_srt(d),
        Some("parse_vtt") => textos::parse_vtt(d),
        Some("parse_pages") => textos::parse_pages(d),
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
