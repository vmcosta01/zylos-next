//! Conversão de valores: número, verdade, texto e igualdade solta, como no ECMAScript.
use crate::tipos::{Operador, Valor};

/// Texto maior que isto não se junta: o programa vem de um modelo e pode dobrar um texto sem fim.
const TEXTO_MAXIMO: usize = 1_000_000;

/// Converte para número: número é ele mesmo, texto é lido como número ou vira 0,
/// `true` é 1 e todo o resto é 0. Nunca há NaN.
pub fn para_numero(v: &Valor) -> f64 {
    match v {
        Valor::Numero(n) => *n,
        Valor::Texto(t) => texto_numerico(t).unwrap_or(0.0),
        Valor::Logico(true) => 1.0,
        _ => 0.0,
    }
}

/// Lê um texto como número, com as regras do ECMAScript. Vazio vale 0.
pub fn texto_numerico(t: &str) -> Option<f64> {
    let t = t.trim();
    let base = |prefixos: [&str; 2], base| {
        let resto = prefixos.iter().find_map(|p| t.strip_prefix(p))?;
        u64::from_str_radix(resto, base).ok().map(|n| n as f64)
    };
    match t {
        "" => Some(0.0),
        "Infinity" | "+Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        // O Rust também lê "inf" e "nan", que lá não são números.
        _ if t.ends_with(|c: char| c.is_ascii_digit() || c == '.') => base(["0x", "0X"], 16)
            .or_else(|| base(["0o", "0O"], 8))
            .or_else(|| base(["0b", "0B"], 2))
            .or_else(|| t.parse().ok()),
        _ => base(["0x", "0X"], 16),
    }
}

/// Verdade como no JavaScript: só `false`, `0`, `""` e nulo são falsos.
pub fn verdade(v: &Valor) -> bool {
    match v {
        Valor::Nulo => false,
        Valor::Logico(b) => *b,
        Valor::Numero(n) => *n != 0.0 && !n.is_nan(),
        Valor::Texto(t) => !t.is_empty(),
        _ => true,
    }
}

/// Converte para texto, como o `Number::toString` do ECMAScript.
pub fn para_texto(v: &Valor) -> String {
    match v {
        Valor::Nulo => String::new(),
        Valor::Logico(b) => {
            if *b {
                "true".into()
            } else {
                "false".into()
            }
        }
        Valor::Numero(n) => numero_para_texto(*n),
        Valor::Texto(t) => t.clone(),
        Valor::Lista(l) => l
            .iter()
            .map(|e| match e {
                Valor::Nulo => String::new(),
                _ => para_texto(e),
            })
            .collect::<Vec<_>>()
            .join(","),
        Valor::Objeto(_) => "[object Object]".into(),
        Valor::Componente(_) => "[object Object]".into(),
        Valor::Acoes(_) => "[object Object]".into(),
        Valor::Ligacao(n) => n.clone(),
    }
}

/// Como o `Number::toString`: expoente só no número muito grande ou muito pequeno.
fn numero_para_texto(n: f64) -> String {
    let tamanho = n.abs();
    if n == 0.0 {
        "0".into()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if (1e-6..1e21).contains(&tamanho) {
        n.to_string()
    } else if tamanho >= 1e21 {
        format!("{n:e}").replace('e', "e+")
    } else {
        format!("{n:e}")
    }
}

/// Igualdade solta, como o `IsLooselyEqual` do ECMAScript.
pub fn igual_solto(a: &Valor, b: &Valor) -> bool {
    if a == b {
        return true;
    }
    match (a, b) {
        (Valor::Numero(x), Valor::Texto(t)) | (Valor::Texto(t), Valor::Numero(x)) => {
            texto_numerico(t) == Some(*x)
        }
        (Valor::Logico(x), _) => igual_solto(&Valor::Numero(if *x { 1.0 } else { 0.0 }), b),
        (_, Valor::Logico(y)) => igual_solto(a, &Valor::Numero(if *y { 1.0 } else { 0.0 })),
        _ => false,
    }
}

/// Lê um campo de um valor: objeto lê o campo, lista faz o pluck e
/// `.length` dá a contagem. Nulo e o resto dão nulo.
pub fn campo_de(v: &Valor, nome: &str) -> Valor {
    match v {
        Valor::Objeto(o) => o
            .iter()
            .find(|(k, _)| k == nome)
            .map(|(_, val)| val.clone())
            .unwrap_or(Valor::Nulo),
        Valor::Lista(l) => {
            if nome == "length" {
                return Valor::Numero(l.len() as f64);
            }
            Valor::Lista(
                l.iter()
                    .map(|e| match e {
                        Valor::Objeto(_) => campo_de(e, nome),
                        // Lista de listas: `linhas.0` lê a primeira casa de cada linha.
                        Valor::Lista(d) => nome
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| d.get(i).cloned())
                            .unwrap_or(Valor::Nulo),
                        _ => Valor::Nulo,
                    })
                    .collect(),
            )
        }
        _ => Valor::Nulo,
    }
}

/// Acessa por índice: lista por número, objeto por chave de texto.
pub fn indice_de(v: &Valor, i: &Valor) -> Valor {
    match (v, i) {
        (Valor::Lista(l), Valor::Numero(n)) => {
            if *n >= 0.0 && n.fract() == 0.0 && (*n as usize) < l.len() {
                l[*n as usize].clone()
            } else {
                Valor::Nulo
            }
        }
        (Valor::Objeto(o), Valor::Texto(k)) => o
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, val)| val.clone())
            .unwrap_or(Valor::Nulo),
        _ => Valor::Nulo,
    }
}

/// Aplica um operador binário, exceto `&&` e `||`, que o avaliador resolve
/// sem calcular o segundo lado.
pub fn binario(op: Operador, a: &Valor, b: &Valor) -> Valor {
    match op {
        Operador::Mais => {
            if matches!(a, Valor::Texto(_)) || matches!(b, Valor::Texto(_)) {
                let junto = para_texto(a) + &para_texto(b);
                if junto.len() > TEXTO_MAXIMO {
                    return Valor::Nulo;
                }
                Valor::Texto(junto)
            } else {
                Valor::Numero(para_numero(a) + para_numero(b))
            }
        }
        Operador::Menos => Valor::Numero(para_numero(a) - para_numero(b)),
        Operador::Vezes => Valor::Numero(para_numero(a) * para_numero(b)),
        Operador::Dividir if para_numero(b) == 0.0 => Valor::Numero(0.0),
        Operador::Dividir => Valor::Numero(para_numero(a) / para_numero(b)),
        Operador::Resto if para_numero(b) == 0.0 => Valor::Numero(0.0),
        Operador::Resto => Valor::Numero(para_numero(a) % para_numero(b)),
        Operador::Igual => Valor::Logico(igual_solto(a, b)),
        Operador::Diferente => Valor::Logico(!igual_solto(a, b)),
        Operador::Maior => Valor::Logico(para_numero(a) > para_numero(b)),
        Operador::Menor => Valor::Logico(para_numero(a) < para_numero(b)),
        Operador::MaiorIgual => Valor::Logico(para_numero(a) >= para_numero(b)),
        Operador::MenorIgual => Valor::Logico(para_numero(a) <= para_numero(b)),
        // Quem avalia resolve estes dois antes, sem calcular o lado que não decide.
        Operador::Ou if verdade(a) => a.clone(),
        Operador::E if !verdade(a) => a.clone(),
        Operador::Ou | Operador::E => b.clone(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn texto_e_numero_seguem_o_ecmascript() {
        let casos = [
            ("0x1f", 31.0),
            (" 12 ", 12.0),
            ("1e3", 1000.0),
            (".5", 0.5),
            ("", 0.0),
        ];
        for (t, n) in casos {
            assert_eq!(texto_numerico(t), Some(n), "{t}");
        }
        for t in ["abc", "12abc", "nan", "inf", "--1"] {
            assert_eq!(texto_numerico(t), None, "{t}");
        }
        let casos = [
            (3.0, "3"),
            (-0.5, "-0.5"),
            (1e21, "1e+21"),
            (1e-7, "1e-7"),
            (0.1 + 0.2, "0.30000000000000004"),
        ];
        for (n, t) in casos {
            assert_eq!(numero_para_texto(n), t);
        }
    }

    #[test]
    fn texto_que_dobra_sem_parar_vira_nulo() {
        let mut t = Valor::texto("x");
        for _ in 0..40 {
            t = binario(Operador::Mais, &t, &t);
        }
        assert!(para_texto(&t).len() <= TEXTO_MAXIMO);
    }
}
