//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

pub fn check_animation_on_timeline(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut files: Vec<String> = Vec::new();
    if dist.e_arquivo("index.html") {
        files.push("index.html".to_string());
    }
    if dist.e_pasta("compositions") {
        for f in dist.glob("compositions/*.html") {
            files.push(f);
        }
    }
    files.sort();
    files.dedup();

    if files.is_empty() {
        return Ok(json!({
            "saida": "OK: no compositions under dist.\n",
            "codigo": 0
        }));
    }

    let re_bare = regex::Regex::new(r"(?i)\bgsap\s*\.\s*(to|from|fromTo)\s*\(")
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_kf =
        regex::Regex::new(r"(?i)@keyframes\b").map_err(|e| err("ValueError", &e.to_string()))?;
    let re_comment =
        regex::Regex::new(r"(?s)<!--.*?-->").map_err(|e| err("ValueError", &e.to_string()))?;

    let mut total = 0usize;
    let mut saida = String::new();

    for rel in &files {
        let raw = match dist.ler(rel) {
            Some(s) => s,
            None => continue,
        };
        // strip comments preserving line count
        let txt = re_comment.replace_all(&raw, |caps: &regex::Captures| {
            let m = caps.get(0).unwrap().as_str();
            "\n".repeat(m.matches('\n').count())
        });
        let name = rel.rsplit('/').next().unwrap_or(rel);

        for cap in re_bare.captures_iter(&txt) {
            total += 1;
            let m = cap.get(0).unwrap();
            let ln = linha_de(&txt, m.start());
            let method = cap.get(1).unwrap().as_str();
            let msg = format!(
                "{}:{}: bare `gsap.{}(` \u{2014} \u{8be5}\u{52a8}\u{753b}\u{6ca1}\u{6302}\u{5230}\u{53ef} seek \u{7684}\u{65f6}\u{95f4}\u{8f74}(tl)\u{ff0c}\u{6e32}\u{67d3}\u{65f6}\u{53ea} seek `window.__timelines[id]`\u{ff0c}\u{6b64} tween \u{4e0d}\u{4f1a}\u{88ab}\u{9a71}\u{52a8} \u{2192} \u{52a8}\u{6548}\u{5728} MP4 \u{91cc}\u{4e0d}\u{64ad}/\u{4e71}\u{64ad}(\u{6e32}\u{4e0d}\u{51fa}\u{6765})\u{3002}\n",
                name, ln, method
            );
            saida.push_str(&msg);
        }

        for m in re_kf.find_iter(&txt) {
            total += 1;
            let ln = linha_de(&txt, m.start());
            let msg = format!(
                "{}:{}: CSS `@keyframes` \u{2014} CSS \u{5173}\u{952e}\u{5e27}\u{52a8}\u{753b}\u{4e0d}\u{968f} seek \u{6e32}\u{67d3} \u{2192} \u{52a8}\u{6548}\u{6e32}\u{4e0d}\u{51fa}\u{6765}\u{3002}\u{6539}\u{7528}\u{6302}\u{5728} tl \u{4e0a}\u{7684} GSAP \u{8865}\u{95f4}\u{3002}\n",
                name, ln
            );
            saida.push_str(&msg);
        }
    }

    if total > 0 {
        saida.push_str("\nFAIL: ");
        saida.push_str(&total.to_string());
        saida.push_str(" \u{5904}\u{52a8}\u{753b}\u{4e0d}\u{5728}\u{53ef} seek \u{7684}\u{65f6}\u{95f4}\u{8f74}\u{4e0a}(\u{6e32}\u{67d3}\u{65f6}\u{4e0d}\u{4f1a}\u{64ad})\u{3002}\n");
        saida.push_str("FIX: \u{628a}\u{6bcf}\u{4e00}\u{4e2a}\u{8865}\u{95f4}\u{90fd}\u{6302}\u{5230}\u{8be5}\u{573a}\u{666f}\u{3010}\u{6682}\u{505c}\u{4e14}\u{5df2}\u{6ce8}\u{518c}\u{3011}\u{7684}\u{65f6}\u{95f4}\u{8f74}\u{4e0a}\u{2014}\u{2014}`tl.to(...)` / `tl.fromTo(...)`\u{ff1b}\u{73af}\u{5883}\u{5faa}\u{73af}\u{52a8}\u{6548}(orb \u{6f02}\u{79fb}\u{3001}\u{8f89}\u{5149}\u{8109}\u{52a8}\u{3001}\u{706b}\u{661f}\u{56db}\u{5c04})\u{4e5f}\u{8981}\u{7528} `tl.to(el,{\u{2026},repeat:R(dur),yoyo:true}, at)` \u{6302}\u{5728} tl \u{4e0a}\u{ff0c}\u{4e0d}\u{8981}\u{7528}\u{88f8} `gsap.to()`\u{3002}\u{786e}\u{4fdd} `tl = gsap.timeline({paused:true})` \u{4e14} `window.__timelines[\"<id>\"]=tl`\u{3002}CSS `@keyframes`/`animation:` \u{4e5f}\u{8981}\u{6539}\u{6210} tl \u{4e0a}\u{7684} GSAP \u{8865}\u{95f4}\u{3002}\u{6e32}\u{67d3}\u{540e}\u{62bd}\u{5e27}\u{786e}\u{8ba4}\u{52a8}\u{6548}\u{771f}\u{7684}\u{5728}\u{52a8}(\u{89c1} step-6 \u{89c6}\u{89c9}\u{81ea}\u{67e5}\u{95ed}\u{73af})\u{3002}\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        let mut ok_msg = String::from("OK: ");
        ok_msg.push_str(&files.len().to_string());
        ok_msg.push_str(" \u{4e2a}\u{6587}\u{4ef6}\u{7684}\u{52a8}\u{753b}\u{5747}\u{6302}\u{5728}\u{53ef} seek \u{7684}\u{65f6}\u{95f4}\u{8f74}\u{4e0a}(\u{65e0}\u{88f8} gsap.to / \u{65e0} @keyframes)\u{3002}\n");
        Ok(json!({"saida": ok_msg, "codigo": 0}))
    }
}

pub fn check_chromosome_example(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut files: Vec<String> = Vec::new();
    if dist.e_arquivo("index.html") {
        files.push("index.html".to_string());
    }
    if dist.e_pasta("compositions") {
        for f in dist.glob("compositions/*.html") {
            files.push(f);
        }
    }
    files.sort();
    files.dedup();

    if files.is_empty() {
        return Ok(json!({
            "saida": "OK: no compositions under dist.\n",
            "codigo": 0
        }));
    }

    let mut texts: Vec<(String, String)> = Vec::new();
    let mut allt = String::new();
    for rel in &files {
        if let Some(txt) = dist.ler(rel) {
            allt.push_str(&txt);
            allt.push('\n');
            texts.push((rel.clone(), txt));
        }
    }

    let re_div = regex::Regex::new(r"(?i)(\u{6709}\u{4e1d}\u{5206}\u{88c2}|\u{51cf}\u{6570}\u{5206}\u{88c2}|\u{7740}\u{4e1d}\u{70b9}|\u{7eba}\u{9524}|\u{59d0}\u{59b9}\u{67d3}\u{8272}\u{5355}\u{4f53}|\u{79fb}\u{5411}\u{4e24}\u{6781}|\u{8d64}\u{9053}\u{677f}|mitosis|meiosis|spindle|centromere)")
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_chrom = regex::Regex::new(
        r"(?i)(\u{67d3}\u{8272}\u{4f53}|\u{67d3}\u{8272}\u{5355}\u{4f53}|chromosome|chromatid)",
    )
    .map_err(|e| err("ValueError", &e.to_string()))?;

    if !(re_chrom.is_match(&allt) && re_div.is_match(&allt)) {
        return Ok(json!({
            "saida": "OK: not a chromosome cell-division scene \u{2014} check not applicable.\n",
            "codigo": 0
        }));
    }

    let re_line_tween = regex::Regex::new(r"(?i)attr\s*:\s*\{[^}]*\b(?:x2|y2)\s*:")
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_spin = regex::Regex::new(r#"(?i)rotation\s*:\s*['"]?\+?=?\s*360|rotate\([^)]*360"#)
        .map_err(|e| err("ValueError", &e.to_string()))?;
    let re_repeat = regex::Regex::new(r"(?i)repeat\s*:\s*(-1|[1-9])")
        .map_err(|e| err("ValueError", &e.to_string()))?;

    let mut fails: Vec<String> = Vec::new();

    let has_line_tween = texts.iter().any(|(_, t)| re_line_tween.is_match(t));
    if !has_line_tween {
        fails.push("\u{67d3}\u{8272}\u{4f53}\u{7ec6}\u{80de}\u{5206}\u{88c2}\u{52a8}\u{753b}\u{7f3a}\u{5c11}\u{300c}\u{7eba}\u{9524}\u{4e1d}\u{7275}\u{5f15}\u{4e14}\u{7f29}\u{77ed}\u{300d}\u{7684}\u{5199}\u{6cd5}\u{ff1a}\u{5168}\u{9879}\u{76ee}\u{627e}\u{4e0d}\u{5230}\u{4efb}\u{4f55} `<line>` \u{7684} x2/y2 \u{52a8}\u{753b}\u{8865}\u{95f4}(GSAP `attr:{x2:\u{2026}}` / `attr:{y2:\u{2026}}`)\u{3002}\u{7eba}\u{9524}\u{4e1d}\u{5fc5}\u{987b}\u{662f}\u{5e26} id \u{7684} <line>\u{ff0c}\u{5176}\u{67d3}\u{8272}\u{5355}\u{4f53}\u{7aef}\u{968f}\u{67d3}\u{8272}\u{5355}\u{4f53}\u{79fb}\u{52a8}\u{800c}\u{7f29}\u{77ed}\u{7275}\u{5f15}(\u{4e0e}\u{79fb}\u{52a8}\u{540c}\u{8d77}\u{6b62}/\u{540c}\u{7f13}\u{52a8})\u{3002}".to_string());
    }

    for (rel, t) in &texts {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        for m in re_spin.find_iter(t) {
            let start = m.start();
            let end = m.end();
            // Janela de 120 CARACTERES (o Python fatia por caractere: t[max(0, s-120):e+120]).
            let seg_start = t[..start]
                .char_indices()
                .rev()
                .nth(119)
                .map(|(k, _)| k)
                .unwrap_or(0);
            let seg_end = t[end..]
                .char_indices()
                .nth(120)
                .map(|(k, _)| end + k)
                .unwrap_or(t.len());
            let seg = &t[seg_start..seg_end];
            if re_repeat.is_match(seg) {
                let ln = linha_de(t, start);
                let msg = format!(
                    "{}:{}: \u{51fa}\u{73b0}\u{6301}\u{7eed} 360\u{b0} \u{8f6c}\u{5708}\u{52a8}\u{6548}(rotation:360 + repeat) \u{2192} \u{67d3}\u{8272}\u{4f53}/\u{5185}\u{5bb9}\u{7269}\u{4f53}\u{7981}\u{6b62}\u{8f6c}\u{5708}(\u{663e}\u{5ec9}\u{4ef7})\u{3002}\u{6539}\u{7528}\u{7ed8}\u{5236}/\u{4f4d}\u{79fb}/\u{8109}\u{51b2}/\u{7f13}\u{6162}\u{6f02}\u{6d6e}\u{3002}",
                    name, ln
                );
                fails.push(msg);
                break;
            }
        }
    }

    if !fails.is_empty() {
        let mut saida = String::from("FAIL: \u{67d3}\u{8272}\u{4f53}/\u{7ec6}\u{80de}\u{5206}\u{88c2}\u{7c7b}\u{573a}\u{666f}\u{672a}\u{9075}\u{5faa} mitosis \u{8303}\u{4f8b}:\n");
        for f in &fails {
            saida.push_str("  - ");
            saida.push_str(f);
            saida.push('\n');
        }
        saida.push_str("\nFIX: \u{5fc5}\u{8bfb}\u{5e76}\u{5957}\u{7528}\u{8303}\u{4f8b} references/examples/mitosis-anaphase.scene.html (\u{8bb2}\u{89e3}\u{89c1} references/example-process-animation.md \u{7684} T2 \u{4e00}\u{5206}\u{4e3a}\u{4e8c}\u{5e76}\u{79fb}\u{52a8} / T3 \u{8fde}\u{63a5}\u{7ebf}\u{8ddf}\u{968f}\u{5e76}\u{7f29}\u{77ed}\u{7275}\u{5f15} / T4 \u{6570}\u{76ee}\u{5b9e}\u{65f6}\u{8ba1}\u{6570} / T6 \u{7981}\u{6b62}360\u{b0}\u{8f6c}\u{5708})\u{3002}\u{7eba}\u{9524}\u{4e1d}=\u{52a8}\u{753b}<line>\u{ff0c}x2/y2 \u{968f}\u{67d3}\u{8272}\u{5355}\u{4f53}\u{79fb}\u{5411}\u{4e24}\u{6781}\u{800c}\u{7f29}\u{77ed}\u{3002}\n");
        Ok(json!({"saida": saida, "codigo": 1}))
    } else {
        Ok(json!({
            "saida": "OK: \u{67d3}\u{8272}\u{4f53}\u{5206}\u{88c2}\u{573a}\u{666f}\u{5df2}\u{5305}\u{542b}\u{7eba}\u{9524}\u{4e1d}\u{7275}\u{5f15}\u{7f29}\u{77ed}\u{52a8}\u{753b}\u{ff0c}\u{4e14}\u{65e0}360\u{b0}\u{8f6c}\u{5708} \u{2014} \u{7b26}\u{5408} mitosis \u{8303}\u{4f8b}\u{3002}\n",
            "codigo": 0
        }))
    }
}
