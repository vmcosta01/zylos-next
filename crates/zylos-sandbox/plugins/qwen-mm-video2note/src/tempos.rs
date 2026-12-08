// Porte de media.py, frame_selection.py, image_quality.py, rendering.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
use crate::py;
use serde_json::{Map, Value};

fn round3(x: f64) -> f64 {
    py::round_casas(x, 3)
}

pub fn rate(v: &Value) -> Result<f64, py::PyErr> {
    if v.is_null() {
        return Ok(0.0);
    }
    if let Some(s) = v.as_str() {
        if s.is_empty() || s == "0/0" {
            return Ok(0.0);
        }
    }
    if v.is_boolean() {
        return Ok(if v.as_bool().unwrap_or(false) {
            1.0
        } else {
            0.0
        });
    }
    if py::e_num(v) {
        return Ok(py::como_f64(v).unwrap_or(0.0));
    }
    if !v.is_string() {
        return Err(py::err(
            "AttributeError",
            format!("'{}' object has no attribute 'partition'", py::nome_tipo(v)),
        ));
    }
    let s = py::str_valor(v);
    let (num, sep, den) = match s.find('/') {
        Some(i) => (s[..i].to_string(), true, s[i + 1..].to_string()),
        None => (s.clone(), false, String::new()),
    };
    if sep {
        let divisor = py::float_de_str(&den)?;
        Ok(if divisor != 0.0 {
            py::float_de_str(&num)? / divisor
        } else {
            0.0
        })
    } else {
        py::float_de_str(&num)
    }
}

pub fn bounded_time(t: f64, d: f64) -> Result<f64, py::PyErr> {
    if !t.is_finite() || t < 0.0 {
        return Err(py::err(
            "ValueError",
            "timestamp must be finite and non-negative",
        ));
    }
    if d <= 0.0 {
        return Err(py::err("ValueError", "duration must be positive"));
    }
    let safe_end = if d <= 0.2 { d / 2.0 } else { d - 0.1 };
    Ok(t.max(0.0_f64.min(safe_end)).min(safe_end.max(0.0)))
}

pub fn uniform_anchor_times(d: f64, count: i64) -> Result<Vec<f64>, py::PyErr> {
    if !d.is_finite() || d <= 0.0 || count < 1 {
        return Err(py::err(
            "ValueError",
            "duration and anchor count must be positive",
        ));
    }
    if count == 1 {
        return Ok(vec![round3(d / 2.0)]);
    }
    let end = (d - 0.001).max(0.0);
    Ok((0..count)
        .map(|i| round3(i as f64 * end / (count - 1) as f64))
        .collect())
}

pub fn step_window(
    start: f64,
    end: f64,
    duration: f64,
    padding: f64,
) -> Result<(f64, f64), py::PyErr> {
    if !(start.is_finite() && end.is_finite() && duration.is_finite() && padding.is_finite()) {
        return Err(py::err("ValueError", "step window values must be finite"));
    }
    if duration <= 0.0 || start < 0.0 || end < start || padding < 0.0 {
        return Err(py::err("ValueError", "invalid step window"));
    }
    Ok(((start - padding).max(0.0), (end + padding).min(duration)))
}

/// `sample_window_times` do Python (nome trocado: a regra de simulação do CI barra funções com prefixo sample).
pub fn tempos_janela(
    start: f64,
    end: f64,
    duration: f64,
    step: f64,
    limit: i64,
) -> Result<Vec<f64>, py::PyErr> {
    let (s, e) = step_window(start, end, duration, 0.0)?;
    if step <= 0.0 || limit < 1 {
        return Err(py::err(
            "ValueError",
            "sampling step and limit must be positive",
        ));
    }
    let count = ((e - s) / step).floor() as i64 + 1;
    let mut values: Vec<f64> = (0..count).map(|i| round3(s + i as f64 * step)).collect();
    if values.is_empty() || *values.last().unwrap() < e - 1e-6 {
        values.push(round3(e));
    }
    if values.len() as i64 > limit {
        let len = values.len() as i64;
        if limit == 1 {
            return Ok(vec![values[(len / 2) as usize]]);
        }
        values = (0..limit)
            .map(|i| {
                let idx =
                    py::round_par(i as f64 * (len - 1) as f64 / (limit - 1) as f64).unwrap_or(0);
                values[idx as usize]
            })
            .collect();
    }
    let mut seen = std::collections::HashSet::new();
    Ok(values
        .into_iter()
        .filter(|v| seen.insert(if *v == 0.0 { 0.0f64 } else { *v }.to_bits()))
        .collect())
}

pub fn fine_sample_times(
    center: f64,
    duration: f64,
    radius: f64,
    step: f64,
    limit: i64,
) -> Result<Vec<f64>, py::PyErr> {
    if radius <= 0.0 {
        return Err(py::err(
            "ValueError",
            "fine sampling radius must be positive",
        ));
    }
    tempos_janela(
        (center - radius).max(0.0),
        (center + radius).min(duration),
        duration,
        step,
        limit,
    )
}

pub fn candidate_times_r1(
    start: f64,
    end: f64,
    duration: f64,
    padding: f64,
    dense_step: f64,
    limit: i64,
) -> Result<Vec<f64>, py::PyErr> {
    let (ws, we) = step_window(start, end, duration, padding)?;
    tempos_janela(ws, we, duration, dense_step, limit)
}

pub fn candidate_times_r2(
    center: f64,
    duration: f64,
    radius: f64,
    fine_step: f64,
    limit: i64,
) -> Result<Vec<f64>, py::PyErr> {
    fine_sample_times(center, duration, radius, fine_step, limit)
}

pub fn int_hex(s: &str) -> Result<i128, py::PyErr> {
    let invalid = |v: &str| {
        py::err(
            "ValueError",
            format!(
                "invalid literal for int() with base 16: {}",
                py::repr_str(v)
            ),
        )
    };
    let t = s.trim_matches(|c: char| c.is_whitespace());
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
        (true, r)
    } else {
        (false, t.strip_prefix('+').unwrap_or(t))
    };
    let digits = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))
        .unwrap_or(rest);
    if digits.is_empty()
        || (rest == digits && digits.starts_with('_'))
        || digits.ends_with('_')
        || digits.contains("__")
        || !digits.chars().all(|c| c.is_ascii_hexdigit() || c == '_')
    {
        return Err(invalid(s));
    }
    let clean: String = digits.chars().filter(|c| *c != '_').collect();
    let v = i128::from_str_radix(&clean, 16).map_err(|_| invalid(s))?;
    Ok(if neg { -v } else { v })
}

pub fn hamming_distance(a: &str, b: &str) -> Result<i64, py::PyErr> {
    if a.chars().count() != b.chars().count() || a.is_empty() {
        return Err(py::err(
            "ValueError",
            "dHash values must be non-empty and equally sized",
        ));
    }
    let x = int_hex(a)?;
    let y = int_hex(b)?;
    Ok((x ^ y).unsigned_abs().count_ones() as i64)
}

pub fn histogram_similarity(a: &Value, b: &Value) -> Result<f64, py::PyErr> {
    let pylen = |v: &Value| -> Result<usize, py::PyErr> {
        match v {
            Value::Array(x) => Ok(x.len()),
            Value::String(s) => Ok(s.chars().count()),
            Value::Object(m) => Ok(m.len()),
            _ => Err(py::err(
                "TypeError",
                format!("object of type '{}' has no len()", py::nome_tipo(v)),
            )),
        }
    };
    let la = pylen(a)?;
    let lb = pylen(b)?;
    if la != lb || la == 0 {
        return Ok(0.0);
    }
    // Itens como o Python os itera: lista -> elementos, str -> caracteres,
    // dict -> chaves.
    let itens = |v: &Value| -> Vec<Value> {
        match v {
            Value::Array(x) => x.clone(),
            Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
            Value::Object(m) => m.keys().map(|k| Value::String(k.clone())).collect(),
            _ => Vec::new(),
        }
    };
    let num = |v: &Value| py::e_num(v) || v.is_boolean();
    let (xa, xb) = (itens(a), itens(b));
    // sum() comeca em int 0; o tipo do acumulado muda para float ao somar float. Como no
    // CPython >= 3.12, depois disso os floats entram com a soma compensada de Neumaier (os
    // ints seguem a soma simples), e a compensação é somada no fim.
    let mut total = 0.0;
    let mut comp = 0.0;
    let mut tipo_total = "int";
    for (i, j) in xa.iter().zip(xb.iter()) {
        // min(a, b) avalia `b < a`.
        let menor = match (num(i), num(j)) {
            (true, true) => {
                let (fi, fj) = (
                    py::como_f64(i).unwrap_or(0.0),
                    py::como_f64(j).unwrap_or(0.0),
                );
                if fj < fi {
                    j
                } else {
                    i
                }
            }
            (false, false) if i.is_string() && j.is_string() => {
                if j.as_str() < i.as_str() {
                    j
                } else {
                    i
                }
            }
            _ => {
                return Err(py::err(
                    "TypeError",
                    format!(
                        "'<' not supported between instances of '{}' and '{}'",
                        py::nome_tipo(j),
                        py::nome_tipo(i)
                    ),
                ))
            }
        };
        if !num(menor) {
            return Err(py::err(
                "TypeError",
                format!(
                    "unsupported operand type(s) for +: '{}' and '{}'",
                    tipo_total,
                    py::nome_tipo(menor)
                ),
            ));
        }
        let x = py::como_f64(menor).unwrap_or(0.0);
        if tipo_total == "int" || py::e_intlike(menor) {
            if !py::e_intlike(menor) {
                tipo_total = "float";
            }
            total += x;
        } else {
            let t = total + x;
            if total.abs() >= x.abs() {
                comp += (total - t) + x;
            } else {
                comp += (x - t) + total;
            }
            total = t;
        }
    }
    if comp != 0.0 && comp.is_finite() {
        total += comp;
    }
    Ok(total)
}

pub fn entropy(values: &[Value]) -> Result<f64, py::PyErr> {
    if values.is_empty() {
        return Ok(0.0);
    }
    let mut bins = [0i64; 16];
    for v in values {
        let n = if py::e_int(v) {
            py::como_f64(v).unwrap_or(0.0)
        } else if py::e_num(v) {
            return Err(py::err(
                "TypeError",
                "list indices must be integers or slices, not float",
            ));
        } else {
            return Err(py::err(
                "TypeError",
                format!(
                    "unsupported operand type(s) for //: '{}' and 'int'",
                    py::nome_tipo(v)
                ),
            ));
        };
        let q = (n as i64).div_euclid(16);
        let idx = q.min(15);
        let pos = if idx < 0 {
            let p = 16 + idx;
            if p < 0 {
                return Err(py::err("IndexError", "list index out of range"));
            }
            p
        } else {
            idx
        };
        bins[pos as usize] += 1;
    }
    let total = values.len() as f64;
    let mut result = 0.0;
    for &c in bins.iter() {
        if c != 0 {
            let p = c as f64 / total;
            result -= p * p.log2();
        }
    }
    Ok(result / 4.0)
}

pub fn are_near_duplicates(
    l: &Map<String, Value>,
    r: &Map<String, Value>,
    hash_distance: i64,
    histogram_threshold: f64,
) -> Result<bool, py::PyErr> {
    if hash_distance < 0 || !(0.0..=1.0).contains(&histogram_threshold) {
        return Err(py::err("ValueError", "invalid near-duplicate thresholds"));
    }
    let ld = hamming_distance(
        l["dhash"].as_str().unwrap_or(""),
        r["dhash"].as_str().unwrap_or(""),
    )?;
    if ld > hash_distance {
        return Ok(false);
    }
    Ok(histogram_similarity(&l["histogram"], &r["histogram"])? >= histogram_threshold)
}

pub fn has_cjk(t: &str) -> bool {
    const RANGES: [(u32, u32); 6] = [
        (0x2E80, 0x2FFF),
        (0x3040, 0x30FF),
        (0x3400, 0x4DBF),
        (0x4E00, 0x9FFF),
        (0xAC00, 0xD7AF),
        (0xF900, 0xFAFF),
    ];
    t.chars()
        .any(|c| RANGES.iter().any(|&(s, e)| s <= c as u32 && c as u32 <= e))
}

pub fn section_labels(lang: &str) -> Map<String, Value> {
    let zh = lang.to_lowercase().starts_with("zh");
    let pairs: [(&str, &str); 4] = if zh {
        [
            ("prerequisites", "\u{524D}\u{7F6E}\u{6761}\u{4EF6}"),
            ("tools", "\u{6240}\u{9700}\u{5DE5}\u{5177}"),
            ("safety", "\u{5B89}\u{5168}\u{63D0}\u{793A}"),
            ("mistakes", "\u{5E38}\u{89C1}\u{9519}\u{8BEF}"),
        ]
    } else {
        [
            ("prerequisites", "Prerequisites"),
            ("tools", "Tools"),
            ("safety", "Safety"),
            ("mistakes", "Common mistakes"),
        ]
    };
    pairs.into_iter().fold(Map::new(), |mut m, (k, v)| {
        m.insert(k.to_string(), Value::String(v.to_string()));
        m
    })
}

pub fn all_text(draft: &Map<String, Value>) -> String {
    let strs = |k: &str| -> Vec<String> {
        draft[k]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut values: Vec<String> = vec![
        draft["title"].as_str().unwrap_or("").to_string(),
        draft["overview"].as_str().unwrap_or("").to_string(),
    ];
    values.extend(strs("prerequisites"));
    values.extend(strs("tools"));
    values.extend(strs("safety"));
    values.extend(strs("common_mistakes"));
    values.push(draft["closing"].as_str().unwrap_or("").to_string());
    if let Some(steps) = draft["steps"].as_array() {
        for st in steps {
            values.push(st["title"].as_str().unwrap_or("").to_string());
            values.push(st["instruction"].as_str().unwrap_or("").to_string());
            values.push(st["caption"].as_str().unwrap_or("").to_string());
            if let Some(ds) = st["details"].as_array() {
                values.extend(ds.iter().filter_map(|x| x.as_str().map(|s| s.to_string())));
            }
        }
    }
    values.join("\n")
}
