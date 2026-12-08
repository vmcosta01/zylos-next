//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::py::*;
use serde_json::{Map, Value};

/// `str.splitlines()` do CPython: quebra em \n, \r, \r\n, \v, \f, \x1c-\x1e, \x85, U+2028, U+2029.
fn splitlines_py(s: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\n' => {
                lines.push(std::mem::take(&mut cur));
            }
            '\r' => {
                if it.peek() == Some(&'\n') {
                    it.next();
                }
                lines.push(std::mem::take(&mut cur));
            }
            '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}' => {
                lines.push(std::mem::take(&mut cur));
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Simula o subprocess: devolve Err(exceção) se `falha`, senão (stdout, stderr).
pub fn rodar_driver(d: &Map<String, Value>) -> Result<(Value, String), PyErr> {
    if let Some(Value::String(f)) = d.get("falha") {
        return Err(err("RuntimeError", f.clone()));
    }
    let stdout = match d.get("medicao") {
        None => Value::String(String::new()),
        // None chega ao script: cada check decide (`.strip()` falha, `or ""` não).
        Some(v) => v.clone(),
    };
    let stderr = match d.get("stderr") {
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    Ok((stdout, stderr))
}

/// O laço `for line in reversed(stdout.strip().splitlines())` + json.loads de cada check.
pub fn achar_payload(stdout: &str) -> Option<Value> {
    let stripped = strip(stdout);
    for line in splitlines_py(&stripped).into_iter().rev() {
        let line = strip(&line);
        if line.starts_with('{') {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                return Some(v);
            }
        }
    }
    None
}
