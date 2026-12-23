//! A menor troca de palavras entre dois textos (F83.2 e F83.3).

use std::collections::HashMap;

/// Acima disto (fichas de um lado vezes fichas do outro) o meio inteiro vira uma troca só.
const LIMITE_DE_PARES: usize = 4_000_000;

/// Troca de um trecho do texto de antes. `inicio` e `fim` contam chars; iguais, é só inserção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Troca {
    pub inicio: usize,
    pub fim: usize,
    pub novo: String,
}

/// Palavra ou número inteiro ("1.500,00", "2%"), um espaço, ou um sinal qualquer.
fn fichas(texto: &str) -> Vec<String> {
    let letras: Vec<char> = texto.chars().collect();
    let mut saida: Vec<String> = Vec::new();
    let mut em_palavra = false;
    for (i, &c) in letras.iter().enumerate() {
        let digito = |j: Option<usize>| {
            j.and_then(|j| letras.get(j))
                .is_some_and(char::is_ascii_digit)
        };
        let no_numero =
            matches!(c, '.' | ',' | '/') && digito(i.checked_sub(1)) && digito(i.checked_add(1));
        let de_palavra = c.is_alphanumeric() || no_numero || (c == '%' && em_palavra);
        match saida.last_mut() {
            Some(ultima) if de_palavra && em_palavra => ultima.push(c),
            _ => saida.push(c.to_string()),
        }
        em_palavra = de_palavra;
    }
    saida
}

/// Para cada ficha de `a`, a ficha de `b` que casa com ela na maior sequência comum.
pub(crate) fn casar<T: PartialEq>(a: &[T], b: &[T]) -> Option<Vec<Option<usize>>> {
    let comeco = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (meio_a, meio_b) = (a.get(comeco..)?, b.get(comeco..)?);
    let fim = meio_a
        .iter()
        .rev()
        .zip(meio_b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let meio_a = meio_a.get(..meio_a.len() - fim)?;
    let meio_b = meio_b.get(..meio_b.len() - fim)?;
    if meio_a.len().saturating_mul(meio_b.len()) > LIMITE_DE_PARES {
        return None;
    }
    // tabela[i][j] = tamanho da maior sequência comum de meio_a[i..] e meio_b[j..]
    let largura = meio_b.len() + 1;
    let mut tabela = vec![0u32; (meio_a.len() + 1) * largura];
    let ler = |t: &[u32], i: usize, j: usize| t.get(i * largura + j).copied().unwrap_or(0);
    for (i, x) in meio_a.iter().enumerate().rev() {
        for (j, y) in meio_b.iter().enumerate().rev() {
            let valor = if x == y {
                ler(&tabela, i + 1, j + 1) + 1
            } else {
                ler(&tabela, i + 1, j).max(ler(&tabela, i, j + 1))
            };
            if let Some(casa) = tabela.get_mut(i * largura + j) {
                *casa = valor;
            }
        }
    }
    let mut pares: Vec<Option<usize>> = (0..comeco).map(Some).collect();
    let mut j = 0;
    for (i, x) in meio_a.iter().enumerate() {
        while meio_b.get(j).is_some_and(|y| y != x)
            && ler(&tabela, i, j + 1) > ler(&tabela, i + 1, j)
        {
            j += 1;
        }
        if meio_b.get(j) == Some(x) {
            pares.push(Some(comeco + j));
            j += 1;
        } else {
            pares.push(None);
        }
    }
    pares.extend((b.len() - fim..b.len()).map(Some));
    Some(pares)
}

/// As trocas que levam de `antes` a `depois`, em ordem.
pub fn trocas(antes: &str, depois: &str) -> Vec<Troca> {
    if antes == depois {
        return Vec::new();
    }
    let (a, b) = (fichas(antes), fichas(depois));
    let Some(pares) = casar(&a, &b) else {
        return vec![Troca {
            inicio: 0,
            fim: antes.chars().count(),
            novo: depois.to_string(),
        }];
    };
    let mut saida: Vec<Troca> = Vec::new();
    let mut resto = b.iter();
    let mut lidas = 0;
    let mut pos = 0;
    let mut aberta: Option<Troca> = None;
    let nova = |inicio| Troca {
        inicio,
        fim: inicio,
        novo: String::new(),
    };
    for (ficha, par) in a.iter().zip(&pares) {
        let proximo = pos + ficha.chars().count();
        match par {
            None => aberta.get_or_insert_with(|| nova(pos)).fim = proximo,
            Some(j) => {
                if *j > lidas {
                    let texto: String =
                        resto.by_ref().take(j - lidas).map(String::as_str).collect();
                    aberta
                        .get_or_insert_with(|| nova(pos))
                        .novo
                        .push_str(&texto);
                }
                resto.next();
                lidas = j + 1;
                saida.extend(aberta.take());
            }
        }
        pos = proximo;
    }
    let texto: String = resto.map(String::as_str).collect();
    if !texto.is_empty() {
        aberta
            .get_or_insert_with(|| nova(pos))
            .novo
            .push_str(&texto);
    }
    saida.extend(aberta);
    juntar(saida, antes)
}

/// Junta as trocas separadas só por espaço: "dois por cento" → "vinte por mil" fica legível.
fn juntar(trocas: Vec<Troca>, antes: &str) -> Vec<Troca> {
    let letras: Vec<char> = antes.chars().collect();
    let mut saida: Vec<Troca> = Vec::new();
    for troca in trocas {
        if let Some(ultima) = saida.last_mut() {
            let entre = letras.get(ultima.fim..troca.inicio).unwrap_or_default();
            if entre.iter().all(|c| c.is_whitespace()) {
                ultima.novo.extend(entre);
                ultima.novo.push_str(&troca.novo);
                ultima.fim = troca.fim;
                continue;
            }
        }
        saida.push(troca);
    }
    saida
}

/// Quanto dois textos têm de palavras em comum, de 0 (nada) a 1 (as mesmas).
pub fn semelhanca(a: &str, b: &str) -> f64 {
    let palavras = |t: &str| -> Vec<String> {
        fichas(&t.to_lowercase())
            .into_iter()
            .filter(|f| !f.trim().is_empty())
            .collect()
    };
    let (a, b) = (palavras(a), palavras(b));
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let mut contas: HashMap<&str, usize> = HashMap::new();
    for p in &a {
        *contas.entry(p).or_default() += 1;
    }
    let mut comuns = 0u32;
    for p in &b {
        if let Some(n) = contas.get_mut(p.as_str()).filter(|n| **n > 0) {
            *n -= 1;
            comuns += 1;
        }
    }
    2.0 * f64::from(comuns) / (a.len() + b.len()) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aplicar(antes: &str, trocas: &[Troca]) -> String {
        let letras: Vec<char> = antes.chars().collect();
        let mut saida = String::new();
        let mut pos = 0;
        for t in trocas {
            saida.extend(&letras[pos..t.inicio]);
            saida.push_str(&t.novo);
            pos = t.fim;
        }
        saida.extend(&letras[pos..]);
        saida
    }

    #[test]
    fn troca_so_o_que_mudou_e_chega_no_texto_novo() {
        let casos = [
            (
                "multa de 2% ao mês",
                "multa de 20% ao mês",
                vec![("2%", "20%")],
            ),
            (
                "R$ 1.500,00 à vista",
                "R$ 1.050,00 à vista",
                vec![("1.500,00", "1.050,00")],
            ),
            (
                "a parte não poderá ceder",
                "a parte poderá ceder",
                vec![("não ", "")],
            ),
            (
                "dois por cento",
                "vinte por mil",
                vec![("dois", "vinte"), ("cento", "mil")],
            ),
            (
                "prazo de dez dias",
                "prazo de quinze meses",
                vec![("dez dias", "quinze meses")],
            ),
            ("", "novo", vec![("", "novo")]),
            ("ação à toa", "", vec![("ação à toa", "")]),
            ("igual", "igual", vec![]),
        ];
        for (antes, depois, esperado) in casos {
            let t = trocas(antes, depois);
            assert_eq!(aplicar(antes, &t), depois);
            let letras: Vec<char> = antes.chars().collect();
            let pares: Vec<(String, &str)> = t
                .iter()
                .map(|t| (letras[t.inicio..t.fim].iter().collect(), t.novo.as_str()))
                .collect();
            let esperado: Vec<(String, &str)> =
                esperado.iter().map(|(a, b)| (a.to_string(), *b)).collect();
            assert_eq!(pares, esperado, "{antes} → {depois}");
        }
    }

    #[test]
    fn semelhanca_conta_palavras() {
        assert_eq!(semelhanca("", ""), 1.0);
        assert_eq!(semelhanca("a b", "c d"), 0.0);
        assert_eq!(semelhanca("O prazo é dez", "o prazo é vinte"), 0.75);
    }
}
