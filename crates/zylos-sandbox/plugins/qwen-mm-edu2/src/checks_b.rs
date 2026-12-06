//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use regex::Regex;
use serde_json::{json, Map, Value};

// --- Helpers comuns ---

fn num(v: Option<&str>) -> Option<f64> {
    let s = v?;
    float_de_str(s).ok()
}

fn num_loose(v: Option<&str>) -> Option<f64> {
    let s = v?;
    // Python: re.search(r"-?\d+(?:\.\d+)?", str(v))
    let re = Regex::new(r"-?\d+(?:\.\d+)?").unwrap();
    if let Some(m) = re.find(s) {
        float_de_str(m.as_str()).ok()
    } else {
        None
    }
}

fn html_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            let mut entity = String::new();
            let mut found_semi = false;
            // lookahead limitado para evitar consumo excessivo em entradas malformadas
            for _ in 0..10 {
                if let Some(&nc) = chars.peek() {
                    if nc == ';' {
                        found_semi = true;
                        chars.next();
                        break;
                    }
                    entity.push(nc);
                    chars.next();
                } else {
                    break;
                }
            }
            let lower = entity.to_ascii_lowercase();
            let replaced = match lower.as_str() {
                "amp" | "lt" | "gt" | "quot" | "apos" | "nbsp" => true,
                e if e.starts_with('#') => true,
                _ => false,
            };
            if replaced {
                match lower.as_str() {
                    "amp" => out.push('&'),
                    "lt" => out.push('<'),
                    "gt" => out.push('>'),
                    "quot" => out.push('"'),
                    "apos" => out.push('\''),
                    "nbsp" => out.push('\u{00A0}'),
                    e if e.starts_with('#') => {
                        let (radix, prefix_len) = if e.starts_with("#x") || e.starts_with("#X") {
                            (16, 2)
                        } else {
                            (10, 1)
                        };
                        let digits = &e[prefix_len..];
                        let valid_digits =
                            !digits.is_empty() && digits.chars().all(|ch| ch.is_digit(radix));
                        let cp_opt = if valid_digits {
                            u32::from_str_radix(digits, radix).ok()
                        } else {
                            None
                        };
                        let mapped = cp_opt.and_then(|cp| {
                            if cp == 0 || (0xD800 <= cp && cp <= 0xDFFF) || cp > 0x10FFFF {
                                Some('\u{FFFD}')
                            } else if (0x80 <= cp && cp <= 0x9F) {
                                const CP1252: [char; 32] = [
                                    '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{0192}', '\u{201E}',
                                    '\u{2026}', '\u{2020}', '\u{2021}', '\u{02C6}', '\u{2030}',
                                    '\u{0160}', '\u{2039}', '\u{0152}', '\u{FFFD}', '\u{017D}',
                                    '\u{FFFD}', '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}',
                                    '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}',
                                    '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{FFFD}',
                                    '\u{017E}', '\u{0178}',
                                ];
                                Some(CP1252[(cp - 0x80) as usize])
                            } else {
                                char::from_u32(cp)
                            }
                        });
                        match mapped {
                            Some(ch) => out.push(ch),
                            None => {
                                out.push('&');
                                out.push_str(&entity);
                                if found_semi {
                                    out.push(';');
                                }
                            }
                        }
                    }
                    _ => {
                        out.push('&');
                        out.push_str(&entity);
                        if found_semi {
                            out.push(';');
                        }
                    }
                }
            } else {
                out.push('&');
                out.push_str(&entity);
                if found_semi {
                    out.push(';');
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

// --- check_svg_arrow ---

pub fn check_svg_arrow(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let re_marker = Regex::new(r"(?i)<marker\b[^>]*>").unwrap();
    let re_marker_block = Regex::new(r"(?is)<marker\b[^>]*>.*?</marker\s*>").unwrap();
    let re_has_usou = Regex::new(r#"(?i)markerUnits\s*=\s*"userSpaceOnUse""#).unwrap();
    let re_line = Regex::new(r"(?i)<line\b[^>]*>").unwrap();
    let re_has_markerend = Regex::new(r"(?i)marker-(?:end|start)\s*=").unwrap();
    let re_polygon = Regex::new(r#"(?i)<polygon\b[^>]*\bpoints\s*=\s*"([^"]*)"[^>]*>"#).unwrap();
    let re_path = Regex::new(r#"(?i)<path\b[^>]*\bd\s*=\s*"([^"]*)"[^>]*>"#).unwrap();
    let re_num = Regex::new(r"[-+]?\d*\.?\d+(?:[eE][-+]?\d+)?").unwrap();

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };

        // 1) markerUnits
        for m in re_marker.find_iter(&txt) {
            let tag = m.as_str();
            if !re_has_usou.is_match(tag) {
                let mid = attr(tag, "id").unwrap_or_else(|| "?".to_string());
                let line = linha_de(&txt, m.start());
                let msg = format!(
                    "<marker id=\"{}\"> has no `markerUnits=\"userSpaceOnUse\"` \u{2192} the arrowhead is \
scaled by the line stroke-width (thick force strokes \u{2192} giant head). \
Add markerUnits=\"userSpaceOnUse\" and size the head in absolute px.",
                    mid
                );
                saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
                total += 1;
            }
        }

        // 1b) orient="auto" geometry
        for m in re_marker_block.find_iter(&txt) {
            let block = m.as_str();
            let close_idx = block.find('>').unwrap_or(0);
            let open_tag = &block[..=close_idx];
            let orient = attr(open_tag, "orient")
                .map(|s| strip(&s).to_lowercase())
                .unwrap_or_else(|| "0".to_string());
            if orient != "auto" && orient != "auto-start-reverse" {
                continue;
            }
            let mid = attr(open_tag, "id").unwrap_or_else(|| "?".to_string());

            let nums: Option<Vec<f64>> = if let Some(pm) = re_polygon.captures(block) {
                let pts_str = pm.get(1).map(|x| x.as_str()).unwrap_or("");
                let v: Vec<f64> = re_num
                    .find_iter(pts_str)
                    .filter_map(|mm| float_de_str(mm.as_str()).ok())
                    .collect();
                Some(v)
            } else if let Some(pa) = re_path.captures(block) {
                let d_str = pa.get(1).map(|x| x.as_str()).unwrap_or("");
                let v: Vec<f64> = re_num
                    .find_iter(d_str)
                    .filter_map(|mm| float_de_str(mm.as_str()).ok())
                    .collect();
                Some(v)
            } else {
                None
            };

            let nums = match nums {
                Some(v) if v.len() >= 6 => v,
                _ => continue,
            };

            let pts = points_from(&nums);
            let dir = arrowhead_direction(&pts);
            let (dx, dy) = match dir {
                Some(d) => d,
                None => continue,
            };

            if dx > 0.0 && dx >= dy.abs() {
                continue;
            }
            let wrong = if dy.abs() > dx.abs() {
                "vertically (up/down, +y/-y)"
            } else {
                "to the left (-x)"
            };
            let line = linha_de(&txt, m.start());
            let msg = format!(
                "<marker id=\"{}\" orient=\"auto\"> arrowhead points {}, but orient=\"auto\" \
rotates the marker so its LOCAL +x axis follows the line \u{2014} so the head MUST be drawn \
pointing RIGHT (+x). As drawn, orient=\"auto\" adds the line angle on top, so e.g. a \
straight-down line renders a sideways/horizontal head (\u{65b9}\u{5411}\u{753b}\u{9519}\u{4e86}). \
FIX: draw the triangle pointing +x, e.g. points=\"0,0 0,16 14,8\" (apex at right, \
refX\u{2248}14 refY\u{2248}8); or keep this geometry but set a numeric orient (e.g. orient=\"90\").",
                mid, wrong
            );
            saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
            total += 1;
        }

        // 2) zero-length line with marker
        for m in re_line.find_iter(&txt) {
            let tag = m.as_str();
            if !re_has_markerend.is_match(tag) {
                continue;
            }
            let x1 = num(attr(tag, "x1").as_deref());
            let y1 = num(attr(tag, "y1").as_deref());
            let x2 = num(attr(tag, "x2").as_deref());
            let y2 = num(attr(tag, "y2").as_deref());
            if x1.is_none() || y1.is_none() || x2.is_none() || y2.is_none() {
                continue;
            }
            let (x1, y1, x2, y2) = (x1.unwrap(), y1.unwrap(), x2.unwrap(), y2.unwrap());
            if x1 == x2 && y1 == y2 {
                let lid = attr(tag, "id").unwrap_or_else(|| "?".to_string());
                let line = linha_de(&txt, m.start());
                let msg = format!(
                    "<line id=\"{}\"> has a marker but is ZERO-LENGTH (x1==x2 && y1==y2) \u{2192} no shaft \
renders and `orient=\"auto\"` points the arrowhead sideways (\u{65b9}\u{5411}\u{4e0d}\u{5bf9}). Draw the line \
at FULL length and reveal with stroke-dashoffset (do NOT animate length from a point).",
                    lid
                );
                saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
                total += 1;
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} broken SVG arrow(s) \u{2192} giant/sideways/wrong-direction/invisible force arrows.\n",
            total
        ));
        saida.push_str(
            "FIX: (a) every arrowhead `<marker>` uses `markerUnits=\"userSpaceOnUse\"` + absolute px size; \
(b) an orient=\"auto\" arrowhead must be drawn pointing RIGHT (+x), e.g. points=\"0,0 0,16 14,8\" \
(NOT +y like \"0,0 16,0 8,14\", which renders sideways on vertical lines); \
(c) draw force lines at FULL length with correct direction and reveal via `stroke-dashoffset` \
(never animate a marker line from zero length). Best: reuse the prebuilt CSS `force-arrow` component.\n",
        );
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let n = files.len();
        Ok(
            json!({"saida": format!("OK: SVG arrows are well-formed across {} file(s).\n", n), "codigo": 0}),
        )
    }
}

fn points_from(numbers: &[f64]) -> Vec<(f64, f64)> {
    let mut pts: Vec<(f64, f64)> = Vec::new();
    let len = numbers.len();
    if len < 2 {
        return pts;
    }
    let mut i = 0;
    while i + 1 < len {
        let x = (numbers[i] * 1000.0).round() / 1000.0;
        let y = (numbers[i + 1] * 1000.0).round() / 1000.0;
        let p = (x, y);
        if pts.last() != Some(&p) {
            pts.push(p);
        }
        i += 2;
    }
    if pts.len() > 1 && pts.first() == pts.last() {
        pts.pop();
    }
    pts
}

fn arrowhead_direction(pts: &[(f64, f64)]) -> Option<(f64, f64)> {
    if pts.len() != 3 {
        return None;
    }
    let mut best_apex: Option<(f64, f64)> = None;
    let mut best_asym: Option<f64> = None;
    let mut base: ((f64, f64), (f64, f64)) = ((0.0, 0.0), (0.0, 0.0));

    for i in 0..3 {
        let apex = pts[i];
        let a = pts[(i + 1) % 3];
        let b = pts[(i + 2) % 3];
        let la = dist_pt(apex, a);
        let lb = dist_pt(apex, b);
        let asym = (la - lb).abs();
        if best_asym.is_none() || asym < best_asym.unwrap() {
            best_asym = Some(asym);
            best_apex = Some(apex);
            base = (a, b);
        }
    }
    let apex = best_apex?;
    let mx = (base.0 .0 + base.1 .0) / 2.0;
    let my = (base.0 .1 + base.1 .1) / 2.0;
    let dx = apex.0 - mx;
    let dy = apex.1 - my;
    let n = (dx * dx + dy * dy).sqrt();
    if n == 0.0 {
        return None;
    }
    Some((dx / n, dy / n))
}

fn dist_pt(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

// --- check_svg_label_on_figure ---

pub fn check_svg_label_on_figure(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let re_svg = Regex::new(r"(?is)<svg\b[^>]*>.*?</svg>").unwrap();
    let re_style_block = Regex::new(r"(?is)<style\b[^>]*>(.*?)</style>").unwrap();
    let re_text = Regex::new(r"(?is)<text\b[^>]*>.*?</text>").unwrap();
    let re_line = Regex::new(r"(?i)<line\b[^>]*>").unwrap();
    let re_circle = Regex::new(r"(?i)<circle\b[^>]*>").unwrap();
    let re_tags = Regex::new(r"<[^>]+>").unwrap();
    let re_ws = Regex::new(r"\s+").unwrap();
    let re_anytransform = Regex::new(r"(?i)transform\s*=").unwrap();
    let re_font_size_px = Regex::new(r"(?i)font-size\s*:\s*(\d+(?:\.\d+)?)px").unwrap();
    let re_css_selector = Regex::new(r"\.([-\w]+)").unwrap();
    let re_css_rule = Regex::new(r"([^{}]+)\{([^{}]*)\}").unwrap();

    const VERTEX_DOT_MAX_R: f64 = 12.0;
    const INSET: f64 = 0.20;

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };

        for svg_match in re_svg.find_iter(&txt) {
            let svg = svg_match.as_str();
            let svg_start_byte = svg_match.start();
            // base line: 1-based line of the start of <svg> in full text
            let base_line = linha_de(&txt, svg_start_byte);

            let class_sizes = class_font_sizes(
                &txt,
                &re_style_block,
                &re_font_size_px,
                &re_css_rule,
                &re_css_selector,
            );

            // collect lines
            let mut lines: Vec<(f64, f64, f64, f64)> = Vec::new();
            for lm in re_line.find_iter(svg) {
                let tag = lm.as_str();
                if re_anytransform.is_match(tag) {
                    continue;
                }
                let x1 = num(attr(tag, "x1").as_deref());
                let y1 = num(attr(tag, "y1").as_deref());
                let x2 = num(attr(tag, "x2").as_deref());
                let y2 = num(attr(tag, "y2").as_deref());
                if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (x1, y1, x2, y2) {
                    lines.push((x1, y1, x2, y2));
                }
            }

            // collect dots
            let mut dots: Vec<(f64, f64)> = Vec::new();
            for cm in re_circle.find_iter(svg) {
                let tag = cm.as_str();
                if re_anytransform.is_match(tag) {
                    continue;
                }
                let cx = num(attr(tag, "cx").as_deref());
                let cy = num(attr(tag, "cy").as_deref());
                let r = num(attr(tag, "r").as_deref());
                if let (Some(cx), Some(cy), Some(r)) = (cx, cy, r) {
                    if r <= VERTEX_DOT_MAX_R {
                        dots.push((cx, cy));
                    }
                }
            }

            if lines.is_empty() && dots.is_empty() {
                continue;
            }

            for tm in re_text.find_iter(svg) {
                let tag_full = tm.as_str();
                // check transform only on opening tag
                let open_end = tag_full.find('>').unwrap_or(tag_full.len());
                let open_tag = &tag_full[..=open_end.min(tag_full.len().saturating_sub(1))];
                if re_anytransform.is_match(open_tag) {
                    continue;
                }

                let s = inner_text(tag_full, &re_tags, &re_ws);
                if s.is_empty() {
                    continue;
                }
                let fs = font_size(open_tag, &class_sizes, &re_font_size_px);
                let fs = match fs {
                    Some(v) => v,
                    None => continue,
                };
                let bbox = text_bbox(open_tag, &s, fs);
                let bbox = match bbox {
                    Some(b) => b,
                    None => continue,
                };
                let ib = inset_box(bbox, INSET);

                // line number relative to full file
                let local_offset = tm.start();
                // count newlines in svg[..local_offset] to get line within svg, then add base_line-1
                let newlines_before = svg[..local_offset].matches('\n').count();
                let line = base_line + newlines_before;

                // check line crossing
                let mut hit = false;
                for &(lx1, ly1, lx2, ly2) in &lines {
                    if seg_hits_box(lx1, ly1, lx2, ly2, ib) {
                        let label_preview: String = s.chars().take(14).collect();
                        let msg = format!(
                            "label \"{}\" has a <line> passing THROUGH it (stroke crosses the \
letters) \u{2192} offset the label off the stroke (~18\u{2013}24u away from the figure).",
                            label_preview
                        );
                        saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
                        total += 1;
                        hit = true;
                        break;
                    }
                }
                if hit {
                    continue;
                }

                // check dot inside
                for &(dx, dy) in &dots {
                    if dx >= ib.0 && dx <= ib.2 && dy >= ib.1 && dy <= ib.3 {
                        let label_preview: String = s.chars().take(14).collect();
                        let msg = format!(
                            "label \"{}\" sits on top of a vertex dot \u{2192} offset the label outward \
(~18\u{2013}24u) instead of placing it on the point.",
                            label_preview
                        );
                        saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
                        total += 1;
                        break;
                    }
                }
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} label(s) overlap the drawing (\u{6587}\u{5b57}\u{548c}\u{753b}\u{56fe}\u{91cd}\u{53e0}).\n",
            total
        ));
        saida.push_str(
            "FIX: offset each point/vertex/curve label OUTWARD ~18\u{2013}24 units, away from the shape \
center; never place a label on a stroke or exactly on a point/dot.\n",
        );
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let n = files.len();
        Ok(
            json!({"saida": format!("OK: no label overlaps the drawing across {} file(s).\n", n), "codigo": 0}),
        )
    }
}

fn class_font_sizes(
    page: &str,
    re_style_block: &Regex,
    re_font_size_px: &Regex,
    re_css_rule: &Regex,
    re_css_selector: &Regex,
) -> Map<String, Value> {
    let mut sizes = Map::new();
    for sm in re_style_block.captures_iter(page) {
        let css = sm.get(1).map(|m| m.as_str()).unwrap_or("");
        for rule in re_css_rule.captures_iter(css) {
            let selector = rule.get(1).map(|m| m.as_str()).unwrap_or("");
            let body = rule.get(2).map(|m| m.as_str()).unwrap_or("");
            if let Some(fm) = re_font_size_px.captures(body) {
                if let Some(sz) = fm.get(1).and_then(|m| float_de_str(m.as_str()).ok()) {
                    for cls in re_css_selector.find_iter(selector) {
                        let name = cls.as_str();
                        // strip leading '.'
                        if let Some(stripped) = name.strip_prefix('.') {
                            sizes.insert(stripped.to_string(), json!(sz));
                        }
                    }
                }
            }
        }
    }
    sizes
}

fn font_size(tag: &str, class_sizes: &Map<String, Value>, re_font_size_px: &Regex) -> Option<f64> {
    // attribute font-size
    if let Some(v) = attr(tag, "font-size") {
        if let Ok(f) = float_de_str(&v) {
            return Some(f);
        }
    }
    // inline style
    if let Some(style) = attr(tag, "style") {
        if let Some(m) = re_font_size_px.captures(&style) {
            if let Some(sz) = m.get(1).and_then(|mm| float_de_str(mm.as_str()).ok()) {
                return Some(sz);
            }
        }
    }
    // class
    if let Some(cls_attr) = attr(tag, "class") {
        for c in cls_attr.split_whitespace() {
            if let Some(val) = class_sizes.get(c) {
                if let Some(f) = val.as_f64() {
                    return Some(f);
                }
            }
        }
    }
    None
}

fn inner_text(el: &str, re_tags: &Regex, re_ws: &Regex) -> String {
    // remove opening <text ...>
    let after_open = if let Some(idx) = el.find('>') {
        &el[idx + 1..]
    } else {
        el
    };
    // remove closing </text>
    let trimmed = if let Some(pos) = after_open.rfind("</text>") {
        &after_open[..pos]
    } else {
        after_open
    };
    let no_tags = re_tags.replace_all(trimmed, "");
    let unescaped = html_unescape(&no_tags);
    let collapsed = re_ws.replace_all(&unescaped, " ");
    strip(&collapsed).to_string()
}

fn char_em(ch: char) -> f64 {
    let o = ch as u32;
    if o >= 0x2E80 || (0x3000 <= o && o <= 0x303F) || (0xFF00 <= o && o <= 0xFFEF) {
        return 1.0;
    }
    match ch {
        '0'..='9' | '.' | ',' | '\'' | '"' | '|' | 'i' | 'I' | 'l' | '!' | ':' | ';' => 0.5,
        ' ' => 0.35,
        _ => 0.6,
    }
}

fn text_bbox(tag: &str, s: &str, fs: f64) -> Option<(f64, f64, f64, f64)> {
    let x = num(attr(tag, "x").as_deref())?;
    let y = num(attr(tag, "y").as_deref())?;
    let w: f64 = s.chars().map(char_em).sum::<f64>() * fs;
    let anchor = attr(tag, "text-anchor")
        .map(|a| strip(&a).to_lowercase())
        .unwrap_or_default();
    let x0 = if anchor == "middle" {
        x - w / 2.0
    } else if anchor == "end" {
        x - w
    } else {
        x
    };
    let x1 = x0 + w;
    let y0 = y - 0.75 * fs;
    let y1 = y + 0.20 * fs;
    Some((x0, y0, x1, y1))
}

fn inset_box(b: (f64, f64, f64, f64), inset: f64) -> (f64, f64, f64, f64) {
    let (x0, y0, x1, y1) = b;
    let dx = (x1 - x0) * inset;
    let dy = (y1 - y0) * inset;
    (x0 + dx, y0 + dy, x1 - dx, y1 - dy)
}

fn seg_hits_box(x1: f64, y1: f64, x2: f64, y2: f64, box_: (f64, f64, f64, f64)) -> bool {
    let (bx0, by0, bx1, by1) = box_;
    let dx = x2 - x1;
    let dy = y2 - y1;
    let p = [-dx, dx, -dy, dy];
    let q = [x1 - bx0, bx1 - x1, y1 - by0, by1 - y1];
    let mut u1: f64 = 0.0;
    let mut u2: f64 = 1.0;
    for i in 0..4 {
        let pi = p[i];
        let qi = q[i];
        if pi == 0.0 {
            if qi < 0.0 {
                return false;
            }
        } else {
            let t = qi / pi;
            if pi < 0.0 {
                if t > u1 {
                    u1 = t;
                }
            } else if t < u2 {
                u2 = t;
            }
        }
    }
    u1 <= u2
}
