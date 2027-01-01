//! Mais rápido só vale se o resultado for o mesmo (F98.2).
//!
//! A [`Regua`] aprende com saídas repetidas do original o que muda sozinho: número que varia
//! ganha uma faixa, palavra que varia (um id, uma hora) deixa de contar, e o resto tem de ser
//! igual.

/// Um pedaço de linha.
#[derive(Debug, Clone, PartialEq)]
enum Peca {
    /// Tem de ser igual.
    Fixa(String),
    /// Número dentro da faixa.
    Faixa(f64, f64),
    /// Muda sozinho no original: não conta.
    Varia,
}

/// O que se espera do resultado, aprendido com as saídas do original.
#[derive(Debug, Clone)]
pub struct Regua {
    originais: Vec<String>,
    tolerancia: f64,
    /// Uma entrada por linha; `None`: a linha inteira muda sozinha.
    linhas: Vec<Option<Vec<Peca>>>,
}

/// Separa a linha em palavras e separadores.
fn palavras(linha: &str) -> Vec<&str> {
    let separa = |c: char| c.is_whitespace() || ",;|()[]{}=:\"".contains(c);
    let mut saida = Vec::new();
    let mut inicio = 0;
    for (i, c) in linha.char_indices() {
        if separa(c) {
            if inicio < i {
                saida.push(&linha[inicio..i]);
            }
            inicio = i + c.len_utf8();
            saida.push(&linha[i..inicio]);
        }
    }
    if inicio < linha.len() {
        saida.push(&linha[inicio..]);
    }
    saida
}

fn numero(p: &str) -> Option<f64> {
    p.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A peça que aceita todas as `versoes` da mesma palavra; `folga` vale para número.
fn peca(versoes: &[&str], folga: f64) -> Peca {
    let iguais = versoes.windows(2).all(|p| p[0] == p[1]);
    let nums: Option<Vec<f64>> = versoes.iter().map(|v| numero(v)).collect();
    match nums {
        Some(n) if !iguais || folga > 0.0 => {
            let (min, max) = n
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                    (a.min(*v), b.max(*v))
                });
            let folga = (max - min) + folga;
            Peca::Faixa(min - folga, max + folga)
        }
        _ if iguais => Peca::Fixa(versoes.first().copied().unwrap_or_default().to_string()),
        _ => Peca::Varia,
    }
}

impl Regua {
    /// Aprende com pelo menos duas saídas do original. `tolerancia` é a folga de todo número,
    /// além da variação vista, como fração do maior número da linha (0,001 = 0,1% dele): num
    /// vetor, a casa quase zero não pode pedir mais exatidão do que as outras.
    pub fn aprender(originais: Vec<String>, tolerancia: f64) -> Result<Regua, String> {
        if originais.len() < 2 {
            return Err("preciso de duas execuções do original para conhecer o resultado".into());
        }
        let linhas: Vec<Vec<&str>> = originais.iter().map(|o| o.lines().collect()).collect();
        let total = linhas[0].len();
        if linhas.iter().any(|l| l.len() != total) {
            return Err("o original muda a quantidade de linhas do resultado sozinho".into());
        }
        let regra: Vec<Option<Vec<Peca>>> = (0..total)
            .map(|i| {
                let v: Vec<Vec<&str>> = linhas.iter().map(|l| palavras(l[i])).collect();
                let n = v[0].len();
                v.iter().all(|p| p.len() == n).then(|| {
                    let maior = v.iter().flatten().filter_map(|p| numero(p));
                    let folga = tolerancia * maior.fold(0.0, |m, x| x.abs().max(m));
                    (0..n)
                        .map(|j| peca(&v.iter().map(|p| p[j]).collect::<Vec<_>>(), folga))
                        .collect()
                })
            })
            .collect();
        let confere_algo = regra.iter().flatten().flatten().any(|p| match p {
            Peca::Fixa(t) => t.chars().any(char::is_alphanumeric),
            Peca::Faixa(..) => true,
            Peca::Varia => false,
        });
        if !confere_algo {
            return Err("o resultado do original está vazio ou muda inteiro sozinho".into());
        }
        Ok(Regua {
            originais,
            tolerancia,
            linhas: regra,
        })
    }

    /// Aprende com mais uma saída do original.
    pub fn alargar(&mut self, original: &str) -> Result<(), String> {
        if self.conferir(original).is_ok() {
            return Ok(());
        }
        let mut originais = self.originais.clone();
        originais.push(original.to_string());
        *self = Regua::aprender(originais, self.tolerancia)?;
        Ok(())
    }

    /// Confere uma saída; o erro diz a primeira diferença.
    pub fn conferir(&self, texto: &str) -> Result<(), String> {
        let linhas: Vec<&str> = texto.lines().collect();
        if linhas.len() != self.linhas.len() {
            return Err(format!(
                "o resultado tem {} linhas e o original tem {}",
                linhas.len(),
                self.linhas.len()
            ));
        }
        for (i, (linha, regra)) in linhas.iter().zip(&self.linhas).enumerate() {
            let Some(regra) = regra else { continue };
            let p = palavras(linha);
            if p.len() != regra.len() {
                return Err(format!("linha {}: o formato mudou", i + 1));
            }
            for (palavra, peca) in p.iter().zip(regra) {
                let esperado = match peca {
                    Peca::Varia => continue,
                    Peca::Fixa(t) if t == palavra => continue,
                    Peca::Fixa(t) => t.clone(),
                    Peca::Faixa(a, b) => match numero(palavra) {
                        Some(v) if (*a..=*b).contains(&v) => continue,
                        _ => format!("de {a} a {b}"),
                    },
                };
                return Err(format!(
                    "linha {}: veio \"{}\", esperava \"{}\"",
                    i + 1,
                    curto(palavra),
                    curto(&esperado)
                ));
            }
        }
        Ok(())
    }
}

fn curto(t: &str) -> String {
    t.chars().take(60).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn regua(v: &[&str], tol: f64) -> Result<Regua, String> {
        Regua::aprender(v.iter().map(|s| s.to_string()).collect(), tol)
    }

    #[test]
    fn igual_passa_e_diferente_diz_onde() {
        let r = regua(&["a=1\nok", "a=1\nok"], 0.0).unwrap();
        assert!(r.conferir("a=1\nok").is_ok());
        let e = r.conferir("a=2\nok").unwrap_err();
        assert!(e.contains("linha 1") && e.contains('2'), "{e}");
        assert!(r.conferir("a=1").unwrap_err().contains("linhas"));
        assert!(r.conferir("a=1\nok mais").unwrap_err().contains("formato"));
        assert!(r.conferir("a=NaN\nok").is_err());
    }

    #[test]
    fn aprende_o_que_muda_sozinho() {
        let r = regua(&["id x1 soma 10.0", "id x2 soma 10.2"], 0.0).unwrap();
        assert!(r.conferir("id zz soma 10.3").is_ok());
        assert!(r.conferir("id zz soma 11").is_err());
        assert!(r.conferir("id zz total 10.1").is_err());
    }

    #[test]
    fn tolerancia_vale_para_numero_estavel() {
        let r = regua(&["v -0.5000", "v -0.5000"], 0.001).unwrap();
        assert!(r.conferir("v -0.5004").is_ok());
        assert!(r.conferir("v -0.51").is_err());
        let vetor = regua(&["0.5 0.000012", "0.5 0.000012"], 0.001).unwrap();
        assert!(vetor.conferir("0.5 0.000013").is_ok());
        assert!(vetor.conferir("0.5 0.001").is_err());
    }

    #[test]
    fn alargar_aprende_com_outra_saida_do_original() {
        let mut r = regua(&["n 1 fim", "n 1 fim"], 0.0).unwrap();
        assert!(r.conferir("n 2 fim").is_err());
        r.alargar("n 2 fim").unwrap();
        assert!(r.conferir("n 2 fim").is_ok());
        assert!(r.conferir("n 9 fim").is_err());
    }

    #[test]
    fn resultado_que_nao_prova_nada_e_recusado() {
        assert!(regua(&["a"], 0.0).is_err());
        assert!(regua(&["", ""], 0.0).is_err());
        assert!(regua(&["abc", "xyz"], 0.0).is_err());
        assert!(regua(&["a", "a\nb"], 0.0).is_err());
        assert!(regua(&["||", "||"], 0.0).is_err());
    }
}
