//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

const FRAME_W: f64 = 1920.0;
const SAFE_SVG_H: f64 = 820.0;
const DEFAULT_CONTAINER_W: f64 = 1800.0; // FRAME_W - 120
const PANEL_H_PADDING: f64 = 120.0;

static RE_SVG: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_VIEWBOX: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_ID_ATTR: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_CLASS_ATTR: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_STYLE_ATTR: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_W_ATTR: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_H_ATTR: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_MAXWIDTH_PX: OnceLock<regex::Regex> = OnceLock::new();
static RE_CSS_RULE: OnceLock<regex::Regex> = OnceLock::new();
static RE_DECL: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_ASPECT_RATIO: OnceLock<regex::Regex> = OnceLock::new();
static RE_SIMPLE_SEL: OnceLock<regex::Regex> = OnceLock::new();

fn re_svg() -> &'static fancy_regex::Regex {
    RE_SVG.get_or_init(|| fancy_regex::Regex::new(r"(?i)<svg\b[^>]*>").unwrap())
}

fn re_viewbox() -> &'static fancy_regex::Regex {
    RE_VIEWBOX.get_or_init(|| fancy_regex::Regex::new(r#"(?i)viewBox\s*=\s*"([^"]+)""#).unwrap())
}

fn re_id_attr() -> &'static fancy_regex::Regex {
    RE_ID_ATTR.get_or_init(|| fancy_regex::Regex::new(r#"(?i)\bid\s*=\s*"([^"]+)""#).unwrap())
}

fn re_class_attr() -> &'static fancy_regex::Regex {
    RE_CLASS_ATTR.get_or_init(|| fancy_regex::Regex::new(r#"(?i)\bclass\s*=\s*"([^"]+)""#).unwrap())
}

fn re_style_attr() -> &'static fancy_regex::Regex {
    RE_STYLE_ATTR.get_or_init(|| fancy_regex::Regex::new(r#"(?i)\bstyle\s*=\s*"([^"]+)""#).unwrap())
}

fn re_w_attr() -> &'static fancy_regex::Regex {
    RE_W_ATTR.get_or_init(|| fancy_regex::Regex::new(r#"(?i)(?<![-\w])width\s*=\s*"([^"]+)""#).unwrap())
}

fn re_h_attr() -> &'static fancy_regex::Regex {
    RE_H_ATTR.get_or_init(|| fancy_regex::Regex::new(r#"(?i)(?<![-\w])height\s*=\s*"([^"]+)""#).unwrap())
}

fn re_maxwidth_px() -> &'static regex::Regex {
    RE_MAXWIDTH_PX.get_or_init(|| regex::Regex::new(r"(?i)max-width\s*:\s*(\d+(?:\.\d+)?)px").unwrap())
}

fn re_css_rule() -> &'static regex::Regex {
    RE_CSS_RULE.get_or_init(|| regex::Regex::new(r"(?s)([^{}]+)\{([^{}]*)\}").unwrap())
}

fn re_decl() -> &'static fancy_regex::Regex {
    // Padrão base; o nome da propriedade é injetado dinamicamente ou usamos este genérico
    // Para equivalência exata com decl_value que usa re.escape(prop), compilamos dinamicamente
    // Mas como optimização, podemos usar um padrão genérico e validar o nome depois,
    // OU compilar por chamada. O Python compila a cada chamada de decl_value!
    // Para performance e segurança, vamos criar uma função helper que compila/cacheia ou usa fancy_regex direto.
    // Dado que decl_value é chamado muitas vezes, mas com poucos props únicos,
    // e o prompt pede "Compile cada Regex uma vez quando o padrão é fixo",
    // mas aqui o padrão varia. Vamos usar fancy_regex::Regex::new dentro da função
    // pois não há como cachear infinitos padrões estaticamente sem HashMap global.
    // O overhead é aceitável para correctness.
    RE_DECL.get_or_init(|| fancy_regex::Regex::new(r"(?i)(?<![-\w])PLACEHOLDER\s*:\s*([^;]+)").unwrap())
}

fn re_aspect_ratio() -> &'static regex::Regex {
    RE_ASPECT_RATIO.get_or_init(|| regex::Regex::new(r"^(\d+(?:\.\d+)?)\s*(?:/\s*(\d+(?:\.\d+)?))?$").unwrap())
}

fn re_simple_sel() -> &'static regex::Regex {
    RE_SIMPLE_SEL.get_or_init(|| regex::Regex::new(r"^([#.][\w-]+)").unwrap())
}

fn decl_value(decls: &str, prop: &str) -> Option<String> {
    let pattern = format!(r"(?i)(?<![-\w]){}\s*:\s*([^;]+)", regex::escape(prop));
    let re = match fancy_regex::Regex::new(&pattern) {
        Ok(r) => r,
        Err(_) => return None,
    };
    match re.captures(decls) {
        Ok(Some(caps)) => {
            if let Some(m) = caps.get(1) {
                let v = m.as_str().trim().to_lowercase();
                Some(v)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_aspect_ratio(value: &str) -> Option<f64> {
    if value.is_empty() {
        return None;
    }
    let v = value.replace("auto", "").trim().to_string();
    if v.is_empty() {
        return None;
    }
    let re = re_aspect_ratio();
    if let Some(caps) = re.captures(&v) {
        let w_str = caps.get(1)?.as_str();
        let h_str = caps.get(2).map(|m| m.as_str());

        let w: f64 = match w_str.parse() {
            Ok(f) => f,
            Err(_) => return None,
        };
        let h: f64 = if let Some(s) = h_str {
            match s.parse() {
                Ok(f) => f,
                Err(_) => return None,
            }
        } else {
            1.0
        };

        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        Some(h / w)
    } else {
        None
    }
}

fn build_css_index(txt: &str) -> HashMap<String, String> {
    let mut index: HashMap<String, String> = HashMap::new();
    let re = re_css_rule();
    for caps in re.captures_iter(txt) {
        {
            let c = caps;
            let selectors = c.get(1).map(|m| m.as_str()).unwrap_or("");
            let decls = c.get(2).map(|m| m.as_str()).unwrap_or("");

            for sel in selectors.split(',') {
                let sel = sel.trim();
                let re_sel = re_simple_sel();
                if let Some(tok_caps) = re_sel.captures(sel) {
                    if let Some(tok_m) = tok_caps.get(1) {
                        let key = tok_m.as_str().to_string();
                        let entry = index.entry(key).or_insert_with(String::new);
                        entry.push(';');
                        entry.push_str(decls);
                    }
                }
            }
        }
    }
    index
}

fn resolve_prop(
    prop: &str,
    inline_style: Option<&str>,
    attrs: &HashMap<String, Option<String>>,
    css_index: &HashMap<String, String>,
    svg_id: Option<&str>,
    svg_classes: &[String],
) -> Option<String> {
    // 1. inline style
    if let Some(style) = inline_style {
        if let Some(v) = decl_value(style, prop) {
            return Some(v);
        }
    }

    // 2. presentation attribute (width/height only)
    if prop == "width" || prop == "height" {
        if let Some(Some(val)) = attrs.get(prop) {
            return Some(val.trim().to_lowercase());
        }
    }

    // 3. CSS by id then class
    if let Some(id) = svg_id {
        let key = format!("#{}", id);
        if let Some(decls) = css_index.get(&key) {
            if let Some(v) = decl_value(decls, prop) {
                return Some(v);
            }
        }
    }

    for c in svg_classes {
        let key = format!(".{}", c);
        if let Some(decls) = css_index.get(&key) {
            if let Some(v) = decl_value(decls, prop) {
                return Some(v);
            }
        }
    }

    None
}

fn container_ceiling(txt: &str) -> f64 {
    let re = re_maxwidth_px();
    let mut widths: Vec<f64> = Vec::new();
    for caps in re.captures_iter(txt) {
        if let Some(m) = caps.get(1) {
            if let Ok(w) = m.as_str().parse::<f64>() {
                if w >= 400.0 && w <= FRAME_W {
                    widths.push(w);
                }
            }
        }
    }
    let ceiling = widths.into_iter().fold(0.0_f64, f64::max);
    let ceiling = if ceiling > 0.0 { ceiling } else { DEFAULT_CONTAINER_W };
    ceiling.min(DEFAULT_CONTAINER_W)
}

struct Hit {
    line: usize,
    msg: String,
}

fn scan_file(dist: &Dist, rel: &str) -> Vec<Hit> {
    let txt = match dist.ler(rel) {
        Some(t) => t,
        None => return Vec::new(),
    };

    let css_index = build_css_index(&txt);
    let ceiling = container_ceiling(&txt);
    let inner_w = (ceiling - PANEL_H_PADDING).max(200.0);
    let mut hits = Vec::new();

    let re_svg = re_svg();
    let re_vb = re_viewbox();
    let re_id = re_id_attr();
    let re_cls = re_class_attr();
    let re_sty = re_style_attr();
    let re_w = re_w_attr();
    let re_h = re_h_attr();

    // fancy_regex find_iter returns Result<Match>
    let matches: Vec<_> = re_svg.find_iter(&txt).filter_map(|r| r.ok()).collect();

    for m in matches {
        let tag = m.as_str();
        let start_byte = m.start();

        let vb_str = match re_vb.captures(tag) {
            Ok(Some(c)) => match c.get(1) {
                Some(g) => g.as_str().to_string(),
                None => continue,
            },
            _ => continue,
        };

        let nums: Vec<&str> = vb_str.split(|c: char| c.is_whitespace() || c == ',').filter(|s| !s.is_empty()).collect();
        if nums.len() != 4 {
            continue;
        }

        let vb_w: f64 = match nums[2].parse() {
            Ok(f) => f,
            Err(_) => continue,
        };
        let vb_h: f64 = match nums[3].parse() {
            Ok(f) => f,
            Err(_) => continue,
        };

        if vb_w <= 0.0 || vb_h <= 0.0 {
            continue;
        }

        let svg_id = re_id.captures(tag).ok().flatten().and_then(|c| c.get(1)).map(|g| g.as_str().to_string());
        let svg_classes: Vec<String> = re_cls
            .captures(tag)
            .ok()
            .flatten()
            .and_then(|c| c.get(1))
            .map(|g| g.as_str().split_whitespace().map(|s| s.to_string()).collect())
            .unwrap_or_default();

        let inline_style = re_sty.captures(tag).ok().flatten().and_then(|c| c.get(1)).map(|g| g.as_str());

        let mut attrs: HashMap<String, Option<String>> = HashMap::new();
        attrs.insert(
            "width".to_string(),
            re_w.captures(tag).ok().flatten().and_then(|c| c.get(1)).map(|g| g.as_str().to_string()),
        );
        attrs.insert(
            "height".to_string(),
            re_h.captures(tag).ok().flatten().and_then(|c| c.get(1)).map(|g| g.as_str().to_string()),
        );

        let width = resolve_prop("width", inline_style, &attrs, &css_index, svg_id.as_deref(), &svg_classes);
        let height = resolve_prop("height", inline_style, &attrs, &css_index, svg_id.as_deref(), &svg_classes);
        let max_height = resolve_prop("max-height", inline_style, &attrs, &css_index, svg_id.as_deref(), &svg_classes);
        let aspect = resolve_prop("aspect-ratio", inline_style, &attrs, &css_index, svg_id.as_deref(), &svg_classes);

        // Only full-width blows up
        let w_val = match width {
            Some(ref s) => s.as_str(),
            None => "",
        };
        if w_val != "100%" && w_val != "100vw" {
            continue;
        }

        if max_height.is_some() {
            continue;
        }

        let height_unbounded = height.is_none() || height.as_deref() == Some("auto");
        if !height_unbounded {
            continue;
        }

        let mut ratio = vb_h / vb_w;
        let mut ratio_src = format!("viewBox {}\u{d7}{}", vb_w as i64, vb_h as i64);

        if let Some(ref ar_str) = aspect {
            if let Some(ar) = parse_aspect_ratio(ar_str) {
                ratio = ar;
                ratio_src = format!("aspect-ratio {}", ar_str.trim());
            }
        }

        let projected_h = inner_w * ratio;
        if projected_h > SAFE_SVG_H {
            let label = if let Some(ref id) = svg_id {
                format!("#{}", id)
            } else if !svg_classes.is_empty() {
                format!(".{}", svg_classes[0])
            } else {
                "<svg>".to_string()
            };

            let unbounded_by = if aspect.is_none() || parse_aspect_ratio(aspect.as_deref().unwrap_or("")).is_none() {
                "height:auto"
            } else {
                "aspect-ratio + auto height"
            };

            // Formatação exata: int(projected_h), int(inner_w), ratio:.2f
            let msg = format!(
                "{}: width:100% + {} with {} (ratio {:.2}) \u{2192} renders ~{}px tall at ~{}px wide, past the ~{}px safe height (\u{5185}\u{5bb9}\u{6ea2}\u{51fa}\u{ff0c}\u{573a}\u{666f}\u{7a81}\u{7136}\u{53d8}\u{5927})",
                label,
                unbounded_by,
                ratio_src,
                ratio,
                projected_h as i64,
                inner_w as i64,
                SAFE_SVG_H as i64
            );

            hits.push(Hit {
                line: linha_de(&txt, start_byte),
                msg,
            });
        }
    }

    hits
}

pub fn check_svg_height_bound(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    if files.is_empty() {
        // O Python imprime erro no stderr e retorna 1.
        // Adaptador captura só stdout -> saida "".
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut out = String::new();
    let mut total = 0usize;

    for rel in &files {
        let hits = scan_file(&dist, rel);
        for h in hits {
            total += 1;
            out.push_str(&mostrar(rel));
            out.push(':');
            out.push_str(&h.line.to_string());
            out.push_str(": ");
            out.push_str(&h.msg);
            out.push('\n');
        }
    }

    if total > 0 {
        out.push_str(&format!(
            "\nFAIL: {} unbounded-height SVG(s) will overflow the frame (\u{573a}\u{666f}\u{7a81}\u{7136}\u{53d8}\u{5927}).\n",
            total
        ));
        out.push_str("FIX: never size a content <svg> as `width:100%; height:auto` with a tall/near-square\n");
        out.push_str("     viewBox \u{2014} its height then follows the aspect ratio and can exceed the frame.\n");
        out.push_str("     Bound the height instead so it letterboxes within the scene:\n");
        out.push_str("       - give the SVG `max-height:<usable>px` (e.g. max-height:760px) OR\n");
        out.push_str("         size it by height (`height:100%` inside a bounded flex/grid box) and let\n");
        out.push_str("         `preserveAspectRatio=\"xMidYMid meet\"` fit the width, OR\n");
        out.push_str("       - pick a viewBox whose aspect ratio matches the available box so width:100%\n");
        out.push_str("         keeps the height within ~820px (usable = 1080 \u{2212} top pad \u{2212} 180px captions).\n");

        Ok(json!({"saida": out, "codigo": 1}))
    } else {
        out.push_str(&format!("OK: no unbounded-height SVG overflow across {} file(s).\n", files.len()));
        Ok(json!({"saida": out, "codigo": 0}))
    }
}
