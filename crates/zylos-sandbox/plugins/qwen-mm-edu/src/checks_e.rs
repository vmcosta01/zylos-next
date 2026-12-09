//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

pub fn check_svg_filter_bbox(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({
            "saida": "",
            "codigo": 1
        }));
    }

    let re_line =
        Regex::new(r"(?i)<line\b[^>]*>").map_err(|e| err("ValueError", &e.to_string()))?;
    let re_filter_attr = Regex::new(r#"(?i)\bfilter\s*=\s*["']\s*url\(\s*#([\w:-]+)\s*\)"#)
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_filter_def = Regex::new(r#"(?i)<filter\b[^>]*\bid\s*=\s*["']([\w:-]+)["'][^>]*>"#)
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_userspace = Regex::new(r#"(?i)filterUnits\s*=\s*["']\s*userSpaceOnUse"#)
        .map_err(|e| err("ValueError", &e.to_string()))?;

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };

        let mut safe: HashSet<String> = HashSet::new();
        for m in re_filter_def.captures_iter(&txt) {
            let tag_str = m.get(0).map_or("", |x| x.as_str());
            if re_userspace.is_match(tag_str) {
                if let Some(id) = m.get(1) {
                    safe.insert(id.as_str().to_string());
                }
            }
        }

        for m in re_line.find_iter(&txt) {
            let tag = m.as_str();
            let fm = match re_filter_attr.captures(tag) {
                Some(c) => c,
                None => continue,
            };
            let fid = fm.get(1).unwrap().as_str();
            if safe.contains(fid) {
                continue;
            }

            let x1 = attr(tag, "x1")
                .and_then(|s| float_de_str(&s).ok())
                .unwrap_or(0.0);
            let y1 = attr(tag, "y1")
                .and_then(|s| float_de_str(&s).ok())
                .unwrap_or(0.0);
            let x2 = attr(tag, "x2")
                .and_then(|s| float_de_str(&s).ok())
                .unwrap_or(0.0);
            let y2 = attr(tag, "y2")
                .and_then(|s| float_de_str(&s).ok())
                .unwrap_or(0.0);

            let vertical = x1 == x2;
            let horizontal = y1 == y2;

            if vertical || horizontal {
                let kind = if x1 == x2 && y1 == y2 {
                    "zero-length (draw-on start) \u{2192} axis-aligned"
                } else if vertical {
                    "vertical (bbox width = 0)"
                } else {
                    "horizontal (bbox height = 0)"
                };

                let ln = linha_de(&txt, m.start());
                total += 1;
                saida.push_str(&format!(
                    "{}:{}: <line> is {} but has filter=\"url(#{})\" \u{2192} zero-area filter region makes the line + arrowhead INVISIBLE.\n",
                    mostrar(f), ln, kind, fid
            ));
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} axis-aligned <line>(s) carry a bbox-relative glow/blur filter. They render NOTHING in the video (only their <text> labels show).\n",
            total
        ));
        saida.push_str("FIX (pick one):\n");
        saida.push_str("  1. BEST \u{2014} remove filter=\"url(#\u{2026})\" from the arrow/line; use a thicker stroke.\n");
        saida.push_str("  2. Make the filter absolute so it ignores the degenerate bbox:\n");
        saida.push_str("       <filter id=\"fGlow\" filterUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"<viewBoxW>\" height=\"<viewBoxH>\">\u{2026}</filter>\n");
        saida.push_str("  3. Apply the glow to a wrapping <g> with a non-degenerate child.\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        Ok(json!({
            "saida": format!("OK: no axis-aligned filtered <line>s across {} file(s).\n", files.len()),
            "codigo": 0
        }))
    }
}

pub fn check_circuit_inventory(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({
            "saida": "",
            "codigo": 1
        }));
    }

    // Single-instance instruments — canonical keyword -> human name.
    let instruments: [(&str, &str); 5] = [
        (
            "\u{53d8}\u{963b}\u{5668}",
            "\u{53d8}\u{963b}\u{5668} (rheostat/\u{6ed1}\u{52a8}\u{53d8}\u{963b}\u{5668})",
        ),
        (
            "\u{7535}\u{6d41}\u{8868}",
            "\u{7535}\u{6d41}\u{8868} (ammeter)",
        ),
        (
            "\u{7535}\u{538b}\u{8868}",
            "\u{7535}\u{538b}\u{8868} (voltmeter)",
        ),
        ("\u{7535}\u{952e}", "\u{5f00}\u{5173} (switch)"),
        ("\u{5f00}\u{5173}", "\u{5f00}\u{5173} (switch)"),
    ];

    let circuit_signals: [&str; 15] = [
        "\u{53d8}\u{963b}\u{5668}",
        "\u{7535}\u{6d41}\u{8868}",
        "\u{7535}\u{538b}\u{8868}",
        "\u{5f00}\u{5173}",
        "\u{7535}\u{952e}",
        "\u{7535}\u{6e90}",
        "\u{7535}\u{6c60}",
        "\u{7535}\u{8def}",
        "\u{7535}\u{6d41}",
        "\u{7535}\u{538b}",
        "sch-battery",
        "sch-ammeter",
        "sch-voltmeter",
        "sch-switch",
        "sch-resistor",
    ];

    let re_svg =
        Regex::new(r"(?s)<svg\b[^>]*>.*?</svg>").map_err(|e| err("ValueError", &e.to_string()))?;
    let re_text = Regex::new(r"(?s)<text\b[^>]*>(.*?)</text>")
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_tag = Regex::new(r"<[^>]+>").map_err(|e| err("ValueError", &e.to_string()))?;
    let re_entity =
        Regex::new(r"&[a-zA-Z#0-9]+;").map_err(|e| err("ValueError", &e.to_string()))?;

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };

        let sig_count = circuit_signals.iter().filter(|&&s| txt.contains(s)).count();
        if sig_count < 2 {
            continue;
        }

        for sm in re_svg.find_iter(&txt) {
            let svg = sm.as_str();
            let base = sm.start();
            let mut seen: HashMap<&str, Vec<(usize, String)>> = HashMap::new();

            for tm in re_text.captures_iter(svg) {
                let raw_content = tm.get(1).map_or("", |m| m.as_str());
                let no_tags = re_tag.replace_all(raw_content, "");
                let no_entities = re_entity.replace_all(&no_tags, "");
                let content = strip(&no_entities);
                if content.is_empty() {
                    continue;
                }

                let mut kw_found: Option<&str> = None;
                for &(kw, _) in &instruments {
                    if content.contains(kw) {
                        kw_found = Some(kw);
                        break;
                    }
                }

                if let Some(kw) = kw_found {
                    let ln = linha_de(&txt, base + tm.get(0).map_or(0, |x| x.start()));
                    seen.entry(kw).or_default().push((ln, content.to_string()));
                }
            }

            for (kw, occ) in &seen {
                if occ.len() > 1 {
                    let name = instruments.iter().find(|&&(k, _)| k == *kw).unwrap().1;
                    let lines_desc: Vec<String> = occ
                        .iter()
                        .map(|(ln, lbl)| format!("line {} ('{}')", ln, lbl))
                        .collect();
                    let lines_str = lines_desc.join(", ");
                    for (ln, lbl) in occ {
                        total += 1;
                        saida.push_str(&format!(
                            "{}:{}: duplicated single-instance instrument {}: appears {}\u{d7} in ONE circuit diagram [{}] \u{2014} a K12 circuit has exactly ONE {}; do NOT add a second to fill/balance the loop (\u{77ed}\u{8fb9}\u{53ea}\u{8d70}\u{5bfc}\u{7ebf}\u{5373}\u{53ef})\n",
                            mostrar(f),
                            ln,
                            name,
                            occ.len(),
                            lines_str,
                            kw
                    ));
                    }
                }
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} duplicated-instrument occurrence(s) in circuit scene(s).\n",
            total
        ));
        saida.push_str("FIX:\n");
        saida.push_str("  - Each of \u{53d8}\u{963b}\u{5668}/\u{7535}\u{6d41}\u{8868}/\u{7535}\u{538b}\u{8868}/\u{5f00}\u{5173} must appear EXACTLY ONCE per circuit (these are single-instance instruments in K12 experiments).\n");
        saida.push_str("  - If you duplicated one to fill a side of the rectangular loop, DELETE the extra box \u{2014} an empty side may be just a wire (\u{5bfc}\u{7ebf}), it does not need a component.\n");
        saida.push_str(
            "  - Verify the component set matches the problem's actual circuit before render.\n",
        );
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        Ok(json!({
            "saida": format!("OK: no duplicated single-instance instruments across {} file(s).\n", files.len()),
            "codigo": 0
        }))
    }
}
