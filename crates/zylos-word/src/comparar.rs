//! Compara duas versões de um contrato que chegaram sem alterações marcadas e diz tudo o que mudou
//! (F83.3).

use crate::diferenca::{casar, semelhanca, trocas};
use crate::vista::Linha;

/// Parecidas o bastante para serem a mesma cláusula, mexida.
const MESMA_CLAUSULA: f64 = 0.5;
/// Parecidas o bastante para ser uma cláusula que mudou de lugar.
const MOVIDA: f64 = 0.8;
const PALAVRAS_DE_MOVIDA: usize = 5;
const CONTEXTO: usize = 30;

/// Uma diferença entre as duas versões.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mudanca {
    Alterada(Par),
    Movida(Par),
    Renumerada(Par),
    Incluida(Linha),
    Excluida(Linha),
}

/// A mesma cláusula nas duas versões.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Par {
    pub antes: Linha,
    pub depois: Linha,
}

/// Uma troca de palavras com o que está em volta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trecho {
    pub de: String,
    pub para: String,
    /// O texto de antes e de depois da troca, em volta dela.
    pub contexto: (String, String),
}

/// As mudanças, na ordem do documento novo. Só a diferença de espaços é ignorada.
pub fn comparar(antes: &[Linha], depois: &[Linha]) -> Vec<Mudanca> {
    let textos = |l: &[Linha]| -> Vec<String> { l.iter().map(|l| sem_sobra(&l.texto)).collect() };
    let (a, b) = (textos(antes), textos(depois));
    let pares = casar(&a, &b).unwrap_or_else(|| casar_na_ordem(&a, &b));
    let mut saida = Vec::new();
    let (mut i, mut j) = (0, 0);
    let fim = std::iter::once((antes.len(), depois.len()));
    let iguais = pares
        .iter()
        .enumerate()
        .filter_map(|(i, j)| Some((i, (*j)?)));
    for (ia, jb) in iguais.chain(fim) {
        alinhar(
            antes.get(i..ia).unwrap_or_default(),
            depois.get(j..jb).unwrap_or_default(),
            &mut saida,
        );
        if let (Some(x), Some(y)) = (antes.get(ia), depois.get(jb)) {
            if x.numero != y.numero {
                saida.push(Mudanca::Renumerada(par(x, y)));
            }
        }
        (i, j) = (ia + 1, jb + 1);
    }
    juntar_movidas(saida)
}

fn par(antes: &Linha, depois: &Linha) -> Par {
    Par {
        antes: antes.clone(),
        depois: depois.clone(),
    }
}

fn sem_sobra(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Para documentos enormes: casa cada linha com a próxima igual, sem procurar a melhor sequência.
fn casar_na_ordem(a: &[String], b: &[String]) -> Vec<Option<usize>> {
    let mut proximo = 0;
    a.iter()
        .map(|x| {
            let achado = b.iter().skip(proximo).take(2_000).position(|y| y == x)?;
            proximo += achado + 1;
            Some(proximo - 1)
        })
        .collect()
}

/// Entre duas cláusulas iguais, casa as que mudaram pela semelhança, sem cruzar a ordem.
fn alinhar(antes: &[Linha], depois: &[Linha], saida: &mut Vec<Mudanca>) {
    let largura = depois.len() + 1;
    // Num buraco enorme, comparar todas com todas não acaba: sai tudo como excluído e incluído.
    let cabe = antes.len().saturating_mul(depois.len()) <= 250_000;
    let nota = |x: &Linha, y: &Linha| {
        let s = semelhanca(&x.texto, &y.texto);
        (cabe && s >= MESMA_CLAUSULA).then_some(s)
    };
    let mut melhor = vec![0.0f64; if cabe { (antes.len() + 1) * largura } else { 0 }];
    let ler = |m: &[f64], i: usize, j: usize| m.get(i * largura + j).copied().unwrap_or(0.0);
    if cabe {
        for (i, x) in antes.iter().enumerate().rev() {
            for (j, y) in depois.iter().enumerate().rev() {
                let casando = nota(x, y).map_or(0.0, |s| s + ler(&melhor, i + 1, j + 1));
                let valor = casando
                    .max(ler(&melhor, i + 1, j))
                    .max(ler(&melhor, i, j + 1));
                if let Some(casa) = melhor.get_mut(i * largura + j) {
                    *casa = valor;
                }
            }
        }
    }
    let (mut i, mut j) = (0, 0);
    loop {
        match (antes.get(i), depois.get(j)) {
            (Some(x), Some(y)) => {
                let aqui = ler(&melhor, i, j);
                if aqui > ler(&melhor, i + 1, j) && aqui > ler(&melhor, i, j + 1) {
                    saida.push(Mudanca::Alterada(par(x, y)));
                    i += 1;
                    j += 1;
                } else if aqui > ler(&melhor, i + 1, j) {
                    saida.push(Mudanca::Incluida(y.clone()));
                    j += 1;
                } else {
                    saida.push(Mudanca::Excluida(x.clone()));
                    i += 1;
                }
            }
            (Some(x), None) => {
                saida.push(Mudanca::Excluida(x.clone()));
                i += 1;
            }
            (None, Some(y)) => {
                saida.push(Mudanca::Incluida(y.clone()));
                j += 1;
            }
            (None, None) => return,
        }
    }
}

/// A excluída de um lugar que reaparece incluída em outro mudou de lugar.
fn juntar_movidas(mudancas: Vec<Mudanca>) -> Vec<Mudanca> {
    let mut excluidas: Vec<Option<Linha>> = mudancas
        .iter()
        .map(|m| match m {
            Mudanca::Excluida(l) if l.texto.split_whitespace().count() >= PALAVRAS_DE_MOVIDA => {
                Some(l.clone())
            }
            _ => None,
        })
        .collect();
    let mut origens = vec![false; mudancas.len()];
    let mut saida = Vec::new();
    for m in mudancas {
        let Mudanca::Incluida(nova) = m else {
            saida.push(m);
            continue;
        };
        let origem = excluidas
            .iter()
            .enumerate()
            .filter_map(|(i, l)| Some((i, semelhanca(&l.as_ref()?.texto, &nova.texto))))
            .filter(|(_, s)| *s >= MOVIDA)
            .max_by(|x, y| x.1.total_cmp(&y.1));
        let antes = origem.and_then(|(i, _)| {
            *origens.get_mut(i)? = true;
            excluidas.get_mut(i)?.take()
        });
        saida.push(match antes {
            Some(antes) => Mudanca::Movida(Par {
                antes,
                depois: nova,
            }),
            None => Mudanca::Incluida(nova),
        });
    }
    let mut origens = origens.into_iter();
    saida.retain(|_| !origens.next().unwrap_or(false));
    saida
}

/// As trocas de palavras entre as duas versões da cláusula.
pub fn trechos(p: &Par) -> Vec<Trecho> {
    let antes = sem_sobra(&p.antes.texto);
    let letras: Vec<char> = antes.chars().collect();
    let pedaco = |de: usize, ate: usize| -> String {
        letras
            .get(de..ate.min(letras.len()))
            .unwrap_or_default()
            .iter()
            .collect()
    };
    trocas(&antes, &sem_sobra(&p.depois.texto))
        .into_iter()
        .map(|t| {
            let volta = pedaco(t.inicio.saturating_sub(CONTEXTO), t.inicio);
            let volta = match volta.split_once(' ') {
                Some((_, resto)) if t.inicio > CONTEXTO => resto.to_string(),
                _ => volta,
            };
            let ida = pedaco(t.fim, t.fim + CONTEXTO);
            let ida = match ida.rsplit_once(' ') {
                Some((resto, _)) if t.fim + CONTEXTO < letras.len() => resto.to_string(),
                _ => ida,
            };
            Trecho {
                de: pedaco(t.inicio, t.fim).trim().to_string(),
                para: t.novo.trim().to_string(),
                contexto: (volta, ida),
            }
        })
        .collect()
}
