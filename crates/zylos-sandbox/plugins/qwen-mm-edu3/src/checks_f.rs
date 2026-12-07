//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

static RE_SVG: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_STYLE_BLOCK: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_TSPAN_DY: OnceLock<regex::Regex> = OnceLock::new();
static RE_TAGS: OnceLock<regex::Regex> = OnceLock::new();
static RE_WS: OnceLock<regex::Regex> = OnceLock::new();
static RE_TOKEN: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_TRANSLATE: OnceLock<regex::Regex> = OnceLock::new();
static RE_NONTRANSLATE_TF: OnceLock<regex::Regex> = OnceLock::new();
static RE_SCRIPT: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_TWEEN: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_POS_PROP: OnceLock<regex::Regex> = OnceLock::new();
static RE_CSS_RULE: OnceLock<regex::Regex> = OnceLock::new();
static RE_FONT_SIZE_PX: OnceLock<regex::Regex> = OnceLock::new();
static RE_CLASS_SEL: OnceLock<regex::Regex> = OnceLock::new();
static RE_NUM: OnceLock<regex::Regex> = OnceLock::new();
static RE_TEXT_OPEN: OnceLock<regex::Regex> = OnceLock::new();
static RE_G_OPEN: OnceLock<regex::Regex> = OnceLock::new();

fn re_svg() -> &'static fancy_regex::Regex {
    RE_SVG.get_or_init(|| fancy_regex::Regex::new(r"(?is)<svg\b[^>]*>.*?</svg>").unwrap())
}
fn re_style_block() -> &'static fancy_regex::Regex {
    RE_STYLE_BLOCK.get_or_init(|| fancy_regex::Regex::new(r"(?is)<style\b[^>]*>(.*?)</style>").unwrap())
}
fn re_tspan_dy() -> &'static regex::Regex {
    RE_TSPAN_DY.get_or_init(|| regex::Regex::new(r"(?i)<tspan\b[^>]*\bdy[\s\x1c-\x1f]*=").unwrap())
}
fn re_tags() -> &'static regex::Regex {
    RE_TAGS.get_or_init(|| regex::Regex::new(r"<[^>]+>").unwrap())
}
fn re_ws() -> &'static regex::Regex {
    RE_WS.get_or_init(|| regex::Regex::new(r"[\s\x1c-\x1f]+").unwrap())
}
fn re_token() -> &'static fancy_regex::Regex {
    RE_TOKEN.get_or_init(|| fancy_regex::Regex::new(r"(?is)<g\b[^>]*>|</g[\s\x1c-\x1f]*>|<text\b[^>]*>.*?</text>").unwrap())
}
fn re_translate() -> &'static regex::Regex {
    RE_TRANSLATE.get_or_init(|| regex::Regex::new(r"(?i)translate\([\s\x1c-\x1f]*(-?[\d.]+)(?:[ ,]+(-?[\d.]+))?[\s\x1c-\x1f]*\)").unwrap())
}
fn re_nontranslate_tf() -> &'static regex::Regex {
    RE_NONTRANSLATE_TF.get_or_init(|| regex::Regex::new(r"(?i)\b(rotate|scale|matrix|skew[XY]?)[\s\x1c-\x1f]*\(").unwrap())
}
fn re_script() -> &'static fancy_regex::Regex {
    RE_SCRIPT.get_or_init(|| fancy_regex::Regex::new(r"(?is)<script\b[^>]*>(.*?)</script>").unwrap())
}
fn re_tween() -> &'static fancy_regex::Regex {
    RE_TWEEN.get_or_init(|| fancy_regex::Regex::new(r#"(?s)\.(?:to|from|fromTo)[\s\x1c-\x1f]*\([\s\x1c-\x1f]*(['"])(.*?)\1"#).unwrap())
}
fn re_pos_prop() -> &'static regex::Regex {
    RE_POS_PROP.get_or_init(|| regex::Regex::new(r"(?i)translate\(|[\{,][\s\x1c-\x1f]*x[\s\x1c-\x1f]*:|[\{,][\s\x1c-\x1f]*y[\s\x1c-\x1f]*:|left[\s\x1c-\x1f]*:|top[\s\x1c-\x1f]*:").unwrap())
}
fn re_css_rule() -> &'static regex::Regex {
    RE_CSS_RULE.get_or_init(|| regex::Regex::new(r"([^{}]+)\{([^{}]*)\}").unwrap())
}
fn re_font_size_px() -> &'static regex::Regex {
    RE_FONT_SIZE_PX.get_or_init(|| regex::Regex::new(r"(?i)font-size[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(\d+(?:\.\d+)?)px").unwrap())
}
fn re_class_sel() -> &'static regex::Regex {
    RE_CLASS_SEL.get_or_init(|| regex::Regex::new(r"\.([-\w]+)").unwrap())
}
fn re_num() -> &'static regex::Regex {
    RE_NUM.get_or_init(|| regex::Regex::new(r"-?\d+(?:\.\d+)?").unwrap())
}
fn re_text_open() -> &'static regex::Regex {
    RE_TEXT_OPEN.get_or_init(|| regex::Regex::new(r"(?i)<text\b[^>]*>").unwrap())
}
fn re_g_open() -> &'static regex::Regex {
    RE_G_OPEN.get_or_init(|| regex::Regex::new(r"(?i)^<g[\s\x1c-\x1f>]").unwrap())
}

const OVERLAP_FRAC: f64 = 0.35;

fn html_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            let mut name = String::new();
            let mut found_semi = false;
            for _ in 0..10 {
                if let Some(&nc) = chars.peek() {
                    if nc == ';' {
                        found_semi = true;
                        chars.next();
                        break;
                    }
                    if nc.is_ascii_alphanumeric() || nc == '#' {
                        name.push(nc);
                        chars.next();
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            }
            if found_semi {
                match name.as_str() {
                    "amp" => out.push('&'),
                    "lt" => out.push('<'),
                    "gt" => out.push('>'),
                    "quot" => out.push('"'),
                    "apos" => out.push('\''),
                    "nbsp" => out.push('\u{00A0}'),
                    other => {
                        if let Some(stripped) = other.strip_prefix('#') {
                            let cp = if let Some(hex) = stripped
                                .strip_prefix('x')
                                .or_else(|| stripped.strip_prefix('X'))
                            {
                                u32::from_str_radix(hex, 16).ok()
                            } else {
                                stripped.parse::<u32>().ok()
                            };
                            if let Some(code) = cp.and_then(char::from_u32) {
                                out.push(code);
                            } else {
                                // divergência conhecida
                                out.push('&');
                                out.push_str(other);
                                out.push(';');
                            }
                        } else {
                            // divergência conhecida
                            out.push('&');
                            out.push_str(other);
                            out.push(';');
                        }
                    }
                }
            } else {
                out.push('&');
                out.push_str(&name);
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn num_from_val(val: Option<&str>) -> Option<f64> {
    let v = val?;
    let m = re_num().find(v)?;
    m.as_str().parse::<f64>().ok()
}

fn parse_class_font_sizes(page_text: &str) -> Map<String, Value> {
    let mut sizes = Map::new();
    for sm in re_style_block().captures_iter(page_text) {
        if let Ok(cap) = sm {
            if let Some(css) = cap.get(1) {
                let css_str = css.as_str();
                for rule in re_css_rule().captures_iter(css_str) {
                    let selectors = rule.get(1).map(|m| m.as_str()).unwrap_or("");
                    let body = rule.get(2).map(|m| m.as_str()).unwrap_or("");
                    if let Some(fm) = re_font_size_px().captures(body) {
                        if let Some(fs_str) = fm.get(1) {
                            if let Ok(fs) = fs_str.as_str().parse::<f64>() {
                                for cls in re_class_sel().find_iter(selectors) {
                                    sizes.insert(cls.as_str()[1..].to_string(), json!(fs));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    sizes
}

fn resolve_font_size(tag: &str, class_sizes: &Map<String, Value>) -> Option<f64> {
    if let Some(fs) = num_from_val(attr(tag, "font-size").as_deref()) {
        if fs != 0.0 {
            return Some(fs);
        }
    }
    if let Some(style) = attr(tag, "style") {
        if let Some(fm) = re_font_size_px().captures(&style) {
            if let Some(fs_str) = fm.get(1) {
                if let Ok(fs) = fs_str.as_str().parse::<f64>() {
                    return Some(fs);
                }
            }
        }
    }
    if let Some(cls) = attr(tag, "class") {
        for c in cls.split(crate::py::e_espaco_python).filter(|s| !s.is_empty()) {
            if let Some(v) = class_sizes.get(c) {
                if let Some(f) = v.as_f64() {
                    return Some(f);
                }
            }
        }
    }
    None
}

fn inner_text(text_el: &str) -> String {
    let body = re_text_open().replace(text_el, "");
    let body = if body.ends_with("</text>") {
        &body[..body.len() - 7]
    } else {
        // Python: re.sub(r"</text>$", "", body, flags=re.I) — apenas sufixo exato (re.I)
        if body.len() >= 7 && body[body.len() - 7..].eq_ignore_ascii_case("</text>") {
            &body[..body.len() - 7]
        } else {
            &body
        }
    };
    let no_tags = re_tags().replace_all(body, "");
    let unescaped = html_unescape(&no_tags);
    let collapsed = re_ws().replace_all(&unescaped, " ");
    strip(&collapsed).to_string()
}

fn char_em(ch: char) -> f64 {
    let o = ch as u32;
    if o >= 0x2E80 || (0x3000 <= o && o <= 0x303F) || (0xFF00 <= o && o <= 0xFFEF) {
        1.0
    } else if matches!(ch, '0'..='9' | '.' | ',' | '\'' | '\u{2019}' | '"' | '|' | 'i' | 'I' | 'l' | '!' | ':' | ';') {
        0.5
    } else if ch == ' ' {
        0.35
    } else {
        0.6
    }
}

fn text_width(s: &str, fs: f64) -> f64 {
    s.chars().map(char_em).sum::<f64>() * fs
}

fn text_bbox(tag: &str, s: &str, fs: f64, ox: f64, oy: f64) -> Option<(f64, f64, f64, f64)> {
    let x = num_from_val(attr(tag, "x").as_deref())?;
    let y = num_from_val(attr(tag, "y").as_deref())?;
    let x = x + ox;
    let y = y + oy;
    let w = text_width(s, fs);
    let anchor = strip(&attr(tag, "text-anchor").unwrap_or_default()).to_lowercase();
    let (x0, x1) = if anchor == "middle" {
        (x - w / 2.0, x + w / 2.0)
    } else if anchor == "end" {
        (x - w, x)
    } else {
        (x, x + w)
    };
    let y0 = y - 0.8 * fs;
    let y1 = y + 0.2 * fs;
    Some((x0, y0, x1, y1))
}

fn overlaps(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    let ox = a.2.min(b.2) - a.0.max(b.0);
    let oy = a.3.min(b.3) - a.1.max(b.1);
    if ox <= 0.0 || oy <= 0.0 {
        return false;
    }
    let min_w = (a.2 - a.0).min(b.2 - b.0);
    let min_h = (a.3 - a.1).min(b.3 - b.1);
    if min_w <= 0.0 || min_h <= 0.0 {
        return false;
    }
    ox > OVERLAP_FRAC * min_w && oy > OVERLAP_FRAC * min_h
}

fn has_rotation(tag: &str) -> bool {
    let tr = attr(tag, "transform").unwrap_or_default();
    re_nontranslate_tf().is_match(&tr) || attr(tag, "rotate").is_some()
}

fn parse_transform(tag: &str) -> (f64, f64, bool) {
    let tr = attr(tag, "transform").unwrap_or_default();
    let mut dx = 0.0f64;
    let mut dy = 0.0f64;
    for cap in re_translate().captures_iter(&tr) {
        if let Some(g1) = cap.get(1) {
            if let Ok(v) = g1.as_str().parse::<f64>() {
                dx += v;
            }
        }
        if let Some(g2) = cap.get(2) {
            if let Ok(v) = g2.as_str().parse::<f64>() {
                dy += v;
            }
        }
    }
    let unsup = re_nontranslate_tf().is_match(&tr);
    (dx, dy, unsup)
}

fn selectors_of(tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(id) = attr(tag, "id") {
        out.push(format!("#{}", id));
    }
    if let Some(cls) = attr(tag, "class") {
        for c in cls.split(crate::py::e_espaco_python).filter(|s| !s.is_empty()) {
            out.push(format!(".{}", c));
        }
    }
    out
}

fn moved_selectors(page_text: &str) -> Vec<String> {
    let mut js_parts = Vec::new();
    for cap in re_script().captures_iter(page_text) {
        if let Ok(c) = cap {
            if let Some(m) = c.get(1) {
                js_parts.push(m.as_str().to_string());
            }
        }
    }
    let js = js_parts.join("\n");
    let mut moved = Vec::new();
    for cap in re_tween().captures_iter(&js) {
        if let Ok(c) = cap {
            if let Some(sel_match) = c.get(2) {
                let sel = sel_match.as_str();
                let end_byte = sel_match.end();
                let window_end = (end_byte + 500).min(js.len());
                let mut cut = window_end;
                let window_slice = &js[end_byte..window_end];
                for pat in &[");", ".to(", ".from(", ".fromTo("] {
                    if let Some(i) = window_slice.find(pat) {
                        let abs_i = end_byte + i;
                        if abs_i < cut {
                            cut = abs_i;
                        }
                    }
                }
                let effective_window = &js[end_byte..cut];
                if re_pos_prop().is_match(effective_window) {
                    for s in sel.split(',') {
                        let st = strip(s);
                        if st.starts_with('#') || st.starts_with('.') {
                            moved.push(st.to_string());
                        }
                    }
                }
            }
        }
    }
    moved
}

struct LabelInfo {
    line: usize,
    text: String,
    bbox: (f64, f64, f64, f64),
}

fn scan_file(dist: &Dist, rel: &str) -> Vec<(usize, String, usize, String)> {
    let txt = match dist.ler(rel) {
        Some(t) => t,
        None => return Vec::new(),
    };
    let class_sizes = parse_class_font_sizes(&txt);
    let moved = moved_selectors(&txt);
    let mut hits = Vec::new();

    for svg_cap in re_svg().find_iter(&txt) {
        if let Ok(svg_match) = svg_cap {
            let svg = svg_match.as_str();
            let svg_start = svg_match.start();
            let mut labels: Vec<LabelInfo> = Vec::new();
            let mut gstack: Vec<(f64, f64, bool, Vec<String>)> = Vec::new();
            let mut active_sel: Vec<String> = Vec::new();
            let mut ox = 0.0f64;
            let mut oy = 0.0f64;
            let mut bad_depth = 0i32;

            for tok_cap in re_token().find_iter(svg) {
                if let Ok(tok_match) = tok_cap {
                    let tok = tok_match.as_str();
                    let tl = tok.to_lowercase();
                    if tl.starts_with("</g") {
                        if let Some((dx, dy, unsup, sels)) = gstack.pop() {
                            ox -= dx;
                            oy -= dy;
                            if unsup {
                                bad_depth -= 1;
                            }
                            for s in sels {
                                if let Some(pos) = active_sel.iter().position(|x| x == &s) {
                                    active_sel.remove(pos);
                                }
                            }
                        }
                        continue;
                    }
                    if re_g_open().is_match(&tl) {
                        let (dx, dy, unsup) = parse_transform(tok);
                        let sels = selectors_of(tok);
                        ox += dx;
                        oy += dy;
                        if unsup {
                            bad_depth += 1;
                        }
                        for s in &sels {
                            if !active_sel.contains(s) {
                                active_sel.push(s.clone());
                            }
                        }
                        gstack.push((dx, dy, unsup, sels));
                        continue;
                    }
                    // <text>...</text>
                    if bad_depth > 0 {
                        continue;
                    }
                    let open_tag = match re_text_open().find(tok) {
                        Some(m) => m.as_str(),
                        None => continue,
                    };
                    if has_rotation(open_tag) || re_tspan_dy().is_match(tok) {
                        continue;
                    }
                    let self_sel = selectors_of(open_tag);
                    if !moved.is_empty() {
                        let mut intersect = false;
                        for s in &self_sel {
                            if moved.contains(s) {
                                intersect = true;
                                break;
                            }
                        }
                        if !intersect {
                            for s in &active_sel {
                                if moved.contains(s) {
                                    intersect = true;
                                    break;
                                }
                            }
                        }
                        if intersect {
                            continue;
                        }
                    }
                    let s = inner_text(tok);
                    if s.is_empty() {
                        continue;
                    }
                    let fs = match resolve_font_size(open_tag, &class_sizes) {
                        Some(f) => f,
                        None => continue,
                    };
                    let (tdx, tdy, tunsup) = parse_transform(open_tag);
                    if tunsup {
                        continue;
                    }
                    let bbox = match text_bbox(open_tag, &s, fs, ox + tdx, oy + tdy) {
                        Some(b) => b,
                        None => continue,
                    };
                    let abs_line = linha_de(&txt, svg_start + tok_match.start());
                    labels.push(LabelInfo {
                        line: abs_line,
                        text: s,
                        bbox,
                    });
                }
            }
            for i in 0..labels.len() {
                for j in (i + 1)..labels.len() {
                    if overlaps(labels[i].bbox, labels[j].bbox) {
                        let a = &labels[i];
                        let b = &labels[j];
                        hits.push((a.line, a.text.clone(), b.line, b.text.clone()));
                    }
                }
            }
        }
    }
    hits
}

pub fn check_svg_label_overlap(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let hits = scan_file(&dist, f);
        for (la, sa, lb, sb) in hits {
            total += 1;
            let path = mostrar(f);
            saida.push_str(&format!(
                "{}:{}: SVG <text> \"{}\" overlaps <text> \"{}\" (line {}) \u{2014} labels collide in the same <svg>.\n",
                path, la, sa, sb, lb
            ));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} overlapping SVG <text> label pair(s). The text mashes together in the rendered diagram (\u{6587}\u{5b57}\u{91cd}\u{53e0}).\n",
            total
        ));
        saida.push_str("FIX (see SKILL.md Rule #28):\n");
        saida.push_str("  - Never stack multiple labels on a shared point / short diameter.\n");
        saida.push_str("  - Put a center/fulcrum label ABOVE the line and arm/segment labels BELOW it,\n");
        saida.push_str("    or offset each perpendicular to the line, with a gap of \u{2265} ~1 label-height.\n");
        saida.push_str("  - Anchor arm labels end/start and push them outward past the shape edge.\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let msg = format!("OK: no overlapping SVG <text> labels across {} file(s).\n", files.len());
        Ok(json!({"saida": msg, "codigo": 0}))
    }
}
