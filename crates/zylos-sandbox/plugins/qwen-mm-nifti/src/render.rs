//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).
use serde_json::{Map, Value};
use crate::py::{self, PyErr};
use crate::leitor::{self, Imagem};
use crate::orientacao::{io_orientation, aff2axcodes, inv_ornt_aff, obliquity, matmul};

const LIMITE_EXATO_PADRAO: u64 = 64 * 1024 * 1024;
const MAX_AMOSTRAS_PADRAO: u64 = 1_000_000;

pub fn e_int_py(v: &Value) -> bool {
    v.is_i64() || v.is_u64()
}

fn opt<'a>(opts: &'a Map<String, Value>, k: &str) -> Option<&'a Value> {
    match opts.get(k) {
        Some(Value::Null) | None => None,
        Some(v) => Some(v),
    }
}

fn limite_positivo(d: &Map<String, Value>, k: &str) -> Result<Option<u64>, PyErr> {
    match d.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            if py::e_int(v) && !matches!(v, Value::Bool(_)) {
                match v.as_u64() {
                    Some(n) if n >= 1 => Ok(Some(n)),
                    _ => Err(py::err(
                        "EntradaInvalidaError",
                        if k == "limite_exato" {
                            "limite_exato precisa ser inteiro positivo"
                        } else {
                            "max_amostras precisa ser inteiro positivo"
                        },
                    )),
                }
            } else {
                Err(py::err(
                    "EntradaInvalidaError",
                    if k == "limite_exato" {
                        "limite_exato precisa ser inteiro positivo"
                    } else {
                        "max_amostras precisa ser inteiro positivo"
                    },
                ))
            }
        }
    }
}

pub fn limites(d: &Map<String, Value>) -> Result<(u64, u64), PyErr> {
    let le = limite_positivo(d, "limite_exato")?.unwrap_or(LIMITE_EXATO_PADRAO);
    let ma = limite_positivo(d, "max_amostras")?.unwrap_or(MAX_AMOSTRAS_PADRAO);
    Ok((le, ma))
}

pub fn header_metadata(img: &Imagem) -> Result<(Vec<[f64; 2]>, Map<String, Value>), PyErr> {
    let afim = &img.afim;
    for linha in afim.iter() {
        for x in linha.iter() {
            if !x.is_finite() {
                return Err(py::err("ValueError", "NIfTI affine must be a finite 4x4 matrix"));
            }
        }
    }
    let codigos = aff2axcodes(afim);
    let origem: String = codigos
        .iter()
        .map(|c| c.map(|x| x).unwrap_or('?'))
        .collect();
    let orientacao = io_orientation(afim);
    if orientacao.iter().any(|o| o[0].is_nan()) {
        return Err(py::err(
            "ValueError",
            "Cannot determine all three spatial axes from the NIfTI affine",
        ));
    }
    let inv = inv_ornt_aff(&orientacao, &img.forma)?;
    let display = matmul(afim, &inv);
    let codigos_d = aff2axcodes(&display);
    let display_ornt: String = codigos_d
        .iter()
        .map(|c| c.map(|x| x).unwrap_or('?'))
        .collect();
    let obl = obliquity(afim);
    let max_obl = obl
        .iter()
        .map(|x| x * 57.29577951308232)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_obl = py::round_casas(max_obl, 9);

    let forma: Vec<Value> = img.forma.iter().map(|s| Value::from(*s as i64)).collect();
    let ndim = img.ndim;
    let spacing = img.zooms.clone();
    let espaco_header = img.unidade_espaco.clone();
    let unidade_quarta = img.unidade_tempo.clone();
    let espaco_assumido = espaco_header == "unknown";
    let afim_lista: Vec<Value> = afim
        .iter()
        .map(|linha| {
            Value::Array(linha.iter().map(|x| py::saida_float(*x)).collect())
        })
        .collect();
    let mut meta = Map::new();
    meta.insert("shape".into(), Value::Array(forma));
    meta.insert("ndim".into(), Value::from(ndim as i64));
    meta.insert("dtype".into(), Value::String(img.dtype_nome.clone()));
    meta.insert(
        "voxel_spacing".into(),
        Value::Array(spacing.iter().take(3).map(|x| py::saida_float(*x)).collect()),
    );
    meta.insert("header_spatial_unit".into(), Value::String(espaco_header.clone()));
    meta.insert(
        "spatial_unit".into(),
        Value::String(if espaco_assumido { "mm".into() } else { espaco_header.clone() }),
    );
    meta.insert("spatial_unit_assumed".into(), Value::Bool(espaco_assumido));
    meta.insert("affine".into(), Value::Array(afim_lista));
    meta.insert("source_orientation".into(), Value::String(origem));
    meta.insert(
        "closest_canonical_orientation".into(),
        Value::String(display_ornt),
    );
    meta.insert("max_obliquity_degrees".into(), py::saida_float(max_obl));
    meta.insert(
        "volume_count".into(),
        Value::from(if ndim == 4 { img.forma[3] as i64 } else { 1 }),
    );
    if ndim == 4 {
        let mut quarta = Map::new();
        quarta.insert("spacing".into(), py::saida_float(spacing[3]));
        quarta.insert("unit".into(), Value::String(unidade_quarta));
        meta.insert("fourth_dimension".into(), Value::Object(quarta));
    } else {
        meta.insert("fourth_dimension".into(), Value::Null);
    }
    Ok((orientacao, meta))
}

pub fn metadados(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let (nome, bytes) = leitor::ler_arquivo(d)?;
    let img = leitor::carregar(&nome, &bytes)?;
    let (orientacao, meta) = header_metadata(&img)?;
    let mut out = Map::new();
    out.insert(
        "orientacao".into(),
        Value::Array(
            orientacao
                .iter()
                .map(|o| Value::Array(vec![py::saida_float(o[0]), py::saida_float(o[1])]))
                .collect(),
        ),
    );
    out.insert("metadados".into(), Value::Object(meta));
    Ok(Value::Object(out))
}

pub fn render(d: &Map<String, Value>) -> Result<Value, PyErr> {
    const MAX_RESPONSE_BYTES: usize = 15 * 1024 * 1024;
    const DEFAULT_MAX_VOLUMES: i64 = 20;
    let (limite_exato, max_amostras) = limites(d)?;
    let empty = Map::new();
    let opts: &Map<String, Value> = match d.get("opts") {
        None => &empty,
        Some(Value::Object(m)) => m,
        Some(_) => return Err(py::err("EntradaInvalidaError", "opts precisa ser objeto")),
    };
    let (nome, bytes) = crate::leitor::ler_arquivo(d)?;
    let img = crate::leitor::carregar(&nome, &bytes)?;
    let axis_default = Value::from(2);
    let axis_v = opts.get("slice_axis").unwrap_or(&axis_default);
    let source_axis: usize = match axis_v {
        Value::Null => 0,
        v if e_int_py(v) => {
            let a = py::como_i128(v).unwrap_or(0);
            if a < 0 || a > 2 {
                return Err(py::err("ValueError", "slice_axis must be 0, 1, or 2"));
            }
            a as usize
        }
        _ => return Err(py::err("ValueError", "slice_axis must be 0, 1, or 2")),
    };
    let (ornt, meta) = header_metadata(&img)?;
    let mut sm = Map::new();
    sm.insert("axis_size".into(), Value::from(img.forma[source_axis] as i64));
    sm.insert("opts".into(), Value::Object(opts.clone()));
    let si = crate::fatias::resolve_slice_indices(&sm)?;
    let arr = si.as_array().ok_or_else(|| py::err("ValueError", "slice resolution failed"))?;
    let modo = arr[0].as_str().unwrap_or("all").to_string();
    let pedidos = arr[1].as_i64().unwrap_or(0);
    let indices: Vec<i64> = arr[2]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
        .unwrap_or_default();
    let posicoes: Option<Vec<f64>> = arr[3].as_array().map(|a| {
        a.iter()
            .filter_map(|x| if x.is_number() { x.as_f64() } else { None })
            .collect()
    });
    let pos_ref = posicoes.as_deref();
    let volumes_opt = opt(opts, "volumes");
    let defaulted_4d = img.ndim == 4 && volumes_opt.is_none();
    let mut vol_trunc = false;
    let vol_indices: Vec<Option<i64>>;
    if img.ndim == 4 {
        let mv_default = Value::from(DEFAULT_MAX_VOLUMES);
        let mv_v = opts.get("max_volumes").unwrap_or(&mv_default);
        let mv: i64 = match mv_v {
            Value::Null => DEFAULT_MAX_VOLUMES,
            v if e_int_py(v) => py::como_i128(v).unwrap_or(0) as i64,
            _ => return Err(py::err("ValueError", "max_volumes must be a positive integer")),
        };
        if mv < 1 {
            return Err(py::err("ValueError", "max_volumes must be a positive integer"));
        }
        let req: Vec<i64> = match volumes_opt {
            Some(v) => {
                let mut pm = Map::new();
                pm.insert("total".into(), Value::from(img.forma[3] as i64));
                pm.insert("volumes".into(), v.clone());
                crate::fatias::parse_volumes(&pm)?
                    .as_array()
                    .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                    .unwrap_or_default()
            }
            None => vec![0],
        };
        vol_trunc = req.len() > mv as usize;
        vol_indices = req.into_iter().take(mv as usize).map(Some).collect();
    } else {
        if let Some(v) = volumes_opt {
            let mut pm = Map::new();
            pm.insert("total".into(), Value::from(1i64));
            pm.insert("volumes".into(), v.clone());
            crate::fatias::parse_volumes(&pm)?;
        }
        vol_indices = vec![None];
    }
    let vol_nums: Vec<i64> = vol_indices.iter().filter_map(|x| *x).collect();
    let texto = crate::texto::metadata_text(
        &meta,
        &ornt,
        source_axis,
        &modo,
        pedidos,
        &indices,
        pos_ref,
        Some(&vol_nums),
        defaulted_4d,
        vol_trunc,
    )?;
    let mut result: Vec<Value> = vec![serde_json::json!({"type": "text", "text": texto})];
    img.conferir_tamanho(&nome)?;
    let bsize = |b: &Value| -> usize {
        b.get("text")
            .and_then(|t| t.as_str())
            .map(|s| s.as_bytes().len() + 24)
            .unwrap_or(0)
    };
    let mut response_bytes = bsize(&result[0]);
    let mut rendered_images: usize = 0;
    let mut rendered_volumes: usize = 0;
    for &vi in &vol_indices {
        let vol = crate::voxels::ler_volume(&img, vi.map(|x| x as usize))?;
        let est = crate::voxels::estatisticas(&img, &vol, limite_exato, max_amostras);
        let mut em = Map::new();
        em.insert("method".into(), Value::from(if est.metodo_exato { "exact" } else { "sampled" }));
        em.insert("sample_count".into(), Value::from(est.finitos.len() as i64));
        em.insert("grid_count".into(), Value::from(est.grade as i64));
        em.insert("voxel_count".into(), Value::from(est.voxels as i64));
        em.insert(
            "stride".into(),
            Value::Array(vec![Value::from(est.passo), Value::from(est.passo), Value::from(est.passo)]),
        );
        if !est.finitos.is_empty() {
            em.insert("observed_min".into(), py::saida_float(est.min.unwrap_or(f64::NAN)));
            em.insert("observed_max".into(), py::saida_float(est.max.unwrap_or(f64::NAN)));
        } else {
            em.insert("observed_min".into(), Value::Null);
            em.insert("observed_max".into(), Value::Null);
        }
        let valores: Vec<Value> = est.finitos.iter().map(|&x| Value::from(x)).collect();
        let mut im = Map::new();
        im.insert("valores".into(), Value::Array(valores));
        im.insert("estatisticas".into(), Value::Object(em));
        im.insert("opts".into(), Value::Object(opts.clone()));
        let config = crate::intensidade::resolve_intensity(&im)?;
        let low = config.get("low").and_then(py::como_f64).unwrap_or(0.0);
        let high = config.get("high").and_then(py::como_f64).unwrap_or(0.0);
        let mut pending: Vec<Value> = Vec::new();
        if let Some(i) = vi {
            pending.push(Value::Object(
                serde_json::json!({"type": "text", "text": format!("**Volume number {} / index {}**", i + 1, i)})
                    .as_object()
                    .cloned()
                    .unwrap_or_default(),
            ));
        }
        let est_passo = est.passo;
        let it_map = |ret: Option<i64>| -> Result<String, PyErr> {
            let mut m = Map::new();
            m.insert("config".into(), config.clone());
            m.insert("slices".into(), Value::from(indices.len() as i64));
            m.insert("retornadas".into(), ret.map(|r| Value::from(r)).unwrap_or(Value::Null));
            let t = crate::intensidade::intensity_text(&m)?.as_str().unwrap_or_default().to_string();
            // no Python o stride e a tupla (s, s, s), e o JSON o traz como lista
            let s = est_passo;
            Ok(t.replacen(&format!("grid stride [{s}, {s}, {s}]"), &format!("grid stride ({s}, {s}, {s})"), 1))
        };
        let mut it_text = it_map(None)?;
        pending.push(serde_json::json!({"type": "text", "text": it_text}));
        let mut intensity_idx: Option<usize> = None;
        let mut prefix_added = false;
        let mut rendered_for_volume: i64 = 0;
        for &idx in &indices {
            let (l, c, vals) = crate::voxels::plano(&vol, &ornt, source_axis, idx.max(0) as usize);
            let (h, w, pix) = crate::voxels::cinza(l, c, &vals, low, high);
            let img_text = format!("Source axis {} slice (index={}) {}x{} (HxW)", source_axis, idx, h, w);
            let mut blocks: Vec<Value> = vec![serde_json::json!({"type": "text", "text": img_text})];
            blocks.push(serde_json::json!({
                "type": "image",
                "forma": [h, w],
                "pixels_b64": crate::voxels::base64(&pix)
            }));
            let candidate: Vec<&Value> = if prefix_added {
                blocks.iter().collect()
            } else {
                pending.iter().chain(blocks.iter()).collect()
            };
            let cb: usize = candidate.iter().map(|b| bsize(b)).sum();
            if rendered_images > 0 && response_bytes + cb > MAX_RESPONSE_BYTES {
                if prefix_added {
                    it_text = it_map(Some(rendered_for_volume))?;
                    if let Some(i) = intensity_idx {
                        if let Some(t) = result[i].get_mut("text") {
                            *t = Value::from(it_text.clone());
                        }
                    }
                }
                let stopped_at = match vi {
                    Some(i) => format!("volume number {}, source index {}", i + 1, idx),
                    None => format!("source index {}", idx),
                };
                let slice_word = if rendered_images == 1 { "slice" } else { "slices" };
                let volume_word = if rendered_volumes == 1 { "volume" } else { "volumes" };
                let summary = format!(
                    "{} {} across {} {}",
                    rendered_images, slice_word, rendered_volumes, volume_word
                );
                if let Some(t) = result[0].get_mut("text") {
                    *t = Value::from(format!(
                        "{}\n- Response-size truncation: returned {}",
                        t.as_str().unwrap_or_default(),
                        summary
                    ));
                }
                result.push(serde_json::json!({
                    "type": "text",
                    "text": format!(
                        "NIfTI output truncated at {} before {} to stay below the response size limit; request fewer volumes or slices to inspect the remainder.",
                        summary, stopped_at
                    )
                }));
                return Ok(Value::Array(result));
            }
            if !prefix_added {
                intensity_idx = Some(result.len() + pending.len() - 1);
                result.extend(pending.iter().cloned());
                prefix_added = true;
                rendered_volumes += 1;
            }
            result.extend(blocks);
            response_bytes += cb;
            rendered_images += 1;
            rendered_for_volume += 1;
        }
    }
    Ok(Value::Array(result))
}

