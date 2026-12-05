//! Utilidades de valor JSON: forma canônica, impressão digital FNV-1a e igualdade tolerante
//! a `1` contra `1.0` (Python e Rust escrevem números de jeitos diferentes).

use serde_json::Value;

/// JSON com as chaves dos objetos em ordem, sem espaços. Duas entradas iguais dão o mesmo texto
/// em qualquer máquina.
pub fn canonico(v: &Value) -> String {
    let mut s = String::new();
    escrever(v, &mut s);
    s
}

fn escrever(v: &Value, s: &mut String) {
    match v {
        Value::Object(m) => {
            let mut chaves: Vec<&String> = m.keys().collect();
            chaves.sort();
            s.push('{');
            for (i, k) in chaves.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&Value::String((*k).clone()).to_string());
                s.push(':');
                escrever(&m[*k], s);
            }
            s.push('}');
        }
        Value::Array(a) => {
            s.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                escrever(x, s);
            }
            s.push(']');
        }
        Value::Number(n) => match n.as_f64() {
            // 1.0 e 1 viram o mesmo texto.
            Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => s.push_str(&format!("{}", f as i64)),
            _ => s.push_str(&n.to_string()),
        },
        outro => s.push_str(&outro.to_string()),
    }
}

/// FNV-1a de 64 bits, em hexadecimal. Usado como impressão digital da gravação.
pub fn fnv1a(dados: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in dados {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Igualdade estrutural em que números comparam pelo valor (`1 == 1.0`).
pub fn iguais(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(p), Some(q)) => p == q || (p - q).abs() <= f64::EPSILON * p.abs().max(q.abs()),
            _ => x == y,
        },
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| iguais(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).map(|w| iguais(v, w)).unwrap_or(false))
        }
        _ => a == b,
    }
}

/// Gerador pseudoaleatório determinístico (splitmix64): mesma semente, mesmas entradas de fuzz.
#[derive(Debug, Clone)]
pub struct Semente(u64);

impl Semente {
    pub fn nova(s: u64) -> Self {
        Semente(s)
    }
    pub fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// Número em `0..n` (`n > 0`).
    pub fn ate(&mut self, n: u64) -> u64 {
        self.proximo() % n.max(1)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonico_ordena_chaves_e_iguala_inteiros() {
        assert_eq!(
            canonico(&json!({"b": 1.0, "a": [2, "x"]})),
            r#"{"a":[2,"x"],"b":1}"#
        );
    }

    #[test]
    fn iguais_tolera_float_inteiro() {
        assert!(iguais(&json!({"x": 1}), &json!({"x": 1.0})));
        assert!(!iguais(&json!({"x": 1}), &json!({"x": 2})));
    }

    #[test]
    fn semente_e_deterministica() {
        let mut a = Semente::nova(7);
        let mut b = Semente::nova(7);
        assert_eq!(a.proximo(), b.proximo());
    }
}
