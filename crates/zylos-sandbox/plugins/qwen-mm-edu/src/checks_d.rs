//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

const DEFAULT_MAX_CHARS: usize = 60;
const MAX_MAXWIDTH: f64 = 1728.0;
const MIN_Z: u64 = 1000;

pub fn check_caption_overflow(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();

    // Python: if not files: print(..., file=sys.stderr); return 1
    // Prints em stderr NÃO entram na saída capturada ("saida").
    if files.is_empty() {
        return Ok(json!({
            "saida": "",
            "codigo": 1
        }));
    }

    let mut saida = String::new();
    let mut total = 0usize;

    for rel in &files {
        let txt = match dist.ler(rel) {
            Some(t) => t,
            None => continue,
        };
        let hits = scan_caption(&txt, DEFAULT_MAX_CHARS);
        for (line, msg) in hits {
            total += 1;
            let path = mostrar(rel);
            saida.push_str(&format!("{}:{}: {}\n", path, line, msg));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} caption overflow risk(s) \u{2192} the subtitle can run off the frame edge.\n",
            total
        ));
        saida.push_str("FIX: caption bar = `max-width:1600px; white-space:normal; text-wrap:balance;` (never nowrap), and split long sentences into short sequential one-line cues (see step-6).\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let n = files.len();
        saida.push_str(&format!(
            "OK: captions are width-bounded and short enough across {} file(s).\n",
            n
        ));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}

fn scan_caption(txt: &str, max_chars: usize) -> Vec<(usize, String)> {
    let mut hits = Vec::new();

    // CSS rules whose selector mentions "caption"
    // Python: r"([^{}]*caption[^{}]*)\{([^}]*)\}" com re.I
    // O grupo 2 é o corpo da regra.
    let re_rule = regex::Regex::new(r"(?i)([^{}]*caption[^{}]*)\{([^}]*)\}").unwrap();
    let re_nowrap = regex::Regex::new(r"(?i)white-space\s*:\s*nowrap").unwrap();
    let re_maxw = regex::Regex::new(r"(?i)max-width\s*:\s*(\d+(?:\.\d+)?)px").unwrap();
    let re_zindex = regex::Regex::new(r"(?i)z-index\s*:\s*(\d+)").unwrap();
    let re_left50 = regex::Regex::new(r"(?i)left\s*:\s*50%").unwrap();
    let re_translate =
        regex::Regex::new(r"(?i)transform\s*:[^;]*translate[xX]?\s*\(\s*-?50%").unwrap();
    let re_width_intrinsic =
        regex::Regex::new(r"(?i)width\s*:\s*(?:max-content|fit-content)").unwrap();

    for m in re_rule.captures_iter(txt) {
        // Grupo 2 corresponde ao conteúdo entre { e }
        let body_content = m.get(2).map_or("", |g| g.as_str());
        // line_of usa offset em bytes do match inteiro
        let ln = linha_de(txt, m.get(0).unwrap().start());

        if re_nowrap.is_match(body_content) {
            hits.push((
                ln,
                "caption CSS uses `white-space:nowrap` \u{2192} long lines run off-frame; use `white-space:normal` + `max-width` (wrap as safety net)".to_string(),
        ));
        }

        let has_position_abs =
            body_content.contains("position") && body_content.contains("absolute");
        if has_position_abs && !re_maxw.is_match(body_content) {
            hits.push((
                ln,
                "caption bar CSS has no `max-width` \u{2192} nothing bounds its width; add `max-width:1600px` so it never bleeds past the frame edge".to_string(),
        ));
        }

        if let Some(mw) = re_maxw.captures(body_content) {
            if let Ok(val) = mw.get(1).unwrap().as_str().parse::<f64>() {
                if val > MAX_MAXWIDTH {
                    let val_str = mw.get(1).unwrap().as_str();
                    hits.push((
                        ln,
                        format!(
                            "caption `max-width:{}px` is wider than the safe area (<= {}px on a 1920 frame)",
                            val_str, MAX_MAXWIDTH as u64
                        ),
                ));
                }
            }
        }

        if re_left50.is_match(body_content)
            && re_translate.is_match(body_content)
            && !re_width_intrinsic.is_match(body_content)
        {
            hits.push((
                ln,
                "caption centered with `left:50%`+`translateX(-50%)` but no `width:max-content` \u{2192} it shrink-to-fits to the ~960px half-frame and wraps even short captions; add `width:max-content` (keeps it one line up to max-width)".to_string(),
        ));
        }

        if has_position_abs {
            let zm = re_zindex.captures(body_content);
            let fail_z = match &zm {
                Some(c) => {
                    let v = c.get(1).unwrap().as_str().parse::<u64>().unwrap_or(0);
                    v < MIN_Z
                }
                None => true,
            };
            if fail_z {
                let shown = match &zm {
                    Some(c) => format!("z-index:{}", c.get(1).unwrap().as_str()),
                    None => "no z-index".to_string(),
                };
                hits.push((
                    ln,
                    format!(
                        "caption bar has {} \u{2192} a scene panel can paint OVER it (\u{5b57}\u{5e55}\u{88ab}\u{906e}\u{6321}). Set a very high z-index (e.g. `z-index:2147483647`) so the caption is ALWAYS on top of every scene layer.",
                        shown
                    ),
            ));
            }
        }
    }

    // Inline nowrap on caption elements
    let re_inline =
        regex::Regex::new(r#"(?i)<[^>]*class="[^"]*caption[^"]*"[^>]*style="([^"]*)"[^>]*>"#)
            .unwrap();
    for m in re_inline.captures_iter(txt) {
        if let Some(style_val) = m.get(1) {
            if re_nowrap.is_match(style_val.as_str()) {
                hits.push((
                    linha_de(txt, m.get(0).unwrap().start()),
                    "inline `white-space:nowrap` on a caption element \u{2192} remove it"
                        .to_string(),
                ));
            }
        }
    }

    // Over-long caption cues
    let re_cue =
        regex::Regex::new(r#"(?is)<div[^>]*class="[^"]*caption[^"]*"[^>]*>(.*?)</div>"#).unwrap();
    let re_cm =
        regex::Regex::new(r#"(?is)<span[^>]*class="[^"]*\bcm\b[^"]*"[^>]*>.*?</span>"#).unwrap();
    let re_tag = regex::Regex::new(r"<[^>]+>").unwrap();
    let re_ws = regex::Regex::new(r"\s+").unwrap();

    for m in re_cue.captures_iter(txt) {
        if let Some(inner_m) = m.get(1) {
            let inner = inner_m.as_str();
            let replaced = re_cm.replace_all(inner, "\u{516c}\u{5f0f}");
            let no_tags = re_tag.replace_all(&replaced, "");
            let visible = re_ws.replace_all(&no_tags, "");
            let char_count = visible.chars().count();
            if char_count > max_chars {
                let preview: String = visible.chars().take(30).collect();
                hits.push((
                    linha_de(txt, m.get(0).unwrap().start()),
                    format!(
                        "caption cue is {} chars (> {}) \u{2192} split it into shorter sequential one-line cues (recommend <= 22 chars/cue). Text: {}\u{2026}",
                        char_count, max_chars, preview
                    ),
            ));
            }
        }
    }

    hits
}

pub fn check_composition_format(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;

    if !dist.e_pasta("compositions") {
        return Ok(json!({
            "saida": "OK: no compositions/ directory under dist \u{2014} nothing to check.\n",
            "codigo": 0
        }));
    }

    let files = dist.glob("compositions/*.html");
    if files.is_empty() {
        return Ok(json!({
            "saida": "OK: no .html files in dist/compositions \u{2014} nothing to check.\n",
            "codigo": 0
        }));
    }

    let mut saida = String::new();
    let mut total = 0usize;

    let re_doctype = regex::Regex::new(r"(?i)<!doctype\b").unwrap();
    let re_html = regex::Regex::new(r"(?i)<html[\s>]").unwrap();
    let re_head = regex::Regex::new(r"(?i)<head[\s>]").unwrap();
    let re_body = regex::Regex::new(r"(?i)<body[\s>]").unwrap();
    let re_comp_id =
        regex::Regex::new(r#"(?i)data-composition-id\s*=\s*["']([^"']+)["']"#).unwrap();

    let forbidden: Vec<(&regex::Regex, &str)> = vec![
        (&re_doctype, "<!DOCTYPE>"),
        (&re_html, "<html>"),
        (&re_head, "<head>"),
        (&re_body, "<body>"),
    ];

    for rel in &files {
        let txt = match dist.ler(rel) {
            Some(t) => t,
            None => continue,
        };
        let path = mostrar(rel);

        for (re, tag_name) in &forbidden {
            for m in re.find_iter(&txt) {
                total += 1;
                let ln = linha_de(&txt, m.start());
                saida.push_str(&format!(
                    "{}:{}: \u{5b50}\u{5408}\u{6210}\u{6587}\u{4ef6}\u{5305}\u{542b} `{}` \u{2014} \u{8fd9}\u{662f}\u{5b8c}\u{6574}HTML\u{6587}\u{6863}\u{683c}\u{5f0f},\u{4f1a}\u{5bfc}\u{81f4}GSAP\u{811a}\u{672c}\u{65e0}\u{6cd5}\u{6267}\u{884c},\u{573a}\u{666f}\u{5185}\u{5bb9}\u{5168}\u{90e8}\u{7a7a}\u{767d}\u{3002} Sub-composition contains `{}` \u{2014} full HTML document format breaks GSAP execution \u{2192} blank panels.\n",
                    path, ln, tag_name, tag_name
            ));
            }
        }

        if !re_comp_id.is_match(&txt) {
            total += 1;
            saida.push_str(&format!(
                "{}:1: \u{5b50}\u{5408}\u{6210}\u{6587}\u{4ef6}\u{7f3a}\u{5c11} `data-composition-id` \u{5c5e}\u{6027} \u{2014} \u{6839}\u{5143}\u{7d20}\u{5fc5}\u{987b}\u{662f} `<div data-composition-id=\"...\">`. Missing `data-composition-id` \u{2014} root element must be `<div data-composition-id=\"...\">`\n",
                path
        ));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} format violation(s) in sub-composition files \u{2192} GSAP\u{811a}\u{672c}\u{65e0}\u{6cd5}\u{6b63}\u{786e}\u{6267}\u{884c} \u{2192} \u{573a}\u{666f}\u{9762}\u{677f}\u{5168}\u{90e8}\u{7a7a}\u{767d}(blank panels).\n",
            total
        ));
        saida.push_str("FIX: \u{5b50}\u{5408}\u{6210}\u{6587}\u{4ef6}\u{5fc5}\u{987b}\u{662f}HTML\u{7247}\u{6bb5},\u{4e0d}\u{80fd}\u{662f}\u{5b8c}\u{6574}HTML\u{6587}\u{6863}\u{3002}\n");
        saida.push_str("     \u{5220}\u{9664} <!DOCTYPE>, <html>, <head>, <body> \u{7b49}\u{6807}\u{7b7e},\u{4fdd}\u{7559}\u{4ee5} <div data-composition-id=\"...\"> \u{4e3a}\u{6839}\u{7684}\u{7247}\u{6bb5}\u{5373}\u{53ef}\u{3002}\n");
        saida.push_str("     \u{53ea}\u{6709}\u{6839} index.html \u{624d}\u{662f}\u{5b8c}\u{6574}HTML\u{6587}\u{6863}\u{3002}\n");
        saida.push('\n');
        saida.push_str("     CORRECT format:\n");
        saida.push_str("       <div data-composition-id=\"mt-scene\" data-width=\"1920\" data-height=\"1080\">\n");
        saida.push_str("         ... <style> ... <script> ...\n");
        saida.push_str("       </div>\n");
        saida.push('\n');
        saida.push_str("     WRONG format (causes blank panels):\n");
        saida.push_str("       <!doctype html>\n");
        saida.push_str("       <html><head>...</head><body>\n");
        saida.push_str("         <div data-composition-id=\"mt-scene\" ...>...</div>\n");
        saida.push_str("       </body></html>\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let n = files.len();
        saida.push_str(&format!(
            "OK: {} sub-composition(s) are HTML fragments (correct format).\n",
            n
        ));
        Ok(json!({"saida": saida, "codigo": 0}))
    }
}
