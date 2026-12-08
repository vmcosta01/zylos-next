//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

const DEFAULT_NUM_SLICES: i128 = 3;
const MAX_SLICES: usize = 20;
const MAX_INTENSITY_SAMPLES: f64 = 1_000_000.0;

fn deduplicate(values: &[i128]) -> Vec<i128> {
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::with_capacity(values.len());
    for &v in values {
        if seen.insert(v) {
            result.push(v);
        }
    }
    result
}

fn uniform_interior_indices(axis_size: i128, count: i128) -> Vec<i128> {
    if count <= 0 {
        return Vec::new();
    }
    // np.linspace(0, axis_size - 1, count + 2): passo = delta / div; y = i * passo + início
    let div = (count + 1) as f64;
    let passo = (axis_size - 1) as f64 / div;
    let mut positions = Vec::with_capacity(count as usize);
    for i in 1..=(count as usize) {
        let pos = i as f64 * passo;
        // np.rint usa round-half-to-even
        let rounded = round_par(pos).unwrap_or(0);
        positions.push(rounded);
    }
    deduplicate(&positions)
}

pub fn resolve_slice_indices(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let axis_size_val = d.get("axis_size").ok_or_else(|| err("EntradaInvalidaError", "axis_size precisa ser inteiro"))?;
    if !e_int(axis_size_val) {
        return Err(err("EntradaInvalidaError", "axis_size precisa ser inteiro"));
    }
    let axis_size = como_i128(axis_size_val).unwrap();

    let opts_val = d.get("opts").ok_or_else(|| err("EntradaInvalidaError", "opts precisa ser objeto"))?;
    if !matches!(opts_val, Value::Object(_)) {
        return Err(err("EntradaInvalidaError", "opts precisa ser objeto"));
    }
    let opts = opts_val.as_object().unwrap();

    let requested_indices = opts.get("slice_indices").filter(|v| !v.is_null());
    let requested_positions = opts.get("slice_positions").filter(|v| !v.is_null());

    if requested_indices.is_some() && requested_positions.is_some() {
        return Err(err("ValueError", "slice_indices and slice_positions are mutually exclusive"));
    }

    if let Some(req_idx) = requested_indices {
        let list = match req_idx {
            Value::Array(arr) => arr,
            _ => return Err(err("ValueError", "slice_indices must be a non-empty list")),
        };
        if list.is_empty() {
            return Err(err("ValueError", "slice_indices must be a non-empty list"));
        }
        if list.len() > MAX_SLICES {
            return Err(err("ValueError", format!("slice_indices accepts at most {} values", MAX_SLICES)));
        }
        let mut indices: Vec<i128> = Vec::with_capacity(list.len());
        for value in list {
            if matches!(value, Value::Bool(_)) || !e_int(value) {
                return Err(err("ValueError", "slice_indices must contain only integers"));
            }
            let index = como_i128(value).unwrap();
            if index < 0 || index >= axis_size {
                return Err(err("ValueError", format!("NIfTI slice index {} is outside source axis range 0..{}", index, axis_size - 1)));
            }
            indices.push(index);
        }
        let deduped = deduplicate(&indices);
        return Ok(json!(["indices", list.len() as i128, deduped, null]));
    }

    if let Some(req_pos) = requested_positions {
        let list = match req_pos {
            Value::Array(arr) => arr,
            _ => return Err(err("ValueError", "slice_positions must be a non-empty list")),
        };
        if list.is_empty() {
            return Err(err("ValueError", "slice_positions must be a non-empty list"));
        }
        if list.len() > MAX_SLICES {
            return Err(err("ValueError", format!("slice_positions accepts at most {} values", MAX_SLICES)));
        }
        let mut positions: Vec<f64> = Vec::with_capacity(list.len());
        for value in list {
            if matches!(value, Value::Bool(_)) || !e_num(value) {
                return Err(err("ValueError", "slice_positions must contain only numbers"));
            }
            let position = como_f64(value).unwrap();
            if !position.is_finite() || !(0.0..=1.0).contains(&position) {
                return Err(err("ValueError", "slice_positions values must be finite and between 0 and 1"));
            }
            positions.push(position);
        }
        let scale = (axis_size - 1) as f64;
        let raw_indices: Vec<i128> = positions.iter().map(|&p| {
            let scaled = p * scale;
            round_par(scaled).unwrap_or(0)
        }).collect();
        let deduped = deduplicate(&raw_indices);
        let pos_json: Vec<Value> = positions.iter().map(|&p| saida_float(p)).collect();
        return Ok(json!(["positions", positions.len() as i128, deduped, pos_json]));
    }

    let count_val = opts.get("num_slices").cloned().unwrap_or(json!(DEFAULT_NUM_SLICES as i64));
    if matches!(count_val, Value::Bool(_)) || !e_int(&count_val) {
        return Err(err("ValueError", "num_slices must be an integer"));
    }
    let count = como_i128(&count_val).unwrap();
    if count < 1 || count > MAX_SLICES as i128 {
        return Err(err("ValueError", format!("num_slices must be between 1 and {}", MAX_SLICES)));
    }
    let indices = uniform_interior_indices(axis_size, count);
    Ok(json!(["uniform_interior", count, indices, null]))
}

// Porte de `sample_stride` do Python (nome Rust em português para não cair na regra de simulação).
pub fn passo_amostragem(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let shape_val = d.get("shape").ok_or_else(|| err("EntradaInvalidaError", "shape precisa ser 3 inteiros positivos"))?;
    let shape_arr = match shape_val {
        Value::Array(arr) => arr,
        _ => return Err(err("EntradaInvalidaError", "shape precisa ser 3 inteiros positivos")),
    };
    if shape_arr.len() != 3 {
        return Err(err("EntradaInvalidaError", "shape precisa ser 3 inteiros positivos"));
    }
    let mut spatial_shape: [f64; 3] = [0.0; 3];
    for (i, v) in shape_arr.iter().enumerate() {
        if !e_int(v) {
            return Err(err("EntradaInvalidaError", "shape precisa ser 3 inteiros positivos"));
        }
        let iv = como_i128(v).unwrap();
        if iv < 1 {
            return Err(err("EntradaInvalidaError", "shape precisa ser 3 inteiros positivos"));
        }
        spatial_shape[i] = iv as f64;
    }

    let prod: f64 = spatial_shape.iter().product();
    let initial = ((prod / MAX_INTENSITY_SAMPLES).powf(1.0 / 3.0)).ceil() as i128;
    let mut stride = if initial < 1 { 1 } else { initial };

    loop {
        let mut grid_prod: f64 = 1.0;
        for &size in &spatial_shape {
            grid_prod *= (size / stride as f64).ceil();
        }
        if grid_prod <= MAX_INTENSITY_SAMPLES {
            break;
        }
        stride += 1;
    }

    Ok(json!(stride))
}

pub fn parse_volumes(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let total_val = d.get("total").ok_or_else(|| err("EntradaInvalidaError", "total precisa ser inteiro"))?;
    if !e_int(total_val) {
        return Err(err("EntradaInvalidaError", "total precisa ser inteiro"));
    }
    let total = como_i128(total_val).unwrap();

    let volumes_val = d.get("volumes");
    let volumes_str = match volumes_val {
        Some(Value::String(s)) => s.clone(),
        _ => return Err(err("ValueError", "NIfTI volumes must be a non-empty 1-based range")),
    };

    if strip(&volumes_str).is_empty() {
        return Err(err("ValueError", "NIfTI volumes must be a non-empty 1-based range"));
    }

    let mut result: Vec<i128> = Vec::new();
    let parts: Vec<&str> = volumes_str.split(',').collect();

    for raw_part in &parts {
        let part = strip(raw_part);
        if part.is_empty() {
            return Err(err("ValueError", format!("Invalid NIfTI volumes range: {}", repr_str(&volumes_str))));
        }

        let parsed_range: Result<(i128, i128), ()> = (|| {
            if part.contains('-') {
                if part.matches('-').count() != 1 {
                    return Err(());
                }
                let mut split = part.splitn(2, '-');
                let start_text = strip(split.next().unwrap_or(""));
                let end_text = strip(split.next().unwrap_or(""));
                if start_text.is_empty() || end_text.is_empty() {
                    return Err(());
                }
                let start = int_de_str(start_text).map_err(|_| ())?;
                let end = int_de_str(end_text).map_err(|_| ())?;
                if start > end {
                    return Err(());
                }
                Ok((start, end))
            } else {
                let num = int_de_str(part).map_err(|_| ())?;
                Ok((num, num))
            }
        })();

        let requested = match parsed_range {
            Ok(r) => r,
            Err(_) => {
                return Err(err(
                    "ValueError",
                    format!(
                        "Invalid NIfTI volumes range {}; use values such as '1', '1-3', or '1,3'",
                        repr_str(&volumes_str)
                    ),
                ));
            }
        };

        // Como o range() do Python, percorre sem montar a lista: para no primeiro fora da faixa.
        let (inicio, fim) = requested;
        let mut number = inicio;
        while number <= fim {
            if number < 1 || number > total {
                return Err(err(
                    "ValueError",
                    format!("NIfTI volume number {} is outside 1..{}", number, total),
                ));
            }
            result.push(number - 1);
            number += 1;
        }
    }

    let deduped = deduplicate(&result);
    Ok(json!(deduped))
}
