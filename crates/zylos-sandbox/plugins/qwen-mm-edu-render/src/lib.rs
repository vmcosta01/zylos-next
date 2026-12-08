//! Plugin `qwen-mm-edu-render` (F39.109): porte em Rust de partes puras de QwenLM/Qwen-MM-Plugins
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
mod circuito;
mod circuito_checks;
mod curvas;
mod curvas_amb;
#[path = "../../qwen-mm-edu/src/dist.rs"]
mod dist;
mod driver;
mod png;
#[path = "../../comum/py.rs"]
mod py;

use serde_json::{json, Map, Value};

struct Plugin;

/// Checagens do adaptador que vêm depois do nome da função: este adaptador, ao contrário do
/// lote 6, recusa "../" (o `dist::Dist` aceita um nível acima), e confere os campos que
/// simulam o Chrome e o driver Node.
fn validar(d: &Map<String, Value>) -> Result<(), py::PyErr> {
    let Some(Value::Object(arqs)) = d.get("arquivos") else {
        return Err(py::err(
            "EntradaInvalidaError",
            "arquivos precisa ser objeto",
        ));
    };
    for (rel, texto) in arqs {
        if rel.split(['/', '\\']).any(|p| p == "..") {
            return Err(py::err(
                "EntradaInvalidaError",
                format!("caminho inválido: {}", py::repr_str(rel)),
            ));
        }
        dist::Dist::de(&Map::from_iter([(
            "arquivos".to_string(),
            Value::Object(Map::from_iter([(rel.clone(), texto.clone())])),
        )]))?;
    }
    if !matches!(d.get("chrome"), None | Some(Value::Bool(_))) {
        return Err(py::err(
            "EntradaInvalidaError",
            "chrome precisa ser booleano",
        ));
    }
    if !matches!(
        d.get("medicao"),
        None | Some(Value::Null) | Some(Value::String(_))
    ) {
        return Err(py::err(
            "EntradaInvalidaError",
            "medicao precisa ser texto ou null",
        ));
    }
    if !matches!(d.get("stderr"), None | Some(Value::String(_))) {
        return Err(py::err("EntradaInvalidaError", "stderr precisa ser texto"));
    }
    if !matches!(
        d.get("falha"),
        None | Some(Value::Null) | Some(Value::String(_))
    ) {
        return Err(py::err(
            "EntradaInvalidaError",
            "falha precisa ser texto ou null",
        ));
    }
    Ok(())
}

/// Checagens do adaptador do lote 9c (`check_curves_rendered`), na ordem dele: arquivos,
/// chrome/ffmpeg, medicao, stderr, falha e quadros (decodificados aqui: PNG RGB 8 bits).
fn validar_curvas(d: &Map<String, Value>) -> Result<Vec<(String, Option<png::Quadro>)>, py::PyErr> {
    let Some(Value::Object(arqs)) = d.get("arquivos") else {
        return Err(py::err(
            "EntradaInvalidaError",
            "arquivos precisa ser objeto",
        ));
    };
    for (rel, texto) in arqs {
        if rel.split(['/', '\\']).any(|p| p == "..") {
            return Err(py::err(
                "EntradaInvalidaError",
                format!("caminho inválido: {}", py::repr_str(rel)),
            ));
        }
        dist::Dist::de(&Map::from_iter([(
            "arquivos".to_string(),
            Value::Object(Map::from_iter([(rel.clone(), texto.clone())])),
        )]))?;
    }
    let booleano = |c: &str| matches!(d.get(c), None | Some(Value::Bool(_)));
    if !booleano("chrome") || !booleano("ffmpeg") {
        return Err(py::err(
            "EntradaInvalidaError",
            "chrome e ffmpeg precisam ser booleanos",
        ));
    }
    if !matches!(
        d.get("medicao"),
        None | Some(Value::Null) | Some(Value::String(_))
    ) {
        return Err(py::err(
            "EntradaInvalidaError",
            "medicao precisa ser texto ou null",
        ));
    }
    if !matches!(d.get("stderr"), None | Some(Value::String(_))) {
        return Err(py::err("EntradaInvalidaError", "stderr precisa ser texto"));
    }
    if !matches!(
        d.get("falha"),
        None | Some(Value::Null) | Some(Value::String(_))
    ) {
        return Err(py::err(
            "EntradaInvalidaError",
            "falha precisa ser texto ou null",
        ));
    }
    match d.get("quadros") {
        None => Ok(Vec::new()),
        Some(Value::Object(q)) => png::decodificar_quadros(q),
        Some(_) => Err(py::err(
            "EntradaInvalidaError",
            "quadros precisa ser objeto",
        )),
    }
}

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    if d.get("funcao").and_then(Value::as_str) == Some("check_curves_rendered") {
        let quadros = validar_curvas(d)?;
        return curvas::check_curves_rendered(d, &quadros);
    }
    if d.get("funcao").and_then(Value::as_str) == Some("curves_plano") {
        validar_curvas(d)?;
        return curvas::curves_plano(d);
    }
    let conhecida = matches!(
        d.get("funcao").and_then(Value::as_str),
        Some(
            "check_scene_fit"
                | "check_render_overlap"
                | "check_smooth_curve_render"
                | "check_circuit_closed"
        )
    );
    if conhecida {
        validar(d)?;
    }
    match d.get("funcao").and_then(Value::as_str) {
        Some("check_scene_fit") => checks_a::check_scene_fit(d),
        Some("check_render_overlap") => checks_d::check_render_overlap(d),
        Some("check_smooth_curve_render") => checks_b::check_smooth_curve_render(d),
        Some("check_circuit_closed") => checks_c::check_circuit_closed(d),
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
