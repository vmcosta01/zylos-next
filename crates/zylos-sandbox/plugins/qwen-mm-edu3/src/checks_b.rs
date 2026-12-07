//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

// ============================================================================
// Regex helpers & patterns
// ============================================================================

fn re_cjk() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"[\u{4e00}-\u{9fff}\u{3400}-\u{4dbf}\u{f900}-\u{faff}\u{3040}-\u{30ff}]").unwrap()
    })
}

fn re_svg_text() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r"(?is)<(text|tspan)\b([^>]*)>(.*?)</\1>").unwrap()
    })
}

fn re_inline_ff() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r#"(?is)<[^>]*\bstyle[\s\x1c-\x1f]*=[\s\x1c-\x1f]*(?P<q>['"])[^'"]*font-family[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(?P<ff>[^;'"]+)[^'"]*(?P=q)[^>]*>(?P<txt>[^<]*)"#).unwrap()
    })
}

fn re_ff_attr() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r#"(?i)font-family[\s\x1c-\x1f]*=[\s\x1c-\x1f]*(?P<q>['"])(?P<ff>[^'"]*)(?P=q)"#).unwrap()
    })
}

fn re_ff_in_style() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r#"(?i)font-family[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(?P<ff>[^;'"}]+)"#).unwrap()
    })
}

fn re_cjk_font_ok() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"(?i)noto[\s\x1c-\x1f]*sans[\s\x1c-\x1f]*(sc|cjk)|source[\s\x1c-\x1f]*han|\u{5fae}\u{8f6f}\u{96c5}\u{9ed1}|\u{9ed1}\u{4f53}|\u{5b8b}\u{4f53}").unwrap()
    })
}

fn re_strip_tags() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"<[^>]+>").unwrap())
}

fn re_style_block() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r"(?is)<style\b[^>]*>(.*?)</style>").unwrap()
    })
}

fn re_css_class_rule() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"\.([A-Za-z][\w-]*)[\s\x1c-\x1f]*\{([^}]*)\}").unwrap()
    })
}

fn re_ff_decl() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"(?i)font-family[\s\x1c-\x1f]*:[\s\x1c-\x1f]*([^;}]+)").unwrap())
}

fn re_element_with_class() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r#"<([a-zA-Z][\w-]*)\b([^>]*)\bclass[\s\x1c-\x1f]*=[\s\x1c-\x1f]*(["'])([^"']*)\3([^>]*)>([^<]*)"#).unwrap()
    })
}

fn re_root_div() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r#"(?i)<div\b[^>]*\bdata-composition-id[\s\x1c-\x1f]*=[\s\x1c-\x1f]*"([^"]+)"[^>]*>"#).unwrap()
    })
}

fn re_script_style() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r"(?is)<(script|style)\b[^>]*>.*?</\1>").unwrap()
    })
}

fn re_cm_spans() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r#"(?is)<span\b[^>]*\bclass="[^"]*\bcm\b[^"]*"[^>]*>.*?</span>"#).unwrap()
    })
}

fn re_data_tex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r#"(?s)\bdata-tex="[^"]*""#).unwrap())
}

fn re_tags() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"<[^>]+>").unwrap())
}

fn re_false_positives() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"(?i)\b(?:fraction|fractions|fractional|refraction|diffraction|infractions?)\b").unwrap()
    })
}

fn frac_patterns() -> &'static [(fancy_regex::Regex, &'static str); 5] {
    static PATTERNS: OnceLock<[(fancy_regex::Regex, &'static str); 5]> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            (fancy_regex::Regex::new(r"(?i)\bdfrac\b|\bdfrac\{").unwrap(), "dfrac (from \\dfrac with \\d eaten by JS)"),
            (fancy_regex::Regex::new(r"(?i)\btfrac\b|\btfrac\{").unwrap(), "tfrac (from \\tfrac with \\t eaten by JS)"),
            (fancy_regex::Regex::new(r"(?<!\w)frac\{").unwrap(), "frac{ (raw \\frac not rendered by KaTeX)"),
            (fancy_regex::Regex::new(r"(?<!\w)rac\{").unwrap(), "rac{ (from \\frac with \\f eaten by JS)"),
            (fancy_regex::Regex::new(r"\bdfrac\d").unwrap(), "dfrac+digit (e.g. dfrac12 = unrendered \\dfrac{1}{2})"),
        ]
    })
}

// ============================================================================
// check_cjk_font
// ============================================================================

pub fn check_cjk_font(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut saida = String::new();
    let mut total: usize = 0;

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };
        let hits = scan_cjk_font(&dist, f, &txt);
        for (line, msg) in hits {
            total += 1;
            saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} CJK-on-non-CJK-font issue(s) \u{2192} Chinese renders as NO GLYPH / \u{8c46}\u{8150}\u{5757}.\n",
            total
        ));
        saida.push_str("FIX: any element whose text contains Chinese MUST use a stack that includes \"Noto Sans SC\",\n");
        saida.push_str("     e.g. font-family=\"Noto Sans SC, Inter, sans-serif\". Keep Inter only for pure Latin\n");
        saida.push_str("     labels (v, F, N, digits, units). The sandbox ships no other CJK font.\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        saida.push_str(&format!(
            "OK: all CJK text uses a CJK-capable font across {} file(s).\n",
            files.len()
        ));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}

fn scan_cjk_font(dist: &Dist, _path: &str, txt: &str) -> Vec<(usize, String)> {
    let mut hits: Vec<(usize, String)> = Vec::new();

    // 1) SVG <text>/<tspan>
    { let iter = re_svg_text().captures_iter(txt);
        for cap_result in iter {
            let cap = match cap_result {
                Ok(c) => c,
                Err(_) => continue,
            };
            let tag_name = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let attrs = cap.get(2).map(|m| m.as_str()).unwrap_or("");
            let inner = cap.get(3).map(|m| m.as_str()).unwrap_or("");
            let content = re_strip_tags().replace_all(inner, "").to_string();
            if !re_cjk().is_match(&content) {
                continue;
            }
            let ff_attr = re_ff_attr().captures(attrs).ok().flatten().and_then(|c| c.name("ff").map(|m| m.as_str().to_string()));
            let ff_style = re_ff_in_style().captures(attrs).and_then(|c| c.name("ff").map(|m| m.as_str().to_string()));
            let ff = ff_attr.filter(|v| !v.is_empty()).or(ff_style.filter(|v| !v.is_empty()));
            let ff = match ff {
                Some(v) => v,
                None => continue,
            };
            if re_cjk_font_ok().is_match(&ff) {
                continue;
            }
            let snippet_chars: String = strip(&content).chars().take(16).collect();
            let ff_trimmed: String = strip(&ff).chars().take(40).collect();
            let m_start = cap.get(0).map(|m| m.start()).unwrap_or(0);
            let line = linha_de(txt, m_start);
            hits.push((
                line,
                format!(
                    "<{}> font-family=\"{}\" has no CJK glyphs but text is Chinese (\"{}\") \u{2192} renders as NO GLYPH/\u{8c46}\u{8150}\u{5757}",
                    tag_name, ff_trimmed, snippet_chars
                ),
            ));
        }
    }

    // 2) HTML inline font-family
    { let iter = re_inline_ff().captures_iter(txt);
        for cap_result in iter {
            let cap = match cap_result {
                Ok(c) => c,
                Err(_) => continue,
            };
            let ff = cap.name("ff").map(|m| m.as_str()).unwrap_or("");
            let following = cap.name("txt").map(|m| m.as_str()).unwrap_or("");
            if re_cjk().is_match(following) && !re_cjk_font_ok().is_match(ff) {
                let ff_trimmed: String = strip(ff).chars().take(40).collect();
                let follow_trimmed: String = strip(following).chars().take(16).collect();
                let m_start = cap.get(0).map(|m| m.start()).unwrap_or(0);
                let line = linha_de(txt, m_start);
                hits.push((
                    line,
                    format!(
                        "inline font-family:{} has no CJK glyphs but text is Chinese (\"{}\") \u{2192} renders as NO GLYPH/\u{8c46}\u{8150}\u{5757}",
                        ff_trimmed, follow_trimmed
                    ),
                ));
            }
        }
    }

    // 3) CSS CLASS rules
    let mut risky: Vec<(String, String)> = Vec::new();
    { let style_iter = re_style_block().captures_iter(txt);
        for sm_result in style_iter {
            let sm = match sm_result {
                Ok(c) => c,
                Err(_) => continue,
            };
            let style_body = sm.get(1).map(|m| m.as_str()).unwrap_or("");
            for rm in re_css_class_rule().captures_iter(style_body) {
                let name = rm.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
                let body = rm.get(2).map(|m| m.as_str()).unwrap_or("");
                if name.to_lowercase().contains("katex") {
                    continue;
                }
                if let Some(ffm) = re_ff_decl().captures(body) {
                    let ff_val = ffm.get(1).map(|m| m.as_str()).unwrap_or("");
                    if re_cjk_font_ok().is_match(ff_val) {
                        risky.retain(|(n, _)| n != &name);
                    } else {
                        let trimmed: String = strip(ff_val).chars().take(40).collect();
                        risky.retain(|(n, _)| n != &name);
                        risky.push((name, trimmed));
                    }
                }
            }
        }
    }

    if !risky.is_empty() {
        for em in re_element_with_class().captures_iter(txt).filter_map(Result::ok) {
            let attrs_pre = em.get(2).map(|m| m.as_str()).unwrap_or("");
            let attrs_post = em.get(5).map(|m| m.as_str()).unwrap_or("");
            let attrs_all = format!("{}{}", attrs_pre, attrs_post);
            let classes_str = em.get(4).map(|m| m.as_str()).unwrap_or("");
            let following = em.get(6).map(|m| m.as_str()).unwrap_or("");
            if !re_cjk().is_match(following) {
                continue;
            }
            if let Some(inline_ff) = re_ff_decl().captures(&attrs_all) {
                let iv = inline_ff.get(1).map(|m| m.as_str()).unwrap_or("");
                if re_cjk_font_ok().is_match(iv) {
                    continue;
                }
            }
            let classes: Vec<&str> = classes_str.split(crate::py::e_espaco_python).filter(|s| !s.is_empty()).collect();
            let mut bad: Option<(&str, &str)> = None;
            for c in &classes {
                for (rn, rv) in &risky {
                    if rn == *c {
                        bad = Some((rn.as_str(), rv.as_str()));
                        break;
                    }
                }
                if bad.is_some() {
                    break;
                }
            }
            if let Some((bname, bval)) = bad {
                let follow_trimmed: String = strip(following).chars().take(16).collect();
                let m_start = em.get(0).map(|m| m.start()).unwrap_or(0);
                let line = linha_de(txt, m_start);
                hits.push((
                    line,
                    format!(
                        ".{} sets font-family:{} (no CJK glyphs) but its text is Chinese (\"{}\") \u{2192} renders as NO GLYPH/\u{8c46}\u{8150}\u{5757}. Add \"Noto Sans SC\" to that class.",
                        bname, bval, follow_trimmed
                    ),
                ));
            }
        }
    }

    hits
}

// ============================================================================
// check_composition_root_id
// ============================================================================

pub fn check_composition_root_id(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut saida = String::new();
    let mut total: usize = 0;

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };
        let hits = scan_composition_root_id(f, &txt);
        for (line, msg) in hits {
            total += 1;
            saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} composition(s) scope CSS/JS to `#<composition-id>` with no matching root `id` \u{2192} silent no-op (blank formulas / unstyled scene).\n",
            total
        ));
        saida.push_str("FIX: give the root `<div data-composition-id=\"X\" id=\"X\" \u{2026}>` (both attributes), or scope via class/attribute selector / getElementById instead of `#X`.\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        saida.push_str(&format!(
            "OK: no missing-root-id selector scoping across {} file(s).\n",
            files.len()
        ));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}

fn scan_composition_root_id(_path: &str, txt: &str) -> Vec<(usize, String)> {
    let mut hits: Vec<(usize, String)> = Vec::new();

    let m = match re_root_div().captures(txt) {
        Some(c) => c,
        None => return hits,
    };
    let cid = m.get(1).map(|mm| mm.as_str()).unwrap_or("");
    if cid.is_empty() {
        return hits;
    }

    // Check if #cid is referenced (not followed by word char or hyphen)
    let ref_pattern = format!(r"#{}(?![\w-])", regex::escape(cid));
    let ref_re = match fancy_regex::Regex::new(&ref_pattern) {
        Ok(r) => r,
        Err(_) => return hits,
    };
    let ref_match = match ref_re.find(txt) {
        Ok(Some(mm)) => mm,
        _ => return hits,
    };

    // Check standalone id="cid" not preceded by word char or hyphen
    let id_pattern = format!(r#"(?<![\w-])id[\s\x1c-\x1f]*=[\s\x1c-\x1f]*"{}""#, regex::escape(cid));
    let id_re = match fancy_regex::Regex::new(&id_pattern) {
        Ok(r) => r,
        Err(_) => return hits,
    };
    let has_id = match id_re.is_match(txt) {
        Ok(b) => b,
        Err(_) => false,
    };
    if has_id {
        return hits;
    }

    // Check KaTeX scoped
    let katex_pattern = format!(r#"querySelectorAll\([\s\x1c-\x1f]*["']#{}\b"#, regex::escape(cid));
    let katex_re = match regex::Regex::new(&katex_pattern) {
        Ok(r) => r,
        Err(_) => return hits,
    };
    let katex_scoped = katex_re.is_match(txt);

    let detail = if katex_scoped {
        format!(
            "its KaTeX render loop is scoped there (querySelectorAll(\"#{} [data-tex]\")) \u{2192} 0 matches \u{2192} NO formula is rendered (\u{516c}\u{5f0f}\u{5168}\u{7a7a})",
            cid
        )
    } else {
        "CSS/JS scoped to it will not apply".to_string()
    };

    let line = linha_de(txt, ref_match.start());
    let msg = format!(
        "scene root is <div data-composition-id=\"{}\"> but there is NO element with `id=\"{}\"`, yet the selector `#{}` is used here \u{2014} {}. `data-composition-id` is a data-attribute, NOT a DOM id. FIX: add `id=\"{}\"` to the root div (keep data-composition-id too), or use a class/attribute selector `[data-composition-id=\"{}\"] \u{2026}` / getElementById on inner ids.",
        cid, cid, cid, detail, cid, cid
    );
    hits.push((line, msg));
    hits
}

// ============================================================================
// check_frac_unrendered
// ============================================================================

pub fn check_frac_unrendered(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut saida = String::new();
    let mut total: usize = 0;

    for f in &files {
        let raw = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };
        let hits = scan_frac_unrendered(f, &raw);
        for (line, desc, matched, context) in hits {
            total += 1;
            saida.push_str(&format!(
                "{}:{}: UNRENDERED FRACTION in visible text: '{}' ({})\n",
                mostrar(f), line, matched, desc
            ));
            saida.push_str(&format!("         context: ...{}...\n", context));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} unrendered fraction(s) found in visible HTML text.\n",
            total
        ));
        saida.push_str("These will appear as garbled text (e.g. 'dfrac12') in the final video.\n");
        saida.push_str("\n");
        saida.push_str("COMMON FIXES:\n");
        saida.push_str("  1. Run: python3 scripts/fix_katex_escaping.py dist\n");
        saida.push_str("     (auto-fixes \\dfrac \u{2192} \\\\dfrac in JS strings)\n");
        saida.push_str("  2. Ensure KaTeX JS is loaded from local path: ./katex/katex.min.js\n");
        saida.push_str("  3. Ensure katex.render() calls have throwOnError: false\n");
        saida.push_str("  4. Re-run: python3 scripts/precheck.py dist\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        saida.push_str(&format!(
            "OK: no unrendered fractions in visible text across {} file(s).\n",
            files.len()
        ));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}

fn scan_frac_unrendered(_path: &str, raw: &str) -> Vec<(usize, String, String, String)> {
    // Strip script/style blocks
    let clean = re_script_style().replace_all(raw, " ").to_string();
    // Strip cm spans
    let clean = re_cm_spans().replace_all(&clean, " ").to_string();
    // Strip data-tex attributes
    let clean = re_data_tex().replace_all(&clean, " ").to_string();
    // Strip tags
    let text_only = re_tags().replace_all(&clean, " ").to_string();

    let mut hits: Vec<(usize, String, String, String)> = Vec::new();
    let total_ch = text_only.chars().count();

    for (pat, desc) in frac_patterns().iter() {
        let iter = match pat.find_iter(&text_only) {
            it => it,
        };
        for m_result in iter {
            let m = match m_result {
                Ok(mm) => mm,
                Err(_) => continue,
            };
            let m_start = m.start();
            let m_end = m.end();
            // False positive check
            // Python fatia por caractere: text_only[max(0, start-20):min(len, end+20)].
            let ini_ch = text_only[..m_start].chars().count();
            let fim_ch = ini_ch + text_only[m_start..m_end].chars().count();
            let ctx_ini = ini_ch.saturating_sub(20);
            let ctx_fim = std::cmp::min(total_ch, fim_ch + 20);
            let context_s: String = text_only.chars().skip(ctx_ini).take(ctx_fim - ctx_ini).collect();
            let context = context_s.as_str();
            if re_false_positives().is_match(context) {
                continue;
            }
            let matched = m.as_str().to_string();
            // Find approximate position in raw
            let approx_pos = raw.find(&matched).unwrap_or(0);
            let line = linha_de(raw, approx_pos);
            let context_trimmed = strip(context).to_string();
            hits.push((line, (*desc).to_string(), matched, context_trimmed));
        }
    }

    hits
}

