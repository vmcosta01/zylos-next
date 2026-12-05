//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

fn precisa_numero(d: &Map<String, Value>, k: &str) -> Result<Value, PyErr> {
    match d.get(k) {
        None => Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: format!("{} precisa ser número", k),
        }),
        Some(v) => {
            if e_num(v) {
                Ok(v.clone())
            } else {
                Err(PyErr {
                    tipo: "EntradaInvalidaError".to_string(),
                    mensagem: format!("{} precisa ser número", k),
                })
            }
        }
    }
}

fn precisa_inteiro(d: &Map<String, Value>, k: &str) -> Result<i128, PyErr> {
    match d.get(k) {
        None => Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: format!("{} precisa ser inteiro", k),
        }),
        Some(v) => {
            if e_int(v) {
                Ok(v.as_i64().unwrap() as i128)
            } else {
                Err(PyErr {
                    tipo: "EntradaInvalidaError".to_string(),
                    mensagem: format!("{} precisa ser inteiro", k),
                })
            }
        }
    }
}

pub fn compute_dynamic_fps(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let duration = como_f64(&precisa_numero(d, "duration")?).unwrap();
    let native_fps = como_f64(&precisa_numero(d, "native_fps")?).unwrap();
    let min_frames = precisa_inteiro(d, "min_frames")?;
    let max_frames = precisa_inteiro(d, "max_frames")?;
    let default_fps = como_f64(&precisa_numero(d, "default_fps")?).unwrap();

    // nframes = int(duration * default_fps)
    let nframes0 = int_de_float(duration * default_fps)?;
    // max(min_frames, min(max_frames, nframes)): o min de dentro vem primeiro.
    let mut nframes = min_frames.max(max_frames.min(nframes0));
    if duration > 0.0 && native_fps > 0.0 {
        let limite = (duration * native_fps).ceil();
        // min(nframes, math.ceil(...)); ceil de float não finito vira int enorme, mas
        // math.ceil(inf) levanta OverflowError no Python — int_de_float cobre via comparação
        if limite.is_finite() {
            let limite_i = limite as i128;
            if limite_i < nframes {
                nframes = limite_i;
            }
        } else if limite.is_nan() {
            return Err(PyErr {
                tipo: "ValueError".to_string(),
                mensagem: "cannot convert float NaN to integer".to_string(),
            });
        }
        // +inf: math.ceil(inf) → OverflowError no Python só ao converter para int;
        // aqui min(nframes, inf) não reduz nframes, então não há conversão: nada a fazer.
    }
    let fps = if duration > 0.0 {
        div_f(nframes as f64, duration)?
    } else {
        default_fps
    };
    Ok(json!([saida_float(fps), nframes]))
}

pub fn parse_time(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let v = match d.get("valor") {
        None => Value::Null,
        Some(v) => v.clone(),
    };
    // Checagem do adaptador
    let e_bool = matches!(v, Value::Bool(_));
    let ok = matches!(v, Value::Null | Value::Number(_) | Value::String(_));
    if e_bool || !ok {
        return Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: "valor precisa ser número, texto ou null".to_string(),
        });
    }
    if v.is_null() {
        return Ok(Value::Null);
    }
    if e_num(&v) {
        return Ok(saida_float(como_f64(&v).unwrap()));
    }
    let s0 = v.as_str().unwrap();
    let mut s = strip(s0).to_string();
    if s.ends_with('s') {
        s = strip(&s[..s.len() - 1]).to_string();
    }
    if !s.contains(':') {
        return Ok(saida_float(float_de_str(&s)?));
    }
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() > 3 {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: format!("invalid timestamp: {}", repr_valor(&v)),
        });
    }
    let mut seconds = 0.0f64;
    for p in parts {
        seconds = seconds * 60.0 + float_de_str(p)?;
    }
    Ok(saida_float(seconds))
}

pub fn format_timestamp(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let seconds_v = precisa_numero(d, "seconds")?;
    let max_seconds_v = precisa_numero(d, "max_seconds")?;
    let seconds = como_f64(&seconds_v).unwrap();
    let max_seconds = como_f64(&max_seconds_v).unwrap();

    let seconds = round_casas(seconds, 1);
    let resultado: String;
    if max_seconds >= 3600.0 {
        let h = floordiv_f(seconds, 3600.0)?;
        let h_i = int_de_float(h)?;
        let resto = mod_f(seconds, 3600.0)?;
        let m = floordiv_f(resto, 60.0)?;
        let m_i = int_de_float(m)?;
        let s = mod_f(resto, 60.0)?;
        resultado = format!(
            "{}:{}:{}",
            fmt_d_zeros(h_i, 1),
            fmt_d_zeros(m_i, 2),
            fmt_f_zeros(s, 4, 1)
        );
    } else if max_seconds >= 60.0 {
        let m = floordiv_f(seconds, 60.0)?;
        let m_i = int_de_float(m)?;
        let s = mod_f(seconds, 60.0)?;
        resultado = format!("{}:{}", fmt_d_zeros(m_i, 1), fmt_f_zeros(s, 4, 1));
    } else {
        resultado = format!("{}s", fmt_f(seconds, 1));
    }
    Ok(Value::String(resultado))
}
