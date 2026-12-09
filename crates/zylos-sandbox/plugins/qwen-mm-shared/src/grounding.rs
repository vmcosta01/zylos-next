//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};
use regex::Regex;

fn norm_to_pixel(bbox: &[i128], img_w: i128, img_h: i128) -> Result<Vec<i128>, PyErr> {
    let dims = [img_w, img_h, img_w, img_h];
    let mut out = Vec::with_capacity(4);
    for i in 0..4 {
        let x = bbox[i] as f64 / 1000.0 * dims[i] as f64;
        out.push(round_par(x)?);
    }
    Ok(out)
}

fn int_de_valor(v: &Value) -> Result<i128, PyErr> {
    if let Some(i) = como_i128(v) {
        return Ok(i);
    }
    match v {
        Value::Number(_) => int_de_float(como_f64(v).unwrap()),
        Value::String(s) => int_de_str(s),
        _ => Err(err(
            "TypeError",
            format!(
                "int() argument must be a string, a bytes-like object or a real number, not '{}'",
                nome_tipo(v)
            ),
        )),
    }
}

fn primeiro_verdadeiro<'a>(obj: &'a Map<String, Value>, chaves: &[&str]) -> Option<&'a Value> {
    for k in chaves {
        if let Some(v) = obj.get(*k) {
            if verdadeiro(v) {
                return Some(v);
            }
        }
    }
    None
}

fn _parse_json(text: &str, img_w: i128, img_h: i128) -> Result<Option<Value>, PyErr> {
    let fence_re = Regex::new(r"(?s)```(?:json)?\s*\n?(.*?)```").unwrap();
    let raw = match fence_re.captures(text) {
        Some(c) => strip(c.get(1).unwrap().as_str()),
        None => strip(text),
    };

    let data: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };

    let data = if data.is_object() {
        let obj = data.as_object().unwrap();
        match primeiro_verdadeiro(obj, &["detections", "objects", "results"]) {
            Some(v) => v.clone(),
            None => Value::Array(vec![]),
        }
    } else {
        data
    };

    let arr = match data.as_array() {
        Some(a) => a,
        None => return Ok(None),
    };

    let mut results: Vec<Value> = Vec::new();
    for item in arr {
        let obj = match item.as_object() {
            Some(o) => o,
            None => continue,
        };
        let label = match primeiro_verdadeiro(obj, &["label", "name", "object"]) {
            Some(v) => str_valor(v),
            None => String::new(),
        };
        let bbox = match primeiro_verdadeiro(obj, &["bbox_2d", "bbox", "box", "bounding_box"]) {
            Some(b) => b,
            None => continue,
        };
        let list = match bbox.as_array() {
            Some(l) => l,
            None => continue,
        };
        if list.len() != 4 {
            continue;
        }
        let mut bbox_norm: Vec<i128> = Vec::with_capacity(4);
        for v in list {
            bbox_norm.push(int_de_valor(v)?);
        }
        let px = norm_to_pixel(&bbox_norm, img_w, img_h)?;
        results.push(json!({
            "label": label,
            "bbox_pixel": px,
            "bbox_normalized": bbox_norm,
        }));
    }

    Ok(if results.is_empty() { None } else { Some(Value::Array(results)) })
}

fn _parse_ref_box(text: &str, img_w: i128, img_h: i128) -> Result<Value, PyErr> {
    let ref_re = Regex::new(r"(?s)<ref>(.*?)</ref>").unwrap();
    let box_re = Regex::new(
        r"<box>\(\s*(\d+)\s*,\s*(\d+)\s*\)\s*,\s*\(\s*(\d+)\s*,\s*(\d+)\s*\)</box>",
    )
    .unwrap();

    let refs: Vec<regex::Captures> = ref_re.captures_iter(text).collect();
    let mut results: Vec<Value> = Vec::new();
    for i in 0..refs.len() {
        let m = &refs[i];
        let label = m.get(1).unwrap().as_str();
        let start = m.get(0).unwrap().end();
        let end = if i + 1 < refs.len() {
            refs[i + 1].get(0).unwrap().start()
        } else {
            text.len()
        };
        let region = &text[start..end];

        for bm in box_re.captures_iter(region) {
            let mut bbox_norm: Vec<i128> = Vec::with_capacity(4);
            for j in 1..=4 {
                bbox_norm.push(int_de_str(bm.get(j).unwrap().as_str())?);
            }
            let px = norm_to_pixel(&bbox_norm, img_w, img_h)?;
            results.push(json!({
                "label": label,
                "bbox_pixel": px,
                "bbox_normalized": bbox_norm,
            }));
        }
    }

    Ok(Value::Array(results))
}

fn inteiro_arg(d: &Map<String, Value>, k: &str) -> Result<i128, PyErr> {
    let v = d.get(k);
    let ok = match v {
        Some(v) => como_i128(v).is_some() && !v.is_boolean(),
        None => false,
    };
    if !ok {
        return Err(err("EntradaInvalidaError", format!("{} precisa ser inteiro", k)));
    }
    Ok(como_i128(v.unwrap()).unwrap())
}

fn texto_arg(d: &Map<String, Value>, k: &str) -> Result<String, PyErr> {
    match d.get(k) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(err("EntradaInvalidaError", format!("{} precisa ser texto", k))),
    }
}

/// Parse model output — try JSON first, fall back to ref/box tags.
pub fn parse_grounding(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let text = texto_arg(d, "texto")?;
    let img_w = inteiro_arg(d, "img_w")?;
    let img_h = inteiro_arg(d, "img_h")?;

    let do_json = _parse_json(&text, img_w, img_h)?;
    match do_json {
        Some(v) => {
            let vazia = v.as_array().map_or(true, |a| a.is_empty());
            if vazia {
                _parse_ref_box(&text, img_w, img_h)
            } else {
                Ok(v)
            }
        }
        None => _parse_ref_box(&text, img_w, img_h),
    }
}
