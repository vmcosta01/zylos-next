//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).
fn partes_e(x: f64) -> (String, i32) {
    let s = format!("{:e}", x);
    let pos = s.find('e').unwrap_or(s.len());
    let mant = &s[..pos];
    let exp: i32 = s[pos + 1..].parse().unwrap_or(0);
    (mant.to_string(), exp)
}

fn zeros_fim(s: &str) -> &str {
    s.trim_end_matches('0')
}

fn pad_esq(s: &str, n: usize) -> String {
    if s.len() < n {
        format!("{}{}", " ".repeat(n - s.len()), s)
    } else {
        s.to_string()
    }
}

fn pad_dir(s: &str, n: usize) -> String {
    if s.len() < n {
        format!("{}{}", s, " ".repeat(n - s.len()))
    } else {
        s.to_string()
    }
}

pub fn posicional(
    x: f64,
    precisao: Option<usize>,
    trim: char,
    sign: bool,
    pad_left: usize,
    pad_right: usize,
) -> String {
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let sinal = if neg {
        "-"
    } else if sign {
        "+"
    } else {
        ""
    };
    let corpo = if ax == 0.0 {
        match precisao {
            Some(p) if trim == 'k' => format!("0.{}{}", "0".repeat(p), ""),
            _ => "0.".to_string(),
        }
    } else if let Some(p) = precisao {
        let mut s = format!("{:.*}", p, ax);
        if trim == '.' {
            let ponto = s.find('.').unwrap_or(0);
            let (ip, fp) = s.split_at(ponto);
            let fz = zeros_fim(&fp[1..]);
            s = format!("{}.{}", ip, fz);
        }
        s
    } else {
        let (mant, exp) = partes_e(ax);
        let digitos: String = mant.chars().filter(|c| *c != '.').collect();
        let dpos = exp + 1;
        let (ip, fp) = if dpos <= 0 {
            (
                "0".to_string(),
                format!("{}{}", "0".repeat((-dpos) as usize), digitos),
            )
        } else if (dpos as usize) >= digitos.len() {
            (
                format!("{}{}", digitos, "0".repeat(dpos as usize - digitos.len())),
                String::new(),
            )
        } else {
            let d = dpos as usize;
            (digitos[..d].to_string(), digitos[d..].to_string())
        };
        if fp.is_empty() {
            format!("{}.", ip)
        } else {
            format!("{}.{}", ip, fp)
        }
    };
    pad_dir(&pad_esq(&format!("{}{}", sinal, corpo), pad_left), pad_right)
}

pub fn cientifico(
    x: f64,
    precisao: Option<usize>,
    trim: char,
    sign: bool,
    pad_left: usize,
    exp_digits: usize,
) -> String {
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let sinal = if neg {
        "-"
    } else if sign {
        "+"
    } else {
        ""
    };
    let (mant, exp) = if ax == 0.0 {
        ("0".to_string(), 0i32)
    } else {
        partes_e(ax)
    };
    let ponto = mant.find('.').unwrap_or(mant.len());
    let ip = &mant[..ponto];
    let fp: String = mant[ponto.min(mant.len())..].trim_start_matches('.').to_string();
    if let Some(p) = precisao {
        if fp.len() > p {
            let r = format!("{:.*e}", p, ax);
            let rp = r.find('e').unwrap_or(r.len());
            let rm = &r[..rp];
            let rpe = rm.find('.').unwrap_or(rm.len());
            return cientifico_montado(
                sinal,
                &rm[..rpe].to_string(),
                &rm[rpe.min(rm.len())..].trim_start_matches('.').to_string(),
                r[rp + 1..].parse().unwrap_or(0),
                trim,
                p,
                exp_digits,
                pad_left,
            );
        }
    }
    cientifico_montado(
        sinal,
        &ip.to_string(),
        &fp,
        exp,
        trim,
        precisao.unwrap_or(0),
        exp_digits,
        pad_left,
    )
}

#[allow(clippy::too_many_arguments, reason = "os parâmetros espelham as opções de formatação do numpy")]
fn cientifico_montado(
    sinal: &str,
    ip: &str,
    fp: &str,
    exp: i32,
    trim: char,
    precisao: usize,
    exp_digits: usize,
    pad_left: usize,
) -> String {
    let mut fp = fp.to_string();
    if trim == '.' {
        let fz = zeros_fim(&fp).to_string();
        fp = fz;
    } else if fp.len() < precisao {
        fp.push_str(&"0".repeat(precisao - fp.len()));
    }
    let nd = exp_digits.max(2);
    let (se, ee) = if exp < 0 {
        ("-", (-exp) as usize)
    } else {
        ("+", exp as usize)
    };
    let exps = format!("e{}{}", se, format!("{:0>width$}", ee, width = nd));
    let corpo = if fp.is_empty() {
        format!("{}.{}{}", ip, "", exps)
    } else {
        format!("{}.{}{}", ip, fp, exps)
    };
    pad_esq(&format!("{}{}", sinal, corpo), pad_left)
}

/// np.array2string(a, precision=6, suppress_small=True); demais parâmetros no padrão do numpy 2.x
/// (floatmode="maxprec", sign="-", linewidth=75, separator=" ", legacy=False). Linhas separadas por "\n".
pub fn array2string(a: &[[f64; 4]; 4]) -> String {
    let mut all = [0.0f64; 16];
    let mut n = 0usize;
    for row in a {
        for &x in row {
            all[n] = x;
            n += 1;
        }
    }
    let ff = FloatingFormat::new(&all);
    // _formatArray de 2 dimensões: "[[a b c d]\n [e f g h]...]]" (as linhas cabem em 75 colunas)
    let linhas: Vec<String> = a
        .iter()
        .map(|row| row.iter().map(|&x| ff.formatar(x)).collect::<Vec<_>>().join(" "))
        .collect();
    format!("[[{}]]", linhas.join("]\n ["))
}

/// Preenche a parte inteira até `esq` e a fracionária até `dir` com espaços (pad_left/pad_right do Dragon4).
fn alinhar(s: &str, esq: usize, dir: Option<usize>) -> String {
    let (int_p, resto) = match s.find('.') {
        Some(i) => (&s[..i], &s[i..]),
        None => (s, ""),
    };
    let mut out = " ".repeat(esq.saturating_sub(int_p.len()));
    out.push_str(int_p);
    out.push_str(resto);
    if let Some(d) = dir {
        let frac = resto.len().saturating_sub(1);
        out.push_str(&" ".repeat(d.saturating_sub(frac)));
    }
    out
}

struct FloatingFormat {
    exp_format: bool,
    precision: usize,
    min_digits: usize,
    trim: char,
    pad_left: usize,
    pad_right: usize,
    exp_size: usize,
    unique: bool,
}

impl FloatingFormat {
    fn new(data: &[f64; 16]) -> FloatingFormat {
        let finite: Vec<f64> = data.iter().copied().filter(|x| x.is_finite()).collect();
        let abs_non_zero: Vec<f64> = finite.iter().copied().filter(|x| *x != 0.0).map(f64::abs).collect();
        let mut ff = FloatingFormat {
            exp_format: false,
            precision: 6,
            min_digits: 0,
            trim: '.',
            pad_left: 0,
            pad_right: 0,
            exp_size: 0,
            unique: true,
        };
        if !abs_non_zero.is_empty() {
            let max_val = abs_non_zero.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let min_val = abs_non_zero.iter().cloned().fold(f64::INFINITY, f64::min);
            let suppress_small = true;
            if max_val >= 1e8 || (!suppress_small && (min_val < 0.0001 || max_val / min_val > 1000.0)) {
                ff.exp_format = true;
            }
        }
        if finite.is_empty() {
            ff.pad_left = 0;
            ff.pad_right = 0;
            ff.trim = '.';
            ff.exp_size = 0;
            ff.unique = true;
            ff.min_digits = 0;
            return ff;
        }
        if ff.exp_format {
            let mut max_frac = 0usize;
            let mut max_int = 1usize;
            let mut max_exp = 0usize;
            for &x in &finite {
                let s = cientifico(x, Some(6), '.', false, 0, 0);
                let (frac_str, exp_str) = match s.split_once('e') {
                    Some((f, e)) => (f, e),
                    None => (s.as_str(), ""),
                };
                let (int_p, frac_p) = frac_str.split_once('.').unwrap_or((frac_str, ""));
                max_frac = max_frac.max(frac_p.len());
                max_int = max_int.max(int_p.len());
                max_exp = max_exp.max(exp_str.len());
            }
            ff.exp_size = max_exp.saturating_sub(1);
            ff.trim = 'k';
            ff.precision = max_frac;
            ff.min_digits = ff.precision;
            ff.unique = true;
            ff.pad_left = max_int;
            ff.pad_right = ff.exp_size + 2 + ff.precision;
        } else {
            let mut max_int = 0usize;
            let mut max_frac = 0usize;
            for &x in &finite {
                let s = posicional(x, Some(6), '.', false, 0, 0);
                let (int_p, frac_p) = s.split_once('.').unwrap_or((s.as_str(), ""));
                max_int = max_int.max(int_p.len());
                max_frac = max_frac.max(frac_p.len());
            }
            ff.pad_left = max_int;
            ff.pad_right = max_frac;
            ff.exp_size = 0;
            ff.unique = true;
            ff.trim = '.';
            ff.min_digits = 0;
        }
        if data.iter().any(|x| !x.is_finite()) {
            let neginf = data.iter().any(|x| *x == f64::NEG_INFINITY);
            let offset = ff.pad_right + 1;
            ff.pad_left = ff
                .pad_left
                .max("nan".len().saturating_sub(offset))
                .max(("inf".len() + if neginf { 1 } else { 0 }).saturating_sub(offset));
        }
        ff
    }

    fn formatar(&self, x: f64) -> String {
        if !x.is_finite() {
            let ret = if x.is_nan() {
                "nan".to_string()
            } else if x < 0.0 {
                "-inf".to_string()
            } else {
                "inf".to_string()
            };
            let total = self.pad_left + self.pad_right + 1;
            let pad = total.saturating_sub(ret.len());
            return format!("{}{}", " ".repeat(pad), ret);
        }
        if self.exp_format {
            alinhar(&cientifico(x, Some(self.precision), self.trim, false, 0, self.exp_size), self.pad_left, None)
        } else {
            alinhar(&posicional(x, Some(6), self.trim, false, 0, 0), self.pad_left, Some(self.pad_right))
        }
    }
}

