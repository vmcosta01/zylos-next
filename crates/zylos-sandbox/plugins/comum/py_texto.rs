pub fn e_int(v: &Value) -> bool {
    v.is_i64() || v.is_u64()
}

pub fn e_num(v: &Value) -> bool {
    v.is_number()
}

pub fn e_intlike(v: &Value) -> bool {
    e_int(v) || v.is_boolean()
}

pub fn como_f64(v: &Value) -> Option<f64> {
    if let Some(b) = v.as_bool() {
        return Some(if b { 1.0 } else { 0.0 });
    }
    v.as_f64()
}

pub fn como_i128(v: &Value) -> Option<i128> {
    if let Some(b) = v.as_bool() {
        return Some(if b { 1 } else { 0 });
    }
    if let Some(i) = v.as_i64() {
        return Some(i as i128);
    }
    if let Some(u) = v.as_u64() {
        return Some(u as i128);
    }
    None
}

pub fn verdadeiro(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                f != 0.0
            } else {
                true
            }
        }
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub fn nome_tipo(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) => {
            if n.is_f64() && !n.is_i64() && !n.is_u64() {
                "float"
            } else {
                "int"
            }
        }
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

pub fn e_espaco_python(c: char) -> bool {
    matches!(c,
        ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r'
        | '\x1c' | '\x1d' | '\x1e' | '\x1f'
        | '\u{0085}' | '\u{00a0}'
        | '\u{1680}'
        | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}'
        | '\u{202f}' | '\u{205f}'
        | '\u{3000}')
}

pub fn strip(s: &str) -> &str {
    s.trim_matches(e_espaco_python)
}

fn e_imprimivel(c: char) -> bool {
    // Imprimível = não é controle, não está na lista de "não imprimíveis" do repr do CPython
    if c == ' ' {
        return true;
    }
    if (c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32)) {
        return false;
    }
    !matches!(c,
        '\u{00a0}'
        | '\u{00ad}'
        | '\u{1680}'
        | '\u{2000}'..='\u{200f}'
        | '\u{2028}'..='\u{202f}'
        | '\u{205f}'..='\u{2064}'
        | '\u{3000}'
        | '\u{feff}'
        | '\u{fff9}'..='\u{fffb}')
}

pub fn repr_str(s: &str) -> String {
    let usa_dupla = s.contains('\'') && !s.contains('"');
    let aspa = if usa_dupla { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(aspa);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ if c == aspa => {
                out.push('\\');
                out.push(c);
            }
            _ if !e_imprimivel(c) => {
                let cp = c as u32;
                if cp < 0x100 {
                    out.push_str(&format!("\\x{:02x}", cp));
                } else if cp < 0x10000 {
                    out.push_str(&format!("\\u{:04x}", cp));
                } else {
                    out.push_str(&format!("\\U{:08x}", cp));
                }
            }
            _ => out.push(c),
        }
    }
    out.push(aspa);
    out
}

pub fn str_valor(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::Bool(b) => if *b { "True".to_string() } else { "False".to_string() },
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                repr_float(n.as_f64().unwrap_or(0.0))
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            let itens: Vec<String> = a.iter().map(repr_valor).collect();
            format!("[{}]", itens.join(", "))
        }
        Value::Object(o) => {
            let itens: Vec<String> = o
                .iter()
                .map(|(k, val)| format!("{}: {}", repr_str(k), repr_valor(val)))
                .collect();
            format!("{{{}}}", itens.join(", "))
        }
    }
}

pub fn repr_valor(v: &Value) -> String {
    match v {
        Value::String(s) => repr_str(s),
        _ => str_valor(v),
    }
}

#[cfg(test)]
mod testes_texto {
    use super::*;
    use serde_json::json;

    #[test]
    fn exemplos() {
        assert_eq!(repr_valor(&json!([1, "a", null, true, 1.5, {"k": [2]}])),
            "[1, 'a', None, True, 1.5, {'k': [2]}]");
        assert_eq!(repr_valor(&json!({})), "{}");
        assert_eq!(repr_valor(&json!([])), "[]");
        assert_eq!(repr_valor(&json!({"a": "it's"})), "{'a': \"it's\"}");
        assert_eq!(str_valor(&json!(null)), "None");
        assert_eq!(str_valor(&json!(true)), "True");
        assert_eq!(str_valor(&json!(42)), "42");
        assert_eq!(str_valor(&json!("oi")), "oi");
        assert_eq!(repr_str("a'b"), "'a\\'b'");
        assert_eq!(repr_str("a\"b"), "'a\"b'");
        assert_eq!(repr_str("a'b\"c"), "\"a'b\\\"c\"");
        assert_eq!(repr_str("x\ty"), "'x\\ty'");
        assert!(e_int(&json!(5)));
        assert!(e_intlike(&json!(true)));
        assert_eq!(verdadeiro(&json!(0.0)), false);
        assert_eq!(strip("\t  oi \u{00a0}\n"), "oi");
        assert_eq!(nome_tipo(&json!(1.5)), "float");
        assert_eq!(nome_tipo(&json!(null)), "NoneType");
    }
}
