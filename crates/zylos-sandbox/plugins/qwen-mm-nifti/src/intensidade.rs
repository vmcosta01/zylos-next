//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

const DEFAULT_PERCENTILE_LOW: f64 = 1.0;
const DEFAULT_PERCENTILE_HIGH: f64 = 99.0;

fn finite_number(name: &str, value: &Value) -> Result<f64, PyErr> {
    // float() que falha (TypeError/ValueError) vira a mesma mensagem do original
    let number = float_de(value)
        .map_err(|_| err("ValueError", format!("{} must be a finite number", name)))?;
    if !number.is_finite() {
        return Err(err("ValueError", format!("{} must be a finite number", name)));
    }
    Ok(number)
}

fn get_opt<'a>(opts: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    opts.get(key).filter(|v| !matches!(v, Value::Null))
}

fn np_percentile_linear(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return 0.0;
    }
    if n == 1 {
        return sorted[0];
    }
    let pos = (p / 100.0) * ((n - 1) as f64);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    if lo == hi || hi >= n {
        sorted[lo.min(n - 1)]
    } else {
        sorted[lo] * (1.0 - frac) + sorted[hi] * frac
    }
}

pub fn resolve_intensity(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let valores_val = d.get("valores");
    match valores_val {
        Some(Value::Array(arr)) => {
            for x in arr {
                if !e_num(x) {
                    return Err(err("EntradaInvalidaError", "valores precisa ser lista de números"));
                }
            }
        }
        _ => return Err(err("EntradaInvalidaError", "valores precisa ser lista de números")),
    }

    let estatisticas = match d.get("estatisticas") {
        Some(Value::Object(m)) => m,
        _ => return Err(err("EntradaInvalidaError", "estatisticas precisa ser objeto")),
    };

    let opts = match d.get("opts") {
        Some(Value::Object(m)) => m,
        _ => return Err(err("EntradaInvalidaError", "opts precisa ser objeto")),
    };

    let mode = match opts.get("intensity_mode") {
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err(err("ValueError", "intensity_mode must be 'auto_volume', 'window', or 'preset'")),
        None => "auto_volume",
    };

    if mode != "auto_volume" && mode != "window" && mode != "preset" {
        return Err(err("ValueError", "intensity_mode must be 'auto_volume', 'window', or 'preset'"));
    }

    let mut config: Map<String, Value> = Map::new();
    config.insert("mode".to_string(), json!(mode));
    for (k, v) in estatisticas {
        config.insert(k.clone(), v.clone());
    }

    if mode == "auto_volume" {
        if get_opt(opts, "window_center").is_some() || get_opt(opts, "window_width").is_some() {
            return Err(err("ValueError", "window_center/width require intensity_mode='window'"));
        }
        if get_opt(opts, "window_preset").is_some() {
            return Err(err("ValueError", "window_preset requires intensity_mode='preset'"));
        }

        let pl_val = opts.get("percentile_low").cloned().unwrap_or(json!(DEFAULT_PERCENTILE_LOW));
        let ph_val = opts.get("percentile_high").cloned().unwrap_or(json!(DEFAULT_PERCENTILE_HIGH));

        let percentile_low = finite_number("percentile_low", &pl_val)?;
        let percentile_high = finite_number("percentile_high", &ph_val)?;

        if !(0.0 <= percentile_low && percentile_low < percentile_high && percentile_high <= 100.0) {
            return Err(err("ValueError", "NIfTI percentiles must satisfy 0 <= low < high <= 100"));
        }

        let valores_arr = valores_val.unwrap().as_array().unwrap();
        let mut finite_vals: Vec<f64> = valores_arr
            .iter()
            .filter_map(|v| como_f64(v))
            .filter(|x| x.is_finite())
            .collect();

        let (low, high) = if !finite_vals.is_empty() {
            finite_vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let l = np_percentile_linear(&finite_vals, percentile_low);
            let h = np_percentile_linear(&finite_vals, percentile_high);
            (l, h)
        } else {
            config.insert("fallback".to_string(), json!("no finite voxels"));
            (0.0, 1.0)
        };

        config.insert("percentiles".to_string(), json!([percentile_low, percentile_high]));
        config.insert("low".to_string(), saida_float(low));
        config.insert("high".to_string(), saida_float(high));

        return Ok(Value::Object(config));
    }

    if mode == "window" {
        if get_opt(opts, "window_preset").is_some() {
            return Err(err("ValueError", "window_preset cannot be combined with intensity_mode='window'"));
        }

        let center_opt = get_opt(opts, "window_center");
        let width_opt = get_opt(opts, "window_width");

        if center_opt.is_none() || width_opt.is_none() {
            return Err(err("ValueError", "intensity_mode='window' requires both window_center and window_width"));
        }

        let center = finite_number("window_center", center_opt.unwrap())?;
        let width = finite_number("window_width", width_opt.unwrap())?;

        if width <= 0.0 {
            return Err(err("ValueError", "window_width must be greater than 0"));
        }

        config.insert("center".to_string(), saida_float(center));
        config.insert("width".to_string(), saida_float(width));
        config.insert("low".to_string(), saida_float(center - width / 2.0));
        config.insert("high".to_string(), saida_float(center + width / 2.0));

        return Ok(Value::Object(config));
    }

    // mode == "preset"
    let preset_val = opts.get("window_preset");
    let preset = match preset_val {
        Some(Value::String(s)) => s.as_str(),
        _ => {
            return Err(err(
                "ValueError",
                "intensity_mode='preset' requires window_preset to be one of: ct_brain, ct_soft_tissue, ct_lung, ct_bone",
            ));
        }
    };

    let presets: [(&str, (f64, f64)); 4] = [
        ("ct_brain", (40.0, 80.0)),
        ("ct_soft_tissue", (50.0, 400.0)),
        ("ct_lung", (-600.0, 1500.0)),
        ("ct_bone", (500.0, 2000.0)),
    ];

    let found = presets.iter().find(|(name, _)| *name == preset);
    if found.is_none() {
        return Err(err(
            "ValueError",
            "intensity_mode='preset' requires window_preset to be one of: ct_brain, ct_soft_tissue, ct_lung, ct_bone",
        ));
    }

    if get_opt(opts, "window_center").is_some() || get_opt(opts, "window_width").is_some() {
        return Err(err("ValueError", "window_center/width cannot be combined with intensity_mode='preset'"));
    }

    let (center, width) = found.unwrap().1;
    config.insert("preset".to_string(), json!(preset));
    config.insert("center".to_string(), saida_float(center));
    config.insert("width".to_string(), saida_float(width));
    config.insert("low".to_string(), saida_float(center - width / 2.0));
    config.insert("high".to_string(), saida_float(center + width / 2.0));

    Ok(Value::Object(config))
}

pub fn intensity_text(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let config = match d.get("config") {
        Some(Value::Object(m)) => m,
        _ => return Err(err("EntradaInvalidaError", "config precisa ser objeto")),
    };

    let slices_val = d.get("slices");
    if !e_int(slices_val.unwrap_or(&Value::Null)) {
        return Err(err("EntradaInvalidaError", "slices precisa ser inteiro"));
    }
    let slice_count = como_i128(slices_val.unwrap()).unwrap() as i64;

    let retornadas_val = d.get("retornadas");
    let returned_count: Option<i64> = match retornadas_val {
        Some(Value::Null) | None => None,
        Some(v) if e_int(v) => Some(como_i128(v).unwrap() as i64),
        _ => return Err(err("EntradaInvalidaError", "retornadas precisa ser inteiro ou null")),
    };

    let mode = config.get("mode")
        .and_then(|v| v.as_str())
        .ok_or_else(|| err("KeyError", "'mode'"))?;

    let mut lines: Vec<String> = vec!["**Effective NIfTI intensity configuration**".to_string()];
    lines.push(format!("- Intensity mode: {}", mode));

    if mode == "auto_volume" {
        let percentiles = config.get("percentiles")
            .and_then(|v| v.as_array())
            .ok_or_else(|| err("KeyError", "'percentiles'"))?;
        let pl = percentiles.first().ok_or_else(|| err("KeyError", "'percentiles'"))?;
        let ph = percentiles.get(1).ok_or_else(|| err("KeyError", "'percentiles'"))?;
        let pl_s = fmt_g(como_f64(pl).unwrap_or(0.0), 6);
        let ph_s = fmt_g(como_f64(ph).unwrap_or(0.0), 6);
        lines.push(format!("- Percentiles requested: {}–{}", pl_s, ph_s));
    } else if mode == "preset" {
        let preset = config.get("preset")
            .and_then(|v| v.as_str())
            .ok_or_else(|| err("KeyError", "'preset'"))?;
        lines.push(format!("- Window preset: {}", preset));
        let center = config.get("center").cloned().unwrap_or(Value::Null);
        let width = config.get("width").cloned().unwrap_or(Value::Null);
        lines.push(format!(
            "- Window center / width: {} / {}",
            format_number_val(&center),
            format_number_val(&width)
        ));
    } else {
        // window
        let center = config.get("center").cloned().unwrap_or(Value::Null);
        let width = config.get("width").cloned().unwrap_or(Value::Null);
        lines.push(format!(
            "- Window center / width: {} / {}",
            format_number_val(&center),
            format_number_val(&width)
        ));
    }

    let method = config.get("method")
        .and_then(|v| v.as_str())
        .ok_or_else(|| err("KeyError", "'method'"))?;

    if method == "exact" {
        lines.push("- Statistics: exact".to_string());
    } else {
        lines.push("- Statistics: sampled (deterministic regular grid)".to_string());
    }

    let sample_count = config.get("sample_count").cloned().unwrap_or(Value::Null);
    let voxel_count = config.get("voxel_count").cloned().unwrap_or(Value::Null);
    let stride = config.get("stride").cloned().unwrap_or(Value::Null);
    lines.push(format!(
        "- Finite sample voxels: {} / {}; grid stride {}",
        str_valor(&sample_count),
        str_valor(&voxel_count),
        str_valor(&stride)
    ));

    let obs_min = config.get("observed_min").cloned().unwrap_or(Value::Null);
    let obs_max = config.get("observed_max").cloned().unwrap_or(Value::Null);
    lines.push(format!(
        "- Observed sample range: [{}, {}]",
        format_number_val(&obs_min),
        format_number_val(&obs_max)
    ));

    let low = config.get("low").cloned().unwrap_or(Value::Null);
    let high = config.get("high").cloned().unwrap_or(Value::Null);
    lines.push(format!(
        "- Effective display range: [{}, {}]",
        format_number_val(&low),
        format_number_val(&high)
    ));

    lines.push(format!("- Configured consistently for: {} resolved slices", slice_count));

    if let Some(rc) = returned_count {
        if rc < slice_count {
            lines.push(format!("- Returned before response-size truncation: {} / {} slices", rc, slice_count));
        }
    }

    if let Some(fallback) = config.get("fallback").and_then(|v| v.as_str()) {
        lines.push(format!("- Fallback: {}", fallback));
    }

    let low_f = como_f64(&low).unwrap_or(0.0);
    let high_f = como_f64(&high).unwrap_or(0.0);
    if high_f <= low_f {
        lines.push("- Degenerate range: rendered finite pixels are black".to_string());
    }

    Ok(json!(lines.join("\n")))
}

fn format_number_val(value: &Value) -> String {
    match value {
        Value::Null => "n/a".to_string(),
        _ => {
            if let Some(f) = como_f64(value) {
                fmt_g(f, 6)
            } else {
                str_valor(value)
            }
        }
    }
}

pub fn format_number(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let valor = d.get("valor");
    match valor {
        Some(Value::Null) | None => Ok(json!("n/a")),
        Some(v) if e_num(v) => {
            let f = como_f64(v).unwrap();
            Ok(json!(fmt_g(f, 6)))
        }
        _ => Err(err("EntradaInvalidaError", "valor precisa ser número ou null")),
    }
}
