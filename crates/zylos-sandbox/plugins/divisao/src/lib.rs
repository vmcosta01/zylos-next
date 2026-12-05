//! Porte da skill `divisao.py`: divide com piso (como `//` e `%` do Python), avisa por HTTP
//! quando `a > 100` e manda e-mail quando `avisar` é `true`.

wit_bindgen::generate!({
    path: "../../wit/skill.wit",
    world: "skill",
});

use serde_json::{json, Value};
use zylos::skill::host;

struct Divisao;

fn erro(tipo: &str, mensagem: &str) -> Erro {
    Erro {
        tipo: tipo.into(),
        mensagem: mensagem.into(),
    }
}

impl Guest for Divisao {
    fn chamar(entrada: String) -> Result<String, Erro> {
        let d: Value =
            serde_json::from_str(&entrada).map_err(|e| erro("JSONDecodeError", &e.to_string()))?;
        let a = d.get("a").and_then(Value::as_i64).unwrap_or(0);
        let b = d.get("b").and_then(Value::as_i64).unwrap_or(0);
        if b == 0 {
            return Err(erro("ZeroDivisionError", "division by zero"));
        }
        if a > 100 {
            let r = host::http("POST", "/alertas", &json!({ "valor": a }).to_string());
            if r.status >= 400 {
                return Err(erro("HTTPError", &format!("HTTP Error {}", r.status)));
            }
        }
        if d.get("avisar").and_then(Value::as_bool) == Some(true) {
            host::email(
                "zylos@local",
                &["dono@local".to_string()],
                &format!("Subject: divisao\n\n{a}/{b}"),
            );
        }
        let q = a.div_euclid(b) - if b < 0 && a.rem_euclid(b) != 0 { 1 } else { 0 };
        Ok(json!({ "quociente": q, "resto": a - b * q }).to_string())
    }
}

export!(Divisao);
