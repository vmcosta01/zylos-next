//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

const DEFAULT_MAX_PAGES: i128 = 20;

fn texto_de(d: &Map<String, Value>, k: &str) -> Result<String, PyErr> {
    match d.get(k) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: format!("{} precisa ser texto", k),
        }),
    }
}

pub fn parse_srt(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let text = texto_de(d, "texto")?;
    let re = regex::Regex::new(r"\n\s*\n").unwrap();
    let stripped = strip(&text);
    let blocks: Vec<&str> = re.split(stripped).collect();
    let mut entries: Vec<Value> = Vec::new();
    for block in blocks {
        let lines: Vec<&str> = block.strip().split('\n').collect();
        if lines.len() < 2 {
            continue;
        }
        let mut ts_line: Option<String> = None;
        let mut content_lines: Vec<String> = Vec::new();
        for line in lines {
            if line.contains("-->") {
                ts_line = Some(strip(line).to_string());
            } else if ts_line.is_some() {
                content_lines.push(strip(line).to_string());
            }
        }
        if let Some(ts) = ts_line {
            if !ts.is_empty() && !content_lines.is_empty() {
                entries.push(json!([ts, content_lines.join(" ")]));
            }
        }
    }
    Ok(Value::Array(entries))
}

pub fn parse_vtt(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let text = texto_de(d, "texto")?;
    let lines: Vec<&str> = text.split('\n').collect();
    let mut entries: Vec<Value> = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        if lines[i].contains("-->") {
            let ts = strip(lines[i]).to_string();
            let mut content_lines: Vec<String> = Vec::new();
            i += 1;
            while i < lines.len() && !strip(lines[i]).is_empty() {
                content_lines.push(strip(lines[i]).to_string());
                i += 1;
            }
            if !content_lines.is_empty() {
                entries.push(json!([ts, content_lines.join(" ")]));
            }
        } else {
            i += 1;
        }
    }
    Ok(Value::Array(entries))
}

pub fn parse_pages(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let pages_str = texto_de(d, "pages")?;
    let total_v = match d.get("total") {
        Some(v) => v,
        None => &Value::Null,
    };
    let total = if e_int(total_v) {
        como_i128(total_v).unwrap()
    } else {
        return Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: "total precisa ser inteiro".to_string(),
        });
    };
    let mut result: Vec<i128> = Vec::new();
    for part_raw in pages_str.split(',') {
        let part = strip(part_raw);
        if part.is_empty() {
            continue;
        }
        if part.contains('-') {
            let (start_s, end_s) = part.split_once('-').unwrap();
            let start_v = strip(start_s);
            let end_v = strip(end_s);
            let start_n = int_de_str(start_v)?;
            let end_n = int_de_str(end_v)?;
            let start = std::cmp::max(1, start_n);
            let end = std::cmp::min(total, end_n);
            let mut p = start - 1;
            while p < end {
                result.push(p);
                p += 1;
            }
        } else {
            let n = int_de_str(strip(part))?;
            let idx = n - 1;
            if 0 <= idx && idx < total {
                result.push(idx);
            }
        }
    }
    if !result.is_empty() {
        result.sort_unstable();
        result.dedup();
        return Ok(json!(result));
    }
    if !strip(&pages_str).is_empty() {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: format!(
                "no pages selected from {} (document has {} page(s))",
                repr_str(&pages_str),
                str_valor(total_v)
            ),
        });
    }
    let fim = std::cmp::min(total, DEFAULT_MAX_PAGES);
    let mut r: Vec<Value> = Vec::new();
    let mut p: i128 = 0;
    while p < fim {
        r.push(json!(p));
        p += 1;
    }
    Ok(Value::Array(r))
}
