//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

fn entrada_invalida(msg: impl Into<String>) -> PyErr {
    err("EntradaInvalidaError", msg)
}

fn protocol_error(msg: impl Into<String>) -> PyErr {
    err("qwen_mm_plugins_mhs.protocol.ProtocolError", msg)
}

fn texto(d: &Map<String, Value>, k: &str) -> Result<String, PyErr> {
    match d.get(k) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(entrada_invalida(format!("{} precisa ser texto", k))),
    }
}

fn as_str(value: &Value, default: &str) -> String {
    match value {
        Value::String(s) => s.clone(),
        _ => default.to_string(),
    }
}

fn tags_of(raw: &Map<String, Value>) -> Value {
    match raw.get("tags") {
        Some(Value::Array(a)) => {
            Value::Array(a.iter().filter(|t| t.is_string()).cloned().collect())
        }
        _ => Value::Array(Vec::new()),
    }
}

fn normalize_capabilities(raw: &Value) -> Value {
    let arr = match raw {
        Value::Array(a) => a,
        _ => return Value::Array(Vec::new()),
    };
    let mut out: Vec<Value> = Vec::new();
    for entry in arr {
        // A bare string is allowed as shorthand for a read/write capability with no description.
        if let Value::String(s) = entry {
            let t = strip(s);
            if !t.is_empty() {
                let mut m = Map::new();
                m.insert("name".into(), json!(t));
                m.insert("direction".into(), json!("both"));
                m.insert("description".into(), json!(""));
                m.insert("unit".into(), json!(""));
                m.insert("value_type".into(), json!(""));
                m.insert("params".into(), json!({}));
                m.insert("requires_confirm".into(), json!(false));
                out.push(Value::Object(m));
                continue;
            }
        }
        let obj = match entry {
            Value::Object(o) => o,
            _ => continue,
        };
        let name = match obj.get("name") {
            Some(Value::String(s)) => s,
            _ => continue,
        };
        let stripped = strip(name);
        if stripped.is_empty() {
            continue;
        }
        let direction = match obj.get("direction") {
            Some(Value::String(s)) if s == "read" || s == "write" || s == "both" => {
                Value::String(s.clone())
            }
            _ => json!("both"),
        };
        let mut m = Map::new();
        m.insert("name".into(), json!(stripped));
        m.insert("direction".into(), direction);
        m.insert("description".into(), json!(as_str(obj.get("description").unwrap_or(&Value::Null), "")));
        m.insert("unit".into(), json!(as_str(obj.get("unit").unwrap_or(&Value::Null), "")));
        m.insert("value_type".into(), json!(as_str(obj.get("value_type").unwrap_or(&Value::Null), "")));
        m.insert(
            "params".into(),
            match obj.get("params") {
                Some(p @ Value::Object(_)) => p.clone(),
                _ => json!({}),
            },
        );
        m.insert(
            "requires_confirm".into(),
            json!(matches!(obj.get("requires_confirm"), Some(Value::Bool(true)))),
        );
        out.push(Value::Object(m));
    }
    Value::Array(out)
}

fn as_number(value: &Value) -> Value {
    match value {
        v if e_num(v) => {
            let x = como_f64(v).unwrap();
            serde_json::Number::from_f64(x)
                .map(Value::Number)
                .unwrap_or(Value::Null)
        }
        _ => Value::Null,
    }
}

fn normalize_limits(raw: &Value) -> Value {
    let arr = match raw {
        Value::Array(a) => a,
        _ => return Value::Array(Vec::new()),
    };
    let mut out: Vec<Value> = Vec::new();
    for entry in arr {
        let obj = match entry {
            Value::Object(o) => o,
            _ => continue,
        };
        let parameter = match obj.get("parameter") {
            Some(Value::String(s)) => strip(s),
            _ => continue,
        };
        if parameter.is_empty() {
            continue;
        }
        let mut m = Map::new();
        m.insert("parameter".into(), json!(parameter));
        m.insert("min".into(), as_number(obj.get("min").unwrap_or(&Value::Null)));
        m.insert("max".into(), as_number(obj.get("max").unwrap_or(&Value::Null)));
        m.insert("unit".into(), json!(as_str(obj.get("unit").unwrap_or(&Value::Null), "")));
        m.insert(
            "description".into(),
            json!(as_str(obj.get("description").unwrap_or(&Value::Null), "")),
        );
        // Absent means hard: a limit whose strictness the adapter forgot to state is the one
        // you least want to treat as advisory.
        m.insert("hard".into(), json!(!matches!(obj.get("hard"), Some(Value::Bool(false)))));
        out.push(Value::Object(m));
    }
    Value::Array(out)
}

/// format_number(value: float) -> str
fn format_number_str(v: &Value) -> String {
    if e_int(v) {
        return str_valor(v);
    }
    let x = como_f64(v).unwrap_or(f64::NAN);
    // value == int(value)
    if x == x.trunc() && x.is_finite() && x.abs() < 1e19 {
        return format!("{}", x.trunc() as i128);
    }
    if x == x.trunc() && x.is_finite() {
        // int grande: o mesmo dígito exato de int(x)
        return format!("{:.0}", x);
    }
    repr_float(x)
}

fn capability_names(meta: &Map<String, Value>) -> Vec<String> {
    match meta.get("capabilities") {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|c| c.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
            .collect(),
        _ => Vec::new(),
    }
}

fn find<'a>(meta: &'a Map<String, Value>, capability: &str) -> Option<&'a Map<String, Value>> {
    if let Some(Value::Array(a)) = meta.get("capabilities") {
        for entry in a {
            if let Some(o) = entry.as_object() {
                if o.get("name").and_then(|n| n.as_str()) == Some(capability) {
                    return Some(o);
                }
            }
        }
    }
    None
}

fn unknown_capability(meta: &Map<String, Value>, capability: &str) -> String {
    let known = capability_names(meta);
    let available = if known.is_empty() {
        "none reported".to_string()
    } else {
        known.join(", ")
    };
    format!(
        "{} has no capability {}. Available: {}.",
        str_valor(meta.get("device_id").unwrap_or(&Value::Null)),
        repr_str(capability),
        available
    )
}

fn limit_breach(limit: &Map<String, Value>, params: &Map<String, Value>) -> Option<String> {
    let name = match limit.get("parameter").and_then(|p| p.as_str()) {
        Some(n) => n,
        None => return None,
    };
    let value = match params.get(name) {
        Some(v) => v,
        None => return None,
    };
    if !e_num(value) {
        return None;
    }
    let unit_field = match limit.get("unit").and_then(|u| u.as_str()) {
        Some(u) if !u.is_empty() => format!(" {}", u),
        _ => String::new(),
    };
    let low = limit.get("min").and_then(como_f64);
    let high = limit.get("max").and_then(como_f64);
    let v = como_f64(value).unwrap();
    let value_str = str_valor(value);
    if let Some(l) = low {
        if v < l {
            return Some(format!(
                "{}={}{} is below the declared minimum {}{}.",
                name,
                value_str,
                unit_field,
                format_number_str(limit.get("min").unwrap_or(&Value::Null)),
                unit_field
            ));
        }
    }
    if let Some(h) = high {
        if v > h {
            return Some(format!(
                "{}={}{} is above the declared maximum {}{}.",
                name,
                value_str,
                unit_field,
                format_number_str(limit.get("max").unwrap_or(&Value::Null)),
                unit_field
            ));
        }
    }
    None
}

pub fn normalize_device_summary(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let adapter_name = texto(d, "adapter")?;
    let raw = match d.get("raw") {
        Some(Value::Object(o)) => o,
        _ => return Ok(Value::Null),
    };
    let device_id = match raw.get("device_id") {
        Some(Value::String(s)) => s,
        _ => return Ok(Value::Null),
    };
    let device_id = strip(device_id);
    if device_id.is_empty() {
        return Ok(Value::Null);
    }
    let capabilities = raw.get("capabilities").cloned().unwrap_or(Value::Null);
    let mut out = Map::new();
    out.insert("device_id".into(), json!(format!("{}/{}", adapter_name, device_id)));
    out.insert("adapter".into(), json!(adapter_name));
    out.insert("adapter_device_id".into(), json!(device_id));
    out.insert(
        "device_type".into(),
        json!(as_str(raw.get("device_type").unwrap_or(&Value::Null), "unknown")),
    );
    out.insert("state".into(), json!(as_str(raw.get("state").unwrap_or(&Value::Null), "unknown")));
    out.insert("summary".into(), json!(as_str(raw.get("summary").unwrap_or(&Value::Null), "")));
    out.insert("tags".into(), tags_of(raw));
    out.insert(
        "capabilities".into(),
        match &capabilities {
            Value::Array(a) => Value::Array(a.iter().filter(|c| c.is_string()).cloned().collect()),
            _ => Value::Array(Vec::new()),
        },
    );
    Ok(Value::Object(out))
}

pub fn normalize_meta(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let qualified_id = texto(d, "id")?;
    let raw = match d.get("raw") {
        Some(Value::Object(o)) => o,
        _ => {
            return Err(protocol_error(format!(
                "metadata for {} is not a map",
                qualified_id
            )))
        }
    };
    let mut out = Map::new();
    out.insert("device_id".into(), json!(qualified_id));
    out.insert(
        "device_type".into(),
        json!(as_str(raw.get("device_type").unwrap_or(&Value::Null), "unknown")),
    );
    out.insert(
        "manufacturer".into(),
        json!(as_str(raw.get("manufacturer").unwrap_or(&Value::Null), "")),
    );
    out.insert("model".into(), json!(as_str(raw.get("model").unwrap_or(&Value::Null), "")));
    out.insert(
        "serial_number".into(),
        json!(as_str(raw.get("serial_number").unwrap_or(&Value::Null), "")),
    );
    out.insert("firmware".into(), json!(as_str(raw.get("firmware").unwrap_or(&Value::Null), "")));
    out.insert("location".into(), json!(as_str(raw.get("location").unwrap_or(&Value::Null), "")));
    out.insert(
        "description".into(),
        json!(as_str(raw.get("description").unwrap_or(&Value::Null), "")),
    );
    out.insert(
        "documentation_url".into(),
        json!(as_str(raw.get("documentation_url").unwrap_or(&Value::Null), "")),
    );
    out.insert("state".into(), json!(as_str(raw.get("state").unwrap_or(&Value::Null), "unknown")));
    out.insert("tags".into(), tags_of(raw));
    out.insert("capabilities".into(), normalize_capabilities(raw.get("capabilities").unwrap_or(&Value::Null)));
    out.insert("safety_limits".into(), normalize_limits(raw.get("safety_limits").unwrap_or(&Value::Null)));
    Ok(Value::Object(out))
}

pub fn check_read(d: &Map<String, Value>) -> Result<Value, PyErr> {
    // O adaptador passa `meta` por normalize_meta: mesma função, com a chave `meta` no lugar de `raw`.
    let mut com_raw = d.clone();
    com_raw.insert("raw".into(), d.get("meta").cloned().unwrap_or(Value::Null));
    if d.get("meta").is_none() {
        com_raw.remove("raw");
    }
    let meta_v = normalize_meta(&com_raw)?;
    let meta = meta_v.as_object().unwrap();
    let capability = texto(d, "capability")?;
    let entry = match find(meta, &capability) {
        Some(e) => e,
        None => return Ok(json!(unknown_capability(meta, &capability))),
    };
    let direction = entry.get("direction").and_then(|x| x.as_str()).unwrap_or("");
    if direction != "read" && direction != "both" {
        return Ok(json!(format!(
            "capability {} on {} is write-only",
            repr_str(&capability),
            str_valor(meta.get("device_id").unwrap_or(&Value::Null))
        )));
    }
    Ok(Value::Null)
}

pub fn check_write(d: &Map<String, Value>) -> Result<Value, PyErr> {
    // O adaptador passa `meta` por normalize_meta: mesma função, com a chave `meta` no lugar de `raw`.
    let mut com_raw = d.clone();
    com_raw.insert("raw".into(), d.get("meta").cloned().unwrap_or(Value::Null));
    if d.get("meta").is_none() {
        com_raw.remove("raw");
    }
    let meta_v = normalize_meta(&com_raw)?;
    let meta = meta_v.as_object().unwrap();
    let capability = texto(d, "capability")?;
    let params = match d.get("params") {
        Some(Value::Object(o)) => o,
        _ => return Err(entrada_invalida("params precisa ser objeto")),
    };
    let confirm = match d.get("confirm") {
        Some(Value::Bool(b)) => *b,
        _ => return Err(entrada_invalida("confirm precisa ser true ou false")),
    };
    let entry = match find(meta, &capability) {
        Some(e) => e,
        None => return Ok(json!(unknown_capability(meta, &capability))),
    };
    let direction = entry.get("direction").and_then(|x| x.as_str()).unwrap_or("");
    if direction != "write" && direction != "both" {
        return Ok(json!(format!(
            "capability {} on {} is read-only",
            repr_str(&capability),
            str_valor(meta.get("device_id").unwrap_or(&Value::Null))
        )));
    }

    if let Some(Value::Array(limits)) = meta.get("safety_limits") {
        for limit in limits {
            let l = match limit.as_object() {
                Some(l) => l,
                None => continue,
            };
            let breach = match limit_breach(l, params) {
                Some(b) => b,
                None => continue,
            };
            let hard = matches!(l.get("hard"), Some(Value::Bool(true)));
            if hard {
                return Ok(json!(format!(
                    "refused: {} This is a hard safety limit declared by the device and cannot be overridden. Read {} metadata for the permitted range.",
                    breach,
                    str_valor(meta.get("device_id").unwrap_or(&Value::Null))
                )));
            }
            if !confirm {
                return Ok(json!(format!(
                    "refused: {} This is a soft limit — pass confirm=true to proceed anyway, but only after checking with whoever operates this hardware.",
                    breach
                )));
            }
        }
    }

    let requires_confirm = matches!(entry.get("requires_confirm"), Some(Value::Bool(true)));
    if requires_confirm && !confirm {
        return Ok(json!(format!(
            "capability {} on {} is marked as requiring confirmation. Re-issue with confirm=true once you are sure this should happen to the physical device.",
            repr_str(&capability),
            str_valor(meta.get("device_id").unwrap_or(&Value::Null))
        )));
    }
    Ok(Value::Null)
}

pub fn command_accepted(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let payload = match d.get("payload") {
        Some(Value::Object(o)) => o,
        _ => return Err(entrada_invalida("payload precisa ser objeto")),
    };
    let where_ = texto(d, "where")?;
    match payload.get("ok") {
        Some(Value::Bool(b)) => Ok(json!(b)),
        _ => Err(protocol_error(format!(
            "{} response must contain a boolean 'ok'; command execution is unconfirmed. Check mhs_health_check before retrying.",
            where_
        ))),
    }
}

pub fn format_number(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let v = match d.get("valor") {
        Some(v) if !v.is_boolean() && e_num(v) => v,
        _ => return Err(entrada_invalida("valor precisa ser número")),
    };
    Ok(json!(format_number_str(v)))
}
