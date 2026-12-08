//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9c).
use crate::dist::*;
use crate::py::*;
use serde_json::Value;

use regex::Regex;

/// Nome do tipo Python correspondente a um Value (para mensagens de exceção).
fn nome_tipo(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_f64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// float(x) do Python: aceita int, float, bool (True=1.0) e texto numérico.
fn py_float(v: &Value) -> Result<f64, PyErr> {
    match v {
        Value::Number(n) => Ok(n.as_f64().unwrap_or(0.0)),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => float_de_str(s),
        _ => Err(err(
            "TypeError",
            format!(
                "float() argument must be a string or a real number, not '{}'",
                nome_tipo(v)
            ),
        )),
    }
}

/// Path(f).name do Python: último componente depois de tirar barras finais.
/// "" → ""; "a/b/" → "b"; ".." → ".."; "." → ""; "/" → "".
fn basename_str(s: &str) -> String {
    let comps: Vec<&str> = s
        .split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .collect();
    match comps.last() {
        Some(c) => (*c).to_string(),
        None => String::new(),
    }
}

/// Path(f).name com f não texto lança TypeError (mensagem do CPython 3.13, pathlib).
fn py_basename(v: &Value) -> Result<String, PyErr> {
    match v {
        Value::String(s) => Ok(basename_str(s)),
        _ => Err(err(
            "TypeError",
            format!(
                "argument should be a str or an os.PathLike object where __fspath__ returns a str, not <class '{}'>",
                nome_tipo(v)
            ),
        )),
    }
}

/// Insere em mapa ordenado; chave repetida sobrescreve o valor mantendo a posição.
fn map_put(timing: &mut Vec<(String, (f64, f64))>, k: String, v: (f64, f64)) {
    for e in timing.iter_mut() {
        if e.0 == k {
            e.1 = v;
            return;
        }
    }
    timing.push((k, v));
}

pub fn find_lib(dist: &Dist, rel: &str) -> Option<String> {
    // cands = [dist / rel, dist / "compositions" / rel,
    //          Path(__file__).resolve().parent.parent / "assets" / rel]
    // O terceiro candidato não existe no plugin: sempre falso.
    let cands = [rel.to_string(), format!("compositions/{}", rel)];
    for c in &cands {
        if dist.e_arquivo(c) {
            return Some(mostrar(c));
        }
    }
    None
}

pub fn find_video(dist: &Dist) -> Option<String> {
    // override: sempre None no plugin.
    for name in ["output.mp4", "final.mp4", "video.mp4"] {
        if dist.e_arquivo(name) {
            return Some(name.to_string());
        }
    }
    let mut vids: Vec<(String, usize)> = dist
        .glob("*.mp4")
        .into_iter()
        .map(|rel| {
            let sz = dist.tamanho(&rel).unwrap_or(0);
            (rel, sz)
        })
        .collect();
    // sorted(..., key=st_size, reverse=True) é estável: empates ficam na ordem do glob.
    vids.sort_by(|a, b| b.1.cmp(&a.1));
    vids.into_iter().next().map(|(rel, _)| rel)
}

pub fn scene_timing(dist: &Dist) -> Result<Vec<(String, (f64, f64))>, PyErr> {
    let mut timing: Vec<(String, (f64, f64))> = Vec::new();
    let index_rel = "index.html";
    if dist.e_arquivo(index_rel) {
        if let Some(html) = dist.ler(index_rel) {
            let re_tag =
                match Regex::new(r#"<[^>]*data-composition-src\s*=\s*["']([^"']+)["'][^>]*>"#) {
                    Ok(r) => r,
                    Err(_) => return Err(err("RuntimeError", "regex falhou")),
                };
            let re_ds = match Regex::new(r#"data-start\s*=\s*["']([0-9.]+)["']"#) {
                Ok(r) => r,
                Err(_) => return Err(err("RuntimeError", "regex falhou")),
            };
            let re_dd = match Regex::new(r#"data-duration\s*=\s*["']([0-9.]+)["']"#) {
                Ok(r) => r,
                Err(_) => return Err(err("RuntimeError", "regex falhou")),
            };
            for caps in re_tag.captures_iter(&html) {
                let tag = caps.get(0).map(|m| m.as_str()).unwrap_or("");
                let src = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                let ds = re_ds.captures(tag);
                let dd = re_dd.captures(tag);
                if let (Some(ds), Some(dd)) = (ds, dd) {
                    let gs = ds.get(1).map(|m| m.as_str()).unwrap_or("");
                    let gd = dd.get(1).map(|m| m.as_str()).unwrap_or("");
                    // float(ds.group(1)) NÃO é capturado nesse ramo: ValueError propaga.
                    let start = float_de_str(gs)?;
                    let dur = float_de_str(gd)?;
                    map_put(&mut timing, basename_str(src), (start, dur));
                }
            }
        }
    }
    if timing.is_empty() {
        let plan_rel = "render_plan.json";
        if dist.e_arquivo(plan_rel) {
            // try: ... except Exception: pass  — o que já entrou em timing fica.
            let inner = (|| -> Result<(), PyErr> {
                let texto = match dist.ler(plan_rel) {
                    Some(t) => t,
                    None => {
                        return Err(err(
                            "FileNotFoundError",
                            "[Errno 2] No such file or directory: 'dist/render_plan.json'",
                        ))
                    }
                };
                let data: Value = match serde_json::from_str(&texto) {
                    Ok(v) => v,
                    Err(_) => {
                        return Err(err(
                            "json.decoder.JSONDecodeError",
                            "Expecting value: line 1 column 1 (char 0)",
                        ))
                    }
                };
                let scenes = match data.get("scenes") {
                    Some(v) => v,
                    None => &Value::Null,
                };
                // data.get("scenes", []) com data não objeto lança AttributeError.
                if !data.is_object() {
                    return Err(err(
                        "AttributeError",
                        format!("'{}' object has no attribute 'get'", nome_tipo(&data)),
                    ));
                }
                if let Value::Array(items) = scenes {
                    for s in items {
                        // s.get("file") com s não objeto lança AttributeError.
                        let Some(obj) = s.as_object() else {
                            return Err(err(
                                "AttributeError",
                                format!("'{}' object has no attribute 'get'", nome_tipo(s)),
                            ));
                        };
                        let f = obj.get("file").cloned().unwrap_or(Value::Null);
                        let tem_start = obj.contains_key("start");
                        let tem_dur = obj.contains_key("duration");
                        // `if f` usa truthiness.
                        if verdadeiro(&f) && tem_start && tem_dur {
                            let start = py_float(obj.get("start").unwrap_or(&Value::Null))?;
                            let dur = py_float(obj.get("duration").unwrap_or(&Value::Null))?;
                            let nome = py_basename(&f)?;
                            map_put(&mut timing, nome, (start, dur));
                        }
                    }
                }
                Ok(())
            })();
            let _ = inner; // except Exception: pass
        }
    }
    Ok(timing)
}

pub fn find_fonts_dir(dist: &Dist) -> String {
    let cands = ["assets/fonts", "compositions/assets/fonts"];
    for c in &cands {
        let marca = format!("{}/NotoSansSC-Bold.woff2", c);
        if dist.e_arquivo(&marca) {
            return mostrar(c);
        }
    }
    String::new()
}
