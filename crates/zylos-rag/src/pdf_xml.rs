//! As posições do texto e das imagens de um PDF (34.7) e os títulos que o tamanho da letra e o
//! negrito mostram.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// Um retângulo na página; `y` cresce para baixo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caixa {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Caixa {
    pub fn largura(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn altura(&self) -> f32 {
        self.y1 - self.y0
    }

    pub fn centro_y(&self) -> f32 {
        (self.y0 + self.y1) / 2.0
    }

    pub fn unir(&self, o: &Caixa) -> Caixa {
        Caixa {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }

    pub fn toca(&self, o: &Caixa) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }

    /// No mesmo lugar, com folga de 3 em cada lado.
    pub fn quase(&self, o: &Caixa) -> bool {
        let perto = |a: f32, b: f32| (a - b).abs() <= 3.0;
        perto(self.x0, o.x0) && perto(self.y0, o.y0) && perto(self.x1, o.x1) && perto(self.y1, o.y1)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub caixa: Caixa,
    pub texto: String,
    pub tamanho: f32,
    pub negrito: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Imagem {
    pub caixa: Caixa,
    /// O lugar dela nas medidas do leitor, para recortar.
    pub original: zylos_pdf::Caixa,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pagina {
    pub largura: f32,
    pub altura: f32,
    pub linhas: Vec<Linha>,
    pub imagens: Vec<Imagem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Titulo {
    /// Índice da página, a partir de 0.
    pub pagina: usize,
    pub nivel: usize,
    pub texto: String,
}

/// As medidas daqui são em pontos de 108 por polegada; as do leitor, de 72.
const ESCALA: f32 = 1.5;

/// A página do leitor de PDF, só com o texto em pé.
pub fn de(p: &zylos_pdf::Pagina) -> Pagina {
    let retos = p.trechos.iter().filter(|t| t.giro == 0);
    Pagina {
        largura: p.largura * ESCALA,
        altura: p.altura * ESCALA,
        linhas: retos
            .map(|t| Linha {
                caixa: caixa_de(t.caixa),
                texto: junto(&t.texto),
                tamanho: (t.tamanho * ESCALA).round(),
                negrito: t.negrito,
            })
            .collect(),
        imagens: p
            .figuras
            .iter()
            .map(|c| Imagem {
                caixa: caixa_de(*c),
                original: *c,
            })
            .collect(),
    }
}

fn caixa_de(c: zylos_pdf::Caixa) -> Caixa {
    Caixa {
        x0: c.x0 * ESCALA,
        y0: c.y0 * ESCALA,
        x1: c.x1 * ESCALA,
        y1: c.y1 * ESCALA,
    }
}

/// Espaços e quebras viram um espaço só.
pub(crate) fn junto(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// O tamanho de letra em que há mais texto.
fn corpo(paginas: &[Pagina]) -> f32 {
    let mut quanto: HashMap<u32, usize> = HashMap::new();
    for l in paginas.iter().flat_map(|p| &p.linhas) {
        *quanto.entry(l.tamanho.to_bits()).or_default() += l.texto.chars().count();
    }
    let maior = quanto.into_iter().max_by_key(|(t, n)| (*n, Reverse(*t)));
    maior.map_or(0.0, |(t, _)| f32::from_bits(t))
}

/// Cabeçalhos e rodapés: a mesma linha, fora os números, em 3 páginas (ou nas 2 que há).
fn repetidas(paginas: &[Pagina]) -> HashSet<String> {
    let mut em: HashMap<String, HashSet<usize>> = HashMap::new();
    for (i, p) in paginas.iter().enumerate() {
        for l in &p.linhas {
            em.entry(sem_numeros(&l.texto)).or_default().insert(i);
        }
    }
    let minimo = if paginas.len() == 2 { 2 } else { 3 };
    em.retain(|_, p| p.len() >= minimo);
    em.into_keys().collect()
}

fn sem_numeros(t: &str) -> String {
    t.chars()
        .map(|c| if c.is_ascii_digit() { '#' } else { c })
        .collect()
}

/// Quantas partes tem a numeração do começo: `2.3 Prazos` tem 2, `IV – Multa` tem 1.
fn numeracao(t: &str) -> Option<usize> {
    let (n, resto) = t.split_once(' ')?;
    let romano = |s: &str| !s.is_empty() && s.chars().all(|c| "IVXLCDM".contains(c));
    if n.starts_with(|c: char| c.is_ascii_digit()) {
        let partes: Vec<&str> = n.trim_end_matches('.').split('.').collect();
        let so_numeros = partes
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
        return (n.contains('.') && so_numeros).then_some(partes.len());
    }
    let marcado = n.ends_with('.') || resto.starts_with(['–', '-', '—']);
    (marcado && romano(n.trim_end_matches('.'))).then_some(1)
}

/// O PDF costuma trazer o número do título num trecho à parte: aqui ele se junta ao texto.
fn com_o_numero(paginas: &[Pagina]) -> Vec<Pagina> {
    let so_numero = |t: &str| {
        t.starts_with(|c: char| c.is_ascii_digit())
            && t.chars().all(|c| c.is_ascii_digit() || c == '.')
    };
    let mut paginas = paginas.to_vec();
    for p in &mut paginas {
        let linhas = std::mem::take(&mut p.linhas);
        for l in linhas {
            match p.linhas.last_mut() {
                Some(n)
                    if so_numero(&n.texto)
                        && (n.tamanho, n.negrito) == (l.tamanho, l.negrito)
                        && (n.caixa.centro_y() - l.caixa.centro_y()).abs() < 2.0
                        && (0.0..l.caixa.altura() * 2.0).contains(&(l.caixa.x0 - n.caixa.x1)) =>
                {
                    n.texto = format!("{} {}", n.texto, l.texto);
                    n.caixa = n.caixa.unir(&l.caixa);
                }
                _ => p.linhas.push(l),
            }
        }
    }
    paginas
}

/// Os títulos, na ordem do documento: letra maior que a do corpo, ou negrito em maiúsculas ou
/// numerado, numa linha só dela.
pub fn titulos(paginas: &[Pagina]) -> Vec<Titulo> {
    let paginas = &com_o_numero(paginas);
    let corpo = corpo(paginas);
    let fora = repetidas(paginas);
    let grande = |l: &Linha| corpo > 0.0 && l.tamanho >= corpo * 1.15;
    let serve = |l: &Linha, p: &Pagina| {
        let letras = l.texto.chars().filter(|c| c.is_alphabetic()).count();
        let sozinha = p
            .linhas
            .iter()
            .filter(|o| o.caixa.centro_y() > l.caixa.y0 && o.caixa.centro_y() < l.caixa.y1)
            .count()
            == 1;
        let maiusculas = !l.texto.chars().any(char::is_lowercase);
        letras >= 3
            && l.texto.chars().count() <= 120
            && !l.texto.ends_with(['.', ',', ';'])
            && (grande(l) || (l.negrito && (maiusculas || numeracao(&l.texto).is_some())))
            && sozinha
            && !fora.contains(&sem_numeros(&l.texto))
            && crate::marcar::legenda(&l.texto).is_none()
    };
    let achadas: Vec<(usize, &Linha)> = paginas
        .iter()
        .enumerate()
        .flat_map(|(i, p)| p.linhas.iter().map(move |l| (i, p, l)))
        .filter(|(_, p, l)| serve(l, p))
        .map(|(i, _, l)| (i, l))
        .collect();
    let mut tamanhos: Vec<f32> = achadas
        .iter()
        .filter(|(_, l)| grande(l))
        .map(|(_, l)| l.tamanho)
        .collect();
    tamanhos.sort_by(|a, b| b.total_cmp(a));
    tamanhos.dedup_by(|a, b| (*a - *b).abs() < 1.0);

    let mut out: Vec<Titulo> = Vec::new();
    let mut anterior: Option<(usize, &Linha)> = None;
    for (pagina, l) in achadas {
        let continua = anterior.is_some_and(|(p, a)| {
            p == pagina
                && a.tamanho == l.tamanho
                && a.negrito == l.negrito
                && numeracao(&l.texto).is_none()
                && (0.0..a.caixa.altura()).contains(&(l.caixa.y0 - a.caixa.y1).max(0.0))
                && l.caixa.y0 > a.caixa.y0
        });
        anterior = Some((pagina, l));
        if let Some(t) = out.last_mut().filter(|_| continua) {
            if t.texto.chars().count() + l.texto.chars().count() < 160 {
                t.texto = format!("{} {}", t.texto, l.texto);
                continue;
            }
        }
        let nivel = if grande(l) {
            let i = tamanhos.iter().position(|t| (t - l.tamanho).abs() < 1.0);
            i.map_or(5, |i| (i + 1).min(5))
        } else {
            tamanhos.len().min(5) + numeracao(&l.texto).unwrap_or(1)
        };
        out.push(Titulo {
            pagina,
            nivel: nivel.min(6),
            texto: l.texto.clone(),
        });
    }
    out
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Uma linha de altura 10 no corpo 12.
    pub(crate) fn linha(texto: &str, x0: f32, x1: f32, y0: f32) -> Linha {
        Linha {
            caixa: Caixa {
                x0,
                y0,
                x1,
                y1: y0 + 10.0,
            },
            texto: texto.into(),
            tamanho: 12.0,
            negrito: false,
        }
    }

    #[test]
    fn numero_do_titulo_num_trecho_a_parte() {
        let com = |texto: &str, x0, x1, y, negrito| Linha {
            negrito,
            ..linha(texto, x0, x1, y)
        };
        let p = Pagina {
            linhas: vec![
                com("3.2", 90.0, 109.0, 10.0, true),
                com("Prazos", 124.0, 185.0, 10.0, true),
                com("12", 90.0, 109.0, 40.0, false),
                com(
                    "dias corridos, contados da entrega",
                    124.0,
                    424.0,
                    40.0,
                    false,
                ),
            ],
            ..Default::default()
        };
        let ts = titulos(&[p]);
        let ts: Vec<_> = ts.iter().map(|t| t.texto.as_str()).collect();
        assert_eq!(ts, ["3.2 Prazos"]);
    }

    #[test]
    fn titulo_pelo_tamanho_pelo_negrito_e_sem_cabecalho() {
        let pagina = |titulo: &str| {
            let com = |texto: &str, y, tamanho, negrito| Linha {
                tamanho,
                negrito,
                ..linha(texto, 0.0, 90.0, y)
            };
            Pagina {
                largura: 100.0,
                altura: 200.0,
                linhas: vec![
                    com("Relatório de 2024", 0.0, 20.0, true),
                    com(titulo, 20.0, 18.0, false),
                    linha("Texto comum do corpo do documento", 0.0, 90.0, 40.0),
                    com("DA MULTA", 60.0, 12.0, true),
                    com("2.1 Prazos", 80.0, 12.0, true),
                    com("importante", 100.0, 12.0, true),
                ],
                imagens: vec![],
            }
        };
        let ts = titulos(&[pagina("Um"), pagina("Introdução"), pagina("Fim de tudo")]);
        let ts: Vec<_> = ts.iter().map(|t| (t.nivel, t.texto.as_str())).collect();
        // A multa e os prazos repetem nas 3 páginas, como um cabeçalho; "Um" é curto demais.
        assert_eq!(ts, [(1, "Introdução"), (1, "Fim de tudo")]);
        let uma = titulos(&[pagina("Introdução")]);
        let uma: Vec<_> = uma.iter().map(|t| (t.nivel, t.texto.as_str())).collect();
        assert_eq!(
            uma,
            [
                (1, "Relatório de 2024"),
                (2, "Introdução"),
                (3, "DA MULTA"),
                (4, "2.1 Prazos")
            ]
        );
    }
}
