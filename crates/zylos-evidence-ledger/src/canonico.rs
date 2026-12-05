use serde_json::Value;
use sha2::{Digest, Sha256};

/// Canonicaliza um valor JSON conforme a RFC 8785 (JCS).
pub fn jcs(v: &Value) -> String {
    let mut buf = String::new();
    escrever_jcs(v, &mut buf);
    buf
}

/// Calcula o hash SHA-256 da forma canonica JCS, prefixado com "jcs1:".
pub fn hash_jcs(payload: &Value) -> String {
    let canonico = jcs(payload);
    let mut hasher = Sha256::new();
    hasher.update(canonico.as_bytes());
    let resultado = hasher.finalize();
    format!("jcs1:{}", hex::encode(resultado))
}

fn escrever_jcs(v: &Value, buf: &mut String) {
    match v {
        Value::Null => buf.push_str("null"),
        Value::Bool(b) => {
            if *b {
                buf.push_str("true");
            } else {
                buf.push_str("false");
            }
        }
        Value::Number(n) => {
            let f = n.as_f64().expect("numero invalido no JSON");
            buf.push_str(&formatar_numero(f));
        }
        Value::String(s) => {
            buf.push('"');
            escapar_string(s, buf);
            buf.push('"');
        }
        Value::Array(arr) => {
            buf.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    buf.push(',');
                }
                escrever_jcs(item, buf);
            }
            buf.push(']');
        }
        Value::Object(obj) => {
            buf.push('{');
            let mut chaves: Vec<&String> = obj.keys().collect();
            chaves.sort_by(|a, b| {
                let ca: Vec<u16> = a.encode_utf16().collect();
                let cb: Vec<u16> = b.encode_utf16().collect();
                ca.cmp(&cb)
            });
            for (i, chave) in chaves.iter().enumerate() {
                if i > 0 {
                    buf.push(',');
                }
                buf.push('"');
                escapar_string(chave, buf);
                buf.push_str("\":");
                escrever_jcs(&obj[*chave], buf);
            }
            buf.push('}');
        }
    }
}

fn escapar_string(s: &str, buf: &mut String) {
    for c in s.chars() {
        match c {
            '"' => buf.push_str("\\\""),
            '\\' => buf.push_str("\\\\"),
            '\u{0008}' => buf.push_str("\\b"),
            '\u{000C}' => buf.push_str("\\f"),
            '\n' => buf.push_str("\\n"),
            '\r' => buf.push_str("\\r"),
            '\t' => buf.push_str("\\t"),
            c if c < '\u{0020}' => {
                let codigo = c as u32;
                buf.push_str(&format!("\\u{:04x}", codigo));
            }
            _ => buf.push(c),
        }
    }
}

fn formatar_numero(f: f64) -> String {
    // -0 vira 0
    let f = if f == 0.0 { 0.0 } else { f };

    let abs = f.abs();

    // Faixa de notacao decimal do ECMAScript: 1e-6 <= |x| < 1e21
    if abs == 0.0 || (abs >= 1e-6 && abs < 1e21) {
        return formatar_decimal(f);
    }

    // Notacao cientifica: o `{:e}` do Rust ja da a menor mantissa que
    // volta ao mesmo f64 (mesma regra do ECMAScript), so falta o sinal do expoente.
    let bruto = format!("{:e}", f);
    let (mantissa, expoente) = bruto.split_once('e').expect("formato {:e}");
    let expoente: i32 = expoente.parse().expect("expoente invalido");
    if expoente >= 0 {
        format!("{mantissa}e+{expoente}")
    } else {
        format!("{mantissa}e{expoente}")
    }
}

fn formatar_decimal(f: f64) -> String {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        format!("{}", f as i64)
    } else {
        // Usamos {:e} para obter digitos significativos precisos
        let bruto = format!("{:e}", f);
        let partes: Vec<&str> = bruto.split('e').collect();
        let mantissa = partes[0];
        let expoente: i32 = partes[1].parse().expect("expoente invalido");

        let digitos: String = mantissa.replace('.', "").replace('-', "");
        let negativo = f < 0.0;

        let mut resultado = String::new();
        if negativo {
            resultado.push('-');
        }

        if expoente >= 0 {
            let pos_ponto = 1 + expoente as usize;
            if pos_ponto >= digitos.len() {
                resultado.push_str(&digitos);
                for _ in 0..(pos_ponto - digitos.len()) {
                    resultado.push('0');
                }
            } else {
                resultado.push_str(&digitos[..pos_ponto]);
                let frac = digitos[pos_ponto..].trim_end_matches('0');
                if !frac.is_empty() {
                    resultado.push('.');
                    resultado.push_str(frac);
                }
            }
        } else {
            let zeros = (-expoente as usize) - 1;
            resultado.push_str("0.");
            for _ in 0..zeros {
                resultado.push('0');
            }
            let sem_zeros = digitos.trim_end_matches('0');
            resultado.push_str(sem_zeros);
        }

        resultado
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn teste_ordenacao_chaves_rfc8785() {
        // Exemplo da secao 3.2.3 da RFC 8785
        // Ordem esperada por code units UTF-16:
        // \r (U+000D), 1 (U+0031), \u0080 (U+0080), \u00f6 (U+00F6),
        // \u20ac (U+20AC), \ud83d\ude00 (U+D83D U+DE00), \ufb33 (U+FB33)
        let entrada = json!({
            "\u{20ac}": "Euro",
            "\r": "Retorno",
            "\u{fb33}": "Hebreo",
            "1": "Um",
            "\u{0080}": "Controle",
            "\u{1F600}": "Emoji",
            "\u{00f6}": "o-umlaut"
        });

        let resultado = jcs(&entrada);
        let esperado = "{\"\\r\":\"Retorno\",\"1\":\"Um\",\"\u{0080}\":\"Controle\",\"\u{00f6}\":\"o-umlaut\",\"\u{20ac}\":\"Euro\",\"\u{1F600}\":\"Emoji\",\"\u{fb33}\":\"Hebreo\"}";

        assert_eq!(resultado, esperado);
    }

    #[test]
    fn teste_numeros() {
        assert_eq!(jcs(&json!(1e30)), "1e+30");
        assert_eq!(jcs(&json!(0.000001)), "0.000001");
        assert_eq!(jcs(&json!(1e-7)), "1e-7");
        assert_eq!(jcs(&json!(-0.0)), "0");
        assert_eq!(jcs(&json!(333333333.3333333)), "333333333.3333333");
        assert_eq!(jcs(&json!(4.5)), "4.5");
        assert_eq!(jcs(&json!(0.002)), "0.002");
        assert_eq!(jcs(&json!(1e21)), "1e+21");
        assert_eq!(jcs(&json!(1e20)), "100000000000000000000");
        assert_eq!(jcs(&json!(123)), "123");
        assert_eq!(jcs(&json!(-5)), "-5");
        assert_eq!(jcs(&json!(-1.5e30)), "-1.5e+30");
        assert_eq!(jcs(&json!(u64::MAX)), "18446744073709552000");
        assert_eq!(jcs(&json!(1.2e20)), "120000000000000000000");
        assert_eq!(jcs(&json!(1.2e25)), "1.2e+25");
        assert_eq!(jcs(&json!(1e-6)), "0.000001");
        assert_eq!(jcs(&json!(9007199254740993u64)), "9007199254740992");
    }

    #[test]
    fn teste_objeto_aninhado() {
        let entrada = json!({
            "z": null,
            "a": true,
            "m": [1, false, null, "texto"]
        });

        let resultado = jcs(&entrada);
        let esperado = "{\"a\":true,\"m\":[1,false,null,\"texto\"],\"z\":null}";

        assert_eq!(resultado, esperado);
    }

    #[test]
    fn teste_hash_jcs_prefixo_e_tamanho() {
        let payload = json!({"teste": 123});
        let hash = hash_jcs(&payload);

        assert!(hash.starts_with("jcs1:"), "hash deve comecar com jcs1:");
        // "jcs1:" tem 5 caracteres + 64 do hex SHA-256 = 69
        assert_eq!(hash.len(), 69, "hash deve ter exatamente 69 caracteres");
    }

    /// O exemplo em Python de docs/formatos/evidencias-verificacao.md dá este mesmo hash.
    #[test]
    fn bate_com_o_exemplo_em_python_da_documentacao() {
        let p = json!({"b": 1, "a": [true, null, "x"], "\u{e7}": "\u{e3}"});
        assert_eq!(
            hash_jcs(&p),
            "jcs1:2cc3a9df3d1f7ccda8e363f940704784cf573da858f02d76bb6a242dfcf5576c"
        );
    }
}
