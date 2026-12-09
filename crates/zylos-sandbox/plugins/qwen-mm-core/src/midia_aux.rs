//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

pub fn num(v: Option<&Value>) -> f64 {
    match v {
        None => 0.0,
        Some(val) => float_de(val).unwrap_or(0.0),
    }
}

pub fn fmt_duration(sec: f64) -> Result<String, PyErr> {
    if sec <= 0.0 {
        return Ok("unknown duration".to_string());
    }
    let shown = round_casas(sec, 1);
    let h = (shown / 3600.0).floor() as i128;
    let m = ((shown % 3600.0) / 60.0).floor() as i128;
    let s = shown % 60.0;

    let clock = if h != 0 {
        format!("{}:{:02}:{:04.1}", h, m, s)
    } else {
        format!("{}:{:04.1}", m, s)
    };

    Ok(format!("{} ({:.2}s)", clock, sec))
}

pub fn fmt_bitrate(v: Option<&Value>) -> Option<String> {
    let bps = num(v);
    if bps <= 0.0 {
        return None;
    }
    if bps >= 1e6 {
        Some(format!("{} Mb/s", fmt_f(bps / 1e6, 2)))
    } else {
        Some(format!("{} kb/s", fmt_f(bps / 1e3, 0)))
    }
}

pub fn fmt_size(v: Option<&Value>) -> Option<String> {
    let b = num(v);
    if b <= 0.0 {
        return None;
    }
    const GIB: f64 = (1 << 30) as f64;
    const MIB: f64 = (1 << 20) as f64;
    if b >= GIB {
        Some(format!("{} GiB", fmt_f(b / GIB, 2)))
    } else {
        Some(format!("{} MiB", fmt_f(b / MIB, 2)))
    }
}

pub fn parse_rate(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::String(s)) if s.contains('/') => {
            let mut parts = s.splitn(2, '/');
            let num_s = parts.next().unwrap_or("");
            let den_s = parts.next().unwrap_or("");
            let n = num(Some(&Value::String(num_s.to_string())));
            let d = num(Some(&Value::String(den_s.to_string())));
            if d > 0.0 && n > 0.0 {
                n / d
            } else {
                num(v)
            }
        }
        _ => num(v),
    }
}

pub fn rotation(stream: &Value) -> Result<Option<i128>, PyErr> {
    if !matches!(stream, Value::Object(_)) {
        return Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(stream)),
        ));
    }

    if let Some(sdl) = stream.get("side_data_list") {
        match sdl {
            Value::Array(arr) => {
                for sd in arr {
                    // `"rotation" in sd` do Python: em str é busca de substring e em list é
                    // busca de item; só depois o `sd["rotation"]` falha para esses tipos.
                    match sd {
                        Value::Object(_) => {}
                        Value::String(t) => {
                            if t.contains("rotation") {
                                return Err(err(
                                    "TypeError",
                                    "string indices must be integers, not 'str'",
                                ));
                            }
                            continue;
                        }
                        Value::Array(itens) => {
                            if itens.iter().any(|i| i.as_str() == Some("rotation")) {
                                return Err(err(
                                    "TypeError",
                                    "list indices must be integers or slices, not str",
                                ));
                            }
                            continue;
                        }
                        _ => {
                            return Err(err(
                                "TypeError",
                                format!(
                                    "argument of type '{}' is not iterable",
                                    nome_tipo(sd)
                                ),
                            ));
                        }
                    }
                    if sd.get("rotation").is_some() {
                        let val = num(Some(&sd["rotation"]));
                        return int_de_float(val).map(Some);
                    }
                }
            }
            Value::Null => {}
            _ => {
                return Err(err(
                    "TypeError",
                    format!("'{}' object is not iterable", nome_tipo(sdl)),
                ));
            }
        }
    }

    let tags = match stream.get("tags") {
        Some(Value::Null) | None => &Value::Null,
        Some(t) => t,
    };

    if !matches!(tags, Value::Object(_) | Value::Null) {
        // Em Python, se tags não é dict/null, .get("rotate") falharia com AttributeError
        // Mas o código original faz `(stream.get("tags") or {}).get("rotate")`
        // Se tags for ex: um número, `or {}` não ajuda pois número é truthy.
        // Então `(number).get("rotate")` -> AttributeError.
        if verdadeiro(tags) {
            return Err(err(
                "AttributeError",
                format!("'{}' object has no attribute 'get'", nome_tipo(tags)),
            ));
        }
        // Se for falsy (ex: false, 0, ""), vira {}
    }

    let rotate_val = if matches!(tags, Value::Object(_)) {
        tags.get("rotate")
    } else {
        None
    };

    match rotate_val {
        Some(v) if verdadeiro(v) => {
            let n = num(Some(v));
            int_de_float(n).map(Some)
        }
        _ => Ok(None),
    }
}

pub fn stream_tail(stream: &Value) -> Result<String, PyErr> {
    if !matches!(stream, Value::Object(_)) {
        return Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(stream)),
        ));
    }

    let mut parts: Vec<String> = Vec::new();

    let tags = match stream.get("tags") {
        Some(Value::Null) | None => &Value::Null,
        Some(t) => t,
    };

    if !matches!(tags, Value::Object(_) | Value::Null) && verdadeiro(tags) {
        return Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(tags)),
        ));
    }

    if matches!(tags, Value::Object(_)) {
        if let Some(lang) = tags.get("language") {
            if verdadeiro(lang) {
                if let Value::String(s) = lang {
                    if s != "und" {
                        parts.push(format!("lang={}", s));
                    }
                }
            }
        }
        if let Some(title) = tags.get("title") {
            if verdadeiro(title) {
                parts.push(format!("title={}", repr_valor(title)));
            }
        }
    }

    let disp = match stream.get("disposition") {
        Some(Value::Null) | None => &Value::Null,
        Some(d) => d,
    };

    if !matches!(disp, Value::Object(_) | Value::Null) && verdadeiro(disp) {
        return Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(disp)),
        ));
    }

    if matches!(disp, Value::Object(_)) {
        let flags: Vec<&str> = ["default", "forced", "attached_pic"]
            .iter()
            .filter(|k| {
                disp.get(**k)
                    .map(|v| verdadeiro(v))
                    .unwrap_or(false)
            })
            .copied()
            .collect();

        if !flags.is_empty() {
            parts.push(format!("[{}]", flags.join(", ")));
        }
    }

    if parts.is_empty() {
        Ok(String::new())
    } else {
        Ok(format!(", {}", parts.join(", ")))
    }
}

pub fn stream_bitrate(stream: &Value) -> Result<Option<String>, PyErr> {
    if !matches!(stream, Value::Object(_)) {
        return Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(stream)),
        ));
    }

    let br = stream.get("bit_rate");
    let br_truthy = br.map(|v| verdadeiro(v)).unwrap_or(false);

    if br_truthy {
        return Ok(fmt_bitrate(br));
    }

    let tags = match stream.get("tags") {
        Some(Value::Null) | None => &Value::Null,
        Some(t) => t,
    };

    if !matches!(tags, Value::Object(_) | Value::Null) && verdadeiro(tags) {
        return Err(err(
            "AttributeError",
            format!("'{}' object has no attribute 'get'", nome_tipo(tags)),
        ));
    }

    let bps = if matches!(tags, Value::Object(_)) {
        tags.get("BPS")
    } else {
        None
    };

    Ok(fmt_bitrate(bps))
}
