//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::circuito::*;
use crate::dist::*;
use crate::driver::{achar_payload, rodar_driver};
use crate::py::*;
use serde_json::{Map, Value};

/// `render_check(comp_dir)`: (achados, rodou). `rodou == false` = não deu para renderizar.
pub fn render_check(d: &Map<String, Value>) -> Result<(Vec<(String, String)>, bool), PyErr> {
    // find_chrome()
    if matches!(d.get("chrome"), Some(Value::Bool(false))) {
        return Ok((Vec::new(), false));
    }
    // subprocess.run dentro de try/except Exception: falha -> ([], False)
    let Ok((stdout, _stderr)) = rodar_driver(d) else {
        return Ok((Vec::new(), false));
    };
    // proc.stdout.strip(): None -> AttributeError (fora do try)
    let stdout = match stdout {
        Value::String(s) => s,
        Value::Null => {
            return Err(err(
                "AttributeError",
                "'NoneType' object has no attribute 'strip'",
            ))
        }
        _ => String::new(),
    };
    let Some(payload) = achar_payload(&stdout) else {
        return Ok((Vec::new(), false));
    };
    let pega = |v: &Value, k: &str| -> Result<Value, PyErr> {
        match v {
            Value::Object(m) => Ok(m.get(k).cloned().unwrap_or(Value::Null)),
            _ => Err(err(
                "AttributeError",
                format!("'{}' object has no attribute 'get'", py_type_name(v)),
            )),
        }
    };
    if verdadeiro(&pega(&payload, "__skip__")?) {
        return Ok((Vec::new(), false));
    }
    let results = match &payload {
        Value::Object(m) => m.get("results").cloned().unwrap_or(Value::Array(vec![])),
        _ => Value::Null,
    };
    let mut findings: Vec<(String, String)> = Vec::new();
    for r in iteravel(&results)? {
        if verdadeiro(&pega(&r, "skip")?) || !verdadeiro(&pega(&r, "isCircuit")?) {
            continue;
        }
        let dangling = match &r {
            Value::Object(m) => m.get("dangling").cloned().unwrap_or(Value::Array(vec![])),
            _ => Value::Null,
        };
        for dv in iteravel(&dangling)? {
            let file = item(&r, "file")?;
            let x = item(&dv, "x")?;
            let y = item(&dv, "y")?;
            findings.push((
                format!("compositions/{}", str_valor(&file)),
                format!(
                    "rendered circuit has a DANGLING wire endpoint at screen ({},{}) \u{2014} it connects to no other wire and lands on no component (\u{60ac}\u{7a7a}\u{5bfc}\u{7ebf}/\u{5143}\u{4ef6}\u{98d8}\u{79bb}\u{5bfc}\u{7ebf}, \u{56de}\u{8def}\u{672a}\u{95ed}\u{5408}). A series component (\u{5982} R\u{2082}/\u{7535}\u{963b}/\u{7535}\u{6d41}\u{8868}) is NOT on the closed loop in the RENDERED frame (source\u{5750}\u{6807}\u{770b}\u{4f3c}\u{5728}\u{7ebf}\u{4e0a}, \u{4f46}\u{88ab} transform \u{632a}\u{6b6a}\u{4e86}). [tol\u{2248}{}px, wires={}, boxes={}]",
                    str_valor(&x),
                    str_valor(&y),
                    str_valor(&pega(&r, "tol")?),
                    str_valor(&pega(&r, "nWires")?),
                    str_valor(&pega(&r, "nBoxes")?),
                ),
            ));
        }
    }
    Ok((findings, true))
}

/// `for x in v` do Python sobre um valor JSON (lista; str itera caracteres; dict, chaves).
fn iteravel(v: &Value) -> Result<Vec<Value>, PyErr> {
    match v {
        Value::Array(a) => Ok(a.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        Value::Object(m) => Ok(m.keys().map(|k| Value::String(k.clone())).collect()),
        _ => Err(err(
            "TypeError",
            format!("'{}' object is not iterable", py_type_name(v)),
        )),
    }
}

/// `v[k]` do Python: dict sem a chave -> KeyError; str/list com chave str -> TypeError.
fn item(v: &Value, k: &str) -> Result<Value, PyErr> {
    match v {
        Value::Object(m) => m
            .get(k)
            .cloned()
            .ok_or_else(|| err("KeyError", repr_str(k))),
        Value::String(_) => Err(err(
            "TypeError",
            "string indices must be integers, not 'str'",
        )),
        Value::Array(_) => Err(err(
            "TypeError",
            "list indices must be integers or slices, not str",
        )),
        _ => Err(err(
            "TypeError",
            format!("'{}' object is not subscriptable", py_type_name(v)),
        )),
    }
}

pub fn static_check(dist: &Dist, rel: &str) -> Result<(Vec<(String, String)>, bool), PyErr> {
    let txt = match dist.ler(rel) {
        None => return Err(err("FileNotFoundError", &format!("'{}'", rel))),
        Some(t) => t,
    };
    if !is_circuit_scene(&txt) {
        return Ok((Vec::new(), false));
    }
    let mut findings: Vec<(String, String)> = Vec::new();
    let mut verified = false;
    let re = regex::Regex::new(r"(?s)<svg\b[^>]*>.*?</svg>").unwrap();
    for sm in re.find_iter(&txt) {
        let svg = sm.as_str();
        let segs: Vec<(Pt, Pt)> = {
            let js = js_wire_segments(&txt);
            if !js.is_empty() {
                js
            } else {
                static_wire_segments(svg)
            }
        };
        if segs.len() < 3 {
            continue;
        }
        verified = true;
        let term_pts = component_terminals(svg);
        let comp_boxes = source_component_boxes(svg);
        let connected = |p: Pt, si: usize| -> bool {
            for (sj, (q1, q2)) in segs.iter().enumerate() {
                if sj != si && (near(p, *q1) || near(p, *q2)) {
                    return true;
                }
            }
            if term_pts.iter().any(|tp| near(p, *tp)) {
                return true;
            }
            for (x0, y0, x1, y1) in &comp_boxes {
                if x0 - TOL_UNITS <= p.0
                    && p.0 <= x1 + TOL_UNITS
                    && y0 - TOL_UNITS <= p.1
                    && p.1 <= y1 + TOL_UNITS
                {
                    return true;
                }
            }
            false
        };
        for (si, seg) in segs.iter().enumerate() {
            for p in [seg.0, seg.1] {
                if !connected(p, si) {
                    findings.push((
                        format!("compositions/{}", rel.rsplit('/').next().unwrap_or(rel)),
                        format!(
                            "dangling wire endpoint at ({},{}) in SVG source \u{2014} connects to no other wire / component terminal (\u{60ac}\u{7a7a}\u{5bfc}\u{7ebf}, \u{56de}\u{8def}\u{672a}\u{95ed}\u{5408}).",
                            fmt_f(p.0, 0), fmt_f(p.1, 0)
                        ),
                    ));
                }
            }
        }
    }
    Ok((findings, verified))
}

fn py_type_name(v: &Value) -> &'static str {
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
