//! Plugin `qwen-mm-video2note` (F39.109, lote 8): porte em Rust das partes puras do
//! omni-video2note de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615; ver NOTICE.md). Este
//! arquivo foi modificado: reescrito em Rust para o zylos. Entrada `{"funcao": ..., ...}`, saída
//! `{"resultado": ...}`; a equivalência com o Python original é conferida pelo portão do
//! zylos-assimilator. Rede (modelo Omni), ffmpeg, Pillow e disco ficam no zylos.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

mod casefold;
mod difflib;
mod esquemas;
mod gateway;
mod nota;
#[path = "../../comum/py.rs"]
mod py;
mod tempos;

use serde_json::{json, Map, Value};

struct Plugin;

fn campo<'a>(d: &'a Map<String, Value>, k: &str) -> Result<&'a Value, py::PyErr> {
    d.get(k)
        .ok_or_else(|| py::err("EntradaInvalidaError", format!("falta {k}")))
}

fn texto<'a>(d: &'a Map<String, Value>, k: &str) -> Result<&'a str, py::PyErr> {
    campo(d, k)?
        .as_str()
        .ok_or_else(|| py::err("EntradaInvalidaError", format!("{k} precisa ser texto")))
}

fn numero(d: &Map<String, Value>, k: &str) -> Result<f64, py::PyErr> {
    let v = campo(d, k)?;
    if !py::e_num(v) {
        return Err(py::err(
            "EntradaInvalidaError",
            format!("{k} precisa ser número"),
        ));
    }
    py::como_f64(v)
        .ok_or_else(|| py::err("EntradaInvalidaError", format!("{k} precisa ser número")))
}

fn inteiro(d: &Map<String, Value>, k: &str) -> Result<i64, py::PyErr> {
    let v = campo(d, k)?;
    match v.as_i64() {
        Some(i) if py::e_int(v) => Ok(i),
        _ => Err(py::err(
            "EntradaInvalidaError",
            format!("{k} precisa ser inteiro"),
        )),
    }
}

fn esquema(d: &Map<String, Value>) -> Result<&'static esquemas::Esquema, py::PyErr> {
    let nome = texto(d, "schema")?;
    esquemas::por_nome(nome).ok_or_else(|| {
        py::err(
            "EntradaInvalidaError",
            format!("schema desconhecido: {nome}"),
        )
    })
}

fn floats(v: Vec<f64>) -> Value {
    Value::Array(v.into_iter().map(py::saida_float).collect())
}

fn lista_f64(v: &Value) -> Result<Vec<f64>, py::PyErr> {
    match v {
        Value::Array(a) => a
            .iter()
            .map(|x| {
                py::como_f64(x).ok_or_else(|| {
                    py::err(
                        "TypeError",
                        format!(
                            "unsupported operand type(s) for -: '{}' and 'float'",
                            py::nome_tipo(x)
                        ),
                    )
                })
            })
            .collect(),
        outro => Err(py::err(
            "TypeError",
            format!("'{}' object is not iterable", py::nome_tipo(outro)),
        )),
    }
}

fn rodar(d: &Map<String, Value>) -> Result<Value, py::PyErr> {
    let f = d.get("funcao").and_then(Value::as_str).unwrap_or("");
    Ok(match f {
        "plain_evidence" => json!(nota::plain_evidence(texto(d, "text")?)),
        "recover_json_object" => Value::Object(nota::recover_json_object(texto(d, "text")?)?),
        "json_payload" => gateway::json_payload(texto(d, "text")?)?,
        "normalize_understanding" => Value::Object(nota::normalize_understanding(
            campo(d, "raw")?,
            numero(d, "duration")?,
            texto(d, "language")?,
        )?),
        "build_document" => {
            let und = esquemas::parse(&esquemas::VIDEO_UNDERSTANDING, campo(d, "understanding")?)?;
            let title = match d.get("title") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.as_str()),
                Some(_) => return Err(py::err("EntradaInvalidaError", "title precisa ser texto")),
            };
            let (plan, draft) = nota::build_document(
                campo(d, "raw")?,
                &und,
                numero(d, "duration")?,
                inteiro(d, "max_steps")?,
                title,
            )?;
            json!([plan, draft])
        }
        "coerce_score" => gateway::coerce_score(campo(d, "value")?, numero(d, "maximum")?),
        "normalize_schema_payload" => {
            let e = esquema(d)?;
            gateway::normalize_schema_payload(e.nome, campo(d, "raw")?)?
        }
        "normalize_understanding_payload" => {
            gateway::normalize_understanding_payload(campo(d, "raw")?)?
        }
        "clean_fact" => json!(gateway::clean_fact(texto(d, "value")?)),
        "unique_text" => {
            let v = match campo(d, "values")? {
                Value::Array(a) if a.iter().all(Value::is_string) => a
                    .iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect::<Vec<_>>(),
                _ => {
                    return Err(py::err(
                        "EntradaInvalidaError",
                        "values precisa ser lista de textos",
                    ))
                }
            };
            json!(gateway::unique_text(&v))
        }
        "deduplicate_events" => {
            let Value::Array(ev) = campo(d, "events")? else {
                return Err(py::err("EntradaInvalidaError", "events precisa ser lista"));
            };
            let mut lista = Vec::new();
            for e in ev {
                lista.push(esquemas::parse(&esquemas::TIMED_EVENT, e)?);
            }
            Value::Array(
                gateway::deduplicate_events(lista)?
                    .into_iter()
                    .map(Value::Object)
                    .collect(),
            )
        }
        "validar" => {
            let e = esquema(d)?;
            let m = esquemas::parse(e, campo(d, "raw")?)?;
            Value::Object(esquemas::to_dict(e, &m)?)
        }
        "rate" => py::saida_float(tempos::rate(campo(d, "value")?)?),
        "bounded_time" => py::saida_float(tempos::bounded_time(
            numero(d, "timestamp")?,
            numero(d, "duration")?,
        )?),
        "uniform_anchor_times" => floats(tempos::uniform_anchor_times(
            numero(d, "duration")?,
            inteiro(d, "count")?,
        )?),
        "step_window" => {
            let padding = if d.contains_key("padding") {
                numero(d, "padding")?
            } else {
                2.0
            };
            let (a, b) = tempos::step_window(
                numero(d, "start")?,
                numero(d, "end")?,
                numero(d, "duration")?,
                padding,
            )?;
            json!([py::saida_float(a), py::saida_float(b)])
        }
        "sample_window_times" => floats(tempos::sample_window_times(
            numero(d, "start")?,
            numero(d, "end")?,
            numero(d, "duration")?,
            numero(d, "step")?,
            inteiro(d, "limit")?,
        )?),
        "fine_sample_times" => floats(tempos::fine_sample_times(
            numero(d, "center")?,
            numero(d, "duration")?,
            numero(d, "radius")?,
            numero(d, "step")?,
            inteiro(d, "limit")?,
        )?),
        "candidate_times_r1" => floats(tempos::candidate_times_r1(
            numero(d, "start")?,
            numero(d, "end")?,
            numero(d, "duration")?,
            numero(d, "padding")?,
            numero(d, "dense_step")?,
            inteiro(d, "limit")?,
        )?),
        "candidate_times_r2" => floats(tempos::candidate_times_r2(
            numero(d, "center")?,
            numero(d, "duration")?,
            numero(d, "radius")?,
            numero(d, "fine_step")?,
            inteiro(d, "limit")?,
        )?),
        "hamming_distance" => json!(tempos::hamming_distance(
            texto(d, "left")?,
            texto(d, "right")?
        )?),
        "histogram_similarity" => py::saida_float(tempos::histogram_similarity(
            campo(d, "left")?,
            campo(d, "right")?,
        )?),
        "entropy" => {
            let Value::Array(v) = campo(d, "values")? else {
                return Err(py::err("TypeError", "object of type 'int' has no len()"));
            };
            py::saida_float(tempos::entropy(v)?)
        }
        "are_near_duplicates" => {
            const QM: [&str; 13] = [
                "width",
                "height",
                "brightness",
                "contrast",
                "dark_clip",
                "bright_clip",
                "laplacian_variance",
                "edge_density",
                "entropy",
                "score",
                "reject_reasons",
                "dhash",
                "histogram",
            ];
            let metricas = |k: &str| -> Result<Map<String, Value>, py::PyErr> {
                match campo(d, k)? {
                    Value::Object(m) => {
                        if let Some(extra) = m.keys().find(|kk| !QM.contains(&kk.as_str())) {
                            return Err(py::err("TypeError", format!("QualityMetrics.__init__() got an unexpected keyword argument '{}'", extra)));
                        }
                        let faltam: Vec<&str> =
                            QM.iter().copied().filter(|f| !m.contains_key(*f)).collect();
                        let n = faltam.len();
                        if n > 0 {
                            let lista = match n {
                                1 => format!("'{}'", faltam[0]),
                                2 => format!("'{}' and '{}'", faltam[0], faltam[1]),
                                _ => faltam
                                    .iter()
                                    .enumerate()
                                    .map(|(i, f)| {
                                        if i + 1 == n {
                                            format!("and '{}'", f)
                                        } else {
                                            format!("'{}',", f)
                                        }
                                    })
                                    .collect::<Vec<String>>()
                                    .join(" "),
                            };
                            return Err(py::err("TypeError", format!("QualityMetrics.__init__() missing {} required positional argument{}: {}", n, if n == 1 { "" } else { "s" }, lista)));
                        }
                        Ok(m.clone())
                    }
                    _ => Err(py::err(
                        "EntradaInvalidaError",
                        "m\u{e9}tricas precisam ser objeto",
                    )),
                }
            };
            let hd = if d.contains_key("hash_distance") {
                inteiro(d, "hash_distance")?
            } else {
                6
            };
            let ht = if d.contains_key("histogram_threshold") {
                numero(d, "histogram_threshold")?
            } else {
                0.94
            };
            json!(tempos::are_near_duplicates(
                &metricas("left")?,
                &metricas("right")?,
                hd,
                ht
            )?)
        }
        "has_cjk" => json!(tempos::has_cjk(texto(d, "text")?)),
        "section_labels" => Value::Object(tempos::section_labels(texto(d, "language")?)),
        "all_text" => {
            let draft = esquemas::parse(&esquemas::DOCUMENT_DRAFT, campo(d, "draft")?)?;
            json!(tempos::all_text(&draft))
        }
        _ => {
            return Err(py::err(
                "FuncaoDesconhecidaError",
                format!(
                    "função desconhecida: {}",
                    d.get("funcao")
                        .map(py::repr_valor)
                        .unwrap_or_else(|| "None".into())
                ),
            ))
        }
    })
}

impl Guest for Plugin {
    fn chamar(entrada: String) -> Result<String, Erro> {
        let v: Value = serde_json::from_str(&entrada).map_err(|e| Erro {
            tipo: "JSONDecodeError".into(),
            mensagem: e.to_string(),
        })?;
        let Value::Object(d) = v else {
            return Err(Erro {
                tipo: "EntradaInvalidaError".into(),
                mensagem: "a entrada precisa ser um objeto".into(),
            });
        };
        rodar(&d)
            .map(|r| json!({ "resultado": r }).to_string())
            .map_err(|e| Erro {
                tipo: e.tipo,
                mensagem: e.mensagem,
            })
    }
}

export!(Plugin);
