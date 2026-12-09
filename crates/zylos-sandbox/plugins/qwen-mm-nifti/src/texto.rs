//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).

use serde_json::Value;

const CLOSEST_PLANE_NAMES: [&str; 3] = ["sagittal", "coronal", "axial"];

fn repr_tupla(itens: &[String]) -> String {
    match itens.len() {
        0 => "()".to_string(),
        1 => format!("({},)", itens[0]),
        _ => format!("({})", itens.join(", ")),
    }
}

fn tupla_ints(vals: &[i64]) -> String {
    let itens: Vec<String> = vals.iter().map(|v| v.to_string()).collect();
    repr_tupla(&itens)
}

fn tupla_floats(vals: &[f64]) -> String {
    let itens: Vec<String> = vals.iter().map(|v| crate::py::repr_float(*v)).collect();
    repr_tupla(&itens)
}

fn meta_str(meta: &serde_json::Map<String, Value>, chave: &str) -> Result<String, crate::py::PyErr> {
    match meta.get(chave) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(crate::py::err("KeyError", &format!("'{}'", chave))),
    }
}

fn meta_bool(meta: &serde_json::Map<String, Value>, chave: &str) -> Result<bool, crate::py::PyErr> {
    match meta.get(chave) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(crate::py::err("KeyError", &format!("'{}'", chave))),
    }
}

fn meta_f64(meta: &serde_json::Map<String, Value>, chave: &str) -> Result<f64, crate::py::PyErr> {
    match meta.get(chave) {
        Some(v) if crate::py::e_num(v) => Ok(crate::py::float_de(v)?),
        _ => Err(crate::py::err("KeyError", &format!("'{}'", chave))),
    }
}

fn meta_ints(meta: &serde_json::Map<String, Value>, chave: &str) -> Result<Vec<i64>, crate::py::PyErr> {
    match meta.get(chave) {
        Some(Value::Array(a)) => {
            let mut out = Vec::with_capacity(a.len());
            for v in a {
                if crate::py::e_int(v) {
                    out.push(crate::py::float_de(v)? as i64);
                } else {
                    return Err(crate::py::err("KeyError", &format!("'{}'", chave)));
                }
            }
            Ok(out)
        }
        _ => Err(crate::py::err("KeyError", &format!("'{}'", chave))),
    }
}

fn meta_floats(meta: &serde_json::Map<String, Value>, chave: &str) -> Result<Vec<f64>, crate::py::PyErr> {
    match meta.get(chave) {
        Some(Value::Array(a)) => {
            let mut out = Vec::with_capacity(a.len());
            for v in a {
                if crate::py::e_num(v) {
                    out.push(crate::py::float_de(v)?);
                } else {
                    return Err(crate::py::err("KeyError", &format!("'{}'", chave)));
                }
            }
            Ok(out)
        }
        _ => Err(crate::py::err("KeyError", &format!("'{}'", chave))),
    }
}

fn meta_affine(meta: &serde_json::Map<String, Value>, chave: &str) -> Result<[[f64; 4]; 4], crate::py::PyErr> {
    match meta.get(chave) {
        Some(Value::Array(a)) if a.len() == 4 => {
            let mut out = [[0.0f64; 4]; 4];
            for (i, linha) in a.iter().enumerate() {
                match linha {
                    Value::Array(l) if l.len() == 4 => {
                        for (j, v) in l.iter().enumerate() {
                            if crate::py::e_num(v) {
                                out[i][j] = crate::py::float_de(v)?;
                            } else {
                                return Err(crate::py::err("KeyError", &format!("'{}'", chave)));
                            }
                        }
                    }
                    _ => return Err(crate::py::err("KeyError", &format!("'{}'", chave))),
                }
            }
            Ok(out)
        }
        _ => Err(crate::py::err("KeyError", &format!("'{}'", chave))),
    }
}

pub fn metadata_text(
    meta: &serde_json::Map<String, serde_json::Value>,
    orientacao: &[[f64; 2]],
    eixo: usize,
    modo: &str,
    pedidos: i64,
    indices: &[i64],
    posicoes: Option<&[f64]>,
    volumes: Option<&[i64]>,
    defaulted_4d: bool,
    truncado: bool,
) -> Result<String, crate::py::PyErr> {
    let shape = meta_ints(meta, "shape")?;
    let spacing = meta_floats(meta, "voxel_spacing")?;
    let source_orientation = meta_str(meta, "source_orientation")?;
    let display_orientation = meta_str(meta, "closest_canonical_orientation")?;
    let obliquity_degrees = meta_f64(meta, "max_obliquity_degrees")?;
    let space_unit = if meta_bool(meta, "spatial_unit_assumed")? {
        "mm (default; NIfTI header unit is unknown)".to_string()
    } else {
        meta_str(meta, "spatial_unit")?
    };
    let affine_arr = meta_affine(meta, "affine")?;
    let affine = crate::arrayprint::array2string(&affine_arr);

    if eixo >= orientacao.len() {
        return Err(crate::py::err("IndexError", "list index out of range"));
    }
    if eixo >= source_orientation.chars().count() {
        return Err(crate::py::err("IndexError", "string index out of range"));
    }
    let closest_world_axis = orientacao[eixo][0] as usize;
    if closest_world_axis >= CLOSEST_PLANE_NAMES.len() {
        return Err(crate::py::err("IndexError", "tuple index out of range"));
    }
    let plane_name = CLOSEST_PLANE_NAMES[closest_world_axis];
    let direction_code = source_orientation.chars().nth(eixo).unwrap_or('?');

    let mut lines: Vec<String> = vec![
        "**NIfTI volume**".to_string(),
        format!("- Shape: {}", tupla_ints(&shape)),
        format!("- Dtype: {}", meta_str(meta, "dtype")?),
        format!("- Voxel spacing: {} {}", tupla_floats(&spacing), space_unit),
        format!(
            "- Orientation (closest axis codes): closest-canonical reference {}; source {}",
            display_orientation, source_orientation
        ),
        format!("- Maximum voxel-axis obliquity: {} degrees", crate::py::fmt_f(obliquity_degrees, 3)),
    ];

    let tem_volumes = match volumes {
        Some(v) => !v.is_empty(),
        None => false,
    };
    if tem_volumes {
        let volume_indices = volumes.unwrap();
        let volume_numbers: Vec<i64> = volume_indices.iter().map(|i| i + 1).collect();
        if shape.len() < 4 {
            return Err(crate::py::err("IndexError", "tuple index out of range"));
        }
        let shape3 = shape[3];
        if volume_indices.len() == 1 {
            lines.push(format!(
                "- Selected 3D volume: number {} / index {} (of {})",
                volume_numbers[0], volume_indices[0], shape3
            ));
        } else {
            lines.push(format!(
                "- Selected 3D volumes: numbers {}; indices {} (of {})",
                tupla_ints(&volume_numbers),
                tupla_ints(volume_indices),
                shape3
            ));
        }
        if defaulted_4d {
            lines.push(
                "- 4D handling: defaulted to the first 3D volume; remaining volumes were not rendered"
                    .to_string(),
            );
        }
        let fourth = match meta.get("fourth_dimension") {
            Some(Value::Object(o)) => o,
            _ => return Err(crate::py::err("KeyError", "'fourth_dimension'")),
        };
        let fourth_spacing = match fourth.get("spacing") {
            Some(v) if crate::py::e_num(v) => crate::py::float_de(v)?,
            _ => return Err(crate::py::err("KeyError", "'spacing'")),
        };
        let fourth_unit = match fourth.get("unit") {
            Some(Value::String(s)) => s.clone(),
            _ => return Err(crate::py::err("KeyError", "'unit'")),
        };
        lines.push(format!(
            "- Fourth-dimension spacing: {} {}",
            crate::py::fmt_g(fourth_spacing, 6),
            fourth_unit
        ));
        if truncado {
            lines.push("- Volume selection was truncated by max_volumes".to_string());
        }
    }

    lines.push(format!(
        "- Sampling: source voxel axis {} (closest {} plane; increasing toward {}); no resampling",
        eixo, plane_name, direction_code
    ));
    lines.push(format!("- Slice selection mode: {}", modo));
    lines.push(format!(
        "- Slice count: requested {}; resolved {}",
        pedidos,
        indices.len()
    ));
    lines.push(format!(
        "- Resolved source indices (0-based): {}",
        tupla_ints(indices)
    ));
    if let Some(pos) = posicoes {
        lines.push(format!(
            "- Requested normalized positions: {}",
            tupla_floats(pos)
        ));
    }
    lines.push(format!("- Source affine:\n```text\n{}\n```", affine));
    Ok(lines.join("\n"))
}
