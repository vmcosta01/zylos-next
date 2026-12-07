//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

const MARGIN: f64 = 12.0;
const MIN_PTS: usize = 5;
const MAX_PTS: usize = 29;
const MIN_XSPAN: f64 = 250.0;
const MONO_FRAC: f64 = 0.8;

pub fn check_splint_orientation(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        return Ok(json!({
            "saida": format!("OK: no compositions under {}.\n", mostrar("")),
            "codigo": 0
        }));
    }

    let mut fails: Vec<String> = Vec::new();

    for rel in &files {
        let Some(txt) = dist.ler(rel) else { continue };

        // Triggers
        if !txt.contains("\u{6728}\u{6761}") {
            continue;
        }
        let has_insert = txt.contains("\u{4f38}\u{5165}")
            || txt.contains("\u{63d2}\u{5165}")
            || txt.contains("\u{4f38}\u{8fdb}");
        if !has_insert {
            continue;
        }

        // Exempts
        if txt.contains("\u{5012}\u{7f6e}")
            || txt.contains("\u{74f6}\u{53e3}\u{5411}\u{4e0b}")
            || txt.contains("\u{53e3}\u{671d}\u{4e0b}")
            || txt.contains("\u{5411}\u{4e0b}\u{6392}\u{7a7a}\u{6c14}")
            || txt.contains("\u{9152}\u{7cbe}\u{706f}")
            || txt.contains("\u{8721}\u{70db}")
            || txt.contains("\u{5bfc}\u{7ba1}")
        {
            continue;
        }

        let flame = find_flame_anchor(&txt);
        let vessel = find_vessel(&txt);

        let (Some((fx, fy, idx)), Some((mouth_y, x0, x1))) = (flame, vessel) else {
            continue;
        };

        // Horizontal check
        if !(x0 - 40.0 <= fx && fx <= x1 + 40.0) {
            continue;
        }

        // Vertical check: fail if flame is at or above mouth
        if fy <= mouth_y + MARGIN {
            let ln = linha_de(&txt, idx);
            let name = rel.strip_prefix("compositions/").unwrap_or(rel);
            let msg = format!(
                "{}:{}: \u{71c3}\u{7740}\u{6728}\u{6761}\u{4f38}\u{5165}\u{96c6}\u{6c14}\u{74f6}/\u{8bd5}\u{7ba1}\u{2014}\u{2014}\u{706b}\u{7130}\u{951a}\u{70b9} y\u{2248}{} \u{5728}\u{74f6}\u{53e3} y\u{2248}{} \u{4e4b}\u{4e0a}/\u{9f50}\u{5e73}(y \u{8d8a}\u{5c0f}\u{8d8a}\u{9760}\u{4e0a})\u{ff0c}\u{5373}\u{706b}\u{7130}\u{9732}\u{5728}\u{74f6}\u{53e3}\u{5916}\u{3001}\u{71c3}\u{70e7}\u{7aef}\u{6ca1}\u{6709}\u{4f38}\u{8fdb}\u{74f6}\u{5185} \u{2192} \u{6728}\u{6761}\u{753b}\u{53cd}\u{4e86}\u{3002}",
                name, ln, fmt_f(fy, 0), fmt_f(mouth_y, 0)
            );
            fails.push(msg);
        }
    }

    if !fails.is_empty() {
        let mut out = String::from("FAIL: \u{71c3}\u{7740}\u{6728}\u{6761}\u{65b9}\u{5411}\u{753b}\u{53cd}(\u{706b}\u{7130}\u{5728}\u{74f6}\u{5916}):\n");
        for f in &fails {
            out.push_str("  - ");
            out.push_str(f);
            out.push('\n');
        }
        out.push_str("\nFIX: \u{628a}\u{3010}\u{71c3}\u{70e7}\u{7aef}(\u{706b}\u{7130})\u{3011}\u{671d}\u{4e0b}\u{4f38}\u{8fdb}\u{74f6}\u{5185}\u{2014}\u{2014}\u{706b}\u{7130}\u{5e94}\u{4f4d}\u{4e8e}\u{74f6}\u{53e3}\u{4ee5}\u{4e0b}\u{3001}\u{74f6}\u{8eab}\u{5185}\u{90e8}(\u{706b}\u{7130} y > \u{74f6}\u{53e3} y)\u{ff0c}\u{6728}\u{6761}\u{7684}\u{624b}\u{63e1}(\u{4e0d}\u{71c3})\u{7aef}\u{9732}\u{5728}\u{74f6}\u{53e3}\u{4e4b}\u{4e0a}\u{3002}\u{5373}\u{ff1a}\u{7ffb}\u{8f6c}\u{6728}\u{6761}\u{65b9}\u{5411}\u{ff0c}\u{8ba9}\u{706b}\u{7130}\u{5728}\u{63d2}\u{5165}\u{7aef}\u{3001}\u{4e14}\u{51e0}\u{4f55}\u{4e0a}\u{5728}\u{74f6}\u{53e3}\u{5185}\u{4fa7}\u{ff1b}\u{706b}\u{7130}\u{4ecd}\u{5411}\u{4e0a}\u{7a9c}(\u{5c16}\u{671d}\u{4e0a})\u{ff0c}\u{4f46}\u{6574}\u{7c07}\u{706b}\u{7130}\u{8981}\u{5728}\u{74f6}\u{5185}\u{3002}\u{6539}\u{5b8c}\u{62bd}\u{5e27}\u{81ea}\u{67e5}\u{786e}\u{8ba4}\u{706b}\u{7130}\u{5728}\u{74f6}\u{5185}(\u{89c1} step-6 \u{89c6}\u{89c9}\u{81ea}\u{67e5}\u{95ed}\u{73af})\u{3002}\n");
        return Ok(json!({ "saida": out, "codigo": 1 }));
    }

    Ok(json!({
        "saida": "OK: \u{672a}\u{53d1}\u{73b0}\u{71c3}\u{7740}\u{6728}\u{6761}\u{65b9}\u{5411}\u{753b}\u{53cd}(\u{6216}\u{573a}\u{666f}\u{4e0d}\u{9002}\u{7528})\u{3002}\n",
        "codigo": 0
    }))
}

pub fn check_smooth_curve(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        return Ok(json!({
            "saida": format!("OK: no compositions under {}.\n", mostrar("")),
            "codigo": 0
        }));
    }

    let re_cues = regex::Regex::new(r"(?i)(\u{629b}\u{7269}\u{7ebf}|\u{53cc}\u{66f2}\u{7ebf}|\u{6b63}\u{5f26}|\u{4f59}\u{5f26}|\u{4e09}\u{89d2}\u{51fd}\u{6570}|\u{6307}\u{6570}|\u{5bf9}\u{6570}|\u{8870}\u{51cf}|\u{589e}\u{957f}\u{66f2}\u{7ebf}|\u{79cd}\u{7fa4}|\u{632f}\u{8361}|\u{6ce2}\u{52a8}|\u{963b}\u{5c3c}|\u{751f}\u{6001}|\u{5e73}\u{6ed1}\u{66f2}\u{7ebf}|\u{5149}\u{6ed1}\u{66f2}\u{7ebf}|\u{8fde}\u{7eed}\u{66f2}\u{7ebf}|\u{6b63}\u{6001}|\u{949f}\u{5f62}|parabola|hyperbol|sine|cosine|logarithm|exponential|decay|oscillat|gaussian|y\s*=\s*x\s*[\^²2]|y\s*=\s*a?\s*x\s*\^?\s*2|x²|y\s*=\s*1\s*/\s*x|y\s*=\s*\\?sin|y\s*=\s*\\?cos|y\s*=\s*e\s*\^)").unwrap();
    let re_piecewise = regex::Regex::new(r"(?i)(\u{5206}\u{6bb5}\u{51fd}\u{6570}|\u{5206}\u{6bb5}\u{7ebf}\u{6027}|\u{7edd}\u{5bf9}\u{503c}|\|\s*x\s*\||\u{6298}\u{7ebf}\u{7edf}\u{8ba1}\u{56fe}|\u{6298}\u{7ebf}\u{56fe}|\u{6298}\u{7ebf}|\u{9636}\u{68af}|\u{53f0}\u{9636}|\u{8ddd}\u{79bb}[-\u{2014}\u{ff0d}]?\u{65f6}\u{95f4}|\u{8def}\u{7a0b}[-\u{2014}\u{ff0d}]?\u{65f6}\u{95f4}|s\s*[-\u{2014}\u{ff0d}]\s*t\s*\u{56fe}|v\s*[-\u{2014}\u{ff0d}]\s*t\s*\u{56fe}|piecewise|step\s*chart|step\s*function|line\s*chart)").unwrap();
    let re_polyline =
        regex::Regex::new(r#"(?i)<polyline\b([^>]*)\bpoints\s*=\s*"([^"]+)"([^>]*)>"#).unwrap();
    let re_path = regex::Regex::new(r#"(?i)<path\b([^>]*)\bd\s*=\s*"([^"]+)"([^>]*)>"#).unwrap();
    let re_curvecmd = regex::Regex::new(r"[CcQqSsTtAa]").unwrap();
    let re_num = regex::Regex::new(r"-?\d+(?:\.\d+)?").unwrap();

    let mut total = 0usize;
    let mut out = String::new();

    for rel in &files {
        let Some(txt) = dist.ler(rel) else { continue };
        if !re_cues.is_match(&txt) {
            continue;
        }
        if re_piecewise.is_match(&txt) {
            continue;
        }

        let name = mostrar(rel);

        // Polylines
        for cap in re_polyline.captures_iter(&txt) {
            let pre = cap.get(1).map_or("", |x| x.as_str());
            let points = cap.get(2).map_or("", |x| x.as_str());
            let post = cap.get(3).map_or("", |x| x.as_str());
            if !attrs_open_stroke(pre, post) {
                continue;
            }
            let pts = pts_from_nums(&re_num, points);
            if is_sparse_function_curve(&pts) {
                let ln = linha_de(&txt, cap.get(0).unwrap().start());
                let npts = pts.len();
                out.push_str(&format!(
                    "{}:{}: continuous curve drawn as a sparse straight-chord polyline ({} vertices, monotonic-x, wide span) in a smooth-curve scene \u{2192} \u{7528}\u{5206}\u{6bb5}\u{76f4}\u{7ebf}\u{903c}\u{8fd1}\u{66f2}\u{7ebf} (jagged zig-zag).\n",
                    name, ln, npts
                ));
                total += 1;
            }
        }

        // Paths
        for cap in re_path.captures_iter(&txt) {
            let pre = cap.get(1).map_or("", |x| x.as_str());
            let d_attr = cap.get(2).map_or("", |x| x.as_str());
            let post = cap.get(3).map_or("", |x| x.as_str());
            if re_curvecmd.is_match(d_attr) {
                continue;
            }
            if !attrs_open_stroke(pre, post) {
                continue;
            }
            let pts = pts_from_nums(&re_num, d_attr);
            if is_sparse_function_curve(&pts) {
                let ln = linha_de(&txt, cap.get(0).unwrap().start());
                let npts = pts.len();
                out.push_str(&format!(
                    "{}:{}: continuous curve drawn as a sparse straight-chord path(all-straight) ({} vertices, monotonic-x, wide span) in a smooth-curve scene \u{2192} \u{7528}\u{5206}\u{6bb5}\u{76f4}\u{7ebf}\u{903c}\u{8fd1}\u{66f2}\u{7ebf} (jagged zig-zag).\n",
                    name, ln, npts
                ));
                total += 1;
            }
        }
    }

    if total > 0 {
        out.push_str(&format!(
            "\nFAIL: {} sparse straight-chord curve(s) in continuous-curve scene(s).\n",
            total
        ));
        out.push_str("FIX: render continuous curves SMOOTH \u{2014} either (1) a `<path fill=\"none\" stroke=\u{2026}>` whose `d` is built with the Catmull-Rom `smoothPath()` helper, or (2) a densely-sampled point list (~1 pt per \u{2264}10 px, ~120+ pts across a wide axis). See references/step-5-build-components.md \u{2192} \"Smooth curves (\u{987a}\u{6ed1}\u{66f2}\u{7ebf})\". Genuinely piecewise-linear graphs (y=|x|, \u{5206}\u{6bb5}\u{51fd}\u{6570}, \u{6298}\u{7ebf}\u{7edf}\u{8ba1}\u{56fe}, \u{5300}\u{901f}\u{8ddd}\u{79bb}-\u{65f6}\u{95f4}) are exempt.\n");
        return Ok(json!({ "saida": out, "codigo": 1 }));
    }

    Ok(json!({
        "saida": format!("OK: no sparse straight-chord curves across {} file(s).\n", files.len()),
        "codigo": 0
    }))
}

// --- Helpers for splint_orientation ---

fn find_flame_anchor(txt: &str) -> Option<(f64, f64, usize)> {
    let re_fill = regex::Regex::new(r#"(?i)<(?:path|g|ellipse|polygon)\b[^>]*\bfill\s*=\s*"(?:url\(#[^)]*flame[^)]*\)|#f(?:59e0b|97316|bbf24|b923c|59f00)|orange|gold)""#).unwrap();
    let re_id = regex::Regex::new(
        r#"(?i)<(?:g|path|use|polygon|ellipse|circle)\b[^>]*\bid\s*=\s*"([^"]*flame[^"]*)"[^>]*>"#,
    )
    .unwrap();
    let re_tr = regex::Regex::new(r"translate\(\s*(-?[\d.]+)\s*[ ,]\s*(-?[\d.]+)\s*\)").unwrap();

    let mut cands: Vec<usize> = Vec::new();
    for m in re_fill.find_iter(txt) {
        cands.push(m.start());
    }
    for m in re_id.find_iter(txt) {
        cands.push(m.start());
    }
    cands.sort_unstable();

    for pos in cands {
        // Janela de 300 caracteres antes de pos (Python conta chars, n\u00e3o bytes)
        let before_slice = &txt[..pos];
        let char_len_before = before_slice.chars().count();
        let skip_before = if char_len_before > 300 {
            char_len_before - 300
        } else {
            0
        };
        let win_start_byte = before_slice
            .char_indices()
            .nth(skip_before)
            .map_or(0, |(i, _)| i);
        let window = &txt[win_start_byte..pos];

        let trs: Vec<_> = re_tr.captures_iter(window).collect();
        if let Some(last) = trs.last() {
            let x = last.get(1).and_then(|g| g.as_str().parse::<f64>().ok());
            let y = last.get(2).and_then(|g| g.as_str().parse::<f64>().ok());
            if let (Some(x), Some(y)) = (x, y) {
                return Some((x, y, pos));
            }
        }

        // Janela de 200 caracteres depois de pos
        let after_slice = &txt[pos..];
        let mut end_byte = after_slice.len();
        let mut char_count = 0usize;
        for (i, _) in after_slice.char_indices() {
            if char_count >= 200 {
                end_byte = i;
                break;
            }
            char_count += 1;
        }
        let after = &after_slice[..end_byte];

        if let Some(t2) = re_tr.captures(after) {
            let x = t2.get(1).and_then(|g| g.as_str().parse::<f64>().ok());
            let y = t2.get(2).and_then(|g| g.as_str().parse::<f64>().ok());
            if let (Some(x), Some(y)) = (x, y) {
                return Some((x, y, pos));
            }
        }
    }
    None
}

fn find_vessel(txt: &str) -> Option<(f64, f64, f64)> {
    let re_rect = regex::Regex::new(r"(?i)<rect\b[^>]*>").unwrap();
    let mut best: Option<(f64, f64, f64, f64)> = None; // (area, y, x0, x1)

    for m in re_rect.find_iter(txt) {
        let tag = m.as_str();
        let x = attr(tag, "x").and_then(|v| v.parse::<f64>().ok());
        let y = attr(tag, "y").and_then(|v| v.parse::<f64>().ok());
        let w = attr(tag, "width").and_then(|v| v.parse::<f64>().ok());
        let h = attr(tag, "height").and_then(|v| v.parse::<f64>().ok());
        let (Some(x), Some(y), Some(w), Some(h)) = (x, y, w, h) else {
            continue;
        };
        if h < 120.0 || h < 1.15 * w {
            continue;
        }
        let area = w * h;
        if best.map_or(true, |b| area > b.0) {
            best = Some((area, y, x, x + w));
        }
    }
    best.map(|(_, y, x0, x1)| (y, x0, x1))
}

// --- Helpers for smooth_curve ---

fn pts_from_nums(re: &regex::Regex, s: &str) -> Vec<(f64, f64)> {
    let nums: Vec<f64> = re
        .find_iter(s)
        .filter_map(|m| m.as_str().parse::<f64>().ok())
        .collect();
    nums.chunks_exact(2).map(|c| (c[0], c[1])).collect()
}

fn is_sparse_function_curve(pts: &[(f64, f64)]) -> bool {
    let n = pts.len();
    if n < MIN_PTS || n > MAX_PTS {
        return false;
    }
    let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
    let min_x = xs.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if max_x - min_x < MIN_XSPAN {
        return false;
    }

    let mut pos = 0usize;
    let mut neg = 0usize;
    let mut total_nonzero = 0usize;
    for i in 0..n - 1 {
        let diff = xs[i + 1] - xs[i];
        if diff > 0.0 {
            pos += 1;
            total_nonzero += 1;
        } else if diff < 0.0 {
            neg += 1;
            total_nonzero += 1;
        }
    }
    if total_nonzero == 0 {
        return false;
    }
    let mono = std::cmp::max(pos, neg) as f64 / total_nonzero as f64;
    mono >= MONO_FRAC
}

fn attrs_open_stroke(pre: &str, post: &str) -> bool {
    let combined = format!("{}{}", pre, post);
    let re_fill = regex::Regex::new(r#"(?i)fill\s*[:=]\s*"?\s*([^";\s]+)"#).unwrap();
    if let Some(m) = re_fill.captures(&combined) {
        if let Some(val) = m.get(1) {
            let v = val.as_str().to_lowercase();
            if v != "none" && v != "transparent" {
                return false;
            }
        }
    }
    true
}
