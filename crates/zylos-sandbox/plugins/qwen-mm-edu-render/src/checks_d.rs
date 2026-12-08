//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9).
use crate::dist::*;
use crate::driver::rodar_driver;
use crate::py::*;
use serde_json::{json, Map, Value};

/// Nome do tipo Python de um valor JSON, para mensagens de AttributeError/TypeError.
fn py_tipo(v: &Value) -> &'static str {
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

/// payload.get(chave): devolve None se a chave falta; AttributeError se não é objeto.
fn py_get(v: &Value, chave: &str) -> Result<Option<Value>, PyErr> {
    match v {
        Value::Object(m) => Ok(m.get(chave).cloned()),
        _ => Err(err(
            "AttributeError",
            &format!("'{}' object has no attribute 'get'", py_tipo(v)),
        )),
    }
}

/// Iteração Python: list → itens, dict → chaves, str → caracteres; resto → TypeError.
fn py_iter(v: &Value) -> Result<Vec<Value>, PyErr> {
    match v {
        Value::Array(a) => Ok(a.clone()),
        Value::Object(m) => Ok(m.keys().map(|k| Value::String(k.clone())).collect()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err(err(
            "TypeError",
            &format!("'{}' object is not iterable", py_tipo(v)),
        )),
    }
}

/// splitlines do CPython: quebra em \n, \r, \r\n, \x0b, \x0c, \x1c-\x1e, \x85, \u{2028}, \u{2029}.
fn splitlines_py(s: &str) -> Vec<String> {
    let mut linhas = Vec::new();
    let mut atual = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let quebra = match c {
            '\n' => true,
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                true
            }
            '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}' => true,
            _ => false,
        };
        if quebra {
            linhas.push(std::mem::take(&mut atual));
        } else {
            atual.push(c);
        }
    }
    linhas.push(atual);
    linhas
}

/// Últimos `n` CARACTERES de uma string (fatia do Python).
fn ultimos_chars(s: &str, n: usize) -> &str {
    let total = s.chars().count();
    if total <= n {
        return s;
    }
    let pular = total - n;
    let mut idx = 0usize;
    for (i, _) in s.char_indices() {
        if idx == pular {
            return &s[i..];
        }
        idx += 1;
    }
    s
}

fn achar_payload(stdout: &str) -> Result<Option<Value>, PyErr> {
    for line in splitlines_py(&strip(stdout)).into_iter().rev() {
        let line = strip(&line);
        if line.starts_with('{') {
            match serde_json::from_str::<Value>(&line) {
                Ok(v) => return Ok(Some(v)),
                Err(_) => continue,
            }
        }
    }
    Ok(None)
}

pub fn check_render_overlap(d: &Map<String, Value>) -> Result<Value, PyErr> {
    let dist = Dist::de(d)?;
    let mut saida = String::new();

    let tem_comp = dist.e_pasta("compositions") && !dist.glob("compositions/*.html").is_empty();
    if !tem_comp {
        saida.push_str(&format!(
            "OK: no compositions/*.html under {} \u{2014} nothing to overlap-check.\n",
            mostrar("")
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let chrome = d.get("chrome").map(verdadeiro).unwrap_or(true);
    if !chrome {
        saida.push_str(
            "NOTE: check_render_overlap skipped \u{2014} Chrome not found (set it in ~/.qwen-mm-plugins/config / set PUPPETEER_EXECUTABLE_PATH). Overlap NOT measured.\n",
        );
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    // build_node_env / tempfile / os.unlink não têm efeito no plugin.
    let (stdout_v, stderr) = match rodar_driver(d) {
        Ok(v) => v,
        Err(e) => {
            saida.push_str(&format!(
                "NOTE: check_render_overlap skipped \u{2014} could not run node driver: {}\n",
                e.mensagem
            ));
            return Ok(json!({"saida": saida, "codigo": 0}));
        }
    };

    let stdout = match &stdout_v {
        Value::String(s) => s.clone(),
        _ => String::new(),
    };

    let payload = achar_payload(&stdout)?;
    let payload = match payload {
        Some(p) => p,
        None => {
            saida.push_str(&format!(
                "NOTE: check_render_overlap skipped \u{2014} no measurement output. stderr: {}\n",
                ultimos_chars(&stderr, 300)
            ));
            return Ok(json!({"saida": saida, "codigo": 0}));
        }
    };

    let skip = py_get(&payload, "__skip__")?;
    if skip.as_ref().map(verdadeiro).unwrap_or(false) {
        saida.push_str(&format!(
            "NOTE: check_render_overlap skipped \u{2014} {}\n",
            str_valor(&skip.unwrap())
        ));
        return Ok(json!({"saida": saida, "codigo": 0}));
    }

    let mut fails: Vec<String> = Vec::new();
    let mut n_ok: i64 = 0;
    let results = py_get(&payload, "results")?.unwrap_or(Value::Array(Vec::new()));
    for r in py_iter(&results)? {
        if py_get(&r, "skipped")?
            .map(|v| verdadeiro(&v))
            .unwrap_or(false)
        {
            continue;
        }
        let ok = py_get(&r, "ok")?.unwrap_or(Value::Bool(true));
        if verdadeiro(&ok) {
            n_ok += 1;
            continue;
        }
        let arquivo = match &r {
            Value::Object(m) => match m.get("file") {
                Some(v) => str_valor(v),
                None => return Err(err("KeyError", "'file'")),
            },
            _ => {
                return Err(err(
                    "AttributeError",
                    &format!("'{}' object has no attribute 'get'", py_tipo(&r)),
                ))
            }
        };
        let texto = str_valor(&py_get(&r, "text")?.unwrap_or(Value::Null));
        let frac = str_valor(&py_get(&r, "frac")?.unwrap_or(Value::Null));
        let at = str_valor(&py_get(&r, "at")?.unwrap_or(Value::Null));
        fails.push(format!(
            "compositions/{}: \u{6587}\u{5b57}\u{300c}{}\u{300d}\u{88ab}\u{4e00}\u{4e2a}\u{65b9}\u{6846}\u{8986}\u{76d6}/\u{538b}\u{4f4f} (\u{6e32}\u{67d3}\u{5b9e}\u{6d4b} ~{}% \u{9762}\u{79ef}\u{5728}\u{6846}\u{5185}, t\u{2248}{}) \u{2192} \u{6807}\u{7b7e}\u{88ab}\u{540e}\u{753b}\u{7684}\u{65b9}\u{6846}\u{906e}\u{6321}/\u{88c1}\u{5207}(\u{5982} \u{53d6}\u{98df}\u{2192}\u{53d6}, \u{6355}\u{98df}\u{2192}\u{6355})\u{3002}",
            arquivo, texto, frac, at
        ));
    }

    if !fails.is_empty() {
        saida.push_str("FAIL: \u{6e32}\u{67d3}\u{5b9e}\u{6d4b}\u{53d1}\u{73b0}\u{6587}\u{5b57}\u{88ab}\u{65b9}\u{6846}\u{8986}\u{76d6}/\u{538b}\u{6846}:\n");
        for f in &fails {
            saida.push_str("  - ");
            saida.push_str(f);
            saida.push('\n');
        }
        saida.push_str("\nFIX: \u{8ba9}\u{8be5}\u{6807}\u{7b7e}\u{5b8c}\u{5168}\u{79bb}\u{5f00}\u{65b9}\u{6846}\u{2014}\u{2014}\u{628a}\u{8fde}\u{63a5}\u{8bcd}/\u{8fb9}\u{6807}\u{7b7e}\u{79fb}\u{5230}\u{4e24}\u{6846}\u{6b63}\u{4e2d}\u{7684}\u{7a7a}\u{9699}\u{3001}\u{5e76}\u{4e0e}\u{76f8}\u{90bb}\u{6846}\u{4fdd}\u{6301}\u{8db3}\u{591f} clearance (\u{6807}\u{7b7e}\u{6574}\u{4f53} bbox \u{4e0d}\u{5f97}\u{4e0e}\u{4efb}\u{4f55}\u{975e}\u{81ea}\u{8eab}\u{65b9}\u{6846}\u{76f8}\u{4ea4})\u{ff1b}\u{6216}\u{628a}\u{6807}\u{7b7e}\u{653e}\u{5230}\u{8fde}\u{63a5}\u{7ebf}\u{7684}\u{6b63}\u{4e0a}\u{65b9}\u{3001}\u{62ac}\u{9ad8} y \u{4f7f}\u{5176}\u{5728}\u{6846}\u{9876}\u{4e4b}\u{5916}\u{3002}\u{4e0d}\u{8981}\u{53ea}\u{6309} viewBox \u{5750}\u{6807}\u{4f30}\u{7b97}\u{2014}\u{2014}\u{6e32}\u{67d3}\u{7f29}\u{653e}+CJK \u{5b57}\u{5bbd}\u{4f1a}\u{8ba9}'\u{770b}\u{7740}\u{6709}\u{7a7a}\u{9699}'\u{7684}\u{6807}\u{7b7e}\u{5b9e}\u{9645}\u{538b}\u{4e0a}\u{6846}\u{3002}\u{6539}\u{5b8c}\u{52a1}\u{5fc5}\u{62bd}\u{5e27}\u{81ea}\u{67e5}(\u{89c1} step-6 \u{89c6}\u{89c9}\u{81ea}\u{67e5}\u{95ed}\u{73af})\u{ff0c}\u{76f4}\u{5230}\u{672c}\u{95f8}\u{95e8}\u{901a}\u{8fc7}\u{3002}\n");
        return Ok(json!({"saida": saida, "codigo": 1}));
    }

    saida.push_str(&format!(
        "OK: {} \u{4e2a}\u{573a}\u{666f}\u{6e32}\u{67d3}\u{5b9e}\u{6d4b}\u{65e0}\u{6587}\u{5b57}\u{88ab}\u{65b9}\u{6846}\u{8986}\u{76d6}\u{3002}\n",
        n_ok
    ));
    Ok(json!({"saida": saida, "codigo": 0}))
}
