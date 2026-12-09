//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

/// Porte do `main` de check_circuit_closed.py.
pub fn check_circuit_closed(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();

    let comp_e_pasta = dist.e_pasta("compositions");
    let tem_html = comp_e_pasta && !dist.glob("compositions/*.html").is_empty();

    // ---- PRIMARY: render-based (post-transform screen coords) ----
    let mut findings: Vec<(String, String)> = Vec::new();
    let mut ran = false;
    if tem_html {
        let (fnd, r) = crate::circuito_checks::render_check(d)?;
        findings = fnd;
        ran = r;
    }

    let mut mode = "render";
    if !ran {
        // ---- FALLBACK: static (source coords), now incl. static <path>/<line> ----
        mode = "static";
        let mut any_verified = false;
        findings = Vec::new();
        for f in dist.composicoes() {
            let (fnd, ver) = crate::circuito_checks::static_check(&dist, &f)?;
            any_verified = any_verified || ver;
            findings.extend(fnd);
        }
        if findings.is_empty() && !any_verified {
            saida.push_str("NOTE: no wire geometry found and headless Chrome unavailable \u{2014} circuit closure NOT verified (install Chrome / set it in ~/.qwen-mm-plugins/config for the render-based check).\n");
            return Ok(json!({"saida": saida, "codigo": 0}));
        }
    }

    // dedupe: chave = (file, primeiros 60 CARACTERES da mensagem)
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut uniq: Vec<(String, String)> = Vec::new();
    for (fp, msg) in findings {
        let key = (fp.clone(), msg.chars().take(60).collect::<String>());
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        uniq.push((fp, msg));
    }

    if !uniq.is_empty() {
        saida.push_str(&format!(
            "FAIL: {} circuit loop-closure problem(s) [{} check] \u{2014} open loop / dangling wire / component off the rendered loop (\u{7535}\u{8def}\u{672a}\u{95ed}\u{5408}):\n",
            uniq.len(),
            mode
        ));
        for (fp, msg) in &uniq {
            saida.push_str(&format!("  {}: {}\n", fp, msg));
        }
        saida.push_str("\nFIX:\n");
        saida.push_str("  - Every series component (\u{7535}\u{6d41}\u{8868}/\u{7535}\u{963b}/\u{53d8}\u{963b}\u{5668}/\u{5f00}\u{5173}/\u{7535}\u{6e90}) must sit ON the closed loop: BOTH its terminals connect to a wire, and the wire endpoints land exactly on the component terminals.\n");
        saida.push_str("  - Prefer the skill's sch-* components; if hand-drawing SVG, put the main wires in a `<g id=\"wires\">` group and verify each wire endpoint meets a component terminal or another wire at a corner.\n");
        saida.push_str("  - If it looks right in the source but fails the RENDER check, a GSAP transform / transform-origin (or scoped CSS) is displacing the component group at render time \u{2014} fix the transform so the rendered element stays on its wire.\n");
        return Ok(json!({"saida": saida, "codigo": 1}));
    }

    saida.push_str(&format!(
        "OK: circuit loop appears closed [{} check] \u{2014} no dangling wire endpoints, series components sit on the loop.\n",
        mode
    ));
    Ok(json!({"saida": saida, "codigo": 0}))
}
