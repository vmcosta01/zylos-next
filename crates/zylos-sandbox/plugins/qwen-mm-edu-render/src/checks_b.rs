//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::dist::*;
use crate::driver::{achar_payload, rodar_driver};
use crate::py::*;
use serde_json::{json, Map, Value};

fn tipo_py(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// `x.get(chave)` do Python: AttributeError se `x` não for dict.
fn py_get(v: &Value, chave: &str) -> Result<Option<Value>, PyErr> {
    match v {
        Value::Object(m) => Ok(m.get(chave).cloned()),
        other => Err(err(
            "AttributeError",
            &format!("'{}' object has no attribute 'get'", tipo_py(other)),
        )),
    }
}

/// `x[chave]` do Python: KeyError com a mensagem `'chave'`.
fn py_key(v: &Value, chave: &str) -> Result<Value, PyErr> {
    match v {
        Value::Object(m) => m
            .get(chave)
            .cloned()
            .ok_or_else(|| err("KeyError", &format!("'{}'", chave))),
        other => Err(err(
            "TypeError",
            &format!("'{}' object is not subscriptable", tipo_py(other)),
        )),
    }
}

/// Iterar `x` no Python.
fn py_iter(v: &Value) -> Result<Vec<Value>, PyErr> {
    match v {
        Value::Null => Err(err("TypeError", "'NoneType' object is not iterable")),
        Value::Array(a) => Ok(a.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        Value::Object(m) => Ok(m.keys().map(|k| Value::String(k.clone())).collect()),
        other => Err(err(
            "TypeError",
            &format!("'{}' object is not iterable", tipo_py(other)),
        )),
    }
}

pub fn check_smooth_curve_render(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();

    // comp = dist / "compositions" equivalente: pasta virtual + glob direto
    let htmls = dist.glob("compositions/*.html");
    if !dist.e_pasta("compositions") || htmls.is_empty() {
        saida.push_str(&format!(
            "OK: no compositions/ under {} \u{2014} nothing to smooth-curve check.\n",
            mostrar("")
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let chrome = match d.get("chrome") {
        Some(Value::Bool(b)) => *b,
        _ => true,
    };
    if !chrome {
        saida.push_str(
            "NOTE: check_smooth_curve_render skipped \u{2014} Chrome not found (set PUPPETEER_EXECUTABLE_PATH / set it in ~/.qwen-mm-plugins/config). Static check_smooth_curve.py still applies at pre-render.\n",
        );
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let (stdout_v, _stderr) = match rodar_driver(d) {
        Ok(par) => par,
        Err(e) => {
            saida.push_str(&format!(
                "NOTE: check_smooth_curve_render skipped \u{2014} node driver error: {}\n",
                e.mensagem
            ));
            return Ok(json!({"saida": saida, "codigo": 0}));
        }
    };

    // proc.stdout.strip() com stdout None -> AttributeError (não capturado).
    let stdout = match &stdout_v {
        Value::String(s) => s.clone(),
        Value::Null => {
            return Err(err(
                "AttributeError",
                "'NoneType' object has no attribute 'strip'",
            ))
        }
        _ => String::new(),
    };

    let payload = achar_payload(&stdout);

    // `if payload is None or payload.get("__skip__")` — e a mensagem usa
    // `payload.get('__skip__') if payload else 'no output'`.
    let (skip, skip_txt) = match &payload {
        None => (true, String::from("no output")),
        Some(p) => {
            let sk = py_get(p, "__skip__")?;
            let v = sk.unwrap_or(Value::Null);
            let truthy = verdadeiro(&v);
            let nao_vazio = p.as_object().map(|m| !m.is_empty()).unwrap_or(false);
            let txt = if nao_vazio {
                str_valor(&v)
            } else {
                String::from("no output")
            };
            (truthy, txt)
        }
    };
    if skip {
        saida.push_str(&format!(
            "NOTE: check_smooth_curve_render skipped \u{2014} {}\n",
            skip_txt
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    // `for r in payload.get("results", [])` com payload None -> AttributeError.
    let p = match payload.as_ref() {
        Some(p) => p,
        None => {
            return Err(err(
                "AttributeError",
                "'NoneType' object has no attribute 'get'",
            ))
        }
    };
    let results_v = py_get(p, "results")?.unwrap_or(Value::Array(Vec::new()));

    let mut fails: Vec<String> = Vec::new();
    for r in py_iter(&results_v)? {
        let findings_v = py_get(&r, "findings")?.unwrap_or(Value::Array(Vec::new()));
        for f in py_iter(&findings_v)? {
            let id_v = py_get(&f, "id")?;
            let tem_id = id_v.as_ref().map(|v| verdadeiro(v)).unwrap_or(false);
            let who = if tem_id {
                format!("#{}", str_valor(&py_key(&f, "id")?))
            } else {
                format!("<{}>", str_valor(&py_key(&f, "tag")?))
            };
            let arquivo = str_valor(&py_key(&r, "file")?);
            let kinks = str_valor(&py_key(&f, "kinks")?);
            let max_ang = str_valor(&py_key(&f, "maxAng")?);
            let straight = str_valor(&py_key(&f, "straightPct")?);
            let samples = str_valor(&py_key(&f, "samples")?);
            let span = str_valor(&py_key(&f, "spanPx")?);
            fails.push(format!(
                "compositions/{}: rendered curve {} is a STRAIGHT-CHORD polyline \u{2014} {} sharp kinks (max turn {}\u{00b0}, {}% dead-straight between kinks, {} samples, span {}px) \u{2192} \u{7528}\u{5206}\u{6bb5}\u{76f4}\u{7ebf}\u{903c}\u{8fd1}\u{66f2}\u{7ebf} (jagged zig-zag, not smooth).",
                arquivo, who, kinks, max_ang, straight, samples, span
            ));
        }
    }

    if !fails.is_empty() {
        saida.push_str(
            "FAIL: continuous curve(s) rendered as straight chords (\u{5206}\u{6bb5}\u{76f4}\u{7ebf}\u{903c}\u{8fd1}\u{66f2}\u{7ebf}):\n",
        );
        for f in &fails {
            saida.push_str("  ");
            saida.push_str(f);
            saida.push('\n');
        }
        saida.push_str(
            "\nFIX: rewrite the curve so its RENDERED path is smooth, then re-render and re-check:\n",
        );
        saida.push_str("  - Build the path `d` with the Catmull-Rom `smoothPath()` helper (cubic B\u{00e9}ziers through your data points) \u{2014} see references/step-5-build-components.md \u{2192} \"Smooth curves (\u{987a}\u{6ed1}\u{66f2}\u{7ebf})\"; OR\n");
        saida.push_str("  - Emit a DENSELY-sampled point list (~1 pt per \u{2264}10 px, ~120+ pts across a wide axis) so no single step turns sharply.\n");
        saida.push_str("  Genuinely piecewise-linear graphs (y=|x|, \u{5206}\u{6bb5}\u{51fd}\u{6570}, \u{6298}\u{7ebf}\u{7edf}\u{8ba1}\u{56fe}, \u{5300}\u{901f}\u{8ddd}\u{79bb}-\u{65f6}\u{95f4}) are exempt \u{2014} do not force those smooth.\n");
        return Ok(json!({"saida": saida, "codigo": 1}));
    }

    saida.push_str("OK: continuous curves render smooth (no straight-chord polylines).\n");
    Ok(json!({"saida": saida, "codigo": 0}))
}
