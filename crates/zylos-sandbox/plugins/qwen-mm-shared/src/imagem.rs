//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

const TOKEN_SIZE: i128 = 32;
const DEFAULT_BUDGET: &str = "normal";

fn inteiro(d: &Map<String, Value>, k: &str) -> Result<i128, PyErr> {
    let v = d.get(k);
    match v {
        Some(v) if e_intlike(v) && !v.is_boolean() => Ok(como_i128(v).unwrap()),
        _ => Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: format!("{} precisa ser inteiro", k),
        }),
    }
}

fn texto(d: &Map<String, Value>, k: &str) -> Result<String, PyErr> {
    match d.get(k) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: format!("{} precisa ser texto", k),
        }),
    }
}

fn sqrt_dominio(x: f64) -> Result<f64, PyErr> {
    if x < 0.0 {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: "math domain error".to_string(),
        });
    }
    Ok(x.sqrt())
}

pub fn smart_resize(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let height = inteiro(d, "height")?;
    let width = inteiro(d, "width")?;
    let min_pixels = inteiro(d, "min_pixels")?;
    let max_pixels_in = inteiro(d, "max_pixels")?;
    let factor = match d.get("factor") {
        Some(_) => inteiro(d, "factor")?,
        None => TOKEN_SIZE,
    };

    let mut max_pixels = max_pixels_in;
    if min_pixels > max_pixels {
        max_pixels = min_pixels;
    }
    if factor <= 0 {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: "factor must be positive".to_string(),
        });
    }
    if max_pixels < factor * factor {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: "max_pixels must fit at least one patch".to_string(),
        });
    }

    let rf = height as f64 / factor as f64;
    let mut h_bar = std::cmp::max(factor, round_par(rf)? * factor);
    let rw = width as f64 / factor as f64;
    let mut w_bar = std::cmp::max(factor, round_par(rw)? * factor);

    if h_bar.checked_mul(w_bar).unwrap_or(i128::MAX) < min_pixels {
        let area = height.checked_mul(width).unwrap_or(i128::MAX);
        if area == 0 {
            return Err(PyErr {
                tipo: "ZeroDivisionError".to_string(),
                mensagem: "division by zero".to_string(),
            });
        }
        let beta = sqrt_dominio(min_pixels as f64 / area as f64)?;
        let hb = (height as f64 * beta / factor as f64).ceil() as i128;
        let wb = (width as f64 * beta / factor as f64).ceil() as i128;
        h_bar = hb * factor;
        w_bar = wb * factor;
    }
    if h_bar.checked_mul(w_bar).unwrap_or(i128::MAX) > max_pixels {
        let area = height.checked_mul(width).unwrap_or(i128::MAX);
        let beta = sqrt_dominio(area as f64 / max_pixels as f64)?;
        let hb = (height as f64 / beta / factor as f64).floor() as i128;
        let wb = (width as f64 / beta / factor as f64).floor() as i128;
        h_bar = std::cmp::max(factor, hb * factor);
        w_bar = std::cmp::max(factor, wb * factor);
        if h_bar.checked_mul(w_bar).unwrap_or(i128::MAX) > max_pixels {
            if height <= width {
                w_bar = div_piso(max_pixels, h_bar * factor) * factor;
            } else {
                h_bar = div_piso(max_pixels, w_bar * factor) * factor;
            }
        }
    }
    Ok(json!([h_bar, w_bar]))
}

pub fn norm_to_pixel(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let bbox = match d.get("bbox") {
        Some(Value::Array(a))
            if a.iter().all(|x| e_intlike(x) && !x.is_boolean()) =>
        {
            a.iter()
                .map(|x| como_i128(x).unwrap())
                .collect::<Vec<i128>>()
        }
        _ => {
            return Err(PyErr {
                tipo: "EntradaInvalidaError".to_string(),
                mensagem: "bbox precisa ser lista de inteiros".to_string(),
            })
        }
    };
    let img_w = inteiro(d, "img_w")?;
    let img_h = inteiro(d, "img_h")?;
    if bbox.len() < 4 {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: format!(
                "not enough values to unpack (expected 4, got {})",
                bbox.len()
            ),
        });
    }
    if bbox.len() > 4 {
        return Err(PyErr {
            tipo: "ValueError".to_string(),
            mensagem: "too many values to unpack (expected 4)".to_string(),
        });
    }
    let nx1 = bbox[0] as f64 / 1000.0 * img_w as f64;
    let ny1 = bbox[1] as f64 / 1000.0 * img_h as f64;
    let nx2 = bbox[2] as f64 / 1000.0 * img_w as f64;
    let ny2 = bbox[3] as f64 / 1000.0 * img_h as f64;
    let x1 = round_par(nx1)?;
    let y1 = round_par(ny1)?;
    let x2 = round_par(nx2)?;
    let y2 = round_par(ny2)?;
    Ok(json!([x1, y1, x2, y2]))
}

fn budget_tokens(tipo: &str) -> Vec<(&'static str, i128)> {
    if tipo == "imagem" {
        vec![("small", 256), ("normal", 1024), ("large", 2048)]
    } else {
        vec![("small", 80), ("normal", 256), ("large", 1024)]
    }
}

pub fn budget_to_pixels(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let tipo = texto(d, "tipo")?;
    if tipo != "imagem" && tipo != "video" {
        return Err(PyErr {
            tipo: "EntradaInvalidaError".to_string(),
            mensagem: "tipo precisa ser imagem ou video".to_string(),
        });
    }
    let budget = texto(d, "budget")?;
    let mapa = budget_tokens(&tipo);
    let tokens = mapa
        .iter()
        .find(|(k, _)| *k == budget)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| {
            mapa.iter()
                .find(|(k, _)| *k == DEFAULT_BUDGET)
                .map(|(_, v)| *v)
                .unwrap()
        });
    Ok(json!(tokens * TOKEN_SIZE * TOKEN_SIZE))
}

/// Divisão inteira com piso, como o `//` do Python (Rust trunca em direção a zero).
fn div_piso(a: i128, b: i128) -> i128 {
    let q = a / b;
    if (a % b != 0) && ((a < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}
