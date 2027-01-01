//! Onde um nome ou número aparece na página (F94.3), escrito de qualquer jeito: com ou sem
//! acento, pontuação e espaço, e também partido entre duas linhas.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::{Caixa, Pagina, Trecho};

/// Termo com menos letras que isso só vale como palavra inteira: "Ana" não está em "semana".
const CURTO: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    /// A posição do termo na lista pedida.
    pub termo: usize,
    /// Uma por linha em que o termo aparece.
    pub caixas: Vec<Caixa>,
}

/// O texto só com letras e números, sem acento nem maiúscula.
pub(crate) fn chave(s: &str) -> Vec<char> {
    s.chars().flat_map(lisa).collect()
}

fn lisa(c: char) -> impl Iterator<Item = char> {
    c.nfkd()
        .filter(|c| !is_combining_mark(*c) && c.is_alphanumeric())
        .flat_map(char::to_lowercase)
}

/// O texto sem pontuação, sabendo de onde veio cada letra.
#[derive(Default)]
pub(crate) struct Corrente {
    letras: Vec<char>,
    /// Trecho e letra de cada uma.
    origem: Vec<(usize, usize)>,
    /// Aqui começa uma palavra?
    comeca: Vec<bool>,
}

impl Corrente {
    pub(crate) fn nova<'a>(textos: impl IntoIterator<Item = &'a str>) -> Self {
        let mut out = Corrente::default();
        for (t, texto) in textos.into_iter().enumerate() {
            let mut solta = true;
            for (i, c) in texto.chars().enumerate() {
                let antes = out.letras.len();
                for l in lisa(c) {
                    out.letras.push(l);
                    out.origem.push((t, i));
                    out.comeca.push(solta);
                    solta = false;
                }
                solta |= out.letras.len() == antes;
            }
        }
        out
    }

    /// Começo e fim de cada vez que o termo aparece.
    pub(crate) fn onde(&self, termo: &[char]) -> Vec<(usize, usize)> {
        if termo.is_empty() {
            return Vec::new();
        }
        let inteira = |i: usize| {
            let depois = self.comeca.get(i + termo.len());
            self.comeca[i] && depois.is_none_or(|c| *c)
        };
        self.letras
            .windows(termo.len())
            .enumerate()
            .filter(|(i, j)| *j == termo && (termo.len() >= CURTO || inteira(*i)))
            .map(|(i, _)| (i, i + termo.len()))
            .collect()
    }
}

impl Pagina {
    /// Todos os lugares da página em que algum dos termos aparece.
    pub fn achar(&self, termos: &[&str]) -> Vec<Achado> {
        let chaves: Vec<Vec<char>> = termos.iter().map(|t| chave(t)).collect();
        // Na ordem do arquivo e na ordem da folha: o nome partido em duas linhas pode estar
        // seguido só em uma delas.
        let desenho: Vec<&Trecho> = self.trechos.iter().collect();
        let mut folha = desenho.clone();
        folha.sort_by(|a, b| {
            let linha = |t: &Trecho| (t.base / 4.0).round();
            (linha(a).total_cmp(&linha(b))).then(a.caixa.x0.total_cmp(&b.caixa.x0))
        });
        let mut out: Vec<Achado> = Vec::new();
        for ordem in [desenho, folha] {
            let corrente = Corrente::nova(ordem.iter().map(|t| t.texto.as_str()));
            for (termo, chave) in chaves.iter().enumerate() {
                for (de, ate) in corrente.onde(chave) {
                    let achado = Achado {
                        termo,
                        caixas: caixas(&ordem, &corrente.origem[de..ate]),
                    };
                    if !out.contains(&achado) {
                        out.push(achado);
                    }
                }
            }
        }
        out
    }
}

/// O lugar das letras, uma caixa por trecho.
fn caixas(trechos: &[&Trecho], letras: &[(usize, usize)]) -> Vec<Caixa> {
    letras
        .chunk_by(|a, b| a.0 == b.0)
        .map(|l| {
            let t = trechos[l[0].0];
            let (primeira, ultima) = (l[0].1, l[l.len() - 1].1);
            match (t.letras.get(primeira), t.letras.get(ultima)) {
                (Some(a), Some(b)) => pedaco(t, a.0, b.1),
                _ => t.caixa,
            }
        })
        .collect()
}

/// A parte do trecho que vai de um ponto a outro, na direção em que ele está escrito.
fn pedaco(t: &Trecho, de: f32, ate: f32) -> Caixa {
    let c = t.caixa;
    match t.giro {
        0 => Caixa {
            x0: c.x0 + de,
            x1: c.x0 + ate,
            ..c
        },
        1 => Caixa {
            y0: c.y0 + de,
            y1: c.y0 + ate,
            ..c
        },
        2 => Caixa {
            x0: c.x1 - ate,
            x1: c.x1 - de,
            ..c
        },
        _ => Caixa {
            y0: c.y1 - ate,
            y1: c.y1 - de,
            ..c
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn trecho(texto: &str, x: f32, base: f32) -> Trecho {
        let n = texto.chars().count();
        Trecho {
            caixa: Caixa {
                x0: x,
                y0: base - 8.0,
                x1: x + 10.0 * n as f32,
                y1: base + 2.0,
            },
            base,
            texto: texto.to_string(),
            letras: (0..n)
                .map(|i| (10.0 * i as f32, 10.0 * (i + 1) as f32))
                .collect(),
            tamanho: 10.0,
            negrito: false,
            giro: 0,
        }
    }

    fn pagina(trechos: Vec<Trecho>) -> Pagina {
        Pagina {
            trechos,
            ..Pagina::default()
        }
    }

    fn lados(a: &Achado) -> Vec<(f32, f32)> {
        a.caixas.iter().map(|c| (c.x0, c.x1)).collect()
    }

    #[test]
    fn nome_com_e_sem_acento_e_numero_com_e_sem_ponto() {
        let p = pagina(vec![trecho("Sr. José Quimera, 123.456", 0.0, 10.0)]);
        let a = p.achar(&["JOSE QUIMERA", "123456"]);
        assert_eq!(a.len(), 2);
        assert_eq!((a[0].termo, lados(&a[0])), (0, vec![(40.0, 160.0)]));
        assert_eq!((a[1].termo, lados(&a[1])), (1, vec![(180.0, 250.0)]));
    }

    #[test]
    fn nome_partido_entre_linhas_da_uma_caixa_por_linha() {
        // O carimbo foi desenhado no meio das duas linhas.
        let p = pagina(vec![
            trecho("a autora Joana", 0.0, 10.0),
            trecho("carimbo", 0.0, 500.0),
            trecho("Quimera pede", 0.0, 24.0),
        ]);
        let a = p.achar(&["Joana Quimera"]);
        assert_eq!(a.len(), 1);
        assert_eq!(lados(&a[0]), [(90.0, 140.0), (0.0, 70.0)]);
    }

    #[test]
    fn termo_curto_so_como_palavra_inteira() {
        let p = pagina(vec![trecho("na semana, Ana veio", 0.0, 10.0)]);
        let a = p.achar(&["Ana", ""]);
        assert_eq!(a.len(), 1);
        assert_eq!(lados(&a[0]), [(110.0, 140.0)]);
    }

    #[test]
    fn texto_de_lado_e_texto_inclinado() {
        let mut t = trecho("x Joana Quimera", 0.0, 10.0);
        t.giro = 3;
        t.caixa = Caixa {
            x0: 0.0,
            y0: 0.0,
            x1: 10.0,
            y1: 150.0,
        };
        let c = pagina(vec![t.clone()]).achar(&["Joana Quimera"])[0].caixas[0];
        assert_eq!((c.x0, c.y0, c.x1, c.y1), (0.0, 0.0, 10.0, 130.0));
        t.letras.clear();
        let c = pagina(vec![t.clone()]).achar(&["Joana Quimera"])[0].caixas[0];
        assert_eq!(c, t.caixa);
    }
}
