//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

// --- Regex Patterns ---

// check_katex_escaping
static RE_KATEX_RENDER: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_KATEX_PROP: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_KATEX_LONE: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_KATEX_BAD_SEQ: OnceLock<fancy_regex::Regex> = OnceLock::new();

fn re_katex_render() -> &'static fancy_regex::Regex {
    RE_KATEX_RENDER.get_or_init(|| {
        fancy_regex::Regex::new(r#"(?s)katex\.render[\s\x1c-\x1f]*\([\s\x1c-\x1f]*(?P<q>["'])(?P<v>(?:\\.|[^\\])*?)(?P=q)"#).unwrap()
    })
}

fn re_katex_prop() -> &'static fancy_regex::Regex {
    RE_KATEX_PROP.get_or_init(|| {
        fancy_regex::Regex::new(r#"(?s)\b(?:tex|latex|formula|math|expr|eq)[\s\x1c-\x1f]*:[\s\x1c-\x1f]*(?P<q>["'])(?P<v>(?:\\.|[^\\])*?)(?P=q)"#).unwrap()
    })
}

fn re_katex_lone() -> &'static fancy_regex::Regex {
    RE_KATEX_LONE.get_or_init(|| {
        fancy_regex::Regex::new(r"(?<!\\)\\[a-zA-Z]").unwrap()
    })
}

fn re_katex_bad_seq() -> &'static fancy_regex::Regex {
    RE_KATEX_BAD_SEQ.get_or_init(|| {
        fancy_regex::Regex::new(r"(?<!\\)\\[a-zA-Z]+").unwrap()
    })
}

// check_no_hidden_content
static RE_STYLE: OnceLock<regex::Regex> = OnceLock::new();
static RE_OPACITY0: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_VIS_HIDDEN: OnceLock<regex::Regex> = OnceLock::new();

fn re_style() -> &'static regex::Regex {
    RE_STYLE.get_or_init(|| regex::Regex::new(r"(?is)<style\b[^>]*>(.*?)</style>").unwrap())
}

fn re_opacity0() -> &'static fancy_regex::Regex {
    RE_OPACITY0.get_or_init(|| fancy_regex::Regex::new(r"(?i)opacity[\s\x1c-\x1f]*:[\s\x1c-\x1f]*0(?![.\d])[\s\x1c-\x1f]*(?:!important)?[\s\x1c-\x1f]*;").unwrap())
}

fn re_vis_hidden() -> &'static regex::Regex {
    RE_VIS_HIDDEN.get_or_init(|| regex::Regex::new(r"(?i)visibility[\s\x1c-\x1f]*:[\s\x1c-\x1f]*hidden").unwrap())
}

// check_root_compositions
static RE_GOOD: OnceLock<regex::Regex> = OnceLock::new();
static RE_WRONG: OnceLock<fancy_regex::Regex> = OnceLock::new();
static RE_CLIP_TAG: OnceLock<regex::Regex> = OnceLock::new();
static RE_ROOT_TAG: OnceLock<regex::Regex> = OnceLock::new();
static RE_W: OnceLock<regex::Regex> = OnceLock::new();
static RE_H: OnceLock<regex::Regex> = OnceLock::new();

fn re_good() -> &'static regex::Regex {
    RE_GOOD.get_or_init(|| regex::Regex::new(r#"(?i)data-composition-src[\s\x1c-\x1f]*=[\s\x1c-\x1f]*["']([^"']+)["']"#).unwrap())
}

fn re_wrong() -> &'static fancy_regex::Regex {
    RE_WRONG.get_or_init(|| {
        fancy_regex::Regex::new(r#"(?i)<div\b[^>]*?(?<![\w-])(data-src|src)[\s\x1c-\x1f]*=[\s\x1c-\x1f]*["']([^"']*compositions/[^"']+\.html)["']"#).unwrap()
    })
}

fn re_clip_tag() -> &'static regex::Regex {
    RE_CLIP_TAG.get_or_init(|| {
        regex::Regex::new(r#"(?i)<div\b[^>]*\bdata-composition-src[\s\x1c-\x1f]*=[\s\x1c-\x1f]*["'][^"']+["'][^>]*>"#).unwrap()
    })
}

fn re_root_tag() -> &'static regex::Regex {
    RE_ROOT_TAG.get_or_init(|| {
        regex::Regex::new(r#"(?i)<div\b[^>]*\bdata-composition-id[\s\x1c-\x1f]*=[\s\x1c-\x1f]*["'][^"']+["'][^>]*>"#).unwrap()
    })
}

fn re_w() -> &'static regex::Regex {
    RE_W.get_or_init(|| regex::Regex::new(r"(?i)\bdata-width[\s\x1c-\x1f]*=").unwrap())
}

fn re_h() -> &'static regex::Regex {
    RE_H.get_or_init(|| regex::Regex::new(r"(?i)\bdata-height[\s\x1c-\x1f]*=").unwrap())
}

// --- Implementations ---

pub fn check_katex_escaping(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let Some(txt) = dist.ler(f) else { continue };
        let display_path = mostrar(f);

        let mut process_match = |kind: &str, val: &str, start_byte: usize| {
            if let Ok(true) = re_katex_lone().is_match(val) {
                let mut bad: Vec<String> = re_katex_bad_seq()
                    .find_iter(val)
                    .filter_map(|m| m.ok().map(|x| x.as_str().to_string()))
                    .collect();
                bad.sort();
                bad.dedup();

                let line = linha_de(&txt, start_byte);
                let snippet = strip(val);
                let snippet_trunc: String = snippet.chars().take(70).collect();
                let snippet_repr = repr_str(&snippet_trunc);

                // Format bad list as Python list repr: ['\\sum', '\\t']
                let bad_repr = format!(
                    "[{}]",
                    bad.iter()
                        .map(|s| repr_str(s))
                        .collect::<Vec<_>>()
                        .join(", ")
                );

                saida.push_str(&format!(
                    "{}:{}: single-backslash LaTeX in JS string ({}): {} in {}\n",
                    display_path, line, kind, bad_repr, snippet_repr
                ));
                total += 1;
            }
        };

        for cap in re_katex_render().captures_iter(&txt) {
            if let Ok(c) = cap {
                if let (Some(v), Some(m)) = (c.name("v"), c.get(0)) {
                    process_match("katex.render", v.as_str(), m.start());
                }
            }
        }

        for cap in re_katex_prop().captures_iter(&txt) {
            if let Ok(c) = cap {
                if let (Some(v), Some(m)) = (c.name("v"), c.get(0)) {
                    process_match("tex:/latex: field", v.as_str(), m.start());
                }
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!("\nFAIL: {} KaTeX JS string(s) use a single backslash \u{2192} JS eats the escape and KaTeX renders garbage text instead of math formulas.\n", total));
        saida.push_str("\n");
        saida.push_str("COMMON CASES (all silent \u{2014} no JS error, just wrong rendering):\n");
        saida.push_str("  \\dfrac{1}{2}  \u{2192} JS sees \\d as literal d   \u{2192} KaTeX gets \"dfrac{1}{2}\" \u{2192} renders italic \"dfrac12\"\n");
        saida.push_str("  \\frac{a}{b}   \u{2192} JS sees \\f as form-feed   \u{2192} KaTeX gets \"rac{a}{b}\"   \u{2192} renders \"rac\"\n");
        saida.push_str("  \\times        \u{2192} JS sees \\t as tab          \u{2192} KaTeX gets \"imes\"         \u{2192} renders \"imes\"\n");
        saida.push_str("  \\neq          \u{2192} JS sees \\n as newline      \u{2192} KaTeX gets \"eq\"           \u{2192} renders \"eq\"\n");
        saida.push_str("\n");
        saida.push_str("FIX: double every backslash in JS/Python strings:\n");
        saida.push_str("  WRONG: katex.render(\"\\dfrac{1}{4}\", el)\n");
        saida.push_str("  RIGHT: katex.render(\"\\\\dfrac{1}{4}\", el)\n");
        saida.push_str("     (LaTeX in HTML data-tex=\"4\\times3\" stays single-backslash \u{2014} that is correct.)\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let msg = format!("OK: no single-backslash LaTeX in JS strings across {} file(s).\n", files.len());
        Ok(json!({"saida": msg, "codigo": 0}))
    }
}

pub fn check_no_hidden_content(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let Some(txt) = dist.ler(f) else { continue };
        let display_path = mostrar(f);

        for sm in re_style().captures_iter(&txt) {
            let css = sm.get(1).unwrap().as_str();
            let base = sm.get(1).unwrap().start();

            for m in re_opacity0().find_iter(css).filter_map(Result::ok) {
                let line = linha_de(&txt, base + m.start());
                saida.push_str(&format!(
                    "{}:{}: CSS `opacity: 0` on a content element (use GSAP `autoAlpha:0` in JS instead)\n",
                    display_path, line
                ));
                total += 1;
            }

            for m in re_vis_hidden().find_iter(css) {
                let line = linha_de(&txt, base + m.start());
                saida.push_str(&format!(
                    "{}:{}: CSS `visibility: hidden` on a content element (use GSAP `autoAlpha:0` in JS instead)\n",
                    display_path, line
                ));
                total += 1;
            }
        }
    }

    if total > 0 {
        saida.push_str(&format!("\nFAIL: {} CSS rule(s) statically hide content \u{2192} if any GSAP tween errors, the scene plays over an EMPTY canvas (flaky blank scenes).\n", total));
        saida.push_str("FIX: remove `opacity:0` / `visibility:hidden` from CSS. Hide via GSAP only:\n");
        saida.push_str("       tl.fromTo(el, {autoAlpha:0, y:30}, {autoAlpha:1, y:0, duration:0.6});\n");
        saida.push_str("     and wrap the whole timeline build in try/catch so content stays visible on error.\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let msg = format!("OK: no statically-hidden content across {} file(s).\n", files.len());
        Ok(json!({"saida": msg, "codigo": 0}))
    }
}

fn normaliza_caminho(rel: &str) -> String {
    let mut segs: Vec<&str> = Vec::new();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            // Path.resolve do Python sobe além da raiz do dist; o Dist lê chaves "../X"
            ".." => {
                if matches!(segs.last(), Some(&l) if l != "..") {
                    segs.pop();
                } else {
                    segs.push("..");
                }
            }
            s => segs.push(s),
        }
    }
    segs.join("/")
}

pub fn check_root_compositions(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;

    if !dist.e_pasta("") {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    if !dist.e_arquivo("index.html") {
        return Ok(json!({"saida": "", "codigo": 1}));
    }

    let Some(txt) = dist.ler("index.html") else {
        return Ok(json!({"saida": "", "codigo": 1}));
    };

    let mut comps: Vec<String> = dist.glob("compositions/*.html");
    comps.sort();

    let good: Vec<String> = re_good()
        .captures_iter(&txt)
        .filter_map(|c| c.get(1).map(|x| x.as_str().to_string()))
        .collect();

    let mut fails: Vec<String> = Vec::new();

    // (A) wrong attribute name
    for cap in re_wrong().captures_iter(&txt) {
        if let Ok(c) = cap {
            let attr_name = c.get(1).unwrap().as_str();
            let ref_val = c.get(2).unwrap().as_str();
            let line = linha_de(&txt, c.get(0).unwrap().start());
            let stripped_ref = ref_val.trim_start_matches(|c| c == '.' || c == '/');
            fails.push(format!(
                "index.html:{}: \u{7528}\u{4e86} `{attr_name}=\"{ref_val}\"` \u{5f15}\u{7528}\u{5b50}\u{5408}\u{6210} \u{2192} HyperFrames \u{4e0d}\u{4f1a}\u{52a0}\u{8f7d} \u{2192} \u{573a}\u{666f}\u{5168}\u{767d}\u{3002}\u{5fc5}\u{987b}\u{6539}\u{6210} `data-composition-src=\"{stripped_ref}\"`",
                line
            ));
        }
    }

    // (B) compositions exist but none referenced
    if !comps.is_empty() && good.is_empty() {
        fails.push(format!(
            "dist/compositions/ \u{6709} {} \u{4e2a}\u{573a}\u{666f}\u{6587}\u{4ef6}\u{ff0c}\u{4f46} index.html \u{91cc} 0 \u{4e2a} `data-composition-src` \u{5f15}\u{7528} \u{2192} \u{6ca1}\u{6709}\u{4efb}\u{4f55}\u{573a}\u{666f}\u{4f1a}\u{88ab}\u{52a0}\u{8f7d} \u{2192} \u{5168}\u{7247}\u{53ea}\u{5269}\u{5b57}\u{5e55}(\u{5168}\u{767d})\u{3002}",
            comps.len()
        ));
    }

    // (C) referenced file missing
    for ref_val in &good {
        let normalized = normaliza_caminho(ref_val.trim_start_matches(|c| c == '.' || c == '/'));
        if !dist.e_arquivo(&normalized) {
            fails.push(format!(
                "index.html: `data-composition-src=\"{ref_val}\"` \u{6307}\u{5411}\u{7684}\u{6587}\u{4ef6}\u{4e0d}\u{5b58}\u{5728} \u{2192} \u{8be5}\u{573a}\u{666f}\u{7a7a}\u{767d}\u{3002}"
            ));
        }
    }

    // (D) scene clip in index.html missing data-width/data-height
    for m in re_clip_tag().find_iter(&txt) {
        let tag = m.as_str();
        let mut miss = Vec::new();
        if !re_w().is_match(tag) { miss.push("data-width"); }
        if !re_h().is_match(tag) { miss.push("data-height"); }

        if !miss.is_empty() {
            let line = linha_de(&txt, m.start());
            let src = attr(tag, "data-composition-src").unwrap_or_else(|| "?".to_string());
            let miss_str = miss.join(" \u{548c} ");
            fails.push(format!(
                "index.html:{}: \u{573a}\u{666f} clip (data-composition-src=\"{src}\") \u{7f3a} {miss_str} \u{2192} HyperFrames \u{65e0}\u{6cd5}\u{628a}\u{8be5}\u{573a}\u{666f}\u{94fa}\u{6ee1}\u{753b}\u{5e03}\u{ff0c}\u{573a}\u{666f}\u{4f1a}\u{7f29}\u{5230}\u{5de6}\u{4e0a}\u{89d2}\u{3001}\u{56db}\u{5468}\u{9732}\u{51fa}\u{7070}\u{5e95}(\u{6392}\u{7248}\u{5d29}\u{584c})\u{3002}\u{7ed9}\u{8be5} clip \u{52a0} `data-width=\"1920\" data-height=\"1080\"`(CSS \u{91cc}\u{7684} width/height \u{4e0d}\u{7b97}\u{6570})\u{3002}",
                line
            ));
        }
    }

    // (E) sub-composition root missing data-width/data-height
    for cf in &comps {
        let Some(ctxt) = dist.ler(cf) else { continue };
        if let Some(rm) = re_root_tag().find(&ctxt) {
            let tag = rm.as_str();
            let mut miss = Vec::new();
            if !re_w().is_match(tag) { miss.push("data-width"); }
            if !re_h().is_match(tag) { miss.push("data-height"); }

            if !miss.is_empty() {
                let line = linha_de(&ctxt, rm.start());
                let cid = attr(tag, "data-composition-id").unwrap_or_else(|| "?".to_string());
                let miss_str = miss.join(" \u{548c} ");
                // Extract filename from path like "compositions/foo.html"
                let fname = cf.split('/').last().unwrap_or(cf);
                fails.push(format!(
                    "compositions/{fname}:{line}: \u{5b50}\u{5408}\u{6210}\u{6839} <div data-composition-id=\"{cid}\"> \u{7f3a} {miss_str} \u{5c5e}\u{6027} \u{2192} \u{6e32}\u{67d3}\u{5668}\u{8bfb}\u{4e0d}\u{5230}\u{573a}\u{666f}\u{56fa}\u{6709}\u{5c3a}\u{5bf8}\u{ff0c}\u{573a}\u{666f}\u{4e0d}\u{94fa}\u{6ee1}\u{3001}\u{7f29}\u{5230}\u{5de6}\u{4e0a}\u{89d2}\u{3002}\u{5728}\u{6839} div \u{4e0a}\u{52a0} `data-width=\"1920\" data-height=\"1080\"`(\u{4e0d}\u{80fd}\u{53ea}\u{5199}\u{5728} style/CSS \u{91cc})\u{3002}"
                ));
            }
        }
    }

    if !fails.is_empty() {
        let mut saida = String::new();
        saida.push_str("FAIL: root index.html \u{672a}\u{6b63}\u{786e}\u{5f15}\u{7528}/\u{5c3a}\u{5bf8}\u{5316}\u{5b50}\u{5408}\u{6210}(\u{5168}\u{767d} \u{6216} \u{573a}\u{666f}\u{7f29}\u{5230}\u{5de6}\u{4e0a}\u{89d2}):\n");
        for f in &fails {
            saida.push_str("  - ");
            saida.push_str(f);
            saida.push('\n');
        }
        saida.push_str("\nFIX: (1) \u{6bcf}\u{4e2a}\u{573a}\u{666f} clip \u{5fc5}\u{987b}\u{7528}\u{7cbe}\u{786e}\u{5c5e}\u{6027} **`data-composition-src=\"compositions/scene-X.html\"`** (\u{4e0d}\u{662f} `data-src`/`src`),\u{4e14} `data-composition-id` \u{4e0e}\u{8be5}\u{5408}\u{6210}\u{5185} `window.__timelines[id]` \u{6ce8}\u{518c}\u{7684} id \u{4e00}\u{81f4}; (2) \u{6bcf}\u{4e2a}\u{573a}\u{666f} clip \u{548c}\u{6bcf}\u{4e2a}\u{5b50}\u{5408}\u{6210}\u{6839} div \u{90fd}\u{5fc5}\u{987b}\u{5e26} **`data-width=\"1920\" data-height=\"1080\"` \u{5c5e}\u{6027}** (HyperFrames \u{53ea}\u{8ba4} data-* \u{5c5e}\u{6027}\u{6765}\u{7f29}\u{653e}\u{573a}\u{666f}, CSS \u{7684} width/height \u{4e0d}\u{751f}\u{6548})\u{3002}\u{89c1} step-6 \u{6839}\u{5408}\u{6210}\u{6a21}\u{677f}\u{3002}\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let msg = format!(
            "OK: root \u{6b63}\u{786e}\u{7528} data-composition-src \u{5f15}\u{7528}\u{4e86} {} \u{4e2a}\u{573a}\u{666f}, \u{4e14} clip/\u{5b50}\u{5408}\u{6210}\u{6839}\u{5747}\u{58f0}\u{660e}\u{4e86} data-width/height\u{3002}\n",
            good.len()
        );
        Ok(json!({"saida": msg, "codigo": 0}))
    }
}
