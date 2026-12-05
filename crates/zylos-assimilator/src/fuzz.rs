//! Entradas novas a partir das dadas, com semente fixa (a mesma semente gera as mesmas entradas
//! em qualquer máquina, então o `heldout` pode ser refeito para auditoria).

use serde_json::{Map, Value};

use crate::valor::{canonico, Semente};

/// Gera até `n` entradas diferentes das dadas e entre si.
pub fn gerar(base: &[Value], n: usize, semente: u64) -> Vec<Value> {
    if base.is_empty() || n == 0 {
        return Vec::new();
    }
    let mut rng = Semente::nova(semente);
    let mut vistos: std::collections::BTreeSet<String> = base.iter().map(canonico).collect();
    let mut saida = Vec::new();
    let mut tentativas = 0;
    while saida.len() < n && tentativas < n * 20 {
        tentativas += 1;
        let i = rng.ate(base.len() as u64) as usize;
        let novo = mutar(&base[i], &mut rng, 0);
        if vistos.insert(canonico(&novo)) {
            saida.push(novo);
        }
    }
    saida
}

fn mutar(v: &Value, rng: &mut Semente, nivel: u32) -> Value {
    match v {
        Value::Object(m) if !m.is_empty() => {
            let mut novo: Map<String, Value> = m.clone();
            let chaves: Vec<String> = m.keys().cloned().collect();
            // Muda uma chave e, às vezes, mais uma: bugs de combinação (a grande com b
            // negativo) só aparecem mexendo em duas ao mesmo tempo.
            let vezes = if chaves.len() > 1 && rng.ate(3) == 0 {
                2
            } else {
                1
            };
            for _ in 0..vezes {
                let k = &chaves[rng.ate(chaves.len() as u64) as usize];
                if nivel < 3 && rng.ate(8) == 0 {
                    novo.remove(k);
                } else {
                    let filho = mutar(&m[k], rng, nivel + 1);
                    novo.insert(k.clone(), filho);
                }
            }
            Value::Object(novo)
        }
        Value::Array(a) => {
            let mut novo = a.clone();
            match rng.ate(4) {
                0 => Value::Array(Vec::new()),
                1 if !a.is_empty() => {
                    novo.pop();
                    novo.into()
                }
                2 if !a.is_empty() => {
                    let i = rng.ate(a.len() as u64) as usize;
                    novo.push(a[i].clone());
                    novo.into()
                }
                _ if !a.is_empty() => {
                    let i = rng.ate(a.len() as u64) as usize;
                    novo[i] = mutar(&a[i], rng, nivel + 1);
                    novo.into()
                }
                _ => Value::Array(vec![Value::from(0)]),
            }
        }
        Value::Number(n) => {
            let base = n.as_f64().unwrap_or(0.0);
            let inteiro = n.is_i64() || n.is_u64();
            let escolha = rng.ate(9);
            let f = match escolha {
                0 => 0.0,
                1 => -base,
                2 => base + 1.0,
                3 => base - 1.0,
                4 => base * 10.0,
                5 => 1.0,
                6 => -1.0,
                7 => -(base.abs() + 1.0),
                _ => (rng.ate(2001) as f64) - 1000.0,
            };
            if inteiro {
                Value::from(f as i64)
            } else {
                serde_json::Number::from_f64(f + 0.5)
                    .map(Value::Number)
                    .unwrap_or(Value::from(0))
            }
        }
        Value::String(s) => Value::String(match rng.ate(6) {
            0 => String::new(),
            1 => s.to_uppercase(),
            2 => format!("{s} {s}"),
            3 => format!("{s}ção✓"),
            4 => s.chars().rev().collect(),
            _ => " ".into(),
        }),
        Value::Bool(b) => Value::Bool(!b),
        Value::Null => Value::from(0),
        outro => outro.clone(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn mesma_semente_mesmas_entradas_e_nada_repetido() {
        let base = vec![json!({"a": 10, "b": 2}), json!({"a": 3, "b": 0})];
        let x = gerar(&base, 12, 42);
        assert_eq!(x, gerar(&base, 12, 42));
        assert_eq!(x.len(), 12);
        let mut c: Vec<String> = x.iter().map(canonico).collect();
        c.sort();
        c.dedup();
        assert_eq!(c.len(), 12);
        assert!(!x.contains(&base[0]));
    }
}
