//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

const CLEAR: f64 = 6.0;
const OVERLAP_FRAC: f64 = 0.30;

fn named(c: &str) -> Option<Option<&'static str>> {
    match c {
        "white" => Some(Some("#ffffff")),
        "black" => Some(Some("#000000")),
        "none" => Some(None),
        _ => None,
    }
}

fn re_full_3() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"^#([0-9a-f]{3})$").unwrap())
}

fn re_full_6() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"^#([0-9a-f]{6})$").unwrap())
}

fn re_full_rgba() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"^rgba?\([\s\x1c-\x1f]*(\d+)\D+(\d+)\D+(\d+)$").unwrap())
}

fn re_css_class(class: &str) -> fancy_regex::Regex {
    // lookbehind: (?<![\w-])
    fancy_regex::Regex::new(&format!(r"(?<![\w-])\.{}[\s\x1c-\x1f]*\{{([^}}]*)\}}", regex::escape(class)))
        .unwrap_or_else(|_| fancy_regex::Regex::new(r"(?![\w-])\.\x00[\s\x1c-\x1f]*\{([^}]*)\}").unwrap())
}

fn re_css_fill() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"fill[\s\x1c-\x1f]*:[\s\x1c-\x1f]*([^;}\s\x1c-\x1f]+)").unwrap())
}

fn re_css_fs() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"font-size[\s\x1c-\x1f]*:[\s\x1c-\x1f]*([\d.]+)px").unwrap())
}

fn re_fs_attr() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"^([\d.]+)").unwrap())
}

fn re_entity() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"&[a-zA-Z]+;").unwrap())
}

fn re_tag() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"<[^>]+>").unwrap())
}

fn re_num() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"-?\d+(?:\.\d+)?").unwrap())
}

fn re_g() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"<g\b[^>]*>|</g>").unwrap())
}

fn re_rect() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"<rect\b[^>]*/?>").unwrap())
}

fn re_shape() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"<(circle|ellipse|rect|path)\b[^>]*/?>").unwrap())
}

fn parse_color(c: &str) -> Option<Option<String>> {
    if c.is_empty() {
        return None;
    }
    let c = strip(c).to_lowercase();
    if let Some(v) = named(&c) {
        return Some(v.map(|s| s.to_string()));
    }
    if let Some(m) = re_full_3().captures(&c) {
        let h = m.get(1).unwrap().as_str();
        let mut s = String::from("#");
        for ch in h.chars() {
            s.push(ch);
            s.push(ch);
        }
        return Some(Some(s));
    }
    if let Some(m) = re_full_6().captures(&c) {
        return Some(Some(format!("#{}", m.get(1).unwrap().as_str())));
    }
    if let Some(m) = re_full_rgba().captures(&c) {
        let mut vals = [0u32; 3];
        for (i, gi) in [1usize, 2, 3].iter().enumerate() {
            vals[i] = int_de_str(m.get(*gi).unwrap().as_str()).unwrap_or(0) as u32;
        }
        return Some(Some(format!("#{:02x}{:02x}{:02x}", vals[0], vals[1], vals[2])));
    }
    Some(None)
}

fn luminance(hexc: Option<&str>) -> Option<f64> {
    let hexc = hexc?;
    if hexc.len() < 7 {
        return None;
    }
    let hx = |s: &str| u32::from_str_radix(s, 16).unwrap_or(0) as f64 / 255.0;
    let r = hx(&hexc[1..3]);
    let g = hx(&hexc[3..5]);
    let b = hx(&hexc[5..7]);
    Some(0.2126 * r + 0.7152 * g + 0.0722 * b)
}

fn fill_of(tag: &str, css: &str) -> Option<Option<String>> {
    if let Some(f) = attr(tag, "fill") {
        return parse_color(&f);
    }
    if let Some(cls) = attr(tag, "class") {
        for c in cls.split(crate::py::e_espaco_python) {
            if c.is_empty() {
                continue;
            }
            let m = re_css_class(c).captures(css).ok().flatten();
            if let Some(m) = m {
                let body = m.get(1).unwrap().as_str().to_string();
                if let Some(fm) = re_css_fill().captures(&body) {
                    return parse_color(fm.get(1).unwrap().as_str());
                }
            }
        }
    }
    // Python devolve None (o comentário do original diz preto, mas o código não)
    None
}

fn font_size_of(tag: &str, css: &str) -> f64 {
    if let Some(fs) = attr(tag, "font-size") {
        if !fs.is_empty() {
            if let Some(m) = re_fs_attr().captures(&fs) {
                if let Ok(v) = float_de_str(m.get(1).unwrap().as_str()) {
                    return v;
                }
            }
        }
    }
    if let Some(cls) = attr(tag, "class") {
        for c in cls.split(crate::py::e_espaco_python) {
            if c.is_empty() {
                continue;
            }
            let m = re_css_class(c).captures(css).ok().flatten();
            if let Some(m) = m {
                let body = m.get(1).unwrap().as_str().to_string();
                if let Some(fm) = re_css_fs().captures(&body) {
                    if let Ok(v) = float_de_str(fm.get(1).unwrap().as_str()) {
                        return v;
                    }
                }
            }
        }
    }
    30.0
}

fn text_width(content: &str, fs: f64) -> f64 {
    let txt = re_entity().replace_all(content, "\u{2192}").into_owned();
    let txt = re_tag().replace_all(&txt, "").into_owned();
    let mut w = 0.0;
    for ch in txt.chars() {
        if e_espaco_python(ch) {
            w += fs * 0.32;
        } else if (ch as u32) > 0x2E80 {
            w += fs * 1.0;
        } else {
            w += fs * 0.55;
        }
    }
    w
}

fn text_bbox(tag: &str, content: &str, css: &str) -> Result<(f64, f64, f64, f64), PyErr> {
    let x = float_de_str(&attr(tag, "x").filter(|s| !s.is_empty()).unwrap_or_else(|| "0".to_string()))?;
    let y = float_de_str(&attr(tag, "y").filter(|s| !s.is_empty()).unwrap_or_else(|| "0".to_string()))?;
    let fs = font_size_of(tag, css);
    let w = text_width(content, fs);
    let anchor = strip(&attr(tag, "text-anchor").unwrap_or_else(|| "start".to_string())).to_string();
    let (x0, x1) = if anchor == "middle" {
        (x - w / 2.0, x + w / 2.0)
    } else if anchor == "end" {
        (x - w, x)
    } else {
        (x, x + w)
    };
    Ok((x0, y - fs * 0.9, x1, y + fs * 0.15))
}

fn path_endpoint(d: &str) -> Option<(f64, f64)> {
    let nums: Vec<&str> = re_num().find_iter(d).map(|m| m.as_str()).collect();
    if nums.len() >= 2 {
        let a = float_de_str(nums[nums.len() - 2]).ok()?;
        let b = float_de_str(nums[nums.len() - 1]).ok()?;
        return Some((a, b));
    }
    None
}

fn find_groups(svg: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for m in re_g().find_iter(svg) {
        if m.as_str().starts_with("</g") {
            if let Some(s) = stack.pop() {
                spans.push((s, m.end()));
            }
        } else {
            stack.push(m.start());
        }
    }
    spans
}

fn rects_of(svg: &str, _css: &str) -> Vec<(usize, f64, f64, f64, f64)> {
    let mut boxes = Vec::new();
    for m in re_rect().find_iter(svg) {
        let t = m.as_str();
        let (x, y, w, h) = match (
            attr(t, "x").and_then(|v| float_de_str(&v).ok()),
            attr(t, "y").and_then(|v| float_de_str(&v).ok()),
            attr(t, "width").and_then(|v| float_de_str(&v).ok()),
            attr(t, "height").and_then(|v| float_de_str(&v).ok()),
        ) {
            (Some(x), Some(y), Some(w), Some(h)) => (x, y, w, h),
            _ => continue,
        };
        let has_stroke = attr(t, "stroke").is_some() || attr(t, "class").map(|c| !c.is_empty()).unwrap_or(false);
        if w >= 80.0 && h >= 40.0 && has_stroke {
            boxes.push((m.start(), x, y, w, h));
        }
    }
    boxes
}

fn dark_shapes(svg: &str, css: &str) -> bool {
    for m in re_shape().find_iter(svg) {
        let fill = fill_of(m.as_str(), css);
        let lum = luminance(fill.as_ref().map(|o| o.as_deref()).unwrap_or(None));
        if let Some(l) = lum {
            if l < 0.5 {
                return true;
            }
        }
    }
    false
}
fn re_svg() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"(?s)<svg\b[^>]*>.*?</svg>").unwrap())
}

fn re_text() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"(?s)<text\b([^>]*)>(.*?)</text>").unwrap())
}

fn re_line() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"<line\b[^>]*>").unwrap())
}

fn re_path_tag() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"<path\b[^>]*>").unwrap())
}

fn scan_file(path: &str, dist: &Dist) -> Result<Vec<(usize, String)>, PyErr> {
    let txt = match dist.ler(path) {
        Some(t) => t,
        None => return Ok(Vec::new()),
    };
    let mut hits: Vec<(usize, String)> = Vec::new();
    for sm in re_svg().find_iter(&txt) {
        let svg = sm.as_str();
        let base = sm.start();
        let groups = find_groups(svg);
        let boxes = rects_of(svg, &txt);

        let enclosing_groups = |pos: usize| -> Vec<(usize, usize)> {
            groups.iter().copied().filter(|&(s, e)| s < pos && pos < e).collect()
        };

        // ---- RULE A: light text must be grouped with a dark shape ----
        for tm in re_text().find_iter(svg) {
            let whole = tm.as_str();
            let inner = re_text().captures(whole);
            let (attrs, _content) = match inner {
                Some(c) => (
                    c.get(1).unwrap().as_str().to_string(),
                    c.get(2).unwrap().as_str().to_string(),
                ),
                None => continue,
            };
            let tag = format!("<text{}>", attrs);
            let lum = luminance(fill_of(&tag, &txt).as_ref().map(|o| o.as_deref()).unwrap_or(None));
            match lum {
                None => continue,
                Some(l) if l < 0.75 => continue,
                _ => {}
            }
            let mut ok = false;
            for (s, e) in enclosing_groups(tm.start()) {
                if dark_shapes(&svg[s..e], &txt) {
                    ok = true;
                    break;
                }
            }
            if !ok {
                hits.push((
                    linha_de(&txt, base + tm.start()),
                    "light/white <text> is not grouped with a dark backing shape \
                     (put the shape + its label in ONE <g>, or the label slides off \
                     the shape \u{2192} invisible white-on-panel)".to_string(),
                ));
            }
        }

        // ---- RULE B: arrow/connector endpoint clearance from node boxes ----
        let mut connectors: Vec<(usize, f64, f64)> = Vec::new();
        for lm in re_line().find_iter(svg) {
            let t = lm.as_str();
            if !t.contains("marker-end") {
                continue;
            }
            let x2 = attr(t, "x2").and_then(|v| float_de_str(&v).ok());
            let y2 = attr(t, "y2").and_then(|v| float_de_str(&v).ok());
            if let (Some(x2), Some(y2)) = (x2, y2) {
                connectors.push((lm.start(), x2, y2));
            }
        }
        for pm in re_path_tag().find_iter(svg) {
            let t = pm.as_str();
            if !t.contains("marker-end") {
                continue;
            }
            let d = attr(t, "d").unwrap_or_default();
            if let Some((a, b)) = path_endpoint(&d) {
                connectors.push((pm.start(), a, b));
            }
        }
        for (pos, ex, ey) in connectors {
            for &(_, x, y, w, h) in boxes.iter() {
                if (x - CLEAR) <= ex && ex <= (x + w + CLEAR) && (y - CLEAR) <= ey && ey <= (y + h + CLEAR) {
                    hits.push((
                        linha_de(&txt, base + pos),
                        format!(
                            "arrow/connector endpoint ({},{}) ends inside/flush against a node box \u{2192} arrowhead overlaps the \u{65b9}\u{6846}; stop it >= {}u before the box edge",
                            fmt_f(ex, 0),
                            fmt_f(ey, 0),
                            fmt_f(CLEAR, 0)
                        ),
                    ));
                    break;
                }
            }
        }

        // ---- RULE C: a text label overlaps a node box it doesn't belong to ----
        for tm in re_text().find_iter(svg) {
            let whole = tm.as_str();
            let inner = re_text().captures(whole);
            let (attrs, content) = match inner {
                Some(c) => (
                    c.get(1).unwrap().as_str().to_string(),
                    c.get(2).unwrap().as_str().to_string(),
                ),
                None => continue,
            };
            let tag = format!("<text{}>", attrs);
            let tb = text_bbox(&tag, &content, &txt)?;
            let own = enclosing_groups(tm.start());
            for &(bpos, x, y, w, h) in boxes.iter() {
                // skip the box that owns this text (same <g>)
                if own.iter().any(|&(s, e)| s < bpos && bpos < e) {
                    continue;
                }
                let ix = f64::max(0.0, f64::min(tb.2, x + w) - f64::max(tb.0, x));
                let iy = f64::max(0.0, f64::min(tb.3, y + h) - f64::max(tb.1, y));
                let area = ix * iy;
                let tarea = f64::max(1.0, (tb.2 - tb.0) * (tb.3 - tb.1));
                if area / tarea > OVERLAP_FRAC {
                    hits.push((
                        linha_de(&txt, base + tm.start()),
                        "text label overlaps a node \u{65b9}\u{6846} it doesn't belong to \
                         (move the label into the gap / give it clearance)".to_string(),
                    ));
                    break;
                }
            }
        }
    }
    Ok(hits)
}

pub fn check_svg_node_graph(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();
    let files = dist.composicoes();
    if files.is_empty() {
        // ERROR: no index.html / compositions/*.html — sys.stderr
        return Ok(json!({"saida": "", "codigo": 1}));
    }
    let mut total = 0usize;
    for f in &files {
        for (line, msg) in scan_file(f, &dist)? {
            total += 1;
            saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
        }
    }
    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} node-graph collision(s) \u{2014} invisible in-shape labels or arrows/labels overlapping node boxes (\u{7bad}\u{5934}/\u{6587}\u{5b57}\u{4e0e}\u{65b9}\u{6846}\u{91cd}\u{53e0}).\n",
            fmt_g(total as f64, 20)
        ));
        saida.push_str("FIX:\n");
        saida.push_str("  - Put every in-shape label in the SAME <g> as its shape: <g><circle/><text/></g> (never independent siblings).\n");
        saida.push_str("  - White SVG text is allowed ONLY inside a dark shape that contains it.\n");
        saida.push_str("  - Stop arrow/connector endpoints >= 6u before a node box; keep edge labels out of the boxes.\n");
        return Ok(json!({"saida": saida, "codigo": 1}));
    }
    saida.push_str(&format!(
        "OK: no node-graph collisions across {} file(s).\n",
        fmt_g(files.len() as f64, 20)
    ));
    Ok(json!({"saida": saida, "codigo": 0}))
}
