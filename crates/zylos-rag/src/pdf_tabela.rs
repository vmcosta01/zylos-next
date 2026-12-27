//! Acha tabelas numa página de PDF pela posição dos textos (34.7). O PDF não diz o que é tabela:
//! o que se vê são fileiras de textos curtos alinhados em colunas.

use crate::pdf_xml::{Caixa, Linha};

pub struct TabelaPdf {
    pub caixa: Caixa,
    pub markdown: String,
    /// Índices, em ordem, das linhas que entraram.
    pub usadas: Vec<usize>,
}

/// Textos vizinhos da mesma altura.
struct Celula {
    caixa: Caixa,
    linhas: Vec<usize>,
}

type Fileira = Vec<Celula>;

/// As tabelas da página, de cima para baixo.
pub fn achar(linhas: &[Linha], largura_pagina: f32) -> Vec<TabelaPdf> {
    let mut alturas: Vec<f32> = linhas.iter().map(|l| l.caixa.altura()).collect();
    alturas.sort_by(f32::total_cmp);
    let Some(&altura) = alturas.get(alturas.len() / 2).filter(|a| **a > 0.0) else {
        return Vec::new();
    };
    let fileiras = fileiras(linhas, altura);
    let mut out = Vec::new();
    let mut i = 0;
    while i < fileiras.len() {
        let fim = fim_do_trecho(&fileiras[i..], altura) + i;
        out.extend(tabela(&fileiras[i..fim], linhas, altura, largura_pagina));
        i = fim;
    }
    out
}

fn fileiras(linhas: &[Linha], altura: f32) -> Vec<Fileira> {
    let mut ordem: Vec<usize> = (0..linhas.len()).collect();
    ordem.sort_by(|a, b| {
        let y = |i: &usize| linhas[*i].caixa.centro_y();
        y(a).total_cmp(&y(b))
    });
    let centro = |i: usize| linhas[i].caixa.centro_y();
    let grupos = ordem.chunk_by(|a, b| centro(*b) - centro(*a) < altura / 2.0);
    grupos
        .map(|g| {
            let mut g = g.to_vec();
            g.sort_by(|a, b| linhas[*a].caixa.x0.total_cmp(&linhas[*b].caixa.x0));
            let mut celulas: Fileira = Vec::new();
            for i in g {
                let c = linhas[i].caixa;
                match celulas.last_mut() {
                    Some(u) if c.x0 - u.caixa.x1 < altura => {
                        u.caixa = u.caixa.unir(&c);
                        u.linhas.push(i);
                    }
                    _ => celulas.push(Celula {
                        caixa: c,
                        linhas: vec![i],
                    }),
                }
            }
            celulas
        })
        .collect()
}

fn caixa_da(f: &[Celula]) -> Caixa {
    let caixas = f.iter().map(|c| c.caixa);
    caixas.reduce(|a, b| a.unir(&b)).unwrap_or(Caixa {
        x0: 0.0,
        y0: 0.0,
        x1: 0.0,
        y1: 0.0,
    })
}

fn distancia(cima: &[Celula], baixo: &[Celula]) -> f32 {
    caixa_da(baixo).y0 - caixa_da(cima).y1
}

/// Quantas fileiras, a partir da primeira, podem ser de uma tabela só (sempre pelo menos 1).
fn fim_do_trecho(fs: &[Fileira], altura: f32) -> usize {
    let mut n = 1;
    if fs[0].len() < 2 {
        return n;
    }
    while let Some(f) = fs.get(n) {
        let longe = distancia(&fs[n - 1], f);
        // Uma célula sozinha só entra como continuação da de cima.
        let continua = |c: &Celula| {
            longe < altura
                && fs[..n]
                    .iter()
                    .flatten()
                    .any(|d| c.caixa.x0 >= d.caixa.x0 - altura && c.caixa.x1 <= d.caixa.x1 + altura)
        };
        if longe > 3.0 * altura || (f.len() == 1 && !continua(&f[0])) {
            break;
        }
        n += 1;
    }
    // A última fileira de uma célula só costuma ser o parágrafo seguinte, a menos que esteja colada.
    while n > 1 && fs[n - 1].len() == 1 && distancia(&fs[n - 2], &fs[n - 1]) >= 0.6 * altura {
        n -= 1;
    }
    n
}

/// As faixas horizontais das colunas, pelas fileiras com o número de células mais comum.
fn colunas(fs: &[Fileira]) -> Vec<(f32, f32)> {
    let quantas = |n: usize| fs.iter().filter(|f| f.len() == n).count();
    let comum = fs.iter().map(Vec::len).max_by_key(|n| (quantas(*n), *n));
    let mut faixas: Vec<(f32, f32)> = fs
        .iter()
        .filter(|f| Some(f.len()) == comum)
        .flatten()
        .map(|c| (c.caixa.x0, c.caixa.x1))
        .collect();
    faixas.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f32, f32)> = Vec::new();
    for f in faixas {
        match out.last_mut() {
            Some(u) if f.0 < u.1 => u.1 = u.1.max(f.1),
            _ => out.push(f),
        }
    }
    out
}

/// A coluna com que a célula mais se cruza ou, se nenhuma, a mais próxima.
fn coluna_de(c: &Celula, colunas: &[(f32, f32)]) -> usize {
    let cruza = |k: &(f32, f32)| c.caixa.x1.min(k.1) - c.caixa.x0.max(k.0);
    let melhor = colunas
        .iter()
        .enumerate()
        .max_by(|a, b| cruza(a.1).total_cmp(&cruza(b.1)));
    melhor.map_or(0, |(i, _)| i)
}

fn e_numero(t: &str) -> bool {
    t.contains(|c: char| c.is_ascii_digit())
        && t.chars()
            .all(|c| c.is_ascii_digit() || " R$%.,/-–()".contains(c))
}

fn tabela(fs: &[Fileira], linhas: &[Linha], altura: f32, largura: f32) -> Option<TabelaPdf> {
    let cheias = fs.iter().filter(|f| f.len() >= 2).count();
    let colunas = colunas(fs);
    // Todas largas: é texto em colunas, não tabela.
    let texto_corrido = colunas.iter().all(|c| c.1 - c.0 > 0.3 * largura);
    if cheias < 3 || colunas.len() < 2 || texto_corrido {
        return None;
    }
    let mut grade: Vec<Vec<String>> = Vec::new();
    let por = |onde: &mut String, texto: &str| {
        if !onde.is_empty() {
            onde.push(' ');
        }
        onde.push_str(texto);
    };
    for (i, f) in fs.iter().enumerate() {
        let mut campos = vec![String::new(); colunas.len()];
        for c in f {
            let campo = &mut campos[coluna_de(c, &colunas)];
            c.linhas.iter().for_each(|l| por(campo, &linhas[*l].texto));
        }
        let colada = i > 0 && distancia(&fs[i - 1], f) < 0.6 * altura;
        match grade.last_mut() {
            // A primeira coluna vazia, ou só uma célula, colada na de cima: é o resto dela.
            // Número embaixo de número é outra fileira, por mais perto que esteja.
            Some(cima)
                if colada
                    && (campos[0].is_empty() || f.len() == 1)
                    && !cima
                        .iter()
                        .zip(&campos)
                        .any(|(a, c)| e_numero(a) && e_numero(c)) =>
            {
                let restos = cima.iter_mut().zip(&campos).filter(|(_, c)| !c.is_empty());
                restos.for_each(|(a, c)| por(a, c));
            }
            _ => grade.push(campos),
        }
    }
    if !parece_tabela(&grade) {
        return None;
    }
    let escrever = |f: &Vec<String>| {
        let campos: Vec<String> = f.iter().map(|c| c.replace('|', "\\|")).collect();
        format!("| {} |", campos.join(" | "))
    };
    let mut saida: Vec<String> = grade.iter().map(escrever).collect();
    saida.insert(1, format!("|{}", "---|".repeat(colunas.len())));
    let mut usadas: Vec<usize> = fs.iter().flatten().flat_map(|c| c.linhas.clone()).collect();
    usadas.sort_unstable();
    let caixa = fs.iter().map(|f| caixa_da(f)).reduce(|a, b| a.unir(&b))?;
    Some(TabelaPdf {
        caixa,
        markdown: saida.join("\n"),
        usadas,
    })
}

fn parece_tabela(grade: &[Vec<String>]) -> bool {
    let cheias = |f: &&Vec<String>| f.iter().filter(|c| !c.is_empty()).count() >= 2;
    let fileiras: Vec<&Vec<String>> = grade.iter().filter(cheias).collect();
    if fileiras.len() < 3 {
        return false;
    }
    let n = fileiras[0].len();
    let da_coluna = |k: usize| fileiras.iter().map(move |f| &f[k]);
    let preenchida = |k| da_coluna(k).filter(|c| !c.is_empty()).count() * 2 >= fileiras.len();
    let celulas = grade.iter().flatten().filter(|c| !c.is_empty());
    let (total, palavras) = celulas.fold((0, 0), |(t, p), c| {
        (t + 1, p + c.split_whitespace().count())
    });
    // Duas colunas sem números é formulário ("Nome: Fulano"), não tabela.
    let numerica = |k| {
        let valores = da_coluna(k).skip(1).filter(|c| !c.is_empty());
        let (n, t) = valores.fold((0, 0), |(n, t), c| (n + usize::from(e_numero(c)), t + 1));
        n * 2 > t
    };
    // Tabela de números pode ter coluna quase vazia: a que só diz o que mudou em cada grupo.
    let numericas = (0..n).filter(|k| preenchida(*k) && numerica(*k)).count();
    let cheia = (0..n).all(preenchida) || numericas >= 2;
    cheia && palavras <= 8 * total && (n > 2 || (0..n).any(numerica))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::pdf_xml::testes::linha;

    #[test]
    fn tabela_de_tres_colunas() {
        let ls = [
            linha(
                "Um parágrafo antes da tabela, de lado a lado.",
                0.0,
                500.0,
                0.0,
            ),
            linha("Parcela", 0.0, 60.0, 30.0),
            linha("Vencimento", 150.0, 220.0, 30.0),
            linha("Valor", 330.0, 360.0, 30.0),
            linha("1", 0.0, 8.0, 50.0),
            linha("10/01/2027", 150.0, 215.0, 50.0),
            linha("R$ 1.200,00", 290.0, 360.0, 50.0),
            linha("2 (com", 0.0, 40.0, 70.0),
            linha("10/02/2027", 150.0, 215.0, 70.0),
            linha("R$ 90,00", 305.0, 360.0, 70.0),
            linha("desconto)", 0.0, 55.0, 82.0),
            linha("3", 0.0, 8.0, 100.0),
            linha("a|b", 150.0, 170.0, 100.0),
            linha("R$ 7,00", 310.0, 360.0, 100.0),
            linha("Um parágrafo depois.", 0.0, 100.0, 125.0),
        ];
        let ts = achar(&ls, 600.0);
        assert_eq!(ts.len(), 1);
        assert_eq!(
            ts[0].markdown,
            "| Parcela | Vencimento | Valor |\n|---|---|---|\n\
             | 1 | 10/01/2027 | R$ 1.200,00 |\n\
             | 2 (com desconto) | 10/02/2027 | R$ 90,00 |\n\
             | 3 | a\\|b | R$ 7,00 |"
        );
        assert_eq!(ts[0].usadas, (1..14).collect::<Vec<_>>());
    }

    #[test]
    fn numeros_colados_sao_fileiras_diferentes() {
        let fileira = |a: &str, b: &str, c: &str, y| {
            let celulas = [
                linha(a, 0.0, 40.0, y),
                linha(b, 150.0, 170.0, y),
                linha(c, 300.0, 330.0, y),
            ];
            celulas.into_iter().filter(|l| !l.texto.is_empty())
        };
        let ls: Vec<Linha> = [
            fileira("Modelo", "N", "Nota", 0.0),
            fileira("base", "6", "25,8", 12.0),
            fileira("grande", "2", "23,7", 24.0),
            fileira("", "4", "25,3", 36.0),
        ]
        .into_iter()
        .flatten()
        .collect();
        let ts = achar(&ls, 600.0);
        assert!(ts[0]
            .markdown
            .ends_with("| grande | 2 | 23,7 |\n|  | 4 | 25,3 |"));
    }

    #[test]
    fn texto_em_colunas_e_formulario_nao_sao_tabela() {
        let duas = |a: (f32, f32), b: (f32, f32), x: &str, y: &str| -> Vec<Linha> {
            (0..6)
                .flat_map(|i| {
                    let alto = i as f32 * 14.0;
                    [linha(x, a.0, a.1, alto), linha(y, b.0, b.1, alto)]
                })
                .collect()
        };
        let artigo = duas(
            (0.0, 280.0),
            (320.0, 600.0),
            "texto corrido",
            "outra coluna",
        );
        assert!(achar(&artigo, 600.0).is_empty());
        let formulario = duas((0.0, 50.0), (100.0, 200.0), "Nome:", "Pessoa de exemplo");
        assert!(achar(&formulario, 600.0).is_empty());
        let precos = duas((0.0, 50.0), (100.0, 200.0), "Item", "R$ 10,00");
        assert_eq!(achar(&precos, 600.0).len(), 1);
    }
}
