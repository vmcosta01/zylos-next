//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

const REQUIRED_ASSETS: &[&str] = &[
    "compositions/gsap/gsap.min.js",
    "compositions/katex/katex.min.js",
    "compositions/assets/fonts/NotoSansSC-Bold.woff2",
];

pub fn check_asset_mirror(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut missing: Vec<String> = Vec::new();

    for rel in REQUIRED_ASSETS {
        if !dist.existe(rel) {
            missing.push(mostrar(rel));
        }
    }

    let mut saida = String::new();
    let codigo: i32;

    if !missing.is_empty() {
        saida.push_str("FAIL: asset mirror missing in compositions/ \u{2014} GSAP/KaTeX/fonts will not load in sub-compositions.\n");
        saida.push_str("  Fix: copy assets into compositions/ directory:\n");
        saida.push_str("    cp -r dist/gsap dist/compositions/gsap\n");
        saida.push_str("    cp -r dist/katex dist/compositions/katex\n");
        saida.push_str("    cp -r dist/assets dist/compositions/assets\n");
        saida.push_str("  Missing files:\n");
        for m in missing {
            saida.push_str("    ");
            saida.push_str(&m);
            saida.push('\n');
        }
        codigo = 1;
    } else {
        saida.push_str(
            "Asset mirror OK \u{2014} GSAP, KaTeX, and fonts available in compositions/\n",
        );
        codigo = 0;
    }

    Ok(json!({ "saida": saida, "codigo": codigo }))
}

pub fn check_no_glass(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        // O script Python imprime no stderr e retorna 1; stdout fica vazio.
        return Ok(json!({ "saida": "", "codigo": 1 }));
    }

    let re_backdrop = regex::Regex::new(r#"(?i)(?:-webkit-)?backdrop-filter\s*:\s*[^;"'}]*"#)
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_bg = regex::Regex::new(r#"(?i)background(?:-color)?\s*:\s*([^;"'}]*)"#)
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_rgba = regex::Regex::new(
        r"(?i)rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*([0-9]*\.?[0-9]+)\s*\)",
    )
    .map_err(|e| err("ValueError", &e.to_string()))?;

    let alpha_min: f64 = 0.92;
    let whiteish: i128 = 235;

    let mut total: usize = 0;
    let mut saida = String::new();

    for rel in &files {
        let txt = match dist.ler(rel) {
            Some(t) => t,
            None => continue,
        };

        // backdrop-filter
        for m in re_backdrop.find_iter(&txt) {
            let matched = m.as_str();
            let lower = matched.to_lowercase();
            if lower.contains("blur") || lower.contains("px") {
                let line = linha_de(&txt, m.start());
                let snippet = strip(matched);
                let snippet_trunc = if snippet.chars().count() > 60 {
                    let end_byte = snippet
                        .char_indices()
                        .nth(60)
                        .map(|(i, _)| i)
                        .unwrap_or(snippet.len());
                    &snippet[..end_byte]
                } else {
                    snippet
                };
                total += 1;
                saida.push_str(&mostrar(rel));
                saida.push(':');
                saida.push_str(&line.to_string());
                saida.push_str(": backdrop-filter (frosted glass \u{2014} blurs/occludes content behind the panel)  ->  ");
                saida.push_str(snippet_trunc);
                saida.push('\n');
            }
        }

        // background rgba branco translúcido
        for m_bg in re_bg.captures_iter(&txt) {
            let val_range = m_bg.get(1).unwrap();
            let val_text = val_range.as_str();
            // Offsets relativos ao texto original
            let bg_start = m_bg.get(0).unwrap().start();

            for m_rgba in re_rgba.captures_iter(val_text) {
                let r_str = m_rgba.get(1).unwrap().as_str();
                let g_str = m_rgba.get(2).unwrap().as_str();
                let b_str = m_rgba.get(3).unwrap().as_str();
                let a_str = m_rgba.get(4).unwrap().as_str();

                // \d+ só tem dígitos: erro aqui é estouro de i128, ou seja, valor enorme (>= whiteish).
                let r: i128 = int_de_str(r_str).unwrap_or(i128::MAX);
                let g: i128 = int_de_str(g_str).unwrap_or(i128::MAX);
                let b: i128 = int_de_str(b_str).unwrap_or(i128::MAX);
                let a: f64 = float_de_str(a_str).unwrap_or(1.0);

                if r >= whiteish && g >= whiteish && b >= whiteish && a < alpha_min {
                    // O Python usa line_of(txt, m.start()): linha do início de `background`, não do rgba.
                    let line = linha_de(&txt, bg_start);
                    let snippet = m_rgba.get(0).unwrap().as_str();
                    total += 1;
                    saida.push_str(&mostrar(rel));
                    saida.push(':');
                    saida.push_str(&line.to_string());
                    saida.push_str(&format!(
                        ": see-through white panel background (alpha {} < {})  ->  {}\n",
                        repr_float(a),
                        repr_float(alpha_min),
                        snippet
                    ));
                }
            }
        }
    }

    if total > 0 {
        saida.push('\n');
        saida.push_str(&format!(
            "FAIL: {} frosted-glass / see-through-panel use(s) \u{2192} a blurred/washed-out block occludes the content. Content panels MUST be OPAQUE.\n",
            total
        ));
        saida.push_str("FIX: remove every `backdrop-filter`; set panel `background:#ffffff` (or white alpha >= 0.92). Get the premium look from border + layered box-shadow, never blur/transparency.\n");
        Ok(json!({ "saida": saida, "codigo": 1 }))
    } else {
        saida.push_str(&format!(
            "OK: no frosted glass / see-through panels across {} file(s).\n",
            files.len()
        ));
        Ok(json!({ "saida": saida, "codigo": 0 }))
    }
}
