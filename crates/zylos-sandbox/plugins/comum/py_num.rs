pub fn repr_float(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    // menor decimal que volta ao mesmo f64
    let mut s = format!("{}", x);
    // Rust `{}` já dá os dígitos mínimos, mas às vezes usa notação sem '.'
    // Calcula o expoente decimal do valor
    let e = expoente_decimal(x);
    if e >= -4 && e < 16 {
        // notação fixa
        if !s.contains('.') && !s.contains('e') && !s.contains('E') {
            s.push_str(".0");
        }
        s
    } else {
        // científica: d.ddde+XX / de-XX, pelo menos 2 dígitos no expoente
        let neg = x < 0.0;
        let ax = x.abs();
        let e2 = expoente_decimal(ax);
        // mantissa
        let m = ax / 10f64.powi(e2);
        let mut ms = format!("{}", m);
        // garantir dígitos mínimos: formatar a mantissa com precisão mínima
        // usa {:e} do Rust que já faz o trabalho
        let full = format!("{:e}", ax); // ex: "1.5e16"
        let (mant, exp) = full.split_once('e').unwrap();
        let expn: i32 = exp.parse().unwrap();
        let sinal_exp = if expn < 0 { '-' } else { '+' };
        let abse = expn.abs();
        let mut mant = mant.to_string();
        if !mant.contains('.') {
            mant.push_str(".0");
        }
        // CPython: se só há um dígito antes do ponto e nenhum depois, remove ".0"
        // mant é sempre "d.ddd"; CPython dá "1e+16" (sem .0) quando mantissa == 1
        let mant_sem_zero = {
            // remove zeros à direita mas mantém ao menos 1 dígito
            let mut m2 = mant.clone();
            while m2.ends_with('0') {
                let sem_ponto = m2.contains('.');
                m2.pop();
                if m2.ends_with('.') && !sem_ponto {
                    break;
                }
            }
            m2
        };
        let mantissa_final = if mant == "1.0" {
            "1".to_string()
        } else {
            mant.clone()
        };
        let _ = mant_sem_zero;
        let _ = &ms;
        format!("{}{}e{}{:02}", if neg { "-" } else { "" }, mantissa_final, sinal_exp, abse)
    }
}

fn expoente_decimal(x: f64) -> i32 {
    let ax = x.abs();
    if ax == 0.0 {
        return 0;
    }
    // posição do ponto: d.ddd * 10^e
    let e = format!("{:e}", ax);
    let (_, exp) = e.split_once('e').unwrap();
    exp.parse().unwrap()
}

pub fn float_de_str(s: &str) -> Result<f64, PyErr> {
    let t = strip(s);
    if valida_float(t) {
        // substitui underscores entre dígitos antes do parse
        let limpo: String = remove_underscores(t);
        if let Ok(v) = limpo.parse::<f64>() {
            return Ok(v);
        }
        // casos especiais já validados: inf/infinity/nan com sinal e caixa variada
        let low = limpo.to_ascii_lowercase();
        let (corpo, neg) = if let Some(r) = low.strip_prefix('-') {
            (r, true)
        } else if let Some(r) = low.strip_prefix('+') {
            (r, false)
        } else {
            (low.as_str(), false)
        };
        let val = match corpo {
            "inf" | "infinity" => f64::INFINITY,
            "nan" => f64::NAN,
            _ => return Err(err("ValueError", format!("could not convert string to float: {}", repr_str(s)))),
        };
        return Ok(if neg { -val } else { val });
    }
    Err(err("ValueError", format!("could not convert string to float: {}", repr_str(s))))
}

fn e_digito_unicode(c: char) -> Option<u32> {
    if c.is_ascii_digit() {
        return Some(c.to_digit(10).unwrap());
    }
    let v = c as u32;
    // Nd unicode: usar tabela pequena via propriedade char
    if c.is_numeric() && c.is_alphanumeric() {
        // is_numeric inclui No/Nl; só Nd interessa. char::to_digit só cobre ASCII.
        // Verifica Nd por faixas conhecidas com valor decimal:
        if let Some(d) = valor_decimal_nd(v) {
            return Some(d);
        }
        return None;
    }
    None
}

fn valor_decimal_nd(v: u32) -> Option<u32> {
    // faixas Nd conhecidas (código, base do bloco, dígito = v - base)
    const FAIXAS: &[(u32, u32, u32)] = &[
        (0x0030, 0x0030, 10), // 0-9
        (0x0660, 0x0660, 10), // árabe-índico
        (0x06F0, 0x06F0, 10), // extended arabic
        (0x0966, 0x0966, 10), // devanagari
        (0x09E6, 0x09E6, 10), // bengali
        (0x0A66, 0x0A66, 10), // gurmukhi
        (0x0AE6, 0x0AE6, 10), // gujarati
        (0x0B66, 0x0B66, 10), // oriya
        (0x0BE6, 0x0BE6, 10), // tamil
        (0x0C66, 0x0C66, 10), // telugu
        (0x0CE6, 0x0CE6, 10), // kannada
        (0x0D66, 0x0D66, 10), // malayalam
        (0x0E50, 0x0E50, 10), // tailandês
        (0x0ED0, 0x0ED0, 10), // lao
        (0x0F20, 0x0F20, 10), // tibetano
        (0x1040, 0x1040, 10), // myanmar
        (0xFF10, 0xFF10, 10), // fullwidth
    ];
    for (base, _, tam) in FAIXAS {
        if v >= *base && v < *base + *tam {
            return Some(v - *base);
        }
    }
    None
}

fn valida_float(t: &str) -> bool {
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0usize;
    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
        i += 1;
    }
    // casos inf/infinity/nan
    let resto: String = chars[i..].iter().collect();
    let low = resto.to_ascii_lowercase();
    if low == "inf" || low == "infinity" || low == "nan" {
        return true;
    }
    // parte inteira
    let n = chars.len();
    let mut viu_digito = false;
    while i < n {
        if let Some(_) = e_digito_unicode(chars[i]) {
            viu_digito = true;
            i += 1;
        } else if chars[i] == '_' {
            if !viu_digito {
                return false;
            }
            i += 1;
            if i >= n || e_digito_unicode(chars[i]).is_none() {
                return false;
            }
        } else {
            break;
        }
    }
    let mut viu_qualquer_digito = viu_digito;
    // parte fracionária
    if i < n && chars[i] == '.' {
        i += 1;
        let mut d = false;
        while i < n {
            if let Some(_) = e_digito_unicode(chars[i]) {
                d = true;
                i += 1;
            } else if chars[i] == '_' {
                if !d {
                    return false;
                }
                i += 1;
                if i >= n || e_digito_unicode(chars[i]).is_none() {
                    return false;
                }
            } else {
                break;
            }
        }
        viu_qualquer_digito = viu_qualquer_digito || d;
    }
    if !viu_qualquer_digito {
        return false;
    }
    // expoente
    if i < n && (chars[i] == 'e' || chars[i] == 'E') {
        i += 1;
        if i < n && (chars[i] == '+' || chars[i] == '-') {
            i += 1;
        }
        let mut d = false;
        while i < n {
            if e_digito_unicode(chars[i]).is_some() {
                d = true;
                i += 1;
            } else if chars[i] == '_' {
                if !d {
                    return false;
                }
                i += 1;
                if i >= n || e_digito_unicode(chars[i]).is_none() {
                    return false;
                }
            } else {
                break;
            }
        }
        if !d {
            return false;
        }
    }
    i == n
}

fn remove_underscores(t: &str) -> String {
    t.chars().filter(|c| *c != '_').collect()
}

pub fn float_de(v: &Value) -> Result<f64, PyErr> {
    match v {
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                Ok(f)
            } else {
                Err(err("TypeError", "float() argument must be a string or a real number, not 'int'"))
            }
        }
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => float_de_str(s),
        Value::Null => Err(err("TypeError", "float() argument must be a string or a real number, not 'NoneType'")),
        Value::Array(_) => Err(err("TypeError", "float() argument must be a string or a real number, not 'list'")),
        Value::Object(_) => Err(err("TypeError", "float() argument must be a string or a real number, not 'dict'")),
    }
}

pub fn int_de_str(s: &str) -> Result<i128, PyErr> {
    let t = strip(s);
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0usize;
    let mut neg = false;
    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
        neg = chars[i] == '-';
        i += 1;
    }
    let n = chars.len();
    let mut digitos: Vec<u32> = Vec::new();
    while i < n {
        if let Some(d) = e_digito_unicode(chars[i]) {
            digitos.push(d);
            i += 1;
        } else if chars[i] == '_' {
            if digitos.is_empty() {
                return Err(err("ValueError", format!("invalid literal for int() with base 10: {}", repr_str(s))));
            }
            i += 1;
            match if i < n { e_digito_unicode(chars[i]) } else { None } {
                Some(d) => digitos.push(d),
                None => return Err(err("ValueError", format!("invalid literal for int() with base 10: {}", repr_str(s)))),
            }
            i += 1;
        } else {
            break;
        }
    }
    if digitos.is_empty() || i != n {
        return Err(err("ValueError", format!("invalid literal for int() with base 10: {}", repr_str(s))));
    }
    let mut v: i128 = 0;
    for d in digitos {
        v = v.checked_mul(10).and_then(|x| x.checked_add(d as i128)).ok_or_else(|| {
            err("ValueError", format!("invalid literal for int() with base 10: {}", repr_str(s)))
        })?;
    }
    Ok(if neg { -v } else { v })
}

pub fn int_de_float(x: f64) -> Result<i128, PyErr> {
    if x.is_nan() {
        return Err(err("ValueError", "cannot convert float NaN to integer"));
    }
    if x.is_infinite() {
        return Err(err("OverflowError", "cannot convert float infinity to integer"));
    }
    Ok(x.trunc() as i128)
}

pub fn round_par(x: f64) -> Result<i128, PyErr> {
    if x.is_nan() {
        return Err(err("ValueError", "cannot convert float NaN to integer"));
    }
    if x.is_infinite() {
        return Err(err("OverflowError", "cannot convert float infinity to integer"));
    }
    let r = x.round(); // Rust round: empate para longe de zero
    // corrigir empate para par
    let frac = (x - x.trunc()).abs();
    if frac == 0.5 {
        let t = x.trunc();
        if t % 2.0 == 0.0 {
            return Ok(t as i128);
        }
        return Ok((t + if x > 0.0 { 1.0 } else { -1.0 }) as i128);
    }
    Ok(r as i128)
}

pub fn round_casas(x: f64, n: i32) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    if n >= 0 {
        let s = format!("{:.*}", n as usize, x);
        s.parse::<f64>().unwrap_or(x)
    } else {
        // n negativo: arredonda para múltiplo de 10^-n
        let p = 10f64.powi(-n);
        let y = x / p;
        let r = round_half_par(y);
        r * p
    }
}

fn round_half_par(y: f64) -> f64 {
    let f = y.fract();
    if (f - 0.5).abs() < f64::EPSILON || f == 0.5 {
        // empate binário exato: usar format trick
        let s = format!("{:.0}", y); // Rust {:.0} usa round half to even? Não: half away? Na verdade {:.0} arredonda half-to-even em muitos casos
        return s.parse::<f64>().unwrap_or(y.round());
    }
    // usar a precisão 0 do format que faz empate para par no valor exato
    let s = format!("{:.0}", y);
    s.parse::<f64>().unwrap_or(y.round())
}

pub fn floordiv_f(a: f64, b: f64) -> Result<f64, PyErr> {
    let (dv, _md) = float_divmod(a, b)?;
    Ok(dv)
}

pub fn mod_f(a: f64, b: f64) -> Result<f64, PyErr> {
    let (_dv, md) = float_divmod(a, b)?;
    Ok(md)
}

pub fn div_f(a: f64, b: f64) -> Result<f64, PyErr> {
    if b == 0.0 {
        return Err(err("ZeroDivisionError", "float division by zero"));
    }
    Ok(a / b)
}

fn float_divmod(a: f64, b: f64) -> Result<(f64, f64), PyErr> {
    if b == 0.0 {
        return Err(err("ZeroDivisionError", "float floor division by zero"));
    }
    let mut modr = a % b; // fmod: sinal do dividendo
    if modr != 0.0 && (b < 0.0) != (modr < 0.0) {
        modr += b;
    }
    let mut div = (a - modr) / b;
    if modr == 0.0 {
        modr = 0.0f64.copysign(b);
    }
    let mut floordiv = div.floor();
    if div - floordiv > 0.5 {
        floordiv += 1.0;
    }
    if div == 0.0 {
        floordiv = (a / b).copysign(0.0f64) * 0.0; // copysign(0, a/b)
        floordiv = 0.0f64.copysign(a / b);
    }
    Ok((floordiv, modr))
}

pub fn fmt_f(x: f64, prec: usize) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    format!("{:.*}", prec, x)
}

pub fn fmt_f_zeros(x: f64, largura: usize, prec: usize) -> String {
    let corpo = fmt_f(x, prec);
    if corpo.len() >= largura {
        return corpo;
    }
    let zeros = largura - corpo.len();
    if x < 0.0 || (x == 0.0 && corpo.starts_with('-')) {
        format!("-{}{}", "0".repeat(zeros), &corpo[1..])
    } else {
        format!("{}{}", "0".repeat(zeros), corpo)
    }
}

pub fn fmt_g(x: f64, prec: usize) -> String {
    let p = if prec == 0 { 1 } else { prec };
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let neg = x < 0.0 || (x == 0.0 && x.is_sign_negative());
    let ax = x.abs();
    if ax == 0.0 {
        return if neg { "-0".to_string() } else { "0".to_string() };
    }
    // arredonda para p algarismos significativos
    let sci = format!("{:.*e}", p - 1, ax); // "d.ddde{exp}"
    let (mant_str, exp_str) = sci.split_once('e').unwrap();
    let exp: i32 = exp_str.parse().unwrap();
    // expoente decimal do resultado arredondado
    let e = exp;
    let mant_digits: String = mant_str.chars().filter(|c| *c != '.').collect();
    let mant_trim: String = mant_digits.trim_end_matches('0').to_string();
    let mant_trim = if mant_trim.is_empty() { "0".to_string() } else { mant_trim };
    let corpo = if e >= -4 && e < p as i32 {
        // notação fixa
        if e >= 0 {
            if (e as usize) >= mant_trim.len() {
                // inteiro com zeros
                let mut s = mant_trim.clone();
                for _ in 0..(e as usize + 1 - mant_trim.len()) {
                    s.push('0');
                }
                s
            } else {
                let idx = (e + 1) as usize;
                format!("{}.{}", &mant_trim[..idx], &mant_trim[idx..])
            }
        } else {
            let zeros = "0".repeat((-e - 1) as usize);
            format!("0.{}{}", zeros, mant_trim)
        }
    } else {
        let sinal = if e < 0 { '-' } else { '+' };
        format!("{}e{}{:02}", mant_trim, sinal, e.abs())
    };
    // remove zeros à direita e ponto sozinho
    let mut final_s = if corpo.contains('.') && !corpo.contains('e') {
        let t = corpo.trim_end_matches('0').trim_end_matches('.').to_string();
        t
    } else if corpo.contains('e') {
        let (m, ex) = corpo.split_once('e').unwrap();
        let mt = m.trim_end_matches('0').trim_end_matches('.');
        format!("{}e{}", mt, ex)
    } else {
        corpo
    };
    if final_s.is_empty() {
        final_s = "0".to_string();
    }
    if neg {
        format!("-{}", final_s)
    } else {
        final_s
    }
}

pub fn fmt_d_zeros(n: i128, largura: usize) -> String {
    let s = n.abs().to_string();
    if s.len() >= largura {
        return if n < 0 { format!("-{}", s) } else { s };
    }
    let zeros = "0".repeat(largura - s.len());
    if n < 0 {
        format!("-{}{}", zeros, s)
    } else {
        format!("{}{}", zeros, s)
    }
}

pub fn saida_float(x: f64) -> Value {
    if x.is_nan() {
        Value::String("nan".to_string())
    } else if x.is_infinite() {
        Value::String(if x > 0.0 { "inf" } else { "-inf" }.to_string())
    } else {
        serde_json::Number::from_f64(x)
            .map(Value::Number)
            .unwrap_or(Value::String("nan".to_string()))
    }
}

#[cfg(test)]
mod testes_num {
    use super::*;

    #[test]
    fn testes_numericos() {
        assert_eq!(repr_float(1.0), "1.0");
        assert_eq!(repr_float(0.0001), "0.0001");
        assert_eq!(repr_float(123.5), "123.5");
        assert_eq!(repr_float(1234567890123456.0), "1234567890123456.0");
        assert_eq!(repr_float(1e16), "1e+16");
        assert_eq!(repr_float(1.5e16), "1.5e+16");
        assert_eq!(repr_float(1e-5), "1e-05");
        assert_eq!(repr_float(1.234e-7), "1.234e-07");
        assert_eq!(repr_float(f64::INFINITY), "inf");
        assert_eq!(repr_float(-0.0), "-0.0");
        assert_eq!(float_de_str("  1_000.5 ").unwrap(), 1000.5);
        assert!(float_de_str("1_").is_err());
        assert!(float_de_str("_1").is_err());
        assert_eq!(float_de(&Value::Bool(true)).unwrap(), 1.0);
        assert!(float_de(&Value::Null).is_err());
        assert_eq!(int_de_str(" 1_000 ").unwrap(), 1000);
        assert!(int_de_str("1_").is_err());
        assert_eq!(int_de_float(3.9).unwrap(), 3);
        assert_eq!(round_par(2.5).unwrap(), 2);
        assert_eq!(round_par(3.5).unwrap(), 4);
        assert_eq!(round_casas(2.675, 2), 2.67);
        assert_eq!(floordiv_f(7.0, 2.0).unwrap(), 3.0);
        assert_eq!(mod_f(7.0, -2.0).unwrap(), -1.0);
        assert!(div_f(1.0, 0.0).is_err());
        assert_eq!(fmt_f(2.675, 2), "2.67");
        assert_eq!(fmt_f_zeros(3.5, 6, 1), "003.5");
        assert_eq!(fmt_g(123456789.0, 6), "1.23457e+08");
        assert_eq!(fmt_g(0.0001, 4), "0.0001");
        assert_eq!(fmt_g(1e-5, 4), "1e-05");
        assert_eq!(fmt_g(100000.0, 6), "100000");
        assert_eq!(fmt_g(1e6, 6), "1e+06");
        assert_eq!(fmt_g(-0.0, 4), "-0");
        assert_eq!(fmt_d_zeros(-42, 5), "-00042");
        assert_eq!(saida_float(f64::NAN), Value::String("nan".to_string()));
    }
}
