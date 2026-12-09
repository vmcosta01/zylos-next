//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::dist::*;
use crate::py::*;
use serde_json::{json, Map, Value};

const FRAME_W: i64 = 1920;
const FRAME_H: i64 = 1080;
const TOL: f64 = 8.0;

fn tipo_py(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                "int"
            } else {
                "float"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// r.get(chave, padrao): devolve o valor ou o padrão.
fn py_get(r: &Map<String, Value>, chave: &str, padrao: Value) -> Value {
    r.get(chave).cloned().unwrap_or(padrao)
}

/// `x > TOL` do Python, com TypeError quando x não é numérico.
fn maior_que_tol(v: &Value) -> Result<bool, PyErr> {
    match v {
        Value::Bool(b) => Ok(if *b { 1.0 > TOL } else { 0.0 > TOL }),
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(0.0);
            Ok(x > TOL)
        }
        other => Err(err(
            "TypeError",
            &format!(
                "'>' not supported between instances of '{}' and 'int'",
                tipo_py(other)
            ),
        )),
    }
}

fn get_obj<'a>(v: &'a Value, ctx: &str) -> Result<&'a Map<String, Value>, PyErr> {
    match v {
        Value::Object(m) => Ok(m),
        other => Err(err(
            "AttributeError",
            &format!(
                "'{}' object has no attribute 'get' (em {})",
                tipo_py(other),
                ctx
            ),
        )),
    }
}

pub fn check_scene_fit(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let mut saida = String::new();
    let dist = Dist::de(d)?;

    // comp = dist / "compositions"
    let comp_existe = dist.e_pasta("compositions");
    if !comp_existe {
        saida.push_str(&format!(
            "OK: no compositions/ under {} \u{2014} nothing to fit-check.\n",
            mostrar("")
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let htmls = dist.glob("compositions/*.html");
    if htmls.is_empty() {
        saida.push_str(&format!(
            "OK: no scene HTML under {}.\n",
            mostrar("compositions")
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let chrome = verdadeiro(&json!(d.get("chrome").cloned().unwrap_or(json!(true))));
    let _ = FRAME_W;
    let _ = FRAME_H;
    if !chrome {
        saida.push_str(
            "NOTE: check_scene_fit skipped \u{2014} Chrome not found (set PUPPETEER_EXECUTABLE_PATH / set it in ~/.qwen-mm-plugins/config). Overflow NOT measured.\n",
        );
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    // build_node_env() não tem efeito; subprocess.run via driver.
    let (stdout_v, stderr) = match crate::driver::rodar_driver(d) {
        Ok(v) => v,
        Err(e) => {
            saida.push_str(&format!(
                "NOTE: check_scene_fit skipped \u{2014} could not run node driver: {}\n",
                e.mensagem
            ));
            return Ok(json!({"saida": saida, "codigo": 0}));
        }
    };

    // out = proc.stdout.strip().splitlines()
    let stdout = match &stdout_v {
        Value::String(s) => s.clone(),
        _ => {
            return Err(err(
                "AttributeError",
                "'NoneType' object has no attribute 'strip'",
            ))
        }
    };

    let payload = match crate::driver::achar_payload(&stdout) {
        Some(p) => p,
        None => {
            let s = stderr.as_str();
            let total = s.chars().count();
            let tail: String = if total > 300 {
                s.chars().skip(total - 300).collect()
            } else {
                s.to_string()
            };
            saida.push_str(&format!(
                "NOTE: check_scene_fit skipped \u{2014} no measurement output. stderr: {}\n",
                tail
            ));
            return Ok(json!({"saida": saida, "codigo": 0}));
        }
    };

    let payload_obj = match &payload {
        Value::Object(m) => m,
        other => {
            return Err(err(
                "AttributeError",
                &format!("'{}' object has no attribute 'get'", tipo_py(other)),
            ))
        }
    };

    if verdadeiro(payload_obj.get("__skip__").unwrap_or(&Value::Null)) {
        let skip = str_valor(payload_obj.get("__skip__").unwrap_or(&Value::Null));
        saida.push_str(&format!(
            "NOTE: check_scene_fit skipped \u{2014} {}\n",
            skip
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let results = py_get(payload_obj, "results", Value::Array(vec![]));

    let mut fails: Vec<String> = Vec::new();
    let mut n_ok: i64 = 0;

    match &results {
        Value::Array(items) => {
            for r in items {
                if processa_item(r, &mut n_ok, &mut fails)? {
                    continue;
                }
            }
        }
        Value::String(s) => {
            for r in s.chars() {
                let _ = r;
                return Err(err("AttributeError", "'str' object has no attribute 'get'"));
            }
        }
        // iterar um dict dá as chaves (str): `r.get` falha no primeiro.
        Value::Object(m) if !m.is_empty() => {
            return Err(err("AttributeError", "'str' object has no attribute 'get'"));
        }
        Value::Object(_) => {}
        other => {
            return Err(err(
                "TypeError",
                &format!("'{}' object is not iterable", tipo_py(other)),
            ))
        }
    }

    if !fails.is_empty() {
        saida.push_str("FAIL: \u{573a}\u{666f}\u{5185}\u{5bb9}\u{6ea2}\u{51fa} 1920\u{00d7}1080 \u{753b}\u{9762}\u{88ab}\u{88c1}\u{5207}:\n");
        for f in &fails {
            saida.push_str("  - ");
            saida.push_str(f);
            saida.push('\n');
        }
        saida.push_str("\nFIX: \u{4e00}\u{5c4f}\u{53ea}\u{653e}\u{4e00}\u{4ef6}\u{4e8b}(one concept per scene)\u{3002}\u{628a}\u{8fc7}\u{9ad8}\u{7684}\u{5185}\u{5bb9}\u{62c6}\u{6210}\u{591a}\u{4e2a}\u{573a}\u{666f}\u{ff0c}\u{6216}\u{7f29}\u{5c0f}\u{5b57}\u{53f7}/\u{9762}\u{677f}\u{3001}\u{6539}\u{7528}\u{66f4}\u{7d27}\u{51d1}\u{5e03}\u{5c40}\u{ff0c}\u{4f7f}\u{5185}\u{5bb9}\u{6574}\u{4f53}\u{9ad8}\u{5ea6} \u{2264} \u{53ef}\u{7528}\u{9ad8}\u{5ea6}(\u{2248}1080 \u{2212} \u{9876}\u{90e8}padding \u{2212} \u{5e95}\u{90e8}\u{5b57}\u{5e55}\u{5b89}\u{5168}\u{533a}180px \u{2248} 860px)\u{ff1b}\u{4e5f}\u{53ef}\u{7ed9}\u{5185}\u{5bb9}\u{5916}\u{5c42}\u{52a0} `transform: scale(min(1, \u{53ef}\u{7528}\u{9ad8}/\u{5185}\u{5bb9}\u{9ad8}))` \u{5e76} `transform-origin: top center` \u{6574}\u{4f53}\u{7f29}\u{653e}\u{9002}\u{914d}\u{3002}\n");
        return Ok(json!({"saida": saida, "codigo": 1}));
    }

    saida.push_str(&format!(
        "OK: {} \u{4e2a}\u{573a}\u{666f}\u{5185}\u{5bb9}\u{5747}\u{5728} 1920\u{00d7}1080 \u{753b}\u{9762}\u{5185}\u{ff0c}\u{672a}\u{89c1}\u{88c1}\u{5207}\u{3002}\n",
        n_ok
    ));
    Ok(json!({"saida": saida, "codigo": 0}))
}

/// Processa um item `r` do results; devolve Ok(true) se deve `continue`.
fn processa_item(r: &Value, n_ok: &mut i64, fails: &mut Vec<String>) -> Result<bool, PyErr> {
    let robj = match r {
        Value::Object(m) => m,
        other => {
            return Err(err(
                "AttributeError",
                &format!("'{}' object has no attribute 'get'", tipo_py(other)),
            ))
        }
    };
    if verdadeiro(robj.get("skipped").unwrap_or(&Value::Null)) {
        return Ok(true);
    }
    let ok_v = robj.get("ok").cloned().unwrap_or(json!(true));
    if verdadeiro(&ok_v) {
        *n_ok += 1;
        return Ok(true);
    }

    let mut parts: Vec<String> = Vec::new();

    let top_over = py_get(robj, "topOver", json!(0));
    if maior_que_tol(&top_over)? {
        let v = robj
            .get("topOver")
            .cloned()
            .ok_or_else(|| err("KeyError", "'topOver'"))?;
        parts.push(format!(
            "\u{9876}\u{90e8}\u{8d85}\u{51fa}\u{5e76}\u{88ab}\u{88c1}\u{5207} ~{}px",
            str_valor(&v)
        ));
    }
    let bot_over = py_get(robj, "botOver", json!(0));
    if maior_que_tol(&bot_over)? {
        let v = robj
            .get("botOver")
            .cloned()
            .ok_or_else(|| err("KeyError", "'botOver'"))?;
        parts.push(format!(
            "\u{5e95}\u{90e8}\u{8d85}\u{51fa}\u{753b}\u{9762} ~{}px",
            str_valor(&v)
        ));
    }

    let file = robj
        .get("file")
        .cloned()
        .ok_or_else(|| err("KeyError", "'file'"))?;
    let at_v = robj.get("at").cloned().unwrap_or(Value::Null);
    let join_parts = parts.join(", ");
    fails.push(format!(
        "compositions/{}: \u{573a}\u{666f}\u{5185}\u{5bb9}\u{9ad8}\u{5ea6}\u{8d85}\u{8fc7} 1080 \u{753b}\u{9762}\u{ff08}{}\u{ff1b}t\u{2248}{}\u{ff09}\u{2192} \u{5185}\u{5bb9}\u{88ab}\u{753b}\u{9762}\u{8fb9}\u{7f18}\u{88c1}\u{5207}(\u{6392}\u{7248}\u{5d29}\u{584c})\u{3002}",
        str_valor(&file),
        join_parts,
        str_valor(&at_v)
    ));
    Ok(false)
}
