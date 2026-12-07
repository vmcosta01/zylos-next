// Porte de model_gateway.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
use crate::py;
use serde_json::{Map, Value};

pub fn json_payload(text: &str) -> Result<Value, py::PyErr> {
    match extract_json(text) {
        Ok(v) => Ok(v),
        Err(e) if e.tipo == "TypeError" || e.tipo == "ValueError" => {
            match crate::nota::recover_json_object(text) {
                Ok(m) => Ok(Value::Object(m)),
                Err(e2) => Err(e2),
            }
        }
        Err(e) => Err(e),
    }
}

pub fn coerce_score(v: &Value, maximum: f64) -> Value {
    if !v.is_string() {
        return v.clone();
    }
    let text = py::strip(v.as_str().unwrap_or(""));
    let labels: [(&str, f64); 5] = [
        ("none", 0.0),
        ("irrelevant", 0.0),
        ("low", 0.35),
        ("medium", 0.65),
        ("high", 0.9),
    ];
    let folded = text.to_lowercase();
    for (name, score) in labels.iter() {
        if folded == *name {
            return py::saida_float(score * maximum);
        }
    }
    let percent = text.ends_with('%');
    let mut text2 = text.to_string();
    if percent {
        text2.truncate(text2.len() - 1);
        text2 = py::strip(&text2).to_string();
    }
    let number = match py::float_de_str(&text2) {
        Ok(n) => n,
        Err(_) => return v.clone(),
    };
    if percent {
        py::saida_float(number / 100.0 * maximum)
    } else {
        py::saida_float(number)
    }
}

pub fn normalize_schema_payload(nome_schema: &str, raw: &Value) -> Result<Value, py::PyErr> {
    if !raw.is_object() {
        return Ok(raw.clone());
    }
    if nome_schema == "VideoUnderstanding" {
        return normalize_understanding_payload(raw);
    }
    if nome_schema == "DocumentPlan" && !raw.as_object().unwrap().contains_key("overview_goal") {
        let obj = raw.as_object().unwrap();
        let mut achou: Option<&str> = None;
        for alias in ["overview", "goal"] {
            if obj.contains_key(alias) {
                achou = Some(alias);
                break;
            }
        }
        if let Some(alias) = achou {
            let mut novo: Map<String, Value> = obj.clone();
            let val = novo.shift_remove(alias).unwrap_or(Value::Null);
            novo.insert("overview_goal".to_string(), val);
            return Ok(Value::Object(novo));
        }
    }
    if nome_schema == "ReviewReport" {
        let mut n: Map<String, Value> = raw.as_object().unwrap().clone();
        if !n.contains_key("overall") {
            for alias in ["overall_score", "score"] {
                if n.contains_key(alias) {
                    let val = n.shift_remove(alias).unwrap_or(Value::Null);
                    n.insert("overall".to_string(), val);
                    break;
                }
            }
        }
        if !n.contains_key("scores") && n.contains_key("dimension_scores") {
            let val = n.shift_remove("dimension_scores").unwrap_or(Value::Null);
            n.insert("scores".to_string(), val);
        }
        if n.contains_key("overall") {
            let maximum = 10.0_f64;
            let coerced = coerce_score(&n["overall"], maximum);
            n.insert("overall".to_string(), coerced);
        }
        if let Some(s) = n.get("scores") {
            if s.is_object() {
                let mut novos: Map<String, Value> = Map::new();
                for (k, val) in s.as_object().unwrap().iter() {
                    novos.insert(k.clone(), coerce_score(val, 10.0));
                }
                n.insert("scores".to_string(), Value::Object(novos));
            }
        }
        if !n.contains_key("issues") || n.get("issues") == Some(&Value::Null) {
            n.insert("issues".to_string(), Value::Array(Vec::new()));
        }
        if !n.contains_key("summary") {
            n.insert("summary".to_string(), Value::String(String::new()));
        }
        if !n.contains_key("available") {
            n.insert("available".to_string(), Value::Bool(true));
        }
        return Ok(Value::Object(n));
    }
    Ok(raw.clone())
}

// Porte de model_gateway.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
// PARTE 2

fn parse_time(value: &Value) -> Result<f64, py::PyErr> {
    if value.is_null() {
        return Ok(f64::NAN); // não deve acontecer no chamador; None tratado antes
    }
    // Python: isinstance(value, (int, float)) — inclui bool
    if value.is_boolean() {
        return Ok(if value.as_bool().unwrap_or(false) {
            1.0
        } else {
            0.0
        });
    }
    if py::e_num(value) {
        if let Some(x) = py::como_f64(value) {
            return Ok(x);
        }
        return Ok(0.0);
    }
    let mut s = py::strip(&py::str_valor(value)).to_string();
    if s.ends_with('s') {
        s = py::strip(&s[..s.len() - 1]).to_string();
    }
    if !s.contains(':') {
        return py::float_de_str(&s);
    }
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() > 3 {
        return Err(py::err(
            "ValueError",
            format!("invalid timestamp: {}", py::repr_valor(value)),
        ));
    }
    let mut seconds = 0.0f64;
    for p in parts {
        seconds = seconds * 60.0 + py::float_de_str(p)?;
    }
    Ok(seconds)
}

pub fn normalize_understanding_payload(raw: &Value) -> Result<Value, py::PyErr> {
    if !raw.is_object() {
        return Ok(raw.clone());
    }
    let mut normalized: serde_json::Map<String, Value> =
        raw.as_object().unwrap_or(&serde_json::Map::new()).clone();
    for (target, aliases) in [
        (
            "safety",
            &["security", "security_and_safety_notes", "safety_notes"][..],
        ),
        (
            "uncertainties",
            &["uncertainties_or_ambiguities", "ambiguities"][..],
        ),
    ] {
        let mut values: Vec<Value> = Vec::new();
        for key in std::iter::once(target).chain(aliases.iter().copied()) {
            let value = normalized.remove(key);
            if let Some(value) = value {
                if value.is_string() {
                    let s = value.as_str().unwrap_or_default();
                    if !py::strip(s).is_empty() {
                        values.push(Value::String(s.to_string()));
                    }
                } else if value.is_array() {
                    values.extend(value.as_array().unwrap_or(&Vec::new()).iter().cloned());
                } else if !value.is_null() {
                    values.push(value);
                }
            }
        }
        normalized.insert(target.to_string(), Value::Array(values));
    }
    let audience = normalized.get("audience").cloned();
    if let Some(audience) = audience {
        if audience.is_array() {
            let joined = audience
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .map(|v| py::strip(&py::str_valor(v)).to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<String>>()
                .join(" / ");
            normalized.insert("audience".to_string(), Value::String(joined));
        }
    }
    for field in [
        "prerequisites",
        "tools",
        "safety",
        "uncertainties",
        "visible_terms",
    ] {
        let value = normalized.get(field).cloned();
        match value {
            None => {
                normalized.insert(field.to_string(), Value::Array(Vec::new()));
            }
            Some(v) => {
                if v.is_null() {
                    normalized.insert(field.to_string(), Value::Array(Vec::new()));
                } else if v.is_string() {
                    let s = v.as_str().unwrap_or_default();
                    let list = if py::strip(s).is_empty() {
                        Vec::new()
                    } else {
                        vec![Value::String(s.to_string())]
                    };
                    normalized.insert(field.to_string(), Value::Array(list));
                }
            }
        }
    }
    let events = normalized.get("events").cloned();
    if let Some(events) = events {
        if events.is_array() {
            let mut normalized_events: Vec<Value> = Vec::new();
            for value in events.as_array().unwrap_or(&Vec::new()) {
                if !value.is_object() {
                    normalized_events.push(value.clone());
                    continue;
                }
                let mut event: serde_json::Map<String, Value> =
                    value.as_object().unwrap_or(&serde_json::Map::new()).clone();
                for (target, alias) in [("start", "start_time"), ("end", "end_time")] {
                    if !event.contains_key(target) && event.contains_key(alias) {
                        if let Some(v) = event.remove(alias) {
                            event.insert(target.to_string(), v);
                        }
                    }
                    if let Some(v) = event.get(target).cloned() {
                        let parsed = if v.is_null() {
                            None
                        } else {
                            match parse_time(&v) {
                                Ok(x) => Some(x),
                                Err(_) => None,
                            }
                        };
                        if let Some(x) = parsed {
                            event.insert(target.to_string(), py::saida_float(x));
                        }
                    }
                }
                if !event.contains_key("fact") {
                    for alias in ["description", "content"] {
                        if event.contains_key(alias) {
                            if let Some(v) = event.remove(alias) {
                                event.insert("fact".to_string(), v);
                            }
                            break;
                        }
                    }
                }
                normalized_events.push(Value::Object(event));
            }
            let all_dicts_with_start = normalized_events
                .iter()
                .all(|e| e.is_object() && e.get("start").map_or(false, |s| py::e_num(s)));
            if all_dicts_with_start {
                normalized_events.sort_by(|a, b| {
                    let x = a.get("start").and_then(py::como_f64).unwrap_or(0.0);
                    let y = b.get("start").and_then(py::como_f64).unwrap_or(0.0);
                    x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
                });
            }
            normalized.insert("events".to_string(), Value::Array(normalized_events));
        }
    }
    Ok(Value::Object(normalized))
}

// Porte de model_gateway.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
// PARTE 3: _clean_fact, _deduplicate_events, _unique_text

pub fn clean_fact(v: &str) -> String {
    // Python: re.sub(r"\W+", "", value, flags=re.UNICODE).lower()
    let mut out = String::new();
    let mut sep = false;
    for ch in v.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            if sep {
                sep = false;
            }
            out.push(ch);
        } else {
            sep = true;
        }
    }
    out.to_lowercase()
}

fn ordena(events: &mut [Map<String, Value>]) {
    events.sort_by(|a, b| {
        let ka = (
            a["start"].as_f64().unwrap_or(0.0),
            a["end"].as_f64().unwrap_or(0.0),
            a["fact"].as_str().unwrap_or(""),
        );
        let kb = (
            b["start"].as_f64().unwrap_or(0.0),
            b["end"].as_f64().unwrap_or(0.0),
            b["fact"].as_str().unwrap_or(""),
        );
        ka.0.partial_cmp(&kb.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(ka.1.partial_cmp(&kb.1).unwrap_or(std::cmp::Ordering::Equal))
            .then(ka.2.cmp(kb.2))
    });
}

pub fn deduplicate_events(
    mut events: Vec<Map<String, Value>>,
) -> Result<Vec<Map<String, Value>>, py::PyErr> {
    ordena(&mut events);
    let mut result: Vec<Map<String, Value>> = Vec::new();
    for event in events {
        let start = event["start"].as_f64().unwrap_or(0.0);
        let end = event["end"].as_f64().unwrap_or(0.0);
        let fact = event["fact"].as_str().unwrap_or("").to_string();
        let normalized = clean_fact(&fact);
        let mut dup: Option<usize> = None;
        for (index, previous) in result.iter().enumerate() {
            let ps = previous["start"].as_f64().unwrap_or(0.0);
            let pe = previous["end"].as_f64().unwrap_or(0.0);
            let overlap = pe.min(end) - ps.max(start);
            let close = (start - ps).abs() <= 1.0;
            let pnorm = clean_fact(previous["fact"].as_str().unwrap_or(""));
            let similar = crate::difflib::ratio(&normalized, &pnorm) >= 0.86;
            if similar && (overlap >= 0.0 || close) {
                dup = Some(index);
                break;
            }
        }
        match dup {
            None => result.push(event),
            Some(i) => {
                let previous = &mut result[i];
                let ps = previous["start"].as_f64().unwrap_or(0.0);
                let pe = previous["end"].as_f64().unwrap_or(0.0);
                let pfact = previous["fact"].as_str().unwrap_or("").to_string();
                let mut novo: Map<String, Value> = Map::new();
                novo.insert("start".to_string(), py::saida_float(ps.min(start)));
                novo.insert("end".to_string(), py::saida_float(pe.max(end)));
                let escolhido = if pfact.chars().count() >= fact.chars().count() {
                    pfact
                } else {
                    fact
                };
                novo.insert("fact".to_string(), Value::String(escolhido));
                result[i] = novo;
            }
        }
    }
    result.sort_by(|a, b| {
        let x = a["start"].as_f64().unwrap_or(0.0);
        let y = b["start"].as_f64().unwrap_or(0.0);
        x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal).then(
            a["end"]
                .as_f64()
                .unwrap_or(0.0)
                .partial_cmp(&b["end"].as_f64().unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });
    Ok(result)
}

pub fn unique_text(values: &[String]) -> Vec<String> {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut result = Vec::new();
    for value in values {
        let cleaned = py::strip(value).to_string();
        // casefold: to_lowercase mais ß -> ss
        let mut key = String::new();
        for ch in cleaned.to_lowercase().chars() {
            match ch {
                '\u{00DF}' => key.push_str("ss"),
                '\u{FB00}' => key.push_str("ff"),
                '\u{FB01}' => key.push_str("fi"),
                '\u{FB02}' => key.push_str("fl"),
                '\u{FB03}' => key.push_str("ffi"),
                '\u{FB04}' => key.push_str("ffl"),
                '\u{0149}' => key.push_str("\u{02BC}n"),
                '\u{1E9E}' => key.push_str("ss"),
                _ => key.push(ch),
            }
        }
        if !cleaned.is_empty() && !seen.contains(&key) {
            seen.insert(key);
            result.push(cleaned);
        }
    }
    result
}

/// `extract_json` de shared/api_omni.py: tira cercas de código, recorta do primeiro `{`/`[` ao
/// último `}`/`]`, tenta de novo sem vírgulas finais. O json5 opcional não existe no original
/// gravado, então a última tentativa sempre falha com a mensagem do ImportError.
fn extract_json(text: &str) -> Result<Value, py::PyErr> {
    if py::strip(text).is_empty() {
        return Err(py::err(
            "ValueError",
            "cannot parse JSON from an empty string",
        ));
    }
    let cerca = regex::Regex::new(r"(?s)```(?:json)?\s*\n?(.*?)```").expect("regex fixa");
    let mut raw: String = match cerca.captures(text) {
        Some(c) => py::strip(c.get(1).map_or("", |m| m.as_str())).to_string(),
        None => py::strip(text).to_string(),
    };
    let starts: Vec<usize> = [raw.find('{'), raw.find('[')]
        .into_iter()
        .flatten()
        .collect();
    if let Some(&start) = starts.iter().min() {
        let end = [raw.rfind('}'), raw.rfind(']')].into_iter().flatten().max();
        if let Some(end) = end {
            if end > start {
                raw = raw[start..=end].to_string();
            }
        }
    }
    if let Ok(v) = serde_json::from_str::<Value>(&raw) {
        return Ok(v);
    }
    let virgulas = regex::Regex::new(r",(\s*[}\]])").expect("regex fixa");
    let reparado = virgulas.replace_all(&raw, "$1");
    if let Ok(v) = serde_json::from_str::<Value>(&reparado) {
        return Ok(v);
    }
    Err(py::err(
        "ValueError",
        "could not parse JSON from model output: No module named 'json5'",
    ))
}
