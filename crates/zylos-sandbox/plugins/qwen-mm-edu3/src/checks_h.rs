//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

use std::collections::HashSet;
use std::sync::OnceLock;

const TRANSFORM_PROPS: [&str; 13] = [
    "x",
    "y",
    "rotation",
    "rotationX",
    "rotationY",
    "rotationZ",
    "scale",
    "scaleX",
    "scaleY",
    "xPercent",
    "yPercent",
    "skewX",
    "skewY",
];

const SCALE_ROT_PROPS: [&str; 7] = [
    "scale",
    "scaleX",
    "scaleY",
    "rotation",
    "rotationX",
    "rotationY",
    "rotationZ",
];

fn pos_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"(translate|rotate|scale|matrix|skew)[\s\x1c-\x1f]*\(").unwrap())
}

fn px_origin_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r#"(?i)transformOrigin[\s\x1c-\x1f]*:[\s\x1c-\x1f]*['"][^'"]*px"#).unwrap()
    })
}

fn svg_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"(?s)<svg\b[^>]*>.*?</svg>").unwrap())
}

fn tag_re() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| fancy_regex::Regex::new(r"<([a-zA-Z][\w:-]*)\b([^>]*)>").unwrap())
}

fn tween_re() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        fancy_regex::Regex::new(r#"\.(?:to|from|fromTo)[\s\x1c-\x1f]*\([\s\x1c-\x1f]*(['"])(.*?)\1[\s\x1c-\x1f]*,"#).unwrap()
    })
}

fn id_re() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| fancy_regex::Regex::new(r"#([\w-]+)").unwrap())
}

fn class_re() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| fancy_regex::Regex::new(r"\.([\w-]+)").unwrap())
}

fn split_re() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"[ >+~]").unwrap())
}

fn bare_cut_re() -> &'static fancy_regex::Regex {
    static RE: OnceLock<fancy_regex::Regex> = OnceLock::new();
    RE.get_or_init(|| fancy_regex::Regex::new(r"[\[#.]").unwrap())
}

/// Padrões `(?<![\w$])prop[\s\x1c-\x1f]*:` para cada propriedade, na ordem de TRANSFORM_PROPS.
fn prop_patterns() -> &'static Vec<(&'static str, fancy_regex::Regex)> {
    static P: OnceLock<Vec<(&'static str, fancy_regex::Regex)>> = OnceLock::new();
    P.get_or_init(|| prop_patterns_for(&TRANSFORM_PROPS))
}

fn scale_rot_patterns() -> &'static Vec<(&'static str, fancy_regex::Regex)> {
    static P: OnceLock<Vec<(&'static str, fancy_regex::Regex)>> = OnceLock::new();
    P.get_or_init(|| prop_patterns_for(&SCALE_ROT_PROPS))
}

fn prop_patterns_for(props: &[&'static str]) -> Vec<(&'static str, fancy_regex::Regex)> {
    props
        .iter()
        .map(|p| {
            let pat = format!(r"(?<![\w$]){}[\s\x1c-\x1f]*:", regex::escape(p));
            (*p, fancy_regex::Regex::new(&pat).unwrap())
        })
        .collect()
}

fn vars_animate_transform(vars_text: &str) -> Option<&'static str> {
    for (p, re) in prop_patterns().iter() {
        if matches_ok(|| re.is_match(vars_text)) {
            return Some(p);
        }
    }
    None
}

fn _vars_has(vtext: &str) -> Option<&'static str> {
    let mut res: Option<&'static str> = None;
    for (p, re) in scale_rot_patterns().iter() {
        if matches_ok(|| re.is_match(vtext)) {
            res = Some(p);
            break;
        }
    }
    res
}

fn matches_ok<F: FnOnce() -> Result<bool, fancy_regex::Error>>(f: F) -> bool {
    f().unwrap_or(false)
}

fn positioned_elements(txt: &str) -> (bool, HashSet<String>, HashSet<String>, HashSet<String>) {
    let mut ids: HashSet<String> = HashSet::new();
    let mut classes: HashSet<String> = HashSet::new();
    let mut tags: HashSet<String> = HashSet::new();
    let mut has_any = false;
    for sm in svg_re().find_iter(txt) {
        let svg = sm.as_str();
        for m in tag_re().captures_iter(svg) {
            let m = match m {
                Ok(m) => m,
                Err(_) => continue,
            };
            let tag = m.get(1).map(|g| g.as_str()).unwrap_or("");
            let rest = m.get(2).map(|g| g.as_str()).unwrap_or("");
            let fake = format!("<x {}>", rest);
            let tr = attr(&fake, "transform");
            let tr = match tr {
                Some(t) => t,
                None => continue,
            };
            if !pos_re().is_match(&tr) {
                continue;
            }
            has_any = true;
            let tl = tag.to_lowercase();
            tags.insert(tl);
            if let Some(eid) = attr(&fake, "id") {
                ids.insert(eid);
            }
            if let Some(cls) = attr(&fake, "class") {
                for c in cls.split(crate::py::e_espaco_python).filter(|s| !s.is_empty()) {
                    classes.insert(c.to_string());
                }
            }
        }
    }
    (has_any, ids, classes, tags)
}

fn svg_elements(txt: &str) -> (bool, HashSet<String>, HashSet<String>, HashSet<String>) {
    let mut ids: HashSet<String> = HashSet::new();
    let mut classes: HashSet<String> = HashSet::new();
    let mut tags: HashSet<String> = HashSet::new();
    let mut has_svg = false;
    for sm in svg_re().find_iter(txt) {
        let svg = sm.as_str();
        for m in tag_re().captures_iter(svg) {
            let m = match m {
                Ok(m) => m,
                Err(_) => continue,
            };
            let tag = m.get(1).map(|g| g.as_str()).unwrap_or("").to_lowercase();
            let rest = m.get(2).map(|g| g.as_str()).unwrap_or("");
            if tag == "script" || tag == "style" {
                continue;
            }
            has_svg = true;
            tags.insert(tag);
            let fake = format!("<x {}>", rest);
            if let Some(eid) = attr(&fake, "id") {
                ids.insert(eid);
            }
            if let Some(cls) = attr(&fake, "class") {
                for c in cls.split(crate::py::e_espaco_python).filter(|s| !s.is_empty()) {
                    classes.insert(c.to_string());
                }
            }
        }
    }
    (has_svg, ids, classes, tags)
}

fn selector_hits_positioned(
    sel: &str,
    has_any: bool,
    ids: &HashSet<String>,
    classes: &HashSet<String>,
    tags: &HashSet<String>,
) -> bool {
    for raw in sel.split(',') {
        let one = strip(raw);
        if one.is_empty() {
            continue;
        }
        // attribute selector [transform] → matches any positioned element
        if one.replace(' ', "").contains("[transform") && has_any {
            return true;
        }
        // last simple token in a descendant selector
        let token = split_re().split(&one).last().unwrap_or("");
        // #id
        for m in id_re().captures_iter(token) {
            if let Ok(m) = m {
                if let Some(g) = m.get(1) {
                    if ids.contains(g.as_str()) {
                        return true;
                    }
                }
            }
        }
        // .class
        for m in class_re().captures_iter(token) {
            if let Ok(m) = m {
                if let Some(g) = m.get(1) {
                    if classes.contains(g.as_str()) {
                        return true;
                    }
                }
            }
        }
        // bare tag (no # or .) e.g. "g", "rect"
        let bare = match bare_cut_re().find(token) {
            Ok(Some(fm)) => &token[..fm.start()],
            _ => token,
        };
        let bare = bare.to_lowercase();
        if !bare.is_empty() && tags.contains(&bare) {
            return true;
        }
    }
    false
}

struct Tween {
    start_byte: usize,
    end_byte: usize,
    sel: String,
}

fn tween_calls(txt: &str) -> Vec<Tween> {
    let mut out = Vec::new();
    for c in tween_re().captures_iter(txt) {
        let c = match c {
            Ok(c) => c,
            Err(_) => continue,
        };
        let Some(m) = c.get(0) else { continue };
        let sel = c.get(2).map(|g| g.as_str()).unwrap_or("").to_string();
        let end = m.end();
        let eol = match txt[end..].find('\n') {
            Some(i) => end + i,
            None => txt.len(),
        };
        out.push(Tween {
            start_byte: m.start(),
            end_byte: end,
            sel,
        });
    }
    out
}

fn scan_file(txt: &str) -> Vec<(usize, String)> {
    let (pos_any, pids, pcls, ptags) = positioned_elements(txt);
    let (svg_any, sids, scls, stags) = svg_elements(txt);
    if !svg_any && !pos_any {
        return Vec::new();
    }
    let mut hits: Vec<(usize, String)> = Vec::new();
    for t in tween_calls(txt) {
        let vtext = &txt[t.end_byte..eol_of(txt, t.end_byte)];
        // RULE 1: any transform prop on an element positioned by a transform="…" attribute
        if pos_any {
            if let Some(prop) = vars_animate_transform(vtext) {
                if selector_hits_positioned(&t.sel, pos_any, &pids, &pcls, &ptags) {
                    let msg = format!(
                        "GSAP tween animates transform prop '{}' on selector \"{}\" \u{2014} an SVG element positioned by a transform=\"translate/rotate/\u{2026}\" attribute \u{2192} GSAP overwrites it and the element JUMPS off position (\u{7269}\u{4f53}\u{98de}\u{51fa}\u{753b}\u{9762}). \u{53ea}\u{52a8} autoAlpha / \u{5d4c}\u{5957}\u{9759}\u{6001}\u{5916}\u{5c42}<g> / \u{7528} attr:{{transform:'\u{2026}'}} \u{5199}\u{5168}\u{91cf}, \u{4e0d}\u{8981}\u{7528}\u{88f8} x/y/scale\u{3002}",
                        prop, t.sel
                    );
                    hits.push((linha_de(txt, t.start_byte), msg));
                    continue;
                }
            }
        }
        // RULE 2: scale/rotation on an SVG element with a **px** transformOrigin
        if svg_any {
            if let Some(srp) = _vars_has(vtext) {
                if px_origin_re().is_match(vtext)
                    && !vtext.contains("svgOrigin")
                    && selector_hits_positioned(&t.sel, svg_any, &sids, &scls, &stags)
                {
                    let msg = format!(
                        "GSAP '{}' on SVG selector \"{}\" \u{4f7f}\u{7528}\u{4e86} **px** \u{7684} transformOrigin \u{2192} \u{7f29}\u{653e}/\u{65cb}\u{8f6c}\u{4f1a}\u{628a}\u{5143}\u{7d20}\u{7529}\u{98de}\u{6216}\u{9519}\u{4f4d} (\u{7269}\u{4f53}\u{98de}\u{51fa}\u{753b}\u{9762}). SVG \u{8bf7}\u{6539}\u{7528} svgOrigin:\"x y\"(\u{7528}\u{6237}\u{5750}\u{6807}\u{7cfb}, \u{5982} svgOrigin:\"470 270\"), \u{6216}\u{628a}\u{5143}\u{7d20}\u{5957}\u{8fdb} <g transform=\"translate(...)\"> \u{518d}\u{5bf9}\u{5185}\u{5c42}\u{7f29}\u{653e}\u{3002}",
                        srp, t.sel
                    );
                    hits.push((linha_de(txt, t.start_byte), msg));
                }
            }
        }
    }
    hits
}

fn eol_of(txt: &str, from: usize) -> usize {
    match txt[from..].find('\n') {
        Some(i) => from + i,
        None => txt.len(),
    }
}

pub fn check_svg_transform_anim(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();
    // O adaptador sempre monta a pasta `dist`, então `dist.is_dir()` é verdadeiro aqui;
    // o branch de erro do Python vai para stderr (não aparece em `saida`).
    let files = dist.composicoes();
    if files.is_empty() {
        // print em sys.stderr: não entra em `saida`
        return Ok(json!({"saida": "", "codigo": 1}));
    }
    let mut total = 0usize;
    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };
        for (line, msg) in scan_file(&txt) {
            total += 1;
            saida.push_str(&format!("{}:{}: {}\n", mostrar(f), line, msg));
        }
    }
    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} SVG transform-animation issue(s) (\u{5143}\u{7d20}\u{4f1a}\u{98de}\u{51fa}/\u{9519}\u{4f4d}).\n",
            total
        ));
        saida.push_str("FIX:\n");
        saida.push_str(
            "  [\u{89c4}\u{5219}1] \u{4e0d}\u{8981}\u{5bf9}\u{5e26} transform=\"translate/rotate/\u{2026}\" \u{5c5e}\u{6027}\u{7684} SVG \u{5143}\u{7d20}\u{8865}\u{95f4} x/y/rotation/scale/\u{2026} \u{2014} GSAP \u{4f1a}\u{8986}\u{76d6}\u{5c5e}\u{6027}\u{5bfc}\u{81f4}\u{5143}\u{7d20}\u{98de}\u{51fa}\u{3002}\u{53ea}\u{52a8} autoAlpha / \u{5d4c}\u{5957}\u{9759}\u{6001}\u{5916}\u{5c42}<g> / \u{7528} attr:{transform:'\u{2026}'} \u{5199}\u{5168}\u{91cf}\u{3002}\n",
        );
        saida.push_str(
            "  [\u{89c4}\u{5219}2] \u{5bf9} SVG \u{5143}\u{7d20}\u{505a} scale/rotation \u{65f6}\u{4e0d}\u{8981}\u{7528} px \u{7684} transformOrigin \u{2014} \u{6539}\u{7528} svgOrigin:\"x y\"(\u{7528}\u{6237}\u{5750}\u{6807}\u{7cfb})\u{ff0c}\u{6216}\u{628a}\u{5143}\u{7d20}\u{5957}\u{8fdb} <g transform=\"translate(...)\"> \u{518d}\u{5bf9}\u{5185}\u{5c42}\u{7f29}\u{653e}\u{3002}px transformOrigin \u{4f1a}\u{628a}\u{8fdc}\u{79bb}\u{539f}\u{70b9}\u{7684}\u{7ec4}\u{7529}\u{98de}\u{3002}\n",
        );
        return Ok(json!({"saida": saida, "codigo": 1}));
    }
    saida.push_str(
        "OK: no risky SVG transform animations (no clobbered transform attr, no px transformOrigin scale/rot).\n",
    );
    Ok(json!({"saida": saida, "codigo": 0}))
}
