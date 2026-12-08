//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::dist::*;
use crate::py::*;
use std::sync::OnceLock;

pub const TOL_UNITS: f64 = 16.0;
pub type Pt = (f64, f64);

const CIRCUIT_SIGNALS: [&str; 14] = [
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
];

// NOTA: "sch-resistor" ficou fora da lista acima (len 14); ver linha abaixo.
const CIRCUIT_SIGNALS_FULL: [&str; 15] = [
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

pub fn is_circuit_scene(txt: &str) -> bool {
    CIRCUIT_SIGNALS_FULL
        .iter()
        .filter(|s| txt.contains(*s))
        .count()
        >= 2
}

pub fn near(p: Pt, q: Pt) -> bool {
    (p.0 - q.0).abs() <= TOL_UNITS && (p.1 - q.1).abs() <= TOL_UNITS
}

fn js_wire_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(
        r#"\[\s*"(\w+)"\s*,\s*(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)\s*\]"#,
    ).unwrap())
}

pub fn js_wire_segments(txt: &str) -> Vec<(Pt, Pt)> {
    let mut segs = Vec::new();
    for m in js_wire_re().captures_iter(txt) {
        let f = |i: usize| -> f64 {
            let g = m.get(i).map(|x| x.as_str()).unwrap_or("");
            float_de_str(g).unwrap_or(0.0)
        };
        segs.push(((f(2), f(3)), (f(4), f(5))));
    }
    segs
}

fn g_blocks_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"(?s)<g\b([^>]*)>(.*?)</g>").unwrap())
}

pub fn wire_group_blocks(svg: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    for gm in g_blocks_re().captures_iter(svg) {
        let g1 = gm.get(1).map(|x| x.as_str()).unwrap_or("");
        let g2 = gm.get(2).map(|x| x.as_str()).unwrap_or("");
        let head = format!("<g{}>", g1);
        let gid = format!(
            "{} {}",
            attr(&head, "id").unwrap_or_default(),
            attr(&head, "class").unwrap_or_default()
        );
        if gid.to_lowercase().contains("wire") {
            blocks.push(g2.to_string());
        }
    }
    blocks
}

fn tag_re(nome: &str) -> &'static regex::Regex {
    static LINE: OnceLock<regex::Regex> = OnceLock::new();
    static PATH: OnceLock<regex::Regex> = OnceLock::new();
    static RECT: OnceLock<regex::Regex> = OnceLock::new();
    static CIRCLE: OnceLock<regex::Regex> = OnceLock::new();
    let pat = match nome {
        "line" => r"<line\b[^>]*/?>",
        "path" => r"<path\b[^>]*/?>",
        "rect" => r"<rect\b[^>]*/?>",
        _ => r"<circle\b[^>]*/?>",
    };
    let cell = match nome {
        "line" => &LINE,
        "path" => &PATH,
        "rect" => &RECT,
        _ => &CIRCLE,
    };
    cell.get_or_init(|| regex::Regex::new(pat).unwrap())
}

fn nums_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"[-+]?\d+(?:\.\d+)?").unwrap())
}

fn fattr(t: &str, nome: &str) -> Option<f64> {
    float_de_str(&attr(t, nome)?).ok()
}

pub fn static_wire_segments(svg: &str) -> Vec<(Pt, Pt)> {
    let mut segs = Vec::new();
    for body in wire_group_blocks(svg) {
        for lm in tag_re("line").find_iter(&body) {
            let t = lm.as_str();
            if t.contains("dasharray") || t.contains("marker-") {
                continue;
            }
            let (x1, y1, x2, y2) = match (
                fattr(t, "x1"),
                fattr(t, "y1"),
                fattr(t, "x2"),
                fattr(t, "y2"),
            ) {
                (Some(a), Some(b), Some(c), Some(d)) => (a, b, c, d),
                _ => continue,
            };
            if (x1 - x2).powi(2) + (y1 - y2).powi(2) < 4.0 {
                continue;
            }
            segs.push(((x1, y1), (x2, y2)));
        }
        for pm in tag_re("path").find_iter(&body) {
            let t = pm.as_str();
            if t.contains("dasharray") || t.contains("marker-") {
                continue;
            }
            let d = attr(t, "d").unwrap_or_default();
            let nums: Vec<f64> = nums_re()
                .find_iter(&d)
                .filter_map(|x| float_de_str(x.as_str()).ok())
                .collect();
            if nums.len() < 4 {
                continue;
            }
            let start = (nums[0], nums[1]);
            let end = (nums[nums.len() - 2], nums[nums.len() - 1]);
            if (start.0 - end.0).powi(2) + (start.1 - end.1).powi(2) < 4.0 {
                continue;
            }
            segs.push((start, end));
        }
    }
    segs
}

pub fn component_terminals(svg: &str) -> Vec<Pt> {
    let mut terms = Vec::new();
    for m in tag_re("rect").find_iter(svg) {
        let t = m.as_str();
        let (x, y, w, h) = match (
            fattr(t, "x"),
            fattr(t, "y"),
            fattr(t, "width"),
            fattr(t, "height"),
        ) {
            (Some(a), Some(b), Some(c), Some(d)) => (a, b, c, d),
            _ => continue,
        };
        if w < 40.0 || h < 30.0 {
            continue;
        }
        for p in [
            (x, y + h / 2.0),
            (x + w, y + h / 2.0),
            (x + w / 2.0, y),
            (x + w / 2.0, y + h),
        ] {
            terms.push(p);
        }
    }
    for m in tag_re("circle").find_iter(svg) {
        let t = m.as_str();
        let (cx, cy, r) = match (fattr(t, "cx"), fattr(t, "cy"), fattr(t, "r")) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => continue,
        };
        if r < 15.0 {
            continue;
        }
        for p in [(cx - r, cy), (cx + r, cy), (cx, cy - r), (cx, cy + r)] {
            terms.push(p);
        }
    }
    terms
}

pub fn points_in(body: &str) -> Vec<Pt> {
    let mut pts = Vec::new();
    for lm in tag_re("line").find_iter(body) {
        let t = lm.as_str();
        // Um try só no Python: se o 1º par falha, o 2º nem é lido.
        if let (Some(a), Some(b)) = (fattr(t, "x1"), fattr(t, "y1")) {
            pts.push((a, b));
            if let (Some(a), Some(b)) = (fattr(t, "x2"), fattr(t, "y2")) {
                pts.push((a, b));
            }
        }
    }
    for rm in tag_re("rect").find_iter(body) {
        let t = rm.as_str();
        if let (Some(x), Some(y), Some(w), Some(h)) = (
            fattr(t, "x"),
            fattr(t, "y"),
            fattr(t, "width"),
            fattr(t, "height"),
        ) {
            pts.push((x, y));
            pts.push((x + w, y + h));
        }
    }
    for cm in tag_re("circle").find_iter(body) {
        let t = cm.as_str();
        if let (Some(cx), Some(cy), Some(r)) = (fattr(t, "cx"), fattr(t, "cy"), fattr(t, "r")) {
            pts.push((cx - r, cy - r));
            pts.push((cx + r, cy + r));
        }
    }
    for pm in tag_re("path").find_iter(body) {
        let d = attr(pm.as_str(), "d").unwrap_or_default();
        let nums: Vec<f64> = nums_re()
            .find_iter(&d)
            .filter_map(|x| float_de_str(x.as_str()).ok())
            .collect();
        let mut i = 0;
        while i + 1 < nums.len() {
            pts.push((nums[i], nums[i + 1]));
            i += 2;
        }
    }
    pts
}

fn comp_head_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"\bcomp").unwrap())
}

pub fn source_component_boxes(svg: &str) -> Vec<(f64, f64, f64, f64)> {
    let mut boxes = Vec::new();
    for gm in g_blocks_re().captures_iter(svg) {
        let g1 = gm.get(1).map(|x| x.as_str()).unwrap_or("");
        let g2 = gm.get(2).map(|x| x.as_str()).unwrap_or("");
        let head = format!("<g{}>", g1);
        let gid = format!(
            "{} {}",
            attr(&head, "id").unwrap_or_default(),
            attr(&head, "class").unwrap_or_default()
        )
        .to_lowercase();
        if !(comp_head_re().is_match(&gid) || gid.contains("sch-")) {
            continue;
        }
        let pts = points_in(g2);
        if pts.is_empty() {
            continue;
        }
        let minx = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
        let miny = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let maxx = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
        let maxy = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        boxes.push((minx, miny, maxx, maxy));
    }
    boxes
}
