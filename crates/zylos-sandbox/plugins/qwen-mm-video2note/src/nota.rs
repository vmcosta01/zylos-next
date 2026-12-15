use crate::py;
use serde_json::{json, Map, Value};

// Porte de note_builder.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.

fn texto(valor: &Value, padrao: &str) -> String {
    let Some(s) = valor.as_str() else {
        return padrao.to_string();
    };
    // Frame placeholders are control syntax, not content to publish.
    let re = regex::RegexBuilder::new(r"\{\{frame[^}]*\}\}")
        .case_insensitive(true)
        .build()
        .expect("regex fixa");
    // .strip() do Python e .trim() divergem em alguns espaços Unicode; usar strip.
    let v = py::strip(&re.replace_all(s, "")).to_string();
    if v.is_empty() {
        padrao.to_string()
    } else {
        v
    }
}

fn textos(valor: &Value) -> Vec<String> {
    let itens: Vec<&Value> = if valor.is_string() {
        vec![valor]
    } else if valor.is_array() {
        valor.as_array().unwrap().iter().collect()
    } else {
        vec![]
    };
    let mut saida: Vec<String> = Vec::new();
    for item in itens {
        let t = texto(item, "");
        if !t.is_empty() && !saida.contains(&t) {
            saida.push(t);
        }
    }
    saida
}

fn tempo(valor: &Value, padrao: f64, duracao: f64) -> f64 {
    if valor.is_boolean() {
        return padrao;
    }
    // parse_time aceita int/float e strings numéricas; outros tipos/valores caem no padrão.
    let parsed = match py::float_de(valor) {
        Ok(x) => x,
        Err(_) => return padrao,
    };
    if !parsed.is_finite() {
        return padrao;
    }
    py::round_casas(duracao.min(parsed.max(0.0)), 3)
}

pub fn plain_evidence(text: &str) -> String {
    let text = py::strip(text);
    if text.chars().count() < 20
        || text.starts_with('{')
        || text.starts_with('[')
        || text.starts_with("```")
    {
        return String::new();
    }
    let re1 = regex::Regex::new(r#""(?:events|summary|steps|error)"\s*:"#).expect("regex fixa");
    if re1.is_match(text) {
        return String::new();
    }
    let re2 = regex::RegexBuilder::new(
        "(?:unauthori[sz]ed|invalid[_ ]api[_ ]key|rate[_ ]limit|connection error|\
         request timed? ?out|HTTP [45]\\d\\d|\u{65e0}\u{6cd5}(?:\u{8bbf}\u{95ee}|\u{8bfb}\u{53d6}|\u{5206}\u{6790}|\u{5904}\u{7406})\u{89c6}\u{9891}|\
         (?:cannot|unable to) (?:access|read|analy[sz]e|process) (?:the )?video)",
    )
    .case_insensitive(true)
    .build()
    .expect("regex fixa");
    if re2.is_match(text) {
        return String::new();
    }
    text.to_string()
}

fn avanca_espaco(text: &str, mut i: usize) -> usize {
    while i < text.len() {
        let c = text[i..].chars().next().expect("índice válido");
        if !(c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')) {
            break;
        }
        i += c.len_utf8();
    }
    i
}

fn raw_decode(text: &str, i: usize) -> Option<(Value, usize)> {
    let mut de = serde_json::Deserializer::from_str(&text[i..]).into_iter::<Value>();
    #[allow(clippy::while_let_on_iterator, reason = "laço sobre o leitor do serde para decodificar aos pedaços")]
    while let Some(resultado) = de.next() {
        match resultado {
            Ok(v) => {
                let fim = de.byte_offset();
                return Some((v, i + fim));
            }
            Err(_) => return None,
        }
    }
    None
}

pub fn recover_json_object(text: &str) -> Result<Map<String, Value>, py::PyErr> {
    let start = match text.find('{') {
        Some(i) => i,
        None => return Err(py::err("ValueError", "response contains no JSON object")),
    };
    let mut position = start + 1;
    let mut result: Map<String, Value> = Map::new();
    while position < text.len() {
        position = avanca_espaco(text, position);
        let Some((chave, mut pos)) = raw_decode(text, position) else {
            break;
        };
        let Value::String(chave) = chave else { break };
        position = avanca_espaco(text, pos);
        if position >= text.len() || !text[position..].starts_with(':') {
            break;
        }
        position += 1;
        position = avanca_espaco(text, position);
        match raw_decode(text, position) {
            Some((valor, p)) => {
                position = p;
                result.insert(chave.clone(), valor);
            }
            None => {
                // Preserve completed event/step objects before a stream was interrupted.
                if position < text.len() && text[position..].starts_with('[') {
                    position += 1;
                    let mut valores: Vec<Value> = Vec::new();
                    while position < text.len() {
                        position = avanca_espaco(text, position);
                        let Some((item, p)) = raw_decode(text, position) else {
                            break;
                        };
                        position = p;
                        valores.push(item);
                        position = avanca_espaco(text, position);
                        if position >= text.len() || !text[position..].starts_with(',') {
                            break;
                        }
                        position += 1;
                    }
                    if !valores.is_empty() {
                        result.insert(chave.clone(), Value::Array(valores));
                    }
                }
                break;
            }
        }
        position = avanca_espaco(text, position);
        if position >= text.len() || !text[position..].starts_with(',') {
            break;
        }
        position += 1;
    }
    if result.is_empty() {
        return Err(py::err(
            "ValueError",
            "response contains no recoverable JSON fields",
        ));
    }
    Ok(result)
}

// Porte de note_builder.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
// PARTE 2: normalize_understanding / _fallback_steps

pub fn normalize_understanding(
    raw: &serde_json::Value,
    duration: f64,
    language: &str,
) -> Result<serde_json::Map<String, serde_json::Value>, crate::py::PyErr> {
    if !raw.is_object() {
        return Err(crate::py::err(
            "ValueError",
            "video understanding did not return an object",
        ));
    }
    let obj = raw.as_object().unwrap();
    let mut eventos: Vec<serde_json::Value> = Vec::new();
    let raw_events = obj.get("events").unwrap_or(&serde_json::Value::Null);
    if let Some(lista) = raw_events.as_array() {
        for item in lista {
            let Some(item) = item.as_object() else {
                continue;
            };
            let vazio = serde_json::Value::String(String::new());
            let fact = if texto(item.get("fact").unwrap_or(&vazio), "").is_empty() {
                if texto(item.get("description").unwrap_or(&vazio), "").is_empty() {
                    texto(item.get("content").unwrap_or(&vazio), "")
                } else {
                    texto(item.get("description").unwrap_or(&vazio), "")
                }
            } else {
                texto(item.get("fact").unwrap_or(&vazio), "")
            };
            if fact.is_empty() {
                continue;
            }
            let nulo = serde_json::Value::Null;
            let sv = item
                .get("start")
                .unwrap_or_else(|| item.get("start_time").unwrap_or(&nulo));
            let ev_v = item
                .get("end")
                .unwrap_or_else(|| item.get("end_time").unwrap_or(&nulo));
            let start = tempo(sv, 0.0, duration);
            let end_t = tempo(ev_v, duration, duration);
            let end = if end_t > start { end_t } else { start };
            let m = crate::esquemas::parse(
                &crate::esquemas::TIMED_EVENT,
                &serde_json::json!({"start": start, "end": end, "fact": fact}),
            )?;
            eventos.push(serde_json::Value::Object(m));
        }
    }
    eventos.sort_by(|a, b| {
        let (sa, ea) = (
            a["start"].as_f64().unwrap_or(0.0),
            a["end"].as_f64().unwrap_or(0.0),
        );
        let (sb, eb) = (
            b["start"].as_f64().unwrap_or(0.0),
            b["end"].as_f64().unwrap_or(0.0),
        );
        sa.partial_cmp(&sb)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(ea.partial_cmp(&eb).unwrap_or(std::cmp::Ordering::Equal))
    });
    let summary_v = obj.get("summary").unwrap_or(&serde_json::Value::Null);
    let mut summary = texto(summary_v, "");
    if summary.is_empty() {
        summary = eventos
            .iter()
            .map(|e| texto(&e["fact"], ""))
            .collect::<Vec<_>>()
            .join(" ");
    }
    if summary.is_empty() {
        return Err(crate::py::err(
            "ValueError",
            "video understanding returned no usable summary or events",
        ));
    }
    let mut subject = texto(obj.get("subject").unwrap_or(&serde_json::Value::Null), "");
    if subject.is_empty() {
        subject = texto(obj.get("title").unwrap_or(&serde_json::Value::Null), "");
    }
    if subject.is_empty() {
        subject = summary.chars().take(60).collect();
    }
    let tem_han = summary
        .chars()
        .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
    let mut detected = texto(obj.get("language").unwrap_or(&serde_json::Value::Null), "");
    if detected.is_empty() {
        detected = if tem_han {
            "zh".to_string()
        } else {
            "en".to_string()
        };
    }
    let mut audience = texto(obj.get("audience").unwrap_or(&serde_json::Value::Null), "");
    if audience.is_empty() {
        let j = textos(obj.get("audience").unwrap_or(&serde_json::Value::Null)).join(" / ");
        if !j.is_empty() {
            audience = j;
        }
    }
    if audience.is_empty() {
        audience = "general audience".to_string();
    }
    let nulo = serde_json::Value::Null;
    let lang = if language == "auto" {
        detected
    } else {
        language.to_string()
    };
    let mut result = crate::esquemas::parse(
        &crate::esquemas::VIDEO_UNDERSTANDING,
        &serde_json::json!({
            "language": lang,
            "subject": subject,
            "summary": summary,
            "events": eventos,
            "audience": audience,
            "prerequisites": textos(obj.get("prerequisites").unwrap_or(&nulo)),
            "tools": textos(obj.get("tools").unwrap_or(&nulo)),
            "safety": textos(obj.get("safety").unwrap_or(&nulo)),
            "uncertainties": textos(obj.get("uncertainties").unwrap_or(&nulo)),
            "visible_terms": textos(obj.get("visible_terms").unwrap_or(&nulo)),
        }),
    )?;
    crate::esquemas::validar(&crate::esquemas::VIDEO_UNDERSTANDING, &mut result)?;
    Ok(result)
}

fn fallback_steps(
    und: &serde_json::Map<String, serde_json::Value>,
    maximum: i64,
) -> Vec<serde_json::Value> {
    let nulo = serde_json::Value::Null;
    let subject = texto(&und["subject"], "");
    let summary = texto(&und["summary"], "");
    let eventos = und["events"].as_array().cloned().unwrap_or_default();
    if eventos.is_empty() {
        return vec![serde_json::json!({
            "title": subject,
            "instruction": summary,
            "start": crate::py::saida_float(0.0),
            "end": crate::py::saida_float(0.0),
        })];
    }
    let len = eventos.len();
    let group_size = std::cmp::max(1, ((len as f64) / (maximum as f64)).ceil() as usize);
    let mut steps = Vec::new();
    let mut offset = 0usize;
    while offset < len {
        let fim = std::cmp::min(offset + group_size, len);
        let group = &eventos[offset..fim];
        let first = &group[0];
        let fact0 = texto(&first["fact"], "");
        let title: String = fact0.chars().take(70).collect();
        let details: Vec<serde_json::Value> = group[1..]
            .iter()
            .map(|e| serde_json::Value::String(texto(&e["fact"], "")))
            .collect();
        let end = group
            .iter()
            .map(|e| e["end"].as_f64().unwrap_or(0.0))
            .fold(f64::NEG_INFINITY, f64::max);
        steps.push(serde_json::json!({
            "title": title,
            "instruction": fact0,
            "details": details,
            "start": first["start"].clone(),
            "end": crate::py::saida_float(end),
        }));
        offset = fim;
    }
    steps
}

pub fn build_document(
    raw: &Value,
    und: &Map<String, Value>,
    duration: f64,
    max_steps: i64,
    title: Option<&str>,
) -> Result<(Map<String, Value>, Map<String, Value>), py::PyErr> {
    let vazio = Map::new();
    let raw_obj = raw.as_object().unwrap_or(&vazio);
    let nulo = Value::Null;
    let get = |k: &str| -> &Value { raw_obj.get(k).unwrap_or(&nulo) };
    let mut evidence_steps = fallback_steps(und, max_steps);
    let raw_steps = get("steps");
    let steps: &Vec<Value> = if raw_steps.is_array() {
        raw_steps.as_array().unwrap()
    } else {
        &Vec::new()
    };
    let mut usable: Vec<Map<String, Value>> = Vec::new();
    let ev_len = evidence_steps.len();
    for (index, item) in steps.iter().enumerate() {
        let obj = match item.as_object() {
            Some(o) => o,
            None => continue,
        };
        let fallback = match evidence_steps.get(index.min(ev_len.saturating_sub(1))) {
            Some(f) => f,
            None => continue,
        };
        let fobj = fallback.as_object().unwrap_or(&vazio);
        let instruction = texto(item.get("instruction").unwrap_or(&nulo), "");
        let instruction = if instruction.is_empty() {
            texto(item.get("objective").unwrap_or(&nulo), "")
        } else {
            instruction
        };
        if instruction.is_empty() {
            continue;
        }
        let sv = obj
            .get("start")
            .unwrap_or(obj.get("start_time").unwrap_or(&nulo));
        let ev = obj
            .get("end")
            .unwrap_or(obj.get("end_time").unwrap_or(&nulo));
        let start = tempo(
            sv,
            fobj.get("start").and_then(|v| v.as_f64()).unwrap_or(0.0),
            duration,
        );
        let end_v = tempo(
            ev,
            fobj.get("end").and_then(|v| v.as_f64()).unwrap_or(0.0),
            duration,
        );
        let end = start.max(end_v);
        let mut merged = obj.clone();
        merged.insert("instruction".to_string(), json!(instruction));
        merged.insert("start".to_string(), py::saida_float(start));
        merged.insert("end".to_string(), py::saida_float(end));
        usable.push(merged);
    }
    if usable.is_empty() {
        usable = evidence_steps
            .iter()
            .filter_map(|v| v.as_object().cloned())
            .collect();
    }
    usable.sort_by(|a, b| {
        let (as_, ae) = (
            a["start"].as_f64().unwrap_or(0.0),
            a["end"].as_f64().unwrap_or(0.0),
        );
        let (bs, be) = (
            b["start"].as_f64().unwrap_or(0.0),
            b["end"].as_f64().unwrap_or(0.0),
        );
        as_.partial_cmp(&bs)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(ae.partial_cmp(&be).unwrap_or(std::cmp::Ordering::Equal))
    });
    if max_steps == 0 {
        return Err(py::err("ZeroDivisionError", "division by zero"));
    }
    let max_us = max_steps as usize;
    if usable.len() as i64 > max_steps {
        let group_size = ((usable.len() as f64) / (max_steps as f64)).ceil();
        if group_size == 0.0 {
            return Err(py::err("ValueError", "range() arg 3 must not be zero"));
        } else if group_size < 0.0 {
            usable = Vec::new();
        } else {
            let group_size = group_size as usize;
            let mut grouped: Vec<Map<String, Value>> = Vec::new();
            let mut offset = 0usize;
            while offset < usable.len() {
                let fim = (offset + group_size).min(usable.len());
                let first = &usable[offset];
                let mut details = textos(first.get("details").unwrap_or(&nulo));
                let mut end_max = first["end"].as_f64().unwrap_or(0.0);
                for item in &usable[offset + 1..fim] {
                    details.push(item["instruction"].as_str().unwrap_or("").to_string());
                    details.extend(textos(item.get("details").unwrap_or(&nulo)));
                    end_max = end_max.max(item["end"].as_f64().unwrap_or(0.0));
                }
                let mut g = first.clone();
                g.insert("end".to_string(), py::saida_float(end_max));
                g.insert(
                    "details".to_string(),
                    Value::Array(details.into_iter().map(Value::String).collect()),
                );
                grouped.push(g);
                offset = fim;
            }
            usable = grouped;
        }
    }
    let mut plan_steps: Vec<Value> = Vec::new();
    let mut draft_steps: Vec<Value> = Vec::new();
    for (i, item) in usable.iter().enumerate() {
        let index = (i + 1) as i64;
        let instruction = item["instruction"].as_str().unwrap_or("").to_string();
        let default_title: String = instruction.chars().take(70).collect();
        let step_title = texto(item.get("title").unwrap_or(&nulo), &default_title);
        plan_steps.push(Value::Object(crate::esquemas::parse(&crate::esquemas::PLAN_STEP, &json!({
            "id": index, "title": step_title, "objective": instruction,
            "start": item["start"].as_f64().unwrap_or(0.0), "end": item["end"].as_f64().unwrap_or(0.0),
            "visual_targets": [{"id": format!("step_{}", index), "role": "primary", "query": instruction}],
            "image_required": false
        }))?));
        draft_steps.push(Value::Object(crate::esquemas::parse(
            &crate::esquemas::DRAFT_STEP,
            &json!({
                "id": index, "title": step_title, "instruction": instruction,
                "details": textos(item.get("details").unwrap_or(&nulo)),
                "caption": texto(item.get("caption").unwrap_or(&nulo), "")
            }),
        )?));
    }
    let resolved_title = match title {
        Some(t) => texto(&json!(t), ""),
        None => String::new(),
    };
    let resolved_title = if resolved_title.is_empty() {
        texto(get("title"), &texto(&und["subject"], ""))
    } else {
        resolved_title
    };
    let mut overview = texto(get("overview"), "");
    if overview.is_empty() {
        overview = texto(get("overview_goal"), "");
    }
    if overview.is_empty() {
        overview = texto(&und["summary"], "");
    }
    let mut safety = und["safety"].as_array().cloned().unwrap_or_default();
    safety.extend(textos(get("safety")).into_iter().map(Value::String));
    let mut safety: Vec<Value> = {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for v in safety {
            let k = py::repr_valor(&v);
            if seen.insert(k) {
                out.push(v);
            }
        }
        out
    };
    let prerequisites = {
        let t = textos(get("prerequisites"));
        if t.is_empty() {
            und["prerequisites"].clone()
        } else {
            Value::Array(t.into_iter().map(Value::String).collect())
        }
    };
    let tools = {
        let t = textos(get("tools"));
        if t.is_empty() {
            und["tools"].clone()
        } else {
            Value::Array(t.into_iter().map(Value::String).collect())
        }
    };
    let audience = {
        let a = texto(&und["audience"], "");
        if a.is_empty() {
            "general audience".to_string()
        } else {
            a
        }
    };
    let mut plan = crate::esquemas::parse(
        &crate::esquemas::DOCUMENT_PLAN,
        &json!({
            "title": resolved_title, "prerequisites": prerequisites, "tools": tools,
            "safety": safety, "common_mistakes": textos(get("common_mistakes")),
            "audience": audience, "overview_goal": overview, "steps": plan_steps
        }),
    )?;
    let mut draft = crate::esquemas::parse(
        &crate::esquemas::DOCUMENT_DRAFT,
        &json!({
            "title": resolved_title, "prerequisites": prerequisites, "tools": tools,
            "safety": safety, "common_mistakes": textos(get("common_mistakes")),
            "overview": overview, "steps": draft_steps, "closing": texto(get("closing"), "")
        }),
    )?;
    crate::esquemas::validar(&crate::esquemas::DOCUMENT_PLAN, &mut plan)?;
    crate::esquemas::validar(&crate::esquemas::DOCUMENT_DRAFT, &mut draft)?;
    crate::esquemas::validate_against(&draft, &plan)?;
    let pd = crate::esquemas::to_dict(&crate::esquemas::DOCUMENT_PLAN, &plan)?;
    let dd = crate::esquemas::to_dict(&crate::esquemas::DOCUMENT_DRAFT, &draft)?;
    Ok((pd, dd))
}
