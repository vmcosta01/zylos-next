//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

// --- Regex Patterns ---

// check_caption_position
static RE_RULE_POS: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_CAPTION_EL_POS: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_POS_ABS: OnceLock<regex::Regex> = OnceLock::new();
static RE_BOTTOM: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_TOP: OnceLock<fancy_regex::Regex> = OnceLock::new();

// check_caption_safe_zone
static RE_PAD_BOTTOM: OnceLock<regex::Regex> = OnceLock::new();
static RE_PAD_SHORT: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_CALC: OnceLock<regex::Regex> = OnceLock::new();
static RE_VAR: OnceLock<regex::Regex> = OnceLock::new();
static RE_PX: OnceLock<regex::Regex> = OnceLock::new();
static RE_SCENE_CONTENT_CSS: OnceLock<regex::Regex> = OnceLock::new();
static RE_SCENE_CONTENT_TAG: OnceLock<regex::Regex> = OnceLock::new();
static RE_STYLE_ATTR: OnceLock<regex::Regex> = OnceLock::new();
static RE_SCENE_CONTENT_OPEN: OnceLock<regex::Regex> = OnceLock::new();

// check_caption_size
static RE_RULE_SIZE: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_FONT_PX: OnceLock<regex::Regex> = OnceLock::new();
static RE_CAPTION_TAG_SIZE: OnceLock<fancy_regex::Regex> = OnceLock::new();

fn get_re_rule_pos() -> &'static fancy_regex::Regex {
    RE_RULE_POS.get_or_init(|| fancy_regex::Regex::new(r"(?s)(?P<sel>[^{}]+)\{(?P<body>[^{}]*)\}").unwrap())
}
fn get_re_caption_el_pos() -> &'static fancy_regex::Regex {
    RE_CAPTION_EL_POS.get_or_init(|| fancy_regex::Regex::new(r#"(?i)<[^>]*class\s*=\s*(['"])[^'"]*caption[^'"]*\1"#).unwrap())
}
fn get_re_pos_abs() -> &'static regex::Regex {
    RE_POS_ABS.get_or_init(|| regex::Regex::new(r"(?i)position\s*:\s*(absolute|fixed)").unwrap())
}
fn get_re_bottom() -> &'static fancy_regex::Regex {
    RE_BOTTOM.get_or_init(|| fancy_regex::Regex::new(r"(?i)(?<![-\w])bottom\s*:\s*(-?\d+(?:\.\d+)?)(px|%|em|rem|vh)").unwrap())
}
fn get_re_top() -> &'static fancy_regex::Regex {
    RE_TOP.get_or_init(|| fancy_regex::Regex::new(r"(?i)(?<![-\w])top\s*:\s*(?!auto)(-?\d+(?:\.\d+)?)(px|%|em|rem|vh)").unwrap())
}

fn get_re_pad_bottom() -> &'static regex::Regex {
    RE_PAD_BOTTOM.get_or_init(|| regex::Regex::new(r"(?i)padding-bottom\s*:\s*(\d+(?:\.\d+)?)px").unwrap())
}
fn get_re_pad_short() -> &'static fancy_regex::Regex {
    RE_PAD_SHORT.get_or_init(|| fancy_regex::Regex::new(r"(?i)(?<![-\w])padding\s*:\s*([^;{}]+)").unwrap())
}
fn get_re_calc() -> &'static regex::Regex {
    RE_CALC.get_or_init(|| regex::Regex::new(r"(?i)height\s*:\s*calc\(\s*100%\s*-\s*(\d+(?:\.\d+)?)px").unwrap())
}
fn get_re_var() -> &'static regex::Regex {
    RE_VAR.get_or_init(|| regex::Regex::new(r"(?i)--caption-safe|var\(\s*--caption-safe").unwrap())
}
fn get_re_px() -> &'static regex::Regex {
    RE_PX.get_or_init(|| regex::Regex::new(r"(?i)^(\d+(?:\.\d+)?)px$").unwrap())
}
fn get_re_scene_content_css() -> &'static regex::Regex {
    RE_SCENE_CONTENT_CSS.get_or_init(|| regex::Regex::new(r"\.scene-content\s*\{([^}]*)\}").unwrap())
}
fn get_re_scene_content_tag() -> &'static regex::Regex {
    RE_SCENE_CONTENT_TAG.get_or_init(|| regex::Regex::new(r#"<div[^>]*class="[^"]*\bscene-content\b[^"]*"[^>]*>"#).unwrap())
}
fn get_re_style_attr() -> &'static regex::Regex {
    RE_STYLE_ATTR.get_or_init(|| regex::Regex::new(r#"style="([^"]*)""#).unwrap())
}
fn get_re_scene_content_open() -> &'static regex::Regex {
    RE_SCENE_CONTENT_OPEN.get_or_init(|| regex::Regex::new(r"\.scene-content\s*\{").unwrap())
}

fn get_re_rule_size() -> &'static fancy_regex::Regex {
    RE_RULE_SIZE.get_or_init(|| fancy_regex::Regex::new(r"(?s)(?P<sel>[^{}]+)\{(?P<body>[^{}]*)\}").unwrap())
}
fn get_re_font_px() -> &'static regex::Regex {
    RE_FONT_PX.get_or_init(|| regex::Regex::new(r"(?i)font-size\s*:\s*(\d+(?:\.\d+)?)px").unwrap())
}
fn get_re_caption_tag_size() -> &'static fancy_regex::Regex {
    RE_CAPTION_TAG_SIZE.get_or_init(|| fancy_regex::Regex::new(r#"(?is)<[^>]*class\s*=\s*(?P<q1>['"])[^'"]*caption[^'"]*(?P=q1)[^>]*style\s*=\s*(?P<q2>['"])(?P<style>[^'"]*)(?P=q2)[^>]*>"#).unwrap())
}

// --- Helpers ---

fn caption_rules(txt: &str) -> Vec<(usize, String, String)> {
    let mut out = Vec::new();
    let re = get_re_rule_pos();
    { let iter = re.captures_iter(txt);
        for cap_res in iter {
            if let Ok(cap) = cap_res {
                if let (Some(sel_m), Some(body_m)) = (cap.name("sel"), cap.name("body")) {
                    let sel = sel_m.as_str();
                    if sel.to_lowercase().contains("caption") {
                        out.push((
                            sel_m.start(),
                            strip(sel).to_string(),
                            body_m.as_str().to_string(),
                        ));
                    }
                }
            }
        }
    }
    out
}

fn shorthand_bottom_px(value: &str) -> Option<f64> {
    let toks: Vec<&str> = strip(value).split_whitespace().collect();
    if toks.is_empty() {
        return None;
    }
    let idx = if toks.len() < 3 { 0 } else { 2 };
    if idx >= toks.len() {
        return None;
    }
    let tok = toks[idx];
    if let Some(m) = get_re_px().captures(tok) {
        if let Some(g) = m.get(1) {
            if let Ok(v) = g.as_str().parse::<f64>() {
                return Some(v);
            }
        }
    }
    None
}

fn reserved_px(style: &str) -> f64 {
    if get_re_var().is_match(style) {
        return f64::INFINITY;
    }
    let mut best = 0.0f64;

    if let Some(m) = get_re_pad_bottom().find(style) {
        // Regex crate match gives bytes, but group(1) extraction needs captures
    }
    // Use captures for pad_bottom
    if let Some(caps) = get_re_pad_bottom().captures(style) {
        if let Some(m) = caps.get(1) {
            if let Ok(v) = m.as_str().parse::<f64>() {
                if v > best { best = v; }
            }
        }
    }

    { let iter = get_re_pad_short().captures_iter(style);
        for res in iter {
            if let Ok(cap) = res {
                if let Some(g) = cap.get(1) {
                    if let Some(b) = shorthand_bottom_px(g.as_str()) {
                        if b > best { best = b; }
                    }
                }
            }
        }
    }

    if let Some(caps) = get_re_calc().captures(style) {
        if let Some(m) = caps.get(1) {
            if let Ok(v) = m.as_str().parse::<f64>() {
                if v > best { best = v; }
            }
        }
    }

    best
}

// --- Exports ---

pub fn check_caption_position(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();
    let mut codigo = 0;

    let index_rel = "index.html";
    let comps = dist.glob("compositions/*.html");
    
    let has_index = dist.existe(index_rel);
    if !has_index && comps.is_empty() {
        // stderr only
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut hits: Vec<(String, usize, String)> = Vec::new();

    // (A) caption elements inside scene compositions
    for c in &comps {
        if let Some(txt) = dist.ler(c) {
            // Elements
            for m in get_re_caption_el_pos().find_iter(&txt).filter_map(|m| m.ok()) {
                let line = linha_de(&txt, m.start());
                hits.push((c.clone(), line, "caption element inside a scene composition \u{2014} captions must live only in index.html's root track (inside a scene they land top/middle, not bottom)".to_string()));
            }
            // Rules
            for (idx, sel, body) in caption_rules(&txt) {
                let has_pos = get_re_pos_abs().is_match(&body);
                let has_top = get_re_top().find(&body).ok().flatten().is_some();
                let has_bot = get_re_bottom().find(&body).ok().flatten().is_some();
                
                if has_pos || has_top || has_bot {
                    let line = linha_de(&txt, idx);
                    let sel_trunc = if sel.chars().count() > 40 {
                        sel.chars().take(40).collect::<String>()
                    } else {
                        sel.clone()
                    };
                    hits.push((c.clone(), line, format!("caption CSS rule `{}` inside a scene composition \u{2014} move it to index.html", sel_trunc)));
                }
            }
        }
    }

    // (B)/(C) index.html checks
    if has_index {
        if let Some(txt) = dist.ler(index_rel) {
            let rules = caption_rules(&txt);
            let has_caption_el = get_re_caption_el_pos().is_match(&txt).unwrap_or(false) || !rules.is_empty();
            
            if has_caption_el {
                let any_abs = rules.iter().any(|(_, _, b)| get_re_pos_abs().is_match(b));
                let any_bottom = rules.iter().any(|(_, _, b)| get_re_bottom().find(b).ok().flatten().is_some());

                for (idx, sel, body) in &rules {
                    if let Ok(Some(mt)) = get_re_top().captures(body) {
                        let val = mt.get(1).map_or("", |m| m.as_str());
                        let unit = mt.get(2).map_or("", |m| m.as_str());
                        let line = linha_de(&txt, *idx);
                        let sel_trunc = if sel.chars().count() > 40 {
                            sel.chars().take(40).collect::<String>()
                        } else {
                            sel.clone()
                        };
                        hits.push((index_rel.to_string(), line, format!("caption rule `{}` uses `top:{}{}` \u{2192} caption sits at top/middle; anchor with `bottom:` and remove `top:`", sel_trunc, val, unit)));
                    }
                }

                if !any_abs {
                    let base = rules.first().map_or(0, |(i, _, _)| *i);
                    let line = linha_de(&txt, base);
                    hits.push((index_rel.to_string(), line, "no caption rule is `position:absolute`/`fixed` \u{2192} caption flows to the TOP; add `position:absolute; bottom:48px; left:50%; transform:translateX(-50%)`".to_string()));
                }

                if !any_bottom {
                    let base = rules.first().map_or(0, |(i, _, _)| *i);
                    let line = linha_de(&txt, base);
                    hits.push((index_rel.to_string(), line, "no caption rule sets `bottom:` \u{2192} caption is not pinned to the bottom; add `bottom:48px` (and do not use `top:`)".to_string()));
                }
            }
        }
    }

    if !hits.is_empty() {
        for (f, line, msg) in &hits {
            saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
        }
        saida.push_str(&format!("\nFAIL: {} caption-position issue(s) \u{2192} the subtitle is not fixed at the bottom (\u{6709}\u{7684}\u{5b57}\u{5e55}\u{5728}\u{6700}\u{4e0a}\u{65b9}/\u{4e2d}\u{90e8}\u{906e}\u{6321}\u{5185}\u{5bb9}).\n", hits.len()));
        saida.push_str("FIX: put ALL caption bars in index.html's root track (data-track-index=\"2\"), and style them\n");
        saida.push_str("     `position:absolute; bottom:48px; left:50%; transform:translateX(-50%);` \u{2014} never `top:`,\n");
        saida.push_str("     never inside a scene composition.\n");
        codigo = 1;
    } else {
        saida.push_str("OK: caption is pinned to the bottom (absolute + bottom, root-level only).\n");
        codigo = 0;
    }

    Ok(json!({"saida": saida, "codigo": codigo}))
}

pub fn check_caption_safe_zone(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();
    let mut codigo = 0;
    let min_px = 140.0f64;
    let recommend = 180;

    let files = dist.glob("compositions/*.html");
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut total = 0;
    for f in &files {
        if let Some(txt) = dist.ler(f) {
            let mut css_bodies = Vec::new();
            for m in get_re_scene_content_css().captures_iter(&txt) {
                if let Some(g) = m.get(1) {
                    css_bodies.push(g.as_str().to_string());
                }
            }

            let mut inline_styles = Vec::new();
            for m in get_re_scene_content_tag().find_iter(&txt) {
                let tag_str = m.as_str();
                let style_val = get_re_style_attr().captures(tag_str)
                    .and_then(|c| c.get(1))
                    .map_or("", |g| g.as_str());
                inline_styles.push((m.start(), style_val.to_string()));
            }

            if css_bodies.is_empty() && inline_styles.is_empty() {
                continue;
            }

            let mut best = 0.0f64;
            for b in &css_bodies {
                let r = reserved_px(b);
                if r > best { best = r; }
            }
            for (_, s) in &inline_styles {
                let r = reserved_px(s);
                if r > best { best = r; }
            }

            if best < min_px {
                let idx = get_re_scene_content_open().find(&txt)
                    .map(|m| m.start())
                    .unwrap_or_else(|| inline_styles.first().map_or(0, |(i, _)| *i));
                
                let line = linha_de(&txt, idx);
                let shown = if best == 0.0 {
                    "no bottom reserve".to_string()
                } else {
                    format!("only {}px reserved", fmt_g(best, 6))
                };
                
                saida.push_str(&format!("{}:{}: `.scene-content` does not reserve the caption safe zone ({}; need >= {}px)\n", 
                    mostrar(f), line, shown, fmt_g(min_px, 6)));
                total += 1;
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!("\nFAIL: {} scene(s) do not reserve the bottom caption safe zone \u{2192} the subtitle bar will cover scene content (\u{5b57}\u{5e55}\u{906e}\u{6321}\u{753b}\u{9762}).\n", total));
        saida.push_str(&format!("FIX: reserve the bottom {}px so content floats in the top ~900px, e.g.\n", recommend));
        saida.push_str("       .scene-content { width:100%; height:100%; box-sizing:border-box;\n");
        saida.push_str(&format!("                        padding: 40px 60px {}px; }}\n", recommend));
        saida.push_str("     (keep height:100% for vertical centering; border-box makes the padding\n");
        saida.push_str("      subtract from the 1080px box so content ends ~y900, clear of the caption.)\n");
        codigo = 1;
    } else {
        saida.push_str(&format!("OK: every scene reserves the caption safe zone (>= {}px) across {} file(s).\n", fmt_g(min_px, 6), files.len()));
        codigo = 0;
    }

    Ok(json!({"saida": saida, "codigo": codigo}))
}

pub fn check_caption_size(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();
    let mut codigo = 0;
    let max_px = 44.0f64;
    let recommend = "36-40px";

    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut total = 0;
    for f in &files {
        if let Some(txt) = dist.ler(f) {
            // 1) CSS rules
            { let iter = get_re_rule_size().captures_iter(&txt);
                for cap_res in iter {
                    if let Ok(cap) = cap_res {
                        if let (Some(sel_m), Some(body_m)) = (cap.name("sel"), cap.name("body")) {
                            let sel = sel_m.as_str();
                            if sel.to_lowercase().contains("caption") {
                                for fm in get_re_font_px().captures_iter(body_m.as_str()) {
                                    if let Some(g) = fm.get(1) {
                                        if let Ok(px) = g.as_str().parse::<f64>() {
                                            if px > max_px {
                                                let line = linha_de(&txt, sel_m.start());
                                                let sel_clean = strip(sel);
                                                let sel_trunc = if sel_clean.chars().count() > 50 {
                                                    sel_clean.chars().take(50).collect::<String>()
                                                } else {
                                                    sel_clean.to_string()
                                                };
                                                saida.push_str(&format!("{}:{}: caption font-size {}px exceeds {}px \u{2014} {} {{ font-size:{}px }}\n",
                                                    mostrar(f), line, fmt_g(px, 6), fmt_g(max_px, 6), sel_trunc, g.as_str()));
                                                total += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // 2) Inline styles on caption tags
            { let iter = get_re_caption_tag_size().captures_iter(&txt);
                for cap_res in iter {
                    if let Ok(cap) = cap_res {
                        if let Some(style_m) = cap.name("style") {
                            let style_body = style_m.as_str();
                            // We need the start of the whole match for line number
                            // fancy_regex Captures doesn't expose full match start easily via name, 
                            // but we can use cap.get(0)
                            if let Some(full_m) = cap.get(0) {
                                for fm in get_re_font_px().captures_iter(style_body) {
                                    if let Some(g) = fm.get(1) {
                                        if let Ok(px) = g.as_str().parse::<f64>() {
                                            if px > max_px {
                                                let line = linha_de(&txt, full_m.start());
                                                saida.push_str(&format!("{}:{}: caption font-size {}px exceeds {}px \u{2014} inline style font-size:{}px\n",
                                                    mostrar(f), line, fmt_g(px, 6), fmt_g(max_px, 6), g.as_str()));
                                                total += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!("\nFAIL: {} caption font-size(s) over {}px \u{2192} subtitle too large / wraps and dominates the frame.\n", total, fmt_g(max_px, 6)));
        saida.push_str(&format!("FIX: set caption font-size to {} (the skill template uses 36px). Captions sit at the bottom on a 1920x1080 canvas.\n", recommend));
        codigo = 1;
    } else {
        saida.push_str(&format!("OK: all caption font-sizes <= {}px across {} file(s).\n", fmt_g(max_px, 6), files.len()));
        codigo = 0;
    }

    Ok(json!({"saida": saida, "codigo": codigo}))
}
