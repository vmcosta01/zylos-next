//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::*;
use serde_json::{json, Map, Value};

use crate::midia_aux::*;

pub fn media_info(d: &Map<String, Value>) -> Result<Value, PyErr> {
    // Validação do adaptador
    let path_val = d.get("path");
    if !matches!(path_val, Some(Value::String(_))) {
        return Err(err("EntradaInvalidaError", "path precisa ser texto"));
    }
    let path = path_val.unwrap().as_str().unwrap();

    let erro_probe = d.get("erro_probe");
    if let Some(e) = erro_probe {
        if !e.is_string() {
            return Err(err("EntradaInvalidaError", "erro_probe precisa ser texto"));
        }
    }

    let probe = d.get("probe");
    if erro_probe.is_none() {
        if !matches!(probe, Some(Value::Object(_))) {
            return Err(err("EntradaInvalidaError", "probe precisa ser objeto"));
        }
    }

    let raw_val = d.get("raw").cloned().unwrap_or(Value::Bool(false));
    if !raw_val.is_boolean() {
        return Err(err("EntradaInvalidaError", "raw precisa ser true ou false"));
    }
    let raw = raw_val.as_bool().unwrap();

    // require_file
    if path.is_empty() {
        return Ok(json!([{"type": "text", "text": "Error: file not found: "}]));
    }

    // probe_media
    let probe_obj = if let Some(e) = erro_probe {
        let msg = e.as_str().unwrap();
        return Ok(json!([{"type": "text", "text": format!("Error: {}", msg)}]));
    } else {
        probe.unwrap().as_object().unwrap()
    };

    let fmt = match probe_obj.get("format") {
        Some(Value::Object(m)) => m,
        _ => &Map::new(),
    };
    let streams = match probe_obj.get("streams") {
        Some(Value::Array(a)) => a.as_slice(),
        _ => &[],
    };
    let chapters = match probe_obj.get("chapters") {
        Some(Value::Array(a)) => a.as_slice(),
        _ => &[],
    };

    let mut duration = num(fmt.get("duration"));
    if duration <= 0.0 {
        let mut max_dur = 0.0_f64;
        for s in streams {
            let sd = num(s.get("duration"));
            if sd > max_dur {
                max_dur = sd;
            }
        }
        duration = max_dur;
    }

    let mut container_parts: Vec<String> = Vec::new();
    container_parts.push(
        fmt.get("format_name")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string(),
    );
    container_parts.push(fmt_duration(duration)?);
    if let Some(sz) = fmt_size(fmt.get("size")) {
        container_parts.push(sz);
    }
    if let Some(br) = fmt_bitrate(fmt.get("bit_rate")) {
        container_parts.push(format!("overall {}", br));
    }
    let start = num(fmt.get("start_time"));
    if start.abs() > 0.01 {
        container_parts.push(format!("start_time {}s", fmt_f(start, 2)));
    }
    container_parts.push(format!("{} stream(s)", streams.len()));

    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("Media: {}", path));
    lines.push(format!("Container: {}", container_parts.join(" | ")));

    let ftags = match fmt.get("tags") {
        Some(Value::Object(m)) => m,
        _ => &Map::new(),
    };
    let mut tag_bits: Vec<String> = Vec::new();
    for k in ["title", "encoder", "creation_time"] {
        if let Some(v) = ftags.get(k) {
            if verdadeiro(v) {
                tag_bits.push(format!("{}={}", k, repr_valor(v)));
            }
        }
    }
    if !tag_bits.is_empty() {
        lines.push(format!("Tags: {}", tag_bits.join(", ")));
    }

    lines.push(String::new());

    for s in streams {
        let ctype_val = s.get("codec_type").cloned().unwrap_or(Value::String("?".into()));
        let ctype_str = str_valor(&ctype_val);
        let ctype_cap = capitalize(&ctype_str);

        let desc = match ctype_str.as_str() {
            "video" => describe_video(s, duration)?,
            "audio" => describe_audio(s)?,
            _ => describe_other(s)?,
        };

        let idx = s
            .get("index")
            .map(|v| str_valor(v))
            .unwrap_or_else(|| "?".to_string());
        lines.push(format!("{} stream #{}: {}", ctype_cap, idx, desc));
    }

    let has_audio = streams
        .iter()
        .any(|s| s.get("codec_type").and_then(|v| v.as_str()) == Some("audio"));
    if !has_audio {
        lines.push("Audio: none (no audio stream)".to_string());
    }

    if !chapters.is_empty() {
        lines.push(format!("Chapters ({}):", chapters.len()));
        for ch in chapters {
            let st = num(ch.get("start_time"));
            let et = num(ch.get("end_time"));
            let title = ch
                .get("tags")
                .and_then(|t| t.get("title"))
                .and_then(|t| t.as_str())
                .unwrap_or("");
            let line = format!(
                "  [{}s – {}s] {}",
                fmt_f(st, 1),
                fmt_f(et, 1),
                title
            );
            lines.push(line.trim_end().to_string());
        }
    }

    let text_content = lines.join("\n");
    let mut result: Vec<Value> = vec![json!({"type": "text", "text": text_content})];

    if raw {
        let raw_json = dump_probe_json(probe_obj);
        let raw_text = format!("Raw ffprobe JSON:\n{}", raw_json);
        result.push(json!({"type": "text", "text": raw_text}));
    }

    Ok(Value::Array(result))
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => {
            let upper: String = c.to_uppercase().collect();
            let lower: String = chars.flat_map(|ch| ch.to_lowercase()).collect();
            format!("{}{}", upper, lower)
        }
    }
}

fn describe_video(s: &Value, fallback_duration: f64) -> Result<String, PyErr> {
    let codec = s
        .get("codec_name")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let mut codec_str = codec.to_string();
    if let Some(profile) = s.get("profile").and_then(|v| v.as_str()) {
        if !profile.is_empty() {
            codec_str = format!("{} ({})", codec_str, profile);
        }
    }

    let w = s
        .get("width")
        .map(|v| str_valor(v))
        .unwrap_or_else(|| "0".to_string());
    let h = s
        .get("height")
        .map(|v| str_valor(v))
        .unwrap_or_else(|| "0".to_string());
    let mut res = format!("{}x{}", w, h);

    if let Some(dar) = s.get("display_aspect_ratio").and_then(|v| v.as_str()) {
        if !dar.is_empty() && dar != "0:1" && dar != "N/A" {
            res = format!("{} [DAR {}]", res, dar);
        }
    }

    let mut parts: Vec<String> = vec![codec_str, res];

    if let Some(pf) = s.get("pix_fmt").and_then(|v| v.as_str()) {
        if !pf.is_empty() {
            parts.push(pf.to_string());
        }
    }

    let r_fps = parse_rate(s.get("r_frame_rate"));
    let avg_fps = parse_rate(s.get("avg_frame_rate"));

    if avg_fps > 0.0 && r_fps > 0.0 && (avg_fps - r_fps).abs() > 0.01 {
        parts.push(format!(
            "{} fps (avg {} — possibly VFR)",
            fmt_f(r_fps, 2),
            fmt_f(avg_fps, 2)
        ));
    } else if r_fps > 0.0 || avg_fps > 0.0 {
        let fps = if avg_fps > 0.0 { avg_fps } else { r_fps };
        parts.push(format!("{} fps", fmt_f(fps, 2)));
    }

    if let Some(br) = stream_bitrate(s)? {
        parts.push(br);
    }

    let nb_frames_raw = num(s.get("nb_frames"));
    let nb_frames = nb_frames_raw as i128;
    let dur = {
        let d = num(s.get("duration"));
        if d > 0.0 { d } else { fallback_duration }
    };
    let fps = if avg_fps > 0.0 { avg_fps } else { r_fps };

    if nb_frames > 0 {
        parts.push(format!("{} frames", nb_frames));
    } else if dur > 0.0 && fps > 0.0 {
        let est = (dur * fps) as i128;
        parts.push(format!("~{} frames", est));
    }

    if let Some(rot) = rotation(s)? {
        parts.push(format!("rotation {}°", rot));
    }

    if let Some(cs) = s.get("color_space").and_then(|v| v.as_str()) {
        if cs != "unknown" && !cs.is_empty() {
            parts.push(format!("color {}", cs));
        }
    }

    let tail = stream_tail(s)?;
    Ok(format!("{}{}", parts.join(", "), tail))
}

fn describe_audio(s: &Value) -> Result<String, PyErr> {
    let codec = s
        .get("codec_name")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let mut codec_str = codec.to_string();
    if let Some(profile) = s.get("profile").and_then(|v| v.as_str()) {
        if !profile.is_empty() {
            codec_str = format!("{} ({})", codec_str, profile);
        }
    }

    let mut parts: Vec<String> = vec![codec_str];

    let sr = num(s.get("sample_rate"));
    if sr > 0.0 {
        parts.push(format!("{} Hz", sr as i128));
    }

    let channels = num(s.get("channels")) as i128;
    if channels > 0 {
        if let Some(layout) = s.get("channel_layout").and_then(|v| v.as_str()) {
            if !layout.is_empty() {
                parts.push(format!("{} ch ({})", channels, layout));
            } else {
                parts.push(format!("{} ch", channels));
            }
        } else {
            parts.push(format!("{} ch", channels));
        }
    }

    if let Some(sf) = s.get("sample_fmt").and_then(|v| v.as_str()) {
        if !sf.is_empty() {
            parts.push(sf.to_string());
        }
    }

    if let Some(br) = stream_bitrate(s)? {
        parts.push(br);
    }

    let dur = num(s.get("duration"));
    if dur > 0.0 {
        parts.push(fmt_duration(dur)?);
    }

    let tail = stream_tail(s)?;
    Ok(format!("{}{}", parts.join(", "), tail))
}

fn describe_other(s: &Value) -> Result<String, PyErr> {
    let name = s
        .get("codec_name")
        .and_then(|v| v.as_str())
        .or_else(|| s.get("codec_type").and_then(|v| v.as_str()))
        .unwrap_or("?");
    let tail = stream_tail(s)?;
    Ok(format!("{}{}", name, tail))
}

fn dump_probe_json(obj: &Map<String, Value>) -> String {
    let mut out = String::from("{\n");
    let entries: Vec<_> = obj.iter().collect();
    for (i, (k, v)) in entries.iter().enumerate() {
        out.push_str(&format!("  {}: {}", json_str(k), format_value(v, 1)));
        if i < entries.len() - 1 {
            out.push(',');
        }
        out.push('\n');
    }
    out.push('}');
    out
}

fn format_value(v: &Value, indent: usize) -> String {
    let pad = "  ".repeat(indent);
    let pad_inner = "  ".repeat(indent + 1);
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                repr_float(f)
            } else {
                n.to_string()
            }
        }
        Value::String(s) => json_str(s),
        Value::Array(arr) => {
            if arr.is_empty() {
                "[]".to_string()
            } else {
                let mut s = String::from("[\n");
                for (i, item) in arr.iter().enumerate() {
                    s.push_str(&pad_inner);
                    s.push_str(&format_value(item, indent + 1));
                    if i < arr.len() - 1 {
                        s.push(',');
                    }
                    s.push('\n');
                }
                s.push_str(&pad);
                s.push(']');
                s
            }
        }
        Value::Object(map) => {
            if map.is_empty() {
                "{}".to_string()
            } else {
                let mut s = String::from("{\n");
                let entries: Vec<_> = map.iter().collect();
                for (i, (k, val)) in entries.iter().enumerate() {
                    s.push_str(&pad_inner);
                    s.push_str(&format!(
                        "{}: {}",
                        json_str(k),
                        format_value(val, indent + 1)
                    ));
                    if i < entries.len() - 1 {
                        s.push(',');
                    }
                    s.push('\n');
                }
                s.push_str(&pad);
                s.push('}');
                s
            }
        }
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            // json.dumps(ensure_ascii=False) só escapa os de controle abaixo de 0x20
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
