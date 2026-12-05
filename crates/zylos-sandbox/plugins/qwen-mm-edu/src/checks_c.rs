//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

pub fn check_katex_cjk(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let files = dist.composicoes();
    if files.is_empty() {
        return Ok(json!({
            "saida": "",
            "codigo": 1
        }));
    }

    // CJK / CJK-punctuation / fullwidth ranges
    let cjk_re = regex::Regex::new(
        "[\u{3000}-\u{303f}\u{3400}-\u{4dbf}\u{4e00}-\u{9fff}\u{f900}-\u{faff}\u{ff00}-\u{ffef}\u{3040}-\u{30ff}\u{ac00}-\u{d7af}]"
    ).map_err(|e| err("ValueError", &e.to_string()))?;

    let mut total = 0usize;
    let mut saida = String::new();

    for f in &files {
        let txt = match dist.ler(f) {
            Some(t) => t,
            None => continue,
        };

        let mut hits: Vec<(usize, &'static str, String, String)> = Vec::new();

        // Extração manual sem backreference para data-tex="..." ou data-tex='...'
        extract_quoted_values(&txt, "data-tex", &['"', '\''], |val, byte_start| {
            let bad = collect_cjk(&cjk_re, val);
            if !bad.is_empty() {
                let snippet = strip(val);
                let snippet_trunc = truncate_chars(snippet, 80);
                let line = linha_de(&txt, byte_start);
                hits.push((line, "data-tex", snippet_trunc, bad));
            }
        });

        // Extração manual sem backreference para katex.render("...", '...', `...`)
        extract_quoted_values(
            &txt,
            "katex.render",
            &['"', '\'', '`'],
            |val, byte_start| {
                let bad = collect_cjk(&cjk_re, val);
                if !bad.is_empty() {
                    let snippet = strip(val);
                    let snippet_trunc = truncate_chars(snippet, 80);
                    let line = linha_de(&txt, byte_start);
                    hits.push((line, "katex.render", snippet_trunc, bad));
                }
            },
        );

        for (line, kind, snippet, bad) in hits {
            total += 1;
            let bad_repr = repr_str(&bad);
            let snippet_repr = repr_str(&snippet);
            let path_show = mostrar(f);
            saida.push_str(&format!(
                "{}:{}: CJK {} inside KaTeX ({}): {}\n",
                path_show, line, bad_repr, kind, snippet_repr
            ));
        }
    }

    if total > 0 {
        saida.push_str(&format!(
            "\nFAIL: {} KaTeX input(s) contain CJK characters \u{2192} they render as \u{25a1} tofu boxes.\n",
            total
        ));
        saida.push_str("FIX: move the Chinese unit/text OUT of KaTeX into plain HTML.\n");
        saida.push_str("  bad : <span data-tex=\"50\\\\,\\\\text{\u{79d2}}\"></span>\n");
        saida.push_str("  good: \u{9700}\u{8981} <span data-tex=\"50\"></span> \u{79d2}\n");
        saida.push_str("  (or keep a Latin unit inside KaTeX: data-tex=\"50\\\\,\\\\text{s}\")\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let n = files.len();
        Ok(json!({
            "saida": format!("OK: no CJK inside KaTeX across {} file(s).\n", n),
            "codigo": 0
        }))
    }
}

pub fn check_scene_coverage(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;

    if !dist.e_pasta("") {
        return Ok(json!({
            "saida": "",
            "codigo": 1
        }));
    }

    if !dist.existe("index.html") {
        return Ok(json!({
            "saida": "",
            "codigo": 1
        }));
    }

    let idx_txt = match dist.ler("index.html") {
        Some(t) => t,
        None => {
            return Ok(json!({
                "saida": "",
                "codigo": 1
            }));
        }
    };

    // data-composition-src="..." case insensitive (sem aspas simples no original Python)
    let re_src = regex::Regex::new(r#"(?i)data-composition-src\s*=\s*"([^"]+)""#)
        .map_err(|e| err("ValueError", &e.to_string()))?;

    let mut srcs: Vec<String> = Vec::new();
    for m in re_src.captures_iter(&idx_txt) {
        if let Some(g) = m.get(1) {
            srcs.push(g.as_str().to_string());
        }
    }

    let mut fails: Vec<String> = Vec::new();

    if srcs.is_empty() {
        fails.push(
            "index.html wires NO scene compositions (no data-composition-src found) \u{2014} \
             build one composition per storyboard scene and reference each in index.html."
                .to_string(),
        );
    }

    // Track unique sources preserving order
    let mut seen: Vec<String> = Vec::new();
    for src in &srcs {
        if !seen.contains(src) {
            seen.push(src.clone());
        }
        if !dist.existe(src) {
            fails.push(format!(
                "index.html references missing composition: {}",
                src
            ));
            continue;
        }
        let ctxt = match dist.ler(src) {
            Some(t) => t,
            None => {
                fails.push(format!(
                    "index.html references missing composition: {}",
                    src
                ));
                continue;
            }
        };
        if !ctxt.contains("window.__timelines") {
            fails.push(format!(
                "{}: does not register a timeline on `window.__timelines` (scene will not animate).",
                src
        ));
        }
    }

    let built = seen.len();

    // Planned scenes from STORYBOARD.md
    let mut planned: Option<usize> = None;
    let sb_rel_candidates = ["../STORYBOARD.md", "STORYBOARD.md"];
    let mut sb_text: Option<String> = None;
    for cand in &sb_rel_candidates {
        if dist.existe(cand) {
            if let Some(t) = dist.ler(cand) {
                sb_text = Some(t);
                break;
            }
        }
    }

    if let Some(ref text) = sb_text {
        // ^#{2,4}\s*Scene\s*\d*\s*[:\u{ff1a}] com re.I | re.M
        let re_heading = regex::Regex::new(r"(?im)^#{2,4}\s*Scene\s*\d*\s*[:\u{ff1a}]")
            .map_err(|e| err("ValueError", &e.to_string()))?;
        let count = re_heading.find_iter(text).count();
        if count > 0 {
            planned = Some(count);
        }
    }

    if let Some(p) = planned {
        if p > 0 && built < p {
            fails.push(format!(
                "STORYBOARD.md plans {} scenes but index.html only wires {} composition(s) \u{2014} \
                 do NOT cram multiple planned scenes into one file. Build one composition per \
                 planned scene (one special ray / one solution step per scene).",
                p, built
        ));
        }
    }

    if !fails.is_empty() {
        let mut saida = String::new();
        for m in &fails {
            saida.push_str(m);
            saida.push('\n');
        }
        let planned_str = match planned {
            Some(p) if p > 0 => p.to_string(),
            _ => "n/a".to_string(),
        };
        saida.push_str(&format!(
            "\nFAIL: scene coverage problem(s): {}. (built={}, planned={})\n",
            fails.len(),
            built,
            planned_str
        ));
        saida.push_str(
            "FIX: one composition per storyboard scene; every scene wired in index.html via \
             data-composition-src; every composition registers window.__timelines[...].\n",
        );
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let planned_str = match planned {
            Some(p) if p > 0 => p.to_string(),
            _ => "n/a".to_string(),
        };
        Ok(json!({
            "saida": format!(
                "OK: scene coverage \u{2014} built {} composition(s), planned {}, all exist and register timelines.\n",
                built, planned_str
            ),
            "codigo": 0
        }))
    }
}

/// Extrai valores entre aspas após um prefixo, simulando backreference manualmente.
/// O callback recebe (valor_entre_aspas, byte_offset_do_match_completo).
fn extract_quoted_values<F>(texto: &str, prefixo: &str, quotes: &[char], mut cb: F)
where
    F: FnMut(&str, usize),
{
    let mut search_from = 0;
    while let Some(rel) = texto[search_from..].find(prefixo) {
        let abs_prefix = search_from + rel;
        let after_prefix = abs_prefix + prefixo.len();
        let rest = &texto[after_prefix..];

        // Pula whitespace opcional e '='
        let mut i = 0;
        let bytes = rest.as_bytes();
        while i < bytes.len()
            && (bytes[i] == b' ' || bytes[i] == b'\t' || bytes[i] == b'\n' || bytes[i] == b'\r')
        {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            search_from = after_prefix;
            continue;
        }
        i += 1; // skip '='
        while i < bytes.len()
            && (bytes[i] == b' ' || bytes[i] == b'\t' || bytes[i] == b'\n' || bytes[i] == b'\r')
        {
            i += 1;
        }
        if i >= bytes.len() {
            search_from = after_prefix;
            continue;
        }

        let quote_char = bytes[i] as char;
        if !quotes.contains(&quote_char) {
            search_from = after_prefix;
            continue;
        }
        i += 1; // skip opening quote

        // Encontra a mesma aspa de fechamento (sem escape, igual ao Python non-greedy simples)
        let value_start_byte = after_prefix + i;
        let remaining = &texto[value_start_byte..];
        let close_pos = remaining.find(quote_char);
        match close_pos {
            Some(cp) => {
                let value = &remaining[..cp];
                let match_start = abs_prefix;
                cb(value, match_start);
                search_from = value_start_byte + cp + 1;
            }
            None => {
                search_from = after_prefix;
            }
        }
    }
}

/// Coleta caracteres CJK únicos e ordenados numa string.
fn collect_cjk(re: &regex::Regex, val: &str) -> String {
    let mut chars: Vec<char> = Vec::new();
    for m in re.find_iter(val) {
        if let Some(c) = m.as_str().chars().next() {
            chars.push(c);
        }
    }
    if chars.is_empty() {
        return String::new();
    }
    chars.sort();
    chars.dedup();
    chars.into_iter().collect()
}

/// Trunca uma string por contagem de caracteres (não bytes).
fn truncate_chars(s: &str, max: usize) -> String {
    let cnt = s.chars().count();
    if cnt <= max {
        s.to_string()
    } else {
        s.chars().take(max).collect()
    }
}
