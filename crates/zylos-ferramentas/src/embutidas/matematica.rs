//! `matematica.calcular`: avaliador de expressões próprio (sem `eval`, sem dependências).
//!
//! Gramática:
//! ```text
//! expr   := termo (('+' | '-') termo)*
//! termo  := fator (('*' | '/' | '%') fator)*
//! fator  := unario
//! unario := ('-' | '+') unario | potencia
//! potencia := atomo ('^' unario)?     // direita para esquerda; -2^2 = -4
//! atomo  := numero | constante | funcao '(' args ')' | '(' expr ')'
//! ```

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_TAMANHO: usize = 2000;
const MAX_PROFUNDIDADE: usize = 64;

pub struct Calculadora {
    perfil: Perfil,
}

impl Default for Calculadora {
    fn default() -> Self {
        Calculadora {
            perfil: Perfil::novo(
                "matematica.calcular",
                "Calcula uma expressão numérica exata. Aceita + - * / % ^, parênteses, \
                 pi, e, e as funções sqrt, abs, ln, log10, exp, sin, cos, tan, floor, ceil, \
                 round, min, max. Use sempre que precisar de uma conta.",
                json!({
                    "type": "object",
                    "properties": {
                        "expressao": {"type": "string", "minLength": 1, "maxLength": MAX_TAMANHO}
                    },
                    "required": ["expressao"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Calculadora {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let expr = args
            .get("expressao")
            .and_then(Value::as_str)
            .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta expressao".into()))?;
        let v = avaliar(expr).map_err(ErroFerramenta::ArgumentosInvalidos)?;
        Ok(Saida::texto(formatar(v)).com_dados(json!({"valor": v})))
    }
}

fn formatar(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.12}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Avalia a expressão. Erros em português, prontos para o modelo.
pub fn avaliar(expr: &str) -> Result<f64, String> {
    if expr.len() > MAX_TAMANHO {
        return Err("expressão longa demais".into());
    }
    let mut p = Analisador {
        s: expr.as_bytes(),
        i: 0,
        prof: 0,
    };
    let v = p.expr()?;
    p.espacos();
    if p.i < p.s.len() {
        return Err(format!(
            "sobrou texto na posição {}: {:?}",
            p.i,
            &expr[p.i..]
        ));
    }
    if !v.is_finite() {
        return Err("o resultado não é um número finito".into());
    }
    Ok(v)
}

struct Analisador<'a> {
    s: &'a [u8],
    i: usize,
    prof: usize,
}

impl Analisador<'_> {
    fn espacos(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn olhar(&mut self) -> Option<u8> {
        self.espacos();
        self.s.get(self.i).copied()
    }

    fn entrar(&mut self) -> Result<(), String> {
        self.prof += 1;
        if self.prof > MAX_PROFUNDIDADE {
            return Err("expressão aninhada demais".into());
        }
        Ok(())
    }

    fn expr(&mut self) -> Result<f64, String> {
        self.entrar()?;
        let mut v = self.termo()?;
        while let Some(c @ (b'+' | b'-')) = self.olhar() {
            self.i += 1;
            let d = self.termo()?;
            v = if c == b'+' { v + d } else { v - d };
        }
        self.prof -= 1;
        Ok(v)
    }

    fn termo(&mut self) -> Result<f64, String> {
        let mut v = self.fator()?;
        while let Some(c @ (b'*' | b'/' | b'%')) = self.olhar() {
            self.i += 1;
            let d = self.fator()?;
            v = match c {
                b'*' => v * d,
                b'/' => {
                    if d == 0.0 {
                        return Err("divisão por zero".into());
                    }
                    v / d
                }
                _ => {
                    if d == 0.0 {
                        return Err("resto de divisão por zero".into());
                    }
                    v % d
                }
            };
        }
        Ok(v)
    }

    fn fator(&mut self) -> Result<f64, String> {
        self.unario()
    }

    fn unario(&mut self) -> Result<f64, String> {
        match self.olhar() {
            Some(b'-') => {
                self.i += 1;
                self.entrar()?;
                let v = self.unario()?;
                self.prof -= 1;
                Ok(-v)
            }
            Some(b'+') => {
                self.i += 1;
                self.unario()
            }
            _ => self.potencia(),
        }
    }

    fn potencia(&mut self) -> Result<f64, String> {
        let base = self.atomo()?;
        if self.olhar() == Some(b'^') {
            self.i += 1;
            self.entrar()?;
            let exp = self.unario()?;
            self.prof -= 1;
            return Ok(base.powf(exp));
        }
        Ok(base)
    }

    fn atomo(&mut self) -> Result<f64, String> {
        match self.olhar() {
            Some(b'(') => {
                self.i += 1;
                let v = self.expr()?;
                self.esperar(b')')?;
                Ok(v)
            }
            Some(c) if c.is_ascii_digit() || c == b'.' => self.numero(),
            Some(c) if c.is_ascii_alphabetic() => self.nome(),
            Some(c) => Err(format!(
                "caractere inesperado {:?} na posição {}",
                c as char, self.i
            )),
            None => Err("a expressão terminou cedo".into()),
        }
    }

    fn esperar(&mut self, c: u8) -> Result<(), String> {
        if self.olhar() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperava {:?} na posição {}", c as char, self.i))
        }
    }

    fn numero(&mut self) -> Result<f64, String> {
        let ini = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_digit() || self.s[self.i] == b'.') {
            self.i += 1;
        }
        // Notação científica: 1e3, 2.5E-4.
        if self.i < self.s.len() && matches!(self.s[self.i], b'e' | b'E') {
            let volta = self.i;
            self.i += 1;
            if self.i < self.s.len() && matches!(self.s[self.i], b'+' | b'-') {
                self.i += 1;
            }
            let dig = self.i;
            while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                self.i += 1;
            }
            if self.i == dig {
                self.i = volta;
            }
        }
        let t = std::str::from_utf8(&self.s[ini..self.i]).unwrap_or("");
        t.parse::<f64>()
            .map_err(|_| format!("número inválido: {t:?}"))
    }

    fn nome(&mut self) -> Result<f64, String> {
        let ini = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_')
        {
            self.i += 1;
        }
        let n = std::str::from_utf8(&self.s[ini..self.i])
            .unwrap_or("")
            .to_ascii_lowercase();
        match n.as_str() {
            "pi" => return Ok(std::f64::consts::PI),
            "e" => return Ok(std::f64::consts::E),
            _ => {}
        }
        self.esperar(b'(')?;
        let mut args = vec![self.expr()?];
        while self.olhar() == Some(b',') {
            self.i += 1;
            args.push(self.expr()?);
        }
        self.esperar(b')')?;
        let um = |args: &[f64]| -> Result<f64, String> {
            if args.len() == 1 {
                Ok(args[0])
            } else {
                Err(format!("{n} recebe 1 argumento"))
            }
        };
        let v = match n.as_str() {
            "sqrt" => {
                let x = um(&args)?;
                if x < 0.0 {
                    return Err("raiz de número negativo".into());
                }
                x.sqrt()
            }
            "abs" => um(&args)?.abs(),
            "ln" => {
                let x = um(&args)?;
                if x <= 0.0 {
                    return Err("ln de número não positivo".into());
                }
                x.ln()
            }
            "log10" | "log" => {
                let x = um(&args)?;
                if x <= 0.0 {
                    return Err("log de número não positivo".into());
                }
                x.log10()
            }
            "exp" => um(&args)?.exp(),
            "sin" | "sen" => um(&args)?.sin(),
            "cos" => um(&args)?.cos(),
            "tan" => um(&args)?.tan(),
            "floor" => um(&args)?.floor(),
            "ceil" => um(&args)?.ceil(),
            "round" => um(&args)?.round(),
            "min" => args.iter().copied().fold(f64::INFINITY, f64::min),
            "max" => args.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            _ => return Err(format!("função desconhecida: {n}")),
        };
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(e: &str) -> f64 {
        avaliar(e).unwrap_or_else(|m| panic!("{e}: {m}"))
    }

    #[test]
    fn precedencia() {
        assert_eq!(ok("1 + 2 * 3"), 7.0);
        assert_eq!(ok("(1 + 2) * 3"), 9.0);
        assert_eq!(ok("2 ^ 3 ^ 2"), 512.0);
        assert_eq!(ok("-2 ^ 2"), -4.0);
        assert_eq!(ok("2 ^ -1"), 0.5);
        assert_eq!(ok("10 % 4"), 2.0);
        assert_eq!(ok("1e3 / 4"), 250.0);
    }

    #[test]
    fn funcoes() {
        assert_eq!(ok("sqrt(16) + abs(-2)"), 6.0);
        assert_eq!(ok("max(1, 7, 3)"), 7.0);
        assert!((ok("sin(pi/2)") - 1.0).abs() < 1e-12);
        assert!((ok("ln(e)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn erros() {
        assert!(avaliar("1/0").is_err());
        assert!(avaliar("sqrt(-1)").is_err());
        assert!(avaliar("2 +").is_err());
        assert!(avaliar("foo(1)").is_err());
        assert!(avaliar("1 2").is_err());
        assert!(avaliar(&"(".repeat(200)).is_err());
    }

    #[test]
    fn formato() {
        assert_eq!(formatar(7.0), "7");
        assert_eq!(formatar(0.1 + 0.2), "0.3");
    }
}
