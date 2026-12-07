//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

// --- Regex para check_scene_layout ---

static RE_INSET: OnceLock<regex::Regex> = OnceLock::new();
static RE_POS_ABS: OnceLock<regex::Regex> = OnceLock::new();
static RE_FULL_H: OnceLock<regex::Regex> = OnceLock::new();
static RE_TOP_BOTTOM: OnceLock<regex::Regex> = OnceLock::new();
static RE_DISPLAY_FLEXGRID: OnceLock<regex::Regex> = OnceLock::new();
static RE_ALIGN_CENTER: OnceLock<regex::Regex> = OnceLock::new();
static RE_JUSTIFY_CENTER: OnceLock<regex::Regex> = OnceLock::new();
static RE_PLACE_CENTER: OnceLock<regex::Regex> = OnceLock::new();
static RE_SCENE_CONTENT_TAG: OnceLock<regex::Regex> = OnceLock::new();
static RE_STYLE_ATTR: OnceLock<regex::Regex> = OnceLock::new();
static RE_CLASS_ATTR: OnceLock<regex::Regex> = OnceLock::new();
static RE_FIRST_DIV: OnceLock<regex::Regex> = OnceLock::new();
static RE_HEIGHT_100_PCT: OnceLock<regex::Regex> = OnceLock::new();

fn re_inset() -> &'static regex::Regex {
    RE_INSET.get_or_init(|| regex::Regex::new(r"(?i)inset[\s\x1c-\x1f]*:[\s\x1c-\x1f]*0").unwrap())
}
fn re_pos_abs() -> &'static regex::Regex {
    RE_POS_ABS.get_or_init(|| regex::Regex::new(r"(?i)position[\s\x1c-\x1f]*:[\s\x1c-\x1f]*absolute").unwrap())
}
fn re_full_h() -> &'static regex::Regex {
    RE_FULL_H.get_or_init(|| regex::Regex::new(r"(?i)height[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(100%|100vh|1080px)").unwrap())
}
fn re_top_bottom() -> &'static regex::Regex {
    RE_TOP_BOTTOM.get_or_init(|| regex::Regex::new(r"(?i)top[\s\x1c-\x1f]*:[\s\x1c-\x1f]*0[^;]*;[^}]*bottom[\s\x1c-\x1f]*:[\s\x1c-\x1f]*0").unwrap())
}
fn re_display_flexgrid() -> &'static regex::Regex {
    RE_DISPLAY_FLEXGRID.get_or_init(|| regex::Regex::new(r"(?i)display[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(flex|inline-flex|grid|inline-grid)").unwrap())
}
fn re_align_center() -> &'static regex::Regex {
    RE_ALIGN_CENTER.get_or_init(|| regex::Regex::new(r"(?i)align-items[\s\x1c-\x1f]*:[\s\x1c-\x1f]*center").unwrap())
}
fn re_justify_center() -> &'static regex::Regex {
    RE_JUSTIFY_CENTER.get_or_init(|| regex::Regex::new(r"(?i)justify-content[\s\x1c-\x1f]*:[\s\x1c-\x1f]*center").unwrap())
}
fn re_place_center() -> &'static regex::Regex {
    RE_PLACE_CENTER.get_or_init(|| regex::Regex::new(r"(?i)place-(items|content)[\s\x1c-\x1f]*:[\s\x1c-\x1f]*center").unwrap())
}
fn re_scene_content_tag() -> &'static regex::Regex {
    RE_SCENE_CONTENT_TAG.get_or_init(|| regex::Regex::new(r#"<div[^>]*class="[^"]*\bscene-content\b[^"]*"[^>]*>"#).unwrap())
}
fn re_style_attr() -> &'static regex::Regex {
    RE_STYLE_ATTR.get_or_init(|| regex::Regex::new(r#"style="([^"]*)""#).unwrap())
}
fn re_class_attr() -> &'static regex::Regex {
    RE_CLASS_ATTR.get_or_init(|| regex::Regex::new(r#"class="([^"]*)""#).unwrap())
}
fn re_first_div() -> &'static regex::Regex {
    RE_FIRST_DIV.get_or_init(|| regex::Regex::new(r"<div\b[^>]*>").unwrap())
}
fn re_height_100_pct() -> &'static regex::Regex {
    RE_HEIGHT_100_PCT.get_or_init(|| regex::Regex::new(r"(?i)height[\s\x1c-\x1f]*:[\s\x1c-\x1f]*100%").unwrap())
}

// Lookbehind para css_rule_for_class: (?<![\w-]); regex cacheada por classe (wasm é single-thread)
thread_local! {
    static RE_CSS_RULE_CACHE: RefCell<HashMap<String, std::rc::Rc<fancy_regex::Regex>>> =
        RefCell::new(HashMap::new());
}

fn re_css_rule(cls: &str) -> std::rc::Rc<fancy_regex::Regex> {
    RE_CSS_RULE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache
            .entry(cls.to_string())
            .or_insert_with(|| {
                let pattern = format!(r"(?<![\w-])\.{}[\s\x1c-\x1f]*\{{([^}}]*)\}}", regex::escape(cls));
                std::rc::Rc::new(fancy_regex::Regex::new(&pattern).unwrap())
            })
            .clone()
    })
}

fn establishes_height(style: &str) -> bool {
    if re_full_h().is_match(style) {
        return true;
    }
    if re_pos_abs().is_match(style) && (re_inset().is_match(style) || re_top_bottom().is_match(style)) {
        return true;
    }
    false
}

fn establishes_centering(style: &str) -> bool {
    if !re_display_flexgrid().is_match(style) {
        return false;
    }
    if re_place_center().is_match(style) {
        return true;
    }
    re_align_center().is_match(style) && re_justify_center().is_match(style)
}

fn css_rule_for_class(txt: &str, cls: &str) -> String {
    let re = re_css_rule(cls);
    let mut bodies = Vec::new();
    // fancy_regex captures_iter retorna Result
    for cap in re.captures_iter(txt) {
        if let Ok(c) = cap {
            if let Some(m) = c.get(1) {
                bodies.push(m.as_str());
            }
        }
    }
    bodies.join(" ; ")
}

fn combined_style_for_div(txt: &str, tag: &str) -> String {
    let mut style = String::new();
    if let Some(sm) = re_style_attr().captures(tag) {
        if let Some(m) = sm.get(1) {
            style.push_str(m.as_str());
        }
    }
    if let Some(cm) = re_class_attr().captures(tag) {
        if let Some(m) = cm.get(1) {
            for cls in m.as_str().split(crate::py::e_espaco_python).filter(|s| !s.is_empty()) {
                style.push_str(" ; ");
                style.push_str(&css_rule_for_class(txt, cls));
            }
        }
    }
    style
}

fn first_child_div(txt: &str, after_idx: usize) -> String {
    if after_idx >= txt.len() {
        return String::new();
    }
    // fatia por bytes é segura aqui pois regex opera em bytes e <div começa com ASCII
    let slice = &txt[after_idx..];
    if let Some(m) = re_first_div().find(slice) {
        m.as_str().to_string()
    } else {
        String::new()
    }
}

struct LayoutHit {
    line: usize,
    msg: String,
}

fn scan_file_layout(dist: &Dist, rel: &str) -> Vec<LayoutHit> {
    let mut hits = Vec::new();
    let txt = match dist.ler(rel) {
        Some(t) => t,
        None => return hits,
    };

    let mut inline: Vec<(usize, usize, String)> = Vec::new();
    for m in re_scene_content_tag().find_iter(&txt) {
        inline.push((m.start(), m.end(), m.as_str().to_string()));
    }
    let css_rule = css_rule_for_class(&txt, "scene-content");

    if inline.is_empty() && css_rule.is_empty() {
        return hits;
    }

    let mut sc_inline_style = String::new();
    if let Some(first) = inline.first() {
        if let Some(sm) = re_style_attr().captures(&first.2) {
            if let Some(m) = sm.get(1) {
                sc_inline_style.push_str(m.as_str());
            }
        }
    }
    let sc_style = format!("{} ; {}", sc_inline_style, css_rule);

    let fills = establishes_height(&sc_style);
    let centers = establishes_centering(&sc_style);
    let relies_full_h = re_height_100_pct().is_match(&txt);

    let mut child_fills = false;
    let mut child_centers = false;
    if let Some(first) = inline.first() {
        let child_tag = first_child_div(&txt, first.1);
        if !child_tag.is_empty() {
            let child_style = combined_style_for_div(&txt, &child_tag);
            child_fills = establishes_height(&child_style);
            child_centers = establishes_centering(&child_style);
        }
    }

    let idx = if let Some(first) = inline.first() { first.0 } else { 0 };
    let line = linha_de(&txt, idx);

    if !fills && relies_full_h {
        hits.push(LayoutHit {
            line,
            msg: "`.scene-content` has no definite height but the scene uses height:100% inside".to_string(),
        });
        return hits;
    }

    if fills && !centers && !(child_fills || child_centers) {
        hits.push(LayoutHit {
            line,
            msg: "`.scene-content` fills the frame but is not a centering flex/grid container, and its content wrapper has no height:100% \u{2192} content will pile at the TOP (bottom half empty). Add display:flex;align-items:center;justify-content:center to .scene-content.".to_string(),
        });
    }

    hits
}

pub fn check_scene_layout(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        // Python imprime erro no stderr (não capturado) e retorna 1
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut saida = String::new();
    let mut total = 0usize;

    for f in &files {
        let hits = scan_file_layout(&dist, f);
        for h in hits {
            total += 1;
            let caminho = mostrar(f);
            saida.push_str(&format!("{}:{}: {}\n", caminho, h.line, h.msg));
        }
    }

    if total > 0 {
        saida.push_str(&format!("\nFAIL: {} scene(s) will not vertically center \u{2192} content piles at the top (bottom empty), or height:auto SVGs collapse.\n", total));
        saida.push_str("FIX: make the wrapper a CENTERING container that fills the frame:\n");
        saida.push_str("       .scene-content { position:absolute; inset:0;\n");
        saida.push_str("                        display:flex; align-items:center; justify-content:center;\n");
        saida.push_str("                        padding:40px 60px 180px; box-sizing:border-box; }\n");
        saida.push_str("     (or give the content wrapper height:100% so it fills the frame itself).\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        saida.push_str(&format!("OK: every scene centers/fills its content across {} file(s).\n", files.len()));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}

// --- Regex para check_scene_overflow ---

const FRAME_W: f64 = 1920.0;
const FRAME_H: f64 = 1080.0;
const MAX_SCALE: f64 = 3.0;

// Lookbehind (?<![-\w]) exige fancy_regex
static RE_WIDTH: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_HEIGHT: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_SCALE: OnceLock<fancy_regex::Regex> = OnceLock::new();

fn re_width() -> &'static fancy_regex::Regex {
    RE_WIDTH.get_or_init(|| fancy_regex::Regex::new(r"(?i)(?<![-\w])width[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(\d+(?:\.\d+)?)px").unwrap())
}
fn re_height() -> &'static fancy_regex::Regex {
    RE_HEIGHT.get_or_init(|| fancy_regex::Regex::new(r"(?i)(?<![-\w])height[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(\d+(?:\.\d+)?)px").unwrap())
}
fn re_scale() -> &'static fancy_regex::Regex {
    RE_SCALE.get_or_init(|| fancy_regex::Regex::new(r"(?i)scale(?:3d|X|Y)?\([\s\x1c-\x1f]*(\d+(?:\.\d+)?)").unwrap())
}

struct OverflowHit {
    line: usize,
    msg: String,
}

fn scan_file_overflow(dist: &Dist, rel: &str) -> Vec<OverflowHit> {
    let mut hits = Vec::new();
    let txt = match dist.ler(rel) {
        Some(t) => t,
        None => return hits,
    };

    for cap in re_width().captures_iter(&txt) {
        if let Ok(c) = cap {
            if let Some(m) = c.get(1) {
                if let Ok(val) = crate::py::float_de_str(m.as_str()) {
                    if val > FRAME_W {
                        let line = if let Some(m0) = c.get(0) { linha_de(&txt, m0.start()) } else { 0 };
                        hits.push(OverflowHit {
                            line,
                            msg: format!("width:{}px > {}px frame width (content clipped at edge)", m.as_str(), FRAME_W as i64),
                        });
                    }
                }
            }
        }
    }

    for cap in re_height().captures_iter(&txt) {
        if let Ok(c) = cap {
            if let Some(m) = c.get(1) {
                if let Ok(val) = crate::py::float_de_str(m.as_str()) {
                    if val > FRAME_H {
                        let line = if let Some(m0) = c.get(0) { linha_de(&txt, m0.start()) } else { 0 };
                        hits.push(OverflowHit {
                            line,
                            msg: format!("height:{}px > {}px frame height (content clipped)", m.as_str(), FRAME_H as i64),
                        });
                    }
                }
            }
        }
    }

    for cap in re_scale().captures_iter(&txt) {
        if let Ok(c) = cap {
            if let Some(m) = c.get(1) {
                if let Ok(val) = crate::py::float_de_str(m.as_str()) {
                    if val > MAX_SCALE {
                        let line = if let Some(m0) = c.get(0) { linha_de(&txt, m0.start()) } else { 0 };
                        hits.push(OverflowHit {
                            line,
                            msg: format!("transform scale({}) > {} (blows content off-frame)", m.as_str(), repr_float(MAX_SCALE)),
                        });
                    }
                }
            }
        }
    }

    hits
}

pub fn check_scene_overflow(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        // Python imprime erro no stderr (não capturado) e retorna 1
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut saida = String::new();
    let mut total = 0usize;

    for f in &files {
        let hits = scan_file_overflow(&dist, f);
        for h in hits {
            total += 1;
            let caminho = mostrar(f);
            saida.push_str(&format!("{}:{}: {}\n", caminho, h.line, h.msg));
        }
    }

    if total > 0 {
        saida.push_str(&format!("\nFAIL: {} oversize/overflow signal(s) \u{2192} content is bigger than the frame and gets clipped (\u{6392}\u{7248}\u{8fc7}\u{5927}).\n", total));
        saida.push_str("FIX: keep every element within the 1920x1080 frame (content within the 1920x900 safe area above the caption):\n");
        saida.push_str("     - use %/max-width/max-height and flex/grid instead of fixed px larger than the frame;\n");
        saida.push_str("     - hero/title text <= ~96px, body <= ~40px; scale SVGs via viewBox, not huge px;\n");
        saida.push_str("     - transform: scale() should stay modest (<= ~1.5).\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        saida.push_str(&format!("OK: no gross oversize/overflow across {} file(s).\n", files.len()));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}
