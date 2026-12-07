// Porte de schemas.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
use crate::py;
use serde_json::{json, Map, Value};

pub const MAX_PLAN_STEPS: i64 = 30;

pub fn safe_relative_path(v: &Value) -> Result<String, py::PyErr> {
    if !v.is_string() {
        return Err(py::err("TypeError", "artifact path must be a string"));
    }
    let original = v.as_str().unwrap_or("");
    let text = original.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for p in text.split('/') {
        if !p.is_empty() && p != "." {
            parts.push(p);
        }
    }
    let is_absolute = text.starts_with('/');
    if text.is_empty() || text == "." || is_absolute || parts.iter().any(|p| *p == "..") {
        return Err(py::err(
            "ValueError",
            format!("unsafe workdir-relative path: {}", py::repr_str(original)),
        ));
    }
    Ok(parts.join("/"))
}

pub enum Lit {
    S(&'static str),
    I(i64),
    B(bool),
    Nada,
}

pub enum Tipo {
    Qualquer,
    Float,
    Int,
    Bool,
    Str,
    Nada,
    Lista(&'static Tipo),
    Dict(&'static Tipo, &'static Tipo),
    Literal(&'static [Lit]),
    Uniao(&'static [Tipo]),
    Esquema(&'static Esquema),
}

pub struct Campo {
    pub nome: &'static str,
    pub tipo: Tipo,
    pub padrao: Option<fn() -> Value>,
}

pub struct Esquema {
    pub nome: &'static str,
    pub desconhecido_ok: bool,
    pub campos: &'static [Campo],
    pub validar: Option<fn(&mut Map<String, Value>) -> Result<(), py::PyErr>>,
}

fn lit_eq(l: &Lit, v: &Value) -> bool {
    match l {
        Lit::S(s) => v.as_str() == Some(*s),
        Lit::I(i) => py::e_int(v) && v.as_i64() == Some(*i),
        Lit::B(b) => v.is_boolean() && v.as_bool() == Some(*b),
        Lit::Nada => v.is_null(),
    }
}

fn lit_mesmo_tipo(l: &Lit, v: &Value) -> bool {
    match l {
        Lit::S(_) => v.is_string(),
        Lit::I(_) => py::e_int(v),
        Lit::B(_) => v.is_boolean(),
        Lit::Nada => v.is_null(),
    }
}

fn repr_lit(l: &Lit) -> String {
    match l {
        Lit::S(s) => py::repr_str(s),
        Lit::I(i) => format!("{}", i),
        Lit::B(b) => format!("{}", b),
        Lit::Nada => "None".to_string(),
    }
}

fn repr_lits(lits: &[Lit]) -> String {
    // repr de tupla Python de args
    let itens: Vec<String> = lits.iter().map(repr_lit).collect();
    if itens.len() == 1 {
        format!("({},)", itens[0])
    } else {
        format!("({})", itens.join(", "))
    }
}

fn parse_valor(t: &Tipo, v: &Value, loc: &str) -> Result<Value, py::PyErr> {
    match t {
        Tipo::Qualquer => Ok(v.clone()),
        Tipo::Float => {
            if !py::e_num(v) {
                return Err(py::err("TypeError", format!("{} must be a number", loc)));
            }
            let x = py::como_f64(v).unwrap_or(0.0);
            if !x.is_finite() {
                return Err(py::err("ValueError", format!("{} must be finite", loc)));
            }
            Ok(py::saida_float(x))
        }
        Tipo::Int => {
            if !py::e_int(v) {
                return Err(py::err("TypeError", format!("{} must be an integer", loc)));
            }
            Ok(v.clone())
        }
        Tipo::Bool => {
            if !v.is_boolean() {
                return Err(py::err("TypeError", format!("{} must be a boolean", loc)));
            }
            Ok(v.clone())
        }
        Tipo::Str => {
            if !v.is_string() {
                return Err(py::err("TypeError", format!("{} must be a string", loc)));
            }
            Ok(v.clone())
        }
        Tipo::Nada => {
            if !v.is_null() {
                return Err(py::err(
                    "TypeError",
                    format!("{} must be <class 'NoneType'>", loc),
                ));
            }
            Ok(v.clone())
        }
        Tipo::Lista(item) => {
            if !v.is_array() {
                return Err(py::err("TypeError", format!("{} must be an array", loc)));
            }
            let arr = v.as_array().unwrap_or(&Vec::new()).clone();
            let mut out = Vec::with_capacity(arr.len());
            for (i, item_v) in arr.iter().enumerate() {
                out.push(parse_valor(item, item_v, &format!("{}[{}]", loc, i))?);
            }
            Ok(Value::Array(out))
        }
        Tipo::Dict(kt, vt) => {
            if !v.is_object() {
                return Err(py::err("TypeError", format!("{} must be an object", loc)));
            }
            let obj = v.as_object().cloned().unwrap_or_default();
            let mut out = Map::new();
            for (k, item_v) in &obj {
                let _ = parse_valor(kt, &Value::String(k.clone()), &format!("{}.<key>", loc))?;
                let novo_v = parse_valor(vt, item_v, &format!("{}.{}", loc, k))?;
                out.insert(k.clone(), novo_v);
            }
            Ok(Value::Object(out))
        }
        Tipo::Literal(lits) => {
            let casa = lits.iter().any(|l| lit_eq(l, v));
            let mesmo_tipo = lits.iter().any(|l| lit_eq(l, v) && lit_mesmo_tipo(l, v));
            if !casa || !mesmo_tipo {
                return Err(py::err(
                    "ValueError",
                    format!("{} must be one of {}", loc, repr_lits(lits)),
                ));
            }
            Ok(v.clone())
        }
        Tipo::Uniao(opcoes) => {
            let mut erros: Vec<String> = Vec::new();
            for op in *opcoes {
                match parse_valor(op, v, loc) {
                    Ok(x) => return Ok(x),
                    Err(e) => erros.push(e.mensagem),
                }
            }
            Err(py::err(
                "TypeError",
                format!(
                    "{} does not match any allowed type: {}",
                    loc,
                    erros.join("; ")
                ),
            ))
        }
        Tipo::Esquema(e) => {
            let m = parse(e, v)?;
            Ok(Value::Object(m))
        }
    }
}

pub fn parse(e: &'static Esquema, v: &Value) -> Result<Map<String, Value>, py::PyErr> {
    if !v.is_object() {
        return Err(py::err(
            "TypeError",
            format!("{} must be parsed from an object", e.nome),
        ));
    }
    let dados = v.as_object().cloned().unwrap_or_default();
    let mut desconhecidos: Vec<&String> = dados
        .keys()
        .filter(|k| !e.campos.iter().any(|c| c.nome == k.as_str()))
        .collect();
    desconhecidos.sort();
    if !desconhecidos.is_empty() && !e.desconhecido_ok {
        let nomes: Vec<&str> = desconhecidos.iter().map(|s| s.as_str()).collect();
        return Err(py::err(
            "ValueError",
            format!("unknown {} field(s): {}", e.nome, nomes.join(", ")),
        ));
    }
    let mut valores: Map<String, Value> = Map::new();
    for c in e.campos {
        if let Some(x) = dados.get(c.nome) {
            valores.insert(
                c.nome.to_string(),
                parse_valor(&c.tipo, x, &format!("{}.{}", e.nome, c.nome))?,
            );
        } else if let Some(f) = c.padrao {
            valores.insert(c.nome.to_string(), f());
        } else {
            return Err(py::err(
                "ValueError",
                format!("missing {}.{}", e.nome, c.nome),
            ));
        }
    }
    validar(e, &mut valores)?;
    Ok(valores)
}

pub fn validar(e: &'static Esquema, m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    for c in e.campos {
        if let Some(x) = m.get(c.nome) {
            let novo = parse_valor(&c.tipo, x, &format!("{}.{}", e.nome, c.nome))?;
            m.insert(c.nome.to_string(), novo);
        }
    }
    if let Some(f) = e.validar {
        f(m)?;
    }
    Ok(())
}

pub fn to_dict(
    e: &'static Esquema,
    m: &Map<String, Value>,
) -> Result<Map<String, Value>, py::PyErr> {
    let mut copia = m.clone();
    validar(e, &mut copia)?;
    Ok(copia)
}

pub fn required_text(nome: &str, v: &str) -> Result<(), py::PyErr> {
    if py::strip(v).is_empty() {
        return Err(py::err("ValueError", format!("{} is required", nome)));
    }
    Ok(())
}

pub fn time_range(start: f64, end: f64, nome: &str) -> Result<(), py::PyErr> {
    if !start.is_finite() || !end.is_finite() || start < 0.0 || end < start {
        return Err(py::err(
            "ValueError",
            format!("{} times must be finite, non-negative, and ordered", nome),
        ));
    }
    Ok(())
}

pub fn score(v: f64, nome: &str, upper: f64) -> Result<(), py::PyErr> {
    if !v.is_finite() || !(0.0..=upper).contains(&v) {
        return Err(py::err(
            "ValueError",
            format!("{} must be in [0, {}]", nome, py::fmt_g(upper, 6)),
        ));
    }
    Ok(())
}

// Porte de schemas.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
// PARTE 2: ProbeResult, TranscriptSegment, Transcript, TimedEvent, VideoUnderstanding, VisualTarget

fn validar_probe(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::required_text("probe path", m["path"].as_str().unwrap_or(""))?;
    let neg = m["size_bytes"].as_i64().unwrap_or(0) <= 0
        || m["duration"].as_f64().unwrap_or(0.0) <= 0.0
        || m["width"].as_i64().unwrap_or(0) <= 0
        || m["height"].as_i64().unwrap_or(0) <= 0
        || m["fps"].as_f64().unwrap_or(0.0) <= 0.0;
    if neg {
        return Err(py::err(
            "ValueError",
            "probe requires positive size, duration, dimensions, and fps",
        ));
    }
    if m["video_stream_index"].as_i64().unwrap_or(0) < 0 {
        return Err(py::err(
            "ValueError",
            "video stream index must be non-negative",
        ));
    }
    crate::esquemas::required_text("video codec", m["video_codec"].as_str().unwrap_or(""))
}

fn validar_segment(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::time_range(
        m["start"].as_f64().unwrap_or(0.0),
        m["end"].as_f64().unwrap_or(0.0),
        "transcript segment",
    )?;
    crate::esquemas::required_text("transcript text", m["text"].as_str().unwrap_or(""))
}

fn validar_transcript(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::required_text("transcript language", m["language"].as_str().unwrap_or(""))?;
    let mut previous = -1.0f64;
    for segment in m["segments"].as_array().unwrap_or(&Vec::new()) {
        let mut seg = segment.as_object().cloned().unwrap_or_default();
        crate::esquemas::validar(&TRANSCRIPT_SEGMENT, &mut seg)?;
        if seg["start"].as_f64().unwrap_or(0.0) < previous {
            return Err(py::err(
                "ValueError",
                "transcript segments must be time ordered",
            ));
        }
        previous = seg["start"].as_f64().unwrap_or(0.0);
    }
    Ok(())
}

fn validar_event(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::time_range(
        m["start"].as_f64().unwrap_or(0.0),
        m["end"].as_f64().unwrap_or(0.0),
        "event",
    )?;
    crate::esquemas::required_text("event fact", m["fact"].as_str().unwrap_or(""))
}

fn validar_video_understanding(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    for nome in ["language", "subject", "summary"] {
        crate::esquemas::required_text(nome, m[nome].as_str().unwrap_or(""))?;
    }
    let mut previous = -1.0f64;
    for event in m["events"].as_array().unwrap_or(&Vec::new()) {
        let mut ev = event.as_object().cloned().unwrap_or_default();
        crate::esquemas::validar(&TIMED_EVENT, &mut ev)?;
        if ev["start"].as_f64().unwrap_or(0.0) < previous {
            return Err(py::err("ValueError", "events must be time ordered"));
        }
        previous = ev["start"].as_f64().unwrap_or(0.0);
    }
    Ok(())
}

fn id_seguro(id: &str) -> bool {
    id.chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

fn validar_visual_target(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::required_text("visual target id", m["id"].as_str().unwrap_or(""))?;
    crate::esquemas::required_text("visual target query", m["query"].as_str().unwrap_or(""))?;
    if !id_seguro(m["id"].as_str().unwrap_or("")) {
        return Err(py::err(
            "ValueError",
            "visual target id contains unsafe characters",
        ));
    }
    Ok(())
}

pub static PROBE_RESULT: Esquema = Esquema {
    nome: "ProbeResult",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "path",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "size_bytes",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "duration",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "width",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "height",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "fps",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "video_codec",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "has_audio",
            tipo: Tipo::Bool,
            padrao: None,
        },
        Campo {
            nome: "audio_codec",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "format_name",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "rotation",
            tipo: Tipo::Int,
            padrao: Some(|| json!(0)),
        },
        Campo {
            nome: "video_stream_index",
            tipo: Tipo::Int,
            padrao: Some(|| json!(0)),
        },
    ],
    validar: Some(validar_probe),
};

pub static TRANSCRIPT_SEGMENT: Esquema = Esquema {
    nome: "TranscriptSegment",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "start",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "end",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "text",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "speaker",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
    ],
    validar: Some(validar_segment),
};

pub static TRANSCRIPT: Esquema = Esquema {
    nome: "Transcript",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "language",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "segments",
            tipo: Tipo::Lista(&Tipo::Esquema(&TRANSCRIPT_SEGMENT)),
            padrao: Some(|| Value::Array(vec![])),
        },
        Campo {
            nome: "text",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "error",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
    ],
    validar: Some(validar_transcript),
};

pub static TIMED_EVENT: Esquema = Esquema {
    nome: "TimedEvent",
    desconhecido_ok: true,
    campos: &[
        Campo {
            nome: "start",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "end",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "fact",
            tipo: Tipo::Str,
            padrao: None,
        },
    ],
    validar: Some(validar_event),
};

pub static VIDEO_UNDERSTANDING: Esquema = Esquema {
    nome: "VideoUnderstanding",
    desconhecido_ok: true,
    campos: &[
        Campo {
            nome: "language",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "subject",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "summary",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "events",
            tipo: Tipo::Lista(&Tipo::Esquema(&TIMED_EVENT)),
            padrao: None,
        },
        Campo {
            nome: "audience",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "prerequisites",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| Value::Array(vec![])),
        },
        Campo {
            nome: "tools",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| Value::Array(vec![])),
        },
        Campo {
            nome: "safety",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| Value::Array(vec![])),
        },
        Campo {
            nome: "uncertainties",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| Value::Array(vec![])),
        },
        Campo {
            nome: "visible_terms",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| Value::Array(vec![])),
        },
    ],
    validar: Some(validar_video_understanding),
};

const ROLES: &[Lit] = &[Lit::S("primary"), Lit::S("supporting")];

pub static VISUAL_TARGET: Esquema = Esquema {
    nome: "VisualTarget",
    desconhecido_ok: true,
    campos: &[
        Campo {
            nome: "id",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "role",
            tipo: Tipo::Literal(ROLES),
            padrao: None,
        },
        Campo {
            nome: "query",
            tipo: Tipo::Str,
            padrao: None,
        },
    ],
    validar: Some(validar_visual_target),
};

// Porte de schemas.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.
// PARTE 3 — PlanStep, DocumentPlan, DraftStep, DocumentDraft

fn validar_step(m: &mut serde_json::Map<String, Value>) -> Result<(), py::PyErr> {
    let id = m["id"].as_i64().unwrap_or(0);
    if id < 1 {
        return Err(py::err("ValueError", "step id must be positive"));
    }
    crate::esquemas::required_text("step title", m["title"].as_str().unwrap_or(""))?;
    crate::esquemas::required_text("step objective", m["objective"].as_str().unwrap_or(""))?;
    crate::esquemas::time_range(
        m["start"].as_f64().unwrap_or(0.0),
        m["end"].as_f64().unwrap_or(0.0),
        "step",
    )?;
    let alvos = m["visual_targets"].as_array().cloned().unwrap_or_default();
    if alvos.len() < 1 || alvos.len() > 2 {
        return Err(py::err(
            "ValueError",
            "a step needs one primary and at most one supporting visual target",
        ));
    }
    let mut prim = 0usize;
    let mut sup = 0usize;
    let mut ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    for a in &alvos {
        let r = a["role"].as_str().unwrap_or("");
        if r == "primary" {
            prim += 1;
        }
        if r == "supporting" {
            sup += 1;
        }
        ids.insert(a["id"].as_str().unwrap_or("").to_string());
    }
    if prim != 1 || sup > 1 {
        return Err(py::err(
            "ValueError",
            "visual targets need exactly one primary and at most one supporting role",
        ));
    }
    if ids.len() != alvos.len() {
        return Err(py::err(
            "ValueError",
            "visual target ids must be unique within a step",
        ));
    }
    Ok(())
}

pub static PLAN_STEP: crate::esquemas::Esquema = crate::esquemas::Esquema {
    nome: "PlanStep",
    desconhecido_ok: true,
    validar: Some(validar_step),
    campos: &[
        crate::esquemas::Campo {
            nome: "id",
            tipo: crate::esquemas::Tipo::Int,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "title",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "objective",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "start",
            tipo: crate::esquemas::Tipo::Float,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "end",
            tipo: crate::esquemas::Tipo::Float,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "visual_targets",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Esquema(&VISUAL_TARGET)),
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "image_required",
            tipo: crate::esquemas::Tipo::Bool,
            padrao: Some(|| json!(true)),
        },
    ],
};

pub fn visual_query(step: &serde_json::Map<String, Value>) -> String {
    for a in step["visual_targets"].as_array().unwrap_or(&Vec::new()) {
        if a["role"].as_str() == Some("primary") {
            return a["query"].as_str().unwrap_or("").to_string();
        }
    }
    String::new()
}

fn validar_document_plan(m: &mut serde_json::Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::required_text("title", m["title"].as_str().unwrap_or(""))?;
    crate::esquemas::required_text("audience", m["audience"].as_str().unwrap_or(""))?;
    crate::esquemas::required_text("overview_goal", m["overview_goal"].as_str().unwrap_or(""))?;
    let steps = m["steps"].as_array().cloned().unwrap_or_default();
    if steps.is_empty() {
        return Err(py::err(
            "ValueError",
            "document plan requires at least one step",
        ));
    }
    if (steps.len() as i64) > crate::esquemas::MAX_PLAN_STEPS {
        return Err(py::err(
            "ValueError",
            format!(
                "document plan must not exceed {} steps",
                crate::esquemas::MAX_PLAN_STEPS
            ),
        ));
    }
    let mut anterior = -1.0f64;
    for (i, s) in steps.iter().enumerate() {
        if s["id"].as_i64().unwrap_or(0) != i as i64 + 1 {
            return Err(py::err("ValueError", "step ids must be continuous from 1"));
        }
    }
    for s in &steps {
        let mut sm = s.clone().as_object().cloned().unwrap_or_default();
        validar_step(&mut sm)?;
        let start = s["start"].as_f64().unwrap_or(0.0);
        if start < anterior {
            return Err(py::err("ValueError", "plan steps must be time ordered"));
        }
        anterior = start;
    }
    Ok(())
}

pub static DOCUMENT_PLAN: crate::esquemas::Esquema = crate::esquemas::Esquema {
    nome: "DocumentPlan",
    desconhecido_ok: true,
    validar: Some(validar_document_plan),
    campos: &[
        crate::esquemas::Campo {
            nome: "title",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "audience",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "overview_goal",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "steps",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Esquema(&PLAN_STEP)),
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "prerequisites",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "tools",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "safety",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "common_mistakes",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "completion_checks",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
    ],
};

fn validar_draft_step(m: &mut serde_json::Map<String, Value>) -> Result<(), py::PyErr> {
    if m["id"].as_i64().unwrap_or(0) < 1 {
        return Err(py::err("ValueError", "draft step id must be positive"));
    }
    crate::esquemas::required_text("draft step title", m["title"].as_str().unwrap_or(""))?;
    crate::esquemas::required_text(
        "draft step instruction",
        m["instruction"].as_str().unwrap_or(""),
    )?;
    let mut partes: Vec<String> = vec![
        m["title"].as_str().unwrap_or("").to_string(),
        m["instruction"].as_str().unwrap_or("").to_string(),
        m["caption"].as_str().unwrap_or("").to_string(),
    ];
    for d in m["details"].as_array().unwrap_or(&Vec::new()) {
        partes.push(d.as_str().unwrap_or("").to_string());
    }
    let content = partes.join("\n").to_lowercase();
    if content.contains("{{frame") {
        return Err(py::err(
            "ValueError",
            "draft fields must not contain frame placeholders",
        ));
    }
    Ok(())
}

pub static DRAFT_STEP: crate::esquemas::Esquema = crate::esquemas::Esquema {
    nome: "DraftStep",
    desconhecido_ok: true,
    validar: Some(validar_draft_step),
    campos: &[
        crate::esquemas::Campo {
            nome: "id",
            tipo: crate::esquemas::Tipo::Int,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "title",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "instruction",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "details",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "caption",
            tipo: crate::esquemas::Tipo::Str,
            padrao: Some(|| json!("")),
        },
    ],
};

fn validar_document_draft(m: &mut serde_json::Map<String, Value>) -> Result<(), py::PyErr> {
    crate::esquemas::required_text("draft title", m["title"].as_str().unwrap_or(""))?;
    crate::esquemas::required_text("draft overview", m["overview"].as_str().unwrap_or(""))?;
    let steps = m["steps"].as_array().cloned().unwrap_or_default();
    if steps.is_empty() {
        return Err(py::err("ValueError", "draft requires at least one step"));
    }
    for (i, s) in steps.iter().enumerate() {
        if s["id"].as_i64().unwrap_or(0) != i as i64 + 1 {
            return Err(py::err(
                "ValueError",
                "draft step ids must be continuous from 1",
            ));
        }
    }
    Ok(())
}

pub static DOCUMENT_DRAFT: crate::esquemas::Esquema = crate::esquemas::Esquema {
    nome: "DocumentDraft",
    desconhecido_ok: true,
    validar: Some(validar_document_draft),
    campos: &[
        crate::esquemas::Campo {
            nome: "title",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "overview",
            tipo: crate::esquemas::Tipo::Str,
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "steps",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Esquema(&DRAFT_STEP)),
            padrao: None,
        },
        crate::esquemas::Campo {
            nome: "prerequisites",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "tools",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "safety",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "common_mistakes",
            tipo: crate::esquemas::Tipo::Lista(&crate::esquemas::Tipo::Str),
            padrao: Some(|| json!([])),
        },
        crate::esquemas::Campo {
            nome: "closing",
            tipo: crate::esquemas::Tipo::Str,
            padrao: Some(|| json!("")),
        },
    ],
};

pub fn validate_against(
    draft: &serde_json::Map<String, Value>,
    plan: &serde_json::Map<String, Value>,
) -> Result<(), py::PyErr> {
    let mut dm = draft.clone();
    crate::esquemas::validar(&DOCUMENT_DRAFT, &mut dm)?;
    let ds = draft["steps"].as_array().cloned().unwrap_or_default();
    let ps = plan["steps"].as_array().cloned().unwrap_or_default();
    let ids_draft: Vec<i64> = ds.iter().map(|s| s["id"].as_i64().unwrap_or(0)).collect();
    let ids_plan: Vec<i64> = ps.iter().map(|s| s["id"].as_i64().unwrap_or(0)).collect();
    if ids_draft != ids_plan {
        return Err(py::err(
            "ValueError",
            "draft steps must exactly match plan step ids",
        ));
    }
    Ok(())
}

// Porte de schemas.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos. — PARTE 4
static TIPO_FRAME_SELECTION: Tipo = Tipo::Esquema(&FRAME_SELECTION);
static TIPO_STEP_SELECTION: Tipo = Tipo::Esquema(&STEP_SELECTION);
static TIPO_REVIEW_ISSUE: Tipo = Tipo::Esquema(&REVIEW_ISSUE);

fn val_frame_candidate(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    required_text("candidate id", m["id"].as_str().unwrap_or_default())?;
    if m["step_id"].as_i64().unwrap_or(0) < 0 || m["timestamp"].as_f64().unwrap_or(0.0) < 0.0 {
        return Err(py::err(
            "ValueError",
            "candidate step and timestamp must be non-negative",
        ));
    }
    if m["target_ids"].as_array().map_or(true, |a| a.is_empty()) {
        return Err(py::err(
            "ValueError",
            "candidate requires at least one target id",
        ));
    }
    let p = safe_relative_path(&m["path"])?;
    m["path"] = json!(p);
    score(
        m["quality_score"].as_f64().unwrap_or(0.0),
        "candidate quality score",
        1.0,
    )
}

fn val_candidate_review(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    if m["step_id"].as_i64().unwrap_or(0) < 1 {
        return Err(py::err("ValueError", "review step id must be positive"));
    }
    required_text(
        "review target id",
        m["target_id"].as_str().unwrap_or_default(),
    )?;
    score(
        m["relevance"].as_f64().unwrap_or(0.0),
        "candidate relevance",
        1.0,
    )?;
    if !m["selected_id"].is_null() {
        required_text(
            "selected candidate id",
            m["selected_id"].as_str().unwrap_or_default(),
        )?;
    }
    Ok(())
}

fn val_frame_selection(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    if m["step_id"].as_i64().unwrap_or(0) < 1 || m["timestamp"].as_f64().unwrap_or(0.0) < 0.0 {
        return Err(py::err(
            "ValueError",
            "selection requires positive step id and non-negative timestamp",
        ));
    }
    required_text(
        "selection target id",
        m["target_id"].as_str().unwrap_or_default(),
    )?;
    let p = safe_relative_path(&m["frame_path"])?;
    m["frame_path"] = json!(p);
    score(
        m["relevance"].as_f64().unwrap_or(0.0),
        "selection relevance",
        1.0,
    )
}

fn val_step_selection(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    let choices = m["choices"].as_array().cloned().unwrap_or_default();
    if m["step_id"].as_i64().unwrap_or(0) < 1 || choices.len() > 2 {
        return Err(py::err(
            "ValueError",
            "step selection requires a positive id and at most two images",
        ));
    }
    let mut vistos: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut primaries = 0i64;
    for c in &choices {
        let tid = c["target_id"].as_str().unwrap_or_default().to_string();
        if !vistos.insert(tid) {
            return Err(py::err(
                "ValueError",
                "a target may have at most one selected image",
            ));
        }
        if c["role"].as_str() == Some("primary") {
            primaries += 1;
            if primaries > 1 {
                return Err(py::err(
                    "ValueError",
                    "a step may have at most one primary image",
                ));
            }
        }
    }
    let mut escolhidos = choices;
    for c in escolhidos.iter_mut() {
        let mut cm = c.as_object().cloned().unwrap_or_default();
        validar(&FRAME_SELECTION, &mut cm)?;
        *c = Value::Object(cm);
        if c["step_id"].as_i64() != m["step_id"].as_i64() {
            return Err(py::err(
                "ValueError",
                "selection step id does not match its container",
            ));
        }
    }
    m["choices"] = Value::Array(escolhidos);
    for k in m["misses"]
        .as_object()
        .map(|o| o.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default()
    {
        if vistos.contains(&k) {
            return Err(py::err(
                "ValueError",
                "a target cannot be both selected and missed",
            ));
        }
    }
    Ok(())
}

fn val_candidate_trial(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    if m["step_id"].as_i64().unwrap_or(0) < 0 || m["timestamp"].as_f64().unwrap_or(0.0) < 0.0 {
        return Err(py::err(
            "ValueError",
            "trial step and timestamp must be non-negative",
        ));
    }
    let p = safe_relative_path(&m["path"])?;
    m["path"] = json!(p);
    score(
        m["quality_score"].as_f64().unwrap_or(0.0),
        "trial quality score",
        1.0,
    )?;
    required_text("trial outcome", m["outcome"].as_str().unwrap_or_default())
}

fn val_audit_report(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    let cs = [
        m["step_count"].as_i64().unwrap_or(0),
        m["image_count"].as_i64().unwrap_or(0),
        m["page_count"].as_i64().unwrap_or(0),
    ];
    if cs.iter().any(|&c| c < 0) {
        return Err(py::err("ValueError", "audit counts must be non-negative"));
    }
    score(m["coverage"].as_f64().unwrap_or(0.0), "audit coverage", 1.0)
}

fn val_review_issue(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    for nome in ["dimension", "location", "description"] {
        required_text(nome, m[nome].as_str().unwrap_or_default())?;
    }
    Ok(())
}

fn val_review_report(m: &mut Map<String, Value>) -> Result<(), py::PyErr> {
    score(m["overall"].as_f64().unwrap_or(0.0), "review overall", 10.0)?;
    if let Some(scores) = m["scores"].as_object() {
        for (nome, valor) in scores {
            required_text("review score name", nome)?;
            score(
                valor.as_f64().unwrap_or(0.0),
                &format!("review score {}", nome),
                10.0,
            )?;
        }
    }
    Ok(())
}

pub static FRAME_CANDIDATE: Esquema = Esquema {
    nome: "FrameCandidate",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "id",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "step_id",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "target_ids",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: None,
        },
        Campo {
            nome: "timestamp",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "path",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "round_name",
            tipo: Tipo::Literal(&[Lit::S("R0"), Lit::S("R1"), Lit::S("R2")]),
            padrao: None,
        },
        Campo {
            nome: "quality_score",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "reject_reasons",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| json!([])),
        },
    ],
    validar: Some(val_frame_candidate),
};

pub static CANDIDATE_REVIEW: Esquema = Esquema {
    nome: "CandidateReview",
    desconhecido_ok: true,
    campos: &[
        Campo {
            nome: "step_id",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "target_id",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "selected_id",
            tipo: Tipo::Uniao(&[Tipo::Str, Tipo::Nada]),
            padrao: None,
        },
        Campo {
            nome: "relevance",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "reason",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "caption",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "ranked_ids",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| json!([])),
        },
    ],
    validar: Some(val_candidate_review),
};

pub static FRAME_SELECTION: Esquema = Esquema {
    nome: "FrameSelection",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "step_id",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "target_id",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "role",
            tipo: Tipo::Literal(&[Lit::S("primary"), Lit::S("supporting")]),
            padrao: None,
        },
        Campo {
            nome: "frame_path",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "timestamp",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "relevance",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "reason",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "round_name",
            tipo: Tipo::Literal(&[Lit::S("R0"), Lit::S("R1"), Lit::S("R2")]),
            padrao: None,
        },
        Campo {
            nome: "caption",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "candidate_id",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
    ],
    validar: Some(val_frame_selection),
};

pub static STEP_SELECTION: Esquema = Esquema {
    nome: "StepSelection",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "step_id",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "choices",
            tipo: Tipo::Lista(&TIPO_FRAME_SELECTION),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "misses",
            tipo: Tipo::Dict(&Tipo::Str, &Tipo::Str),
            padrao: Some(|| json!({})),
        },
    ],
    validar: Some(val_step_selection),
};

pub static CANDIDATE_TRIAL: Esquema = Esquema {
    nome: "CandidateTrial",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "step_id",
            tipo: Tipo::Int,
            padrao: None,
        },
        Campo {
            nome: "candidate_id",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "timestamp",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "path",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "round_name",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "outcome",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "quality_score",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "target_id",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "reject_reasons",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| json!([])),
        },
    ],
    validar: Some(val_candidate_trial),
};

pub static SELECTION_RESULT: Esquema = Esquema {
    nome: "SelectionResult",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "selections",
            tipo: Tipo::Lista(&TIPO_STEP_SELECTION),
            padrao: None,
        },
        Campo {
            nome: "tried",
            tipo: Tipo::Lista(&Tipo::Esquema(&CANDIDATE_TRIAL)),
            padrao: None,
        },
    ],
    validar: None,
};

pub static AUDIT_REPORT: Esquema = Esquema {
    nome: "AuditReport",
    desconhecido_ok: false,
    campos: &[
        Campo {
            nome: "passed",
            tipo: Tipo::Bool,
            padrao: None,
        },
        Campo {
            nome: "input_hash_matches",
            tipo: Tipo::Bool,
            padrao: None,
        },
        Campo {
            nome: "unresolved_placeholders",
            tipo: Tipo::Bool,
            padrao: None,
        },
        Campo {
            nome: "missing_placeholder_ids",
            tipo: Tipo::Lista(&Tipo::Int),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "blank_pages",
            tipo: Tipo::Lista(&Tipo::Int),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "edge_warnings",
            tipo: Tipo::Lista(&Tipo::Str),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "duplicate_pairs",
            tipo: Tipo::Lista(&Tipo::Lista(&Tipo::Int)),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "missing_required_steps",
            tipo: Tipo::Lista(&Tipo::Int),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "step_count",
            tipo: Tipo::Int,
            padrao: Some(|| json!(0)),
        },
        Campo {
            nome: "image_count",
            tipo: Tipo::Int,
            padrao: Some(|| json!(0)),
        },
        Campo {
            nome: "page_count",
            tipo: Tipo::Int,
            padrao: Some(|| json!(0)),
        },
        Campo {
            nome: "coverage",
            tipo: Tipo::Float,
            padrao: Some(|| py::saida_float(0.0)),
        },
    ],
    validar: Some(val_audit_report),
};

pub static REVIEW_ISSUE: Esquema = Esquema {
    nome: "ReviewIssue",
    desconhecido_ok: true,
    campos: &[
        Campo {
            nome: "dimension",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "severity",
            tipo: Tipo::Literal(&[Lit::S("low"), Lit::S("medium"), Lit::S("high")]),
            padrao: None,
        },
        Campo {
            nome: "location",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "description",
            tipo: Tipo::Str,
            padrao: None,
        },
        Campo {
            nome: "suggestion",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
    ],
    validar: Some(val_review_issue),
};

pub static REVIEW_REPORT: Esquema = Esquema {
    nome: "ReviewReport",
    desconhecido_ok: true,
    campos: &[
        Campo {
            nome: "verdict",
            tipo: Tipo::Literal(&[Lit::S("pass"), Lit::S("repair"), Lit::S("best_effort")]),
            padrao: None,
        },
        Campo {
            nome: "overall",
            tipo: Tipo::Float,
            padrao: None,
        },
        Campo {
            nome: "scores",
            tipo: Tipo::Dict(&Tipo::Str, &Tipo::Float),
            padrao: None,
        },
        Campo {
            nome: "issues",
            tipo: Tipo::Lista(&TIPO_REVIEW_ISSUE),
            padrao: Some(|| json!([])),
        },
        Campo {
            nome: "summary",
            tipo: Tipo::Str,
            padrao: Some(|| json!("")),
        },
        Campo {
            nome: "available",
            tipo: Tipo::Bool,
            padrao: Some(|| json!(true)),
        },
    ],
    validar: Some(val_review_report),
};

pub fn por_nome(nome: &str) -> Option<&'static Esquema> {
    match nome {
        "ProbeResult" => Some(&PROBE_RESULT),
        "TranscriptSegment" => Some(&TRANSCRIPT_SEGMENT),
        "Transcript" => Some(&TRANSCRIPT),
        "TimedEvent" => Some(&TIMED_EVENT),
        "VideoUnderstanding" => Some(&VIDEO_UNDERSTANDING),
        "VisualTarget" => Some(&VISUAL_TARGET),
        "PlanStep" => Some(&PLAN_STEP),
        "DocumentPlan" => Some(&DOCUMENT_PLAN),
        "DraftStep" => Some(&DRAFT_STEP),
        "DocumentDraft" => Some(&DOCUMENT_DRAFT),
        "FrameCandidate" => Some(&FRAME_CANDIDATE),
        "CandidateReview" => Some(&CANDIDATE_REVIEW),
        "FrameSelection" => Some(&FRAME_SELECTION),
        "StepSelection" => Some(&STEP_SELECTION),
        "CandidateTrial" => Some(&CANDIDATE_TRIAL),
        "SelectionResult" => Some(&SELECTION_RESULT),
        "AuditReport" => Some(&AUDIT_REPORT),
        "ReviewIssue" => Some(&REVIEW_ISSUE),
        "ReviewReport" => Some(&REVIEW_REPORT),
        _ => None,
    }
}
