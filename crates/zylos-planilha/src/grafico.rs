//! Gráficos da planilha em SVG (F47.11): barras, linhas, pizza e dispersão.
//!
//! Lê um intervalo assim: a primeira coluna são os rótulos (ou o X, na dispersão), as outras
//! são as séries. Se a primeira linha não tem número nas séries, ela é o cabeçalho (nomes das
//! séries). Células vazias ou com texto nas séries ficam de fora. O SVG não tem script nem
//! nada externo: dá para publicar como artefato ou pôr num `<img>`.

use std::fmt::Write as _;

use ironcalc::base::cell::CellValue;

use crate::{Erro, Planilha};

/// Até quantas categorias e séries entram (o resto fica de fora, com aviso no título).
pub const MAX_PONTOS: usize = 500;
pub const MAX_SERIES: usize = 8;

const LARGURA: f64 = 640.0;
const ALTURA: f64 = 400.0;
const MARGEM: (f64, f64, f64, f64) = (48.0, 20.0, 64.0, 56.0); // cima, direita, baixo, esquerda
/// Largura média de uma letra no tamanho 12, com folga.
const LARGURA_DA_LETRA: f64 = 7.5;
const CORES: [&str; MAX_SERIES] = [
    "#2563eb", "#f97316", "#16a34a", "#dc2626", "#9333ea", "#0891b2", "#ca8a04", "#db2777",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoGrafico {
    Barras,
    Linhas,
    Pizza,
    Dispersao,
}

impl std::str::FromStr for TipoGrafico {
    type Err = Erro;
    fn from_str(s: &str) -> Result<Self, Erro> {
        match s.trim() {
            "barras" => Ok(Self::Barras),
            "linhas" => Ok(Self::Linhas),
            "pizza" => Ok(Self::Pizza),
            "dispersao" | "dispersão" => Ok(Self::Dispersao),
            o => Err(Erro::Motor(format!(
                "tipo de gráfico {o} (use barras, linhas, pizza ou dispersao)"
            ))),
        }
    }
}

/// Dados lidos do intervalo.
#[derive(Debug, Clone, PartialEq)]
pub struct Dados {
    pub rotulos: Vec<String>,
    /// (nome, valores); `None` = célula sem número.
    pub series: Vec<(String, Vec<Option<f64>>)>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn curto(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut c: String = s.chars().take(max - 1).collect();
        c.push('…');
        c
    }
}

/// Número "bonito" para a escala (1, 2, 5 × 10^n).
fn passo(intervalo: f64) -> f64 {
    if intervalo <= 0.0 || !intervalo.is_finite() {
        return 1.0;
    }
    let bruto = intervalo / 5.0;
    let p = 10f64.powf(bruto.log10().floor());
    // Intervalos minúsculos (subnormais) dão p = 0 e o SVG sairia com NaN.
    if p <= 0.0 || !p.is_finite() {
        return 1.0;
    }
    let n = bruto / p;
    p * if n <= 1.0 {
        1.0
    } else if n <= 2.0 {
        2.0
    } else if n <= 5.0 {
        5.0
    } else {
        10.0
    }
}

fn numero(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e12 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
    }
}

impl Planilha {
    /// Lê rótulos e séries de um intervalo (ver o topo do módulo).
    pub fn dados_do_grafico(&self, texto: &str) -> Result<Dados, Erro> {
        let i = self.intervalo(texto)?;
        if i.largura < 2 {
            return Err(Erro::Motor(
                "o gráfico precisa de pelo menos 2 colunas (rótulos e uma série)".into(),
            ));
        }
        if i.celulas() > (MAX_PONTOS + 1) * (MAX_SERIES + 1) {
            return Err(Erro::Grande(
                i.celulas(),
                (MAX_PONTOS + 1) * (MAX_SERIES + 1),
            ));
        }
        let m = self.modelo.get_model();
        let valor = |l: i32, c: i32| m.get_cell_value_by_index(i.aba, l, c);
        let num = |v: &CellValue| match v {
            CellValue::Number(n) if n.is_finite() => Some(*n),
            _ => None,
        };
        let colunas: Vec<i32> = (i.coluna + 1..i.coluna + i.largura)
            .take(MAX_SERIES)
            .collect();
        let mut linha0 = i.linha;
        // Cabeçalho: nenhuma série tem número na primeira linha.
        let cabecalho = colunas.iter().all(|c| {
            valor(i.linha, *c)
                .map(|v| num(&v).is_none())
                .unwrap_or(true)
        });
        let nomes: Vec<String> = colunas
            .iter()
            .enumerate()
            .map(|(k, c)| {
                if cabecalho {
                    m.get_formatted_cell_value(i.aba, i.linha, *c)
                        .unwrap_or_default()
                } else {
                    format!("Série {}", k + 1)
                }
            })
            .collect();
        if cabecalho {
            linha0 += 1;
        }
        let mut rotulos = Vec::new();
        let mut series: Vec<(String, Vec<Option<f64>>)> =
            nomes.into_iter().map(|n| (n, Vec::new())).collect();
        for l in (linha0..i.linha + i.altura).take(MAX_PONTOS) {
            rotulos.push(m.get_formatted_cell_value(i.aba, l, i.coluna)?);
            for (k, c) in colunas.iter().enumerate() {
                series[k].1.push(num(&valor(l, *c)?));
            }
        }
        if rotulos.is_empty() || series.iter().all(|s| s.1.iter().all(Option::is_none)) {
            return Err(Erro::Motor(
                "o intervalo não tem números para o gráfico".into(),
            ));
        }
        Ok(Dados { rotulos, series })
    }

    /// SVG do gráfico de um intervalo.
    pub fn grafico_svg(
        &self,
        intervalo: &str,
        tipo: TipoGrafico,
        titulo: &str,
    ) -> Result<String, Erro> {
        Ok(svg(&self.dados_do_grafico(intervalo)?, tipo, titulo))
    }
}

/// Letras do título que cabem no desenho; o resto é cortado.
pub const MAX_TITULO: usize = 70;

/// Desenha os dados.
pub fn svg(d: &Dados, tipo: TipoGrafico, titulo: &str) -> String {
    let titulo = curto(titulo, MAX_TITULO);
    // Título comprido encolhe a letra para caber, contando negrito e maiúsculas.
    let letras = titulo.chars().count().max(1) as f64;
    let tamanho = (LARGURA * 0.95 / (letras * 0.72)).min(16.0);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {LARGURA} {ALTURA}\" \
         width=\"{LARGURA}\" height=\"{ALTURA}\" font-family=\"sans-serif\" font-size=\"12\">\
         <rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>\
         <text x=\"{}\" y=\"28\" text-anchor=\"middle\" font-size=\"{tamanho:.1}\" font-weight=\"bold\">{}</text>",
        LARGURA / 2.0,
        esc(&titulo)
    );
    match tipo {
        TipoGrafico::Pizza => pizza(&mut s, d),
        _ => eixos(&mut s, d, tipo),
    }
    legenda(&mut s, d, tipo);
    s.push_str("</svg>");
    s
}

/// Itens por linha da legenda: com 4, cabem nomes de 18 letras.
const POR_LINHA: usize = 4;

fn legenda(s: &mut String, d: &Dados, tipo: TipoGrafico) {
    // Na pizza a legenda são os rótulos; nos outros, as séries (só se houver mais de uma).
    let itens: Vec<&str> = match tipo {
        TipoGrafico::Pizza => d
            .rotulos
            .iter()
            .map(String::as_str)
            .take(MAX_SERIES)
            .collect(),
        _ if d.series.len() > 1 => d.series.iter().map(|x| x.0.as_str()).collect(),
        _ => return,
    };
    let passo_x = (LARGURA - 40.0) / itens.len().clamp(1, POR_LINHA) as f64;
    let linhas = itens.len().div_ceil(POR_LINHA);
    for (k, nome) in itens.iter().enumerate() {
        let x = 20.0 + (k % POR_LINHA) as f64 * passo_x;
        let y = ALTURA - 8.0 - (linhas - 1 - k / POR_LINHA) as f64 * 16.0;
        let _ = write!(
            s,
            "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"10\" height=\"10\" fill=\"{}\"/>\
             <text x=\"{:.1}\" y=\"{y:.1}\">{}</text>",
            y - 9.0,
            CORES[k % CORES.len()],
            x + 14.0,
            esc(&curto(nome, 18))
        );
    }
}

fn pizza(s: &mut String, d: &Dados) {
    let valores: Vec<f64> = d.series[0]
        .1
        .iter()
        .map(|v| v.unwrap_or(0.0).max(0.0))
        .collect();
    let total: f64 = valores.iter().sum();
    let (cx, cy, r) = (LARGURA / 2.0, (ALTURA - 40.0) / 2.0 + 20.0, 130.0);
    if total <= 0.0 {
        let _ = write!(
            s,
            "<text x=\"{cx}\" y=\"{cy}\" text-anchor=\"middle\">sem valores positivos</text>"
        );
        return;
    }
    let mut ang = -std::f64::consts::FRAC_PI_2;
    for (k, v) in valores.iter().enumerate() {
        if *v <= 0.0 {
            continue;
        }
        let fatia = v / total * std::f64::consts::TAU;
        let cor = CORES[k % CORES.len()];
        if (fatia - std::f64::consts::TAU).abs() < 1e-9 {
            let _ = write!(
                s,
                "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{cor}\"/>"
            );
        } else {
            let (x1, y1) = (cx + r * ang.cos(), cy + r * ang.sin());
            let fim = ang + fatia;
            let (x2, y2) = (cx + r * fim.cos(), cy + r * fim.sin());
            let grande = u8::from(fatia > std::f64::consts::PI);
            let _ = write!(
                s,
                "<path d=\"M{cx:.1},{cy:.1} L{x1:.1},{y1:.1} A{r},{r} 0 {grande} 1 {x2:.1},{y2:.1} Z\" \
                 fill=\"{cor}\" stroke=\"#fff\"><title>{}: {}</title></path>",
                esc(&d.rotulos[k]),
                numero(*v)
            );
        }
        ang += fatia;
    }
}

fn eixos(s: &mut String, d: &Dados, tipo: TipoGrafico) {
    let (cima, dir, baixo, esq) = MARGEM;
    let (w, h) = (LARGURA - esq - dir, ALTURA - cima - baixo);
    let todos = d.series.iter().flat_map(|x| x.1.iter().flatten().copied());
    let (mut min, mut max) = todos.fold((0.0f64, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    if max <= min {
        max = min + 1.0;
    }
    let p = passo(max - min);
    min = (min / p).floor() * p;
    max = (max / p).ceil() * p;
    let y_de = |v: f64| cima + h - (v - min) / (max - min) * h;

    // X da dispersão vem dos rótulos (numéricos); os outros usam categorias.
    let xs: Vec<Option<f64>> = d
        .rotulos
        .iter()
        .map(|r| r.replace(',', "").parse().ok())
        .collect();
    let (xmin, xmax) = xs
        .iter()
        .flatten()
        .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let n = d.rotulos.len().max(1) as f64;
    let x_cat = |k: usize| esq + (k as f64 + 0.5) * w / n;
    let x_num = |v: f64| {
        if xmax > xmin {
            esq + (v - xmin) / (xmax - xmin) * w
        } else {
            esq + w / 2.0
        }
    };

    // Grade e escala.
    let mut v = min;
    while v <= max + p / 2.0 {
        let y = y_de(v);
        let _ = write!(
            s,
            "<line x1=\"{esq}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"#e5e7eb\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#6b7280\">{}</text>",
            esq + w,
            esq - 6.0,
            y + 4.0,
            numero(v)
        );
        v += p;
    }
    // Rótulos do X: entra o que não encosta no anterior nem passa da borda.
    let mut rotulos: Vec<(f64, String)> = d
        .rotulos
        .iter()
        .enumerate()
        .filter_map(|(k, r)| {
            let x = match tipo {
                TipoGrafico::Dispersao => x_num(xs[k]?),
                _ => x_cat(k),
            };
            Some((x, curto(r, 12)))
        })
        .collect();
    rotulos.sort_by(|a, b| a.0.total_cmp(&b.0));
    let letras = rotulos.iter().map(|(_, r)| r.chars().count()).max();
    let largura = letras.unwrap_or(0) as f64 * LARGURA_DA_LETRA + 4.0;
    let mut anterior = f64::MIN;
    for (x, r) in rotulos {
        if x - anterior < largura || x + largura / 2.0 > LARGURA {
            continue;
        }
        anterior = x;
        let _ = write!(
            s,
            "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#374151\">{}</text>",
            cima + h + 18.0,
            esc(&r)
        );
    }
    let _ = write!(
        s,
        "<line x1=\"{esq}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#9ca3af\"/>",
        esq + w,
        y_de(0f64.clamp(min, max)),
        y_de(0f64.clamp(min, max))
    );

    let ns = d.series.len() as f64;
    for (k, (nome, vals)) in d.series.iter().enumerate() {
        let cor = CORES[k % CORES.len()];
        match tipo {
            TipoGrafico::Barras => {
                let largura_grupo = w / n * 0.8;
                let lb = largura_grupo / ns;
                for (j, val) in vals.iter().enumerate() {
                    let Some(val) = val else { continue };
                    let x = x_cat(j) - largura_grupo / 2.0 + k as f64 * lb;
                    let (y0, y1) = (y_de(0f64.clamp(min, max)), y_de(*val));
                    let _ = write!(
                        s,
                        "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{cor}\">\
                         <title>{}: {}</title></rect>",
                        y0.min(y1),
                        lb.max(1.0),
                        (y0 - y1).abs(),
                        esc(nome),
                        numero(*val)
                    );
                }
            }
            TipoGrafico::Linhas => {
                let pts: Vec<String> = vals
                    .iter()
                    .enumerate()
                    .filter_map(|(j, v)| v.map(|v| format!("{:.1},{:.1}", x_cat(j), y_de(v))))
                    .collect();
                let _ = write!(
                    s,
                    "<polyline points=\"{}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"2\"/>",
                    pts.join(" ")
                );
            }
            TipoGrafico::Dispersao => {
                for (j, val) in vals.iter().enumerate() {
                    if let (Some(xv), Some(yv)) = (xs[j], val) {
                        let _ = write!(
                            s,
                            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{cor}\"/>",
                            x_num(xv),
                            y_de(*yv)
                        );
                    }
                }
            }
            TipoGrafico::Pizza => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passo_nunca_e_zero_nem_nan() {
        assert_eq!(passo(5e-324), 1.0);
        assert_eq!(passo(0.0), 1.0);
        assert_eq!(passo(10.0), 2.0);
    }

    fn exemplo() -> Planilha {
        let mut p = Planilha::nova("g").unwrap();
        let pares: Vec<(String, String)> = [
            ("A1", "Mês"),
            ("B1", "Receita"),
            ("C1", "Custo"),
            ("A2", "jan"),
            ("B2", "100"),
            ("C2", "60"),
            ("A3", "fev"),
            ("B3", "=B2*1.5"),
            ("C3", "70"),
            ("A4", "mar"),
            ("B4", "x"),
            ("C4", "-10"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        p.escrever(&pares).unwrap();
        p
    }

    #[test]
    fn le_cabecalho_series_e_formulas() {
        let d = exemplo().dados_do_grafico("A1:C4").unwrap();
        assert_eq!(d.rotulos, ["jan", "fev", "mar"]);
        assert_eq!(
            d.series[0],
            ("Receita".into(), vec![Some(100.0), Some(150.0), None])
        );
        assert_eq!(d.series[1].1, [Some(60.0), Some(70.0), Some(-10.0)]);
        let sem = exemplo().dados_do_grafico("A2:B3").unwrap();
        assert_eq!(sem.series[0].0, "Série 1");
        assert!(exemplo().dados_do_grafico("A1:A4").is_err());
        assert!(exemplo().dados_do_grafico("A1:A1").is_err());
    }

    #[test]
    fn rotulos_do_x_nao_se_sobrepoem() {
        let d = Dados {
            rotulos: (0..40)
                .map(|i| format!("{}", (i * 7) % 40 + 1000))
                .collect(),
            series: vec![("Valor".into(), vec![Some(1.0); 40])],
        };
        for tipo in [TipoGrafico::Barras, TipoGrafico::Dispersao] {
            let s = svg(&d, tipo, "t");
            let xs: Vec<f64> = s
                .split("<text x=\"")
                .filter(|t| t.contains("#374151"))
                .map(|t| t.split('"').next().unwrap().parse().unwrap())
                .collect();
            assert!(xs.len() > 10, "{tipo:?}: {xs:?}");
            assert!(
                xs.windows(2).all(|p| p[1] - p[0] >= 34.0),
                "{tipo:?}: {xs:?}"
            );
        }
    }

    #[test]
    fn os_quatro_tipos_saem_como_svg_seguro() {
        let p = exemplo();
        for t in ["barras", "linhas", "pizza", "dispersao"] {
            let s = p
                .grafico_svg("A1:C4", t.parse().unwrap(), "<b>Vendas</b> & custos")
                .unwrap();
            assert!(s.starts_with("<svg") && s.ends_with("</svg>"), "{t}");
            assert!(s.contains("&lt;b&gt;Vendas&lt;/b&gt; &amp; custos"), "{t}");
            assert!(!s.contains("<script") && !s.contains("href"), "{t}");
        }
        assert!(
            p.grafico_svg("A1:C4", TipoGrafico::Barras, "t")
                .unwrap()
                .matches("<rect")
                .count()
                >= 6
        );
        assert!(p
            .grafico_svg("A1:C4", TipoGrafico::Pizza, "t")
            .unwrap()
            .contains("<path"));
        assert!("rosca".parse::<TipoGrafico>().is_err());
        assert_eq!(passo(97.0), 20.0);
        assert_eq!(passo(0.0), 1.0);
    }
}
