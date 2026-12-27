//! As posições do texto e das imagens de um PDF, lidas da saída de `pdftohtml -xml` (34.7), e os
//! títulos que o tamanho da letra e o negrito mostram.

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
    pub arquivo: String,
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

/// As páginas do XML. O que vier torto é pulado: a leitura nunca falha por causa de um elemento.
pub fn ler(xml: &str) -> Vec<Pagina> {
    let mut fontes: HashMap<&str, (f32, bool)> = HashMap::new();
    let mut paginas: Vec<Pagina> = Vec::new();
    for pedaco in xml.split('<').skip(1) {
        let Some((tag, _)) = pedaco.split_once('>') else {
            continue;
        };
        let nome = tag.split_whitespace().next().unwrap_or_default();
        let numero = |n: &str| atributo(tag, n)?.parse::<f32>().ok();
        match nome {
            "fontspec" => {
                if let (Some(id), Some(t)) = (atributo(tag, "id"), numero("size")) {
                    let familia = atributo(tag, "family").unwrap_or_default();
                    fontes.insert(id, (t, e_negrito(familia)));
                }
            }
            "page" => paginas.push(Pagina {
                largura: numero("width").unwrap_or_default(),
                altura: numero("height").unwrap_or_default(),
                ..Default::default()
            }),
            "image" => {
                let arquivo = atributo(tag, "src").and_then(|s| s.rsplit(['/', '\\']).next());
                if let (Some(p), Some(caixa), Some(a)) =
                    (paginas.last_mut(), caixa_de(tag), arquivo)
                {
                    p.imagens.push(Imagem {
                        caixa,
                        arquivo: entidades(a),
                    });
                }
            }
            "text" => {
                // `pedaco` acaba no próximo `<`: o miolo inteiro sai do XML, até `</text>`.
                let inicio = pedaco.as_ptr() as usize - xml.as_ptr() as usize + tag.len() + 1;
                let miolo = xml[inicio..].split("</text>").next().unwrap_or_default();
                let (Some(p), Some(caixa)) = (paginas.last_mut(), caixa_de(tag)) else {
                    continue;
                };
                let fonte = atributo(tag, "font").and_then(|f| fontes.get(f));
                let (tamanho, negrito) = fonte.copied().unwrap_or_default();
                let linha = Linha {
                    caixa,
                    texto: sem_tags(miolo),
                    tamanho,
                    negrito: negrito || todo_negrito(miolo),
                };
                // Texto repetido por cima de si mesmo é negrito falso.
                let repetida = p
                    .linhas
                    .iter()
                    .any(|l| l.texto == linha.texto && l.caixa.quase(&caixa));
                if !linha.texto.is_empty() && !repetida {
                    p.linhas.push(linha);
                }
            }
            _ => {}
        }
    }
    paginas
}

/// O `pdftohtml` só marca `<b>` quando a letra se chama "Bold"; as do LaTeX têm outros nomes.
fn e_negrito(familia: &str) -> bool {
    let f = familia.to_lowercase();
    f.contains("bold") || f.contains("cmbx") || f.ends_with("-medi")
}

fn atributo<'a>(tag: &'a str, nome: &str) -> Option<&'a str> {
    let (_, resto) = tag.split_once(&format!(" {nome}=\""))?;
    resto.split('"').next()
}

fn caixa_de(tag: &str) -> Option<Caixa> {
    let n = |nome: &str| atributo(tag, nome)?.parse::<f32>().ok();
    let (x0, y0) = (n("left")?, n("top")?);
    Some(Caixa {
        x0,
        y0,
        x1: x0 + n("width")?,
        y1: y0 + n("height")?,
    })
}

fn sem_tags(miolo: &str) -> String {
    let mut t = String::new();
    for (i, parte) in miolo.split('<').enumerate() {
        let texto = if i == 0 {
            parte
        } else {
            parte.split_once('>').map_or("", |x| x.1)
        };
        t.push_str(texto);
    }
    junto(&entidades(&t))
}

fn todo_negrito(miolo: &str) -> bool {
    let m = miolo.trim();
    let dentro = m.strip_prefix("<b>").and_then(|m| m.strip_suffix("</b>"));
    dentro.is_some_and(|d| !d.contains("</b>"))
}

/// Espaços e quebras viram um espaço só.
pub(crate) fn junto(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn entidades(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut resto = t;
    while let Some((antes, depois)) = resto.split_once('&') {
        out.push_str(antes);
        let achada = depois
            .split_once(';')
            .and_then(|(e, r)| Some((entidade(e)?, r)));
        match achada {
            Some((c, r)) => {
                out.push(c);
                resto = r;
            }
            None => {
                out.push('&');
                resto = depois;
            }
        }
    }
    out + resto
}

fn entidade(e: &str) -> Option<char> {
    Some(match e {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => {
            let n = e.strip_prefix('#')?;
            let v = match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok()?,
                None => n.parse().ok()?,
            };
            char::from_u32(v)?
        }
    })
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
    fn le_o_xml_do_poppler() {
        let xml = r##"<page number="1" position="absolute" top="0" left="0" height="1263" width="892">
	<fontspec id="0" size="24" family="Helvetica" color="#000000"/>
<image top="483" left="90" width="300" height="180" src="pasta/out-1_1.png"/>
<text top="76" left="90" width="156" height="22" font="0"><b>1. Resultados</b></text>
<text top="76" left="91" width="156" height="22" font="0"><b>1. Resultados</b></text>
<text top="126" left="90" width="433" height="15" font="1">Texto <i>do</i> <a href="x">link</a> &amp;&#160;mais</text>
<text top="150" left="90" width="4" height="15" font="1"> </text>
</page>
<page number="2" height="1263" width="892">
<text top="76" left="90" width="156" height="22" font="0">Fim</text>
</page>"##;
        let ps = ler(xml);
        assert_eq!(ps.len(), 2);
        let (a, b) = (&ps[0].linhas[0], &ps[0].linhas[1]);
        assert_eq!(ps[0].linhas.len(), 2);
        assert_eq!(
            (a.texto.as_str(), a.tamanho, a.negrito),
            ("1. Resultados", 24.0, true)
        );
        assert_eq!(
            (b.texto.as_str(), b.tamanho, b.negrito),
            ("Texto do link & mais", 0.0, false)
        );
        assert_eq!(ps[0].imagens[0].arquivo, "out-1_1.png");
        assert_eq!(ps[1].linhas[0].tamanho, 24.0);
    }

    #[test]
    fn numero_do_titulo_num_trecho_a_parte() {
        let xml = r##"<page number="1" height="800" width="600">
<fontspec id="0" size="15" family="ABCDEF+NimbusRomNo9L-Medi"/>
<fontspec id="1" size="15" family="ABCDEF+NimbusRomNo9L-Regu"/>
<text top="10" left="90" width="19" height="13" font="0">3.2</text>
<text top="10" left="124" width="61" height="13" font="0">Prazos</text>
<text top="40" left="90" width="19" height="13" font="1">12</text>
<text top="40" left="124" width="300" height="13" font="1">dias corridos, contados da entrega</text>
</page>"##;
        let ts = titulos(&ler(xml));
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
