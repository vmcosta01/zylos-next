//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

const MAX_BODY_BYTES: usize = 5 * 1024 * 1024;
const DEFAULT_TIMEOUT: f64 = 10.0;
const MAX_TIMEOUT: f64 = 600.0;
const DEFAULT_BASE_PATH: &str = "/mhs/v1";

fn entrada_invalida(msg: impl Into<String>) -> PyErr {
    PyErr {
        tipo: "EntradaInvalidaError".to_string(),
        mensagem: msg.into(),
    }
}

fn texto(d: &Map<String, Value>, k: &str) -> Result<String, PyErr> {
    match d.get(k) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(entrada_invalida(format!("{} precisa ser texto", k))),
    }
}

// ---------------------------------------------------------------- segment (http_client.py)

/// urllib.parse.quote(value, safe="")
fn quote_seguro(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push_str(&format!("{:02X}", b));
        }
    }
    out
}

pub fn segment(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let valor = texto(d, "valor")?;
    Ok(json!(quote_seguro(&valor)))
}

// ---------------------------------------------------------------- to_content_blocks (protocol.py)

fn texto_bloco(msg: &str) -> Value {
    json!({"type": "text", "text": msg})
}

fn como_str(v: Option<&Value>, default: &str) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        _ => default.to_string(),
    }
}

fn renderizar_valor(entry: &Map<String, Value>) -> String {
    let name = como_str(entry.get("name"), "value");
    let unit = como_str(entry.get("unit"), "");
    let rendered = format!("{} = {}", name, str_valor(entry.get("value").unwrap_or(&Value::Null)));
    if !unit.is_empty() {
        format!("{} {}", rendered, unit).trim_end().to_string()
    } else {
        rendered
    }
}

fn renderizar_imagem(entry: &Map<String, Value>, where_: &str) -> Value {
    let mut mime = como_str(entry.get("mimeType"), "image/jpeg");
    if !mime.starts_with("image/") {
        mime = "image/jpeg".to_string();
    }
    let _ = mime; // data/path vindos de JSON nunca viram bloco de imagem real

    match entry.get("data") {
        Some(v) if !v.is_null() => {
            // JSON nunca produz bytes: qualquer data não nulo falha.
            return texto_bloco(&format!(
                "[{} sent an image block whose data is not non-empty binary bytes]",
                where_
            ));
        }
        _ => {}
    }

    match entry.get("path") {
        Some(Value::String(p)) if !p.is_empty() => {
            // O plugin nunca vê arquivos: todo path não vazio é invisível ao host.
            texto_bloco(&format!(
                "[{} referenced image path {}, which this host cannot see]",
                where_,
                repr_str(p)
            ))
        }
        _ => texto_bloco(&format!(
            "[{} sent an image block with neither 'data' nor 'path']",
            where_
        )),
    }
}

pub fn to_content_blocks(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let raw = d.get("raw").cloned().unwrap_or(Value::Null);
    let where_ = texto(d, "where")?;

    if raw.is_null() {
        return Ok(json!([]));
    }
    if !raw.is_array() {
        return Err(PyErr {
            tipo: "qwen_mm_plugins_mhs.protocol.ProtocolError".to_string(),
            mensagem: format!(
                "{} returned 'blocks' as {}, expected a list",
                where_,
                nome_tipo(&raw)
            ),
        });
    }

    let mut out: Vec<Value> = Vec::new();
    for entry in raw.as_array().unwrap() {
        if !entry.is_object() {
            out.push(texto_bloco(&str_valor(entry)));
            continue;
        }
        let m = entry.as_object().unwrap();
        let kind = m.get("type");
        if kind == Some(&Value::String("text".to_string())) {
            out.push(texto_bloco(&como_str(m.get("text"), "")));
        } else if kind == Some(&Value::String("value".to_string())) {
            out.push(texto_bloco(&renderizar_valor(m)));
        } else if kind == Some(&Value::String("image".to_string())) {
            out.push(renderizar_imagem(m, &where_));
        } else {
            let k = kind.cloned().unwrap_or(Value::Null);
            out.push(texto_bloco(&format!(
                "[unrecognized block type {}] {}",
                repr_valor(&k),
                repr_valor(entry)
            )));
        }
    }
    Ok(Value::Array(out))
}

// ---------------------------------------------------------------- parse_adapter (config.py)

fn config_error(msg: impl Into<String>) -> PyErr {
    PyErr {
        tipo: "qwen_mm_plugins_mhs.config.ConfigError".to_string(),
        mensagem: msg.into(),
    }
}

fn exigir(cond: bool, msg: impl Into<String>) -> Result<(), PyErr> {
    if cond {
        Ok(())
    } else {
        Err(config_error(msg))
    }
}

/// urlsplit simplificado: (scheme, netloc).
/// Remove \t \r \n de dentro da URL e espaços ASCII das pontas.
fn urlsplit(url: &str) -> (String, String) {
    let limpa: String = url
        .chars()
        .filter(|c| *c != '\t' && *c != '\r' && *c != '\n')
        .collect();
    let limpa = limpa.trim_matches(' ');

    let (scheme, rest): (String, &str) = match limpa.find(':') {
        Some(i) if esquema_valido(&limpa[..i]) => (limpa[..i].to_lowercase(), &limpa[i + 1..]),
        _ => (String::new(), limpa),
    };

    let netloc = if let Some(r) = rest.strip_prefix("//") {
        let end = r
            .find(|c| c == '/' || c == '?' || c == '#')
            .unwrap_or(r.len());
        r[..end].to_string()
    } else {
        String::new()
    };
    (scheme, netloc)
}

fn esquema_valido(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    s.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
}

fn parse_auth(auth: &Value, where_: &str) -> Result<Option<String>, PyErr> {
    if auth.is_null() {
        return Ok(None);
    }
    exigir(
        auth.is_object(),
        format!("{}.auth must be an object, got {}", where_, nome_tipo(auth)),
    )?;
    let a = auth.as_object().unwrap();
    let kind = a.get("type").cloned().unwrap_or(json!("bearer"));
    exigir(
        kind == json!("bearer"),
        format!(
            "{}.auth.type must be \"bearer\", got {}",
            where_,
            repr_valor(&kind)
        ),
    )?;
    let token_env = a.get("token_env");
    exigir(
        matches!(token_env, Some(Value::String(s)) if strip(s) != ""),
        format!(
            "{}.auth.token_env must name the environment variable holding the token (the token itself must not be stored in this file)",
            where_
        ),
    )?;
    let s = match token_env {
        Some(Value::String(s)) => s,
        _ => unreachable!(),
    };
    Ok(Some(strip(s).to_string()))
}

pub fn parse_adapter(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let index = match d.get("index") {
        Some(v) if e_int(v) => como_i128(v).unwrap(),
        _ => return Err(entrada_invalida("index precisa ser inteiro")),
    };
    let raw = d.get("raw").cloned().unwrap_or(Value::Null);
    let where_ = format!("adapters[{}]", index);

    exigir(
        raw.is_object(),
        format!("{} must be an object, got {}", where_, nome_tipo(&raw)),
    )?;
    let m = raw.as_object().unwrap();

    // name
    let name_raw = m.get("name");
    exigir(
        matches!(name_raw, Some(Value::String(s)) if strip(s) != ""),
        format!("{}.name must be a non-empty string", where_),
    )?;
    let name = strip(name_raw.unwrap().as_str().unwrap()).to_string();
    exigir(
        !name.contains('/'),
        format!("{}.name {} must not contain '/'", where_, repr_str(&name)),
    )?;

    // url
    let url_raw = m.get("url");
    exigir(
        matches!(url_raw, Some(Value::String(s)) if strip(s) != ""),
        format!("{}.url must be a non-empty string", where_),
    )?;
    let url_val = url_raw.unwrap().as_str().unwrap();
    let url = strip(url_val).trim_end_matches('/').to_string();
    let (scheme, netloc) = urlsplit(&url);
    exigir(
        scheme == "http" || scheme == "https",
        format!(
            "{}.url must be http:// or https://, got {}",
            where_,
            repr_valor(url_raw.unwrap())
        ),
    )?;
    exigir(
        !netloc.is_empty(),
        format!("{}.url has no host: {}", where_, repr_valor(url_raw.unwrap())),
    )?;

    // timeout
    let timeout_raw = m.get("timeout").cloned().unwrap_or(json!(DEFAULT_TIMEOUT));
    let timeout_ok = e_num(&timeout_raw)
        && matches!(como_f64(&timeout_raw), Some(x) if x > 0.0 && x <= MAX_TIMEOUT);
    exigir(
        timeout_ok,
        format!(
            "{}.timeout must be a number in (0, {}], got {}",
            where_,
            repr_float(MAX_TIMEOUT),
            repr_valor(&timeout_raw)
        ),
    )?;
    let timeout = como_f64(&timeout_raw).unwrap();

    // base_path
    let base_raw = m.get("base_path").cloned().unwrap_or(json!(DEFAULT_BASE_PATH));
    exigir(
        base_raw.is_string(),
        format!(
            "{}.base_path must be a string, got {}",
            where_,
            repr_valor(&base_raw)
        ),
    )?;
    let base_str = base_raw.as_str().unwrap();
    let trimmed = strip(base_str).trim_matches('/').to_string();
    let base_path = if trimmed.is_empty() {
        String::new()
    } else {
        format!("/{}", trimmed)
    };

    // auth
    let token_env = parse_auth(m.get("auth").unwrap_or(&Value::Null), &where_)?;

    let mut out = Map::new();
    out.insert("name".to_string(), json!(name));
    out.insert("url".to_string(), json!(url));
    out.insert("timeout".to_string(), json!(timeout));
    out.insert("base_path".to_string(), json!(base_path));
    out.insert(
        "token_env".to_string(),
        match token_env {
            Some(t) => json!(t),
            None => Value::Null,
        },
    );
    Ok(Value::Object(out))
}
