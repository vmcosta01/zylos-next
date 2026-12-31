//! Valores em reais. O modelo de fala ouve "quarenta e oito mil setecentos e cinquenta reais" e
//! escreve "real 48750,00", "R48.750,00 $" e parecidos; [`arrumar`] passa isso para
//! "R$ 48.750,00". Só a escrita: o número também pode ter saído errado, por isso quem usa marca
//! como duvidoso todo trecho com dinheiro ([`tem_valor`]).

/// O que veio antes do número.
#[derive(Default)]
struct Marcadores {
    /// "R$".
    cifrao: bool,
    /// "R" sozinho.
    r: bool,
    /// "real" ou "reais".
    palavra: bool,
}

/// Escreve no formato certo os valores em reais do texto; o resto fica como está.
pub fn arrumar(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::with_capacity(texto.len());
    let mut i = 0;
    while let Some(&atual) = c.get(i) {
        if comeca_palavra(&c, i) {
            if let Some((valor, fim)) = valor_em(&c, i) {
                saida.push_str(&valor);
                i = fim;
                continue;
            }
        }
        saida.push(atual);
        i += 1;
    }
    saida
}

/// O valor que começa em `i`, já escrito, e onde ele termina.
fn valor_em(c: &[char], i: usize) -> Option<(String, usize)> {
    let (antes, inicio) = marcadores(c, i);
    let (numero, centavos, mut fim) = numero(c, inicio)?;
    let depois = pular_espacos(c, fim);
    let mut palavra_depois = false;
    let mut cifrao_depois = false;
    if let Some(f) = palavra_real(c, depois) {
        palavra_depois = true;
        fim = f;
    } else if inicio > i && c.get(depois) == Some(&'$') {
        cifrao_depois = true;
        fim = depois + 1;
    }
    let vale = antes.cifrao
        || palavra_depois
        || (antes.r && (centavos.is_some() || cifrao_depois))
        || (antes.palavra && centavos.is_some());
    if !vale {
        return None;
    }
    let mut valor = format!("R$ {}", com_milhar(&numero));
    if let Some(cc) = centavos {
        valor.push(',');
        valor.push_str(&cc);
    }
    Some((valor, fim))
}

/// Lê os marcadores a partir de `i` ("real R$" vale um só) e diz onde o número deve começar.
fn marcadores(c: &[char], mut i: usize) -> (Marcadores, usize) {
    let mut m = Marcadores::default();
    loop {
        if let Some(fim) = palavra_real(c, i) {
            m.palavra = true;
            i = fim;
        } else if matches!(c.get(i), Some('R' | 'r')) {
            if c.get(i + 1) == Some(&'$') {
                m.cifrao = true;
                i += 2;
            } else if c
                .get(i + 1)
                .is_some_and(|p| p.is_ascii_digit() || p.is_whitespace())
            {
                m.r = true;
                i += 1;
            } else {
                return (m, i);
            }
        } else {
            return (m, i);
        }
        i = pular_espacos(c, i);
    }
}

/// "real" ou "reais", palavra inteira, em `i`: devolve onde ela termina.
fn palavra_real(c: &[char], i: usize) -> Option<usize> {
    let fim = i + c
        .get(i..)?
        .iter()
        .take_while(|x| x.is_alphanumeric())
        .count();
    e_real(&c[i..fim].iter().collect::<String>()).then_some(fim)
}

fn e_real(palavra: &str) -> bool {
    palavra.eq_ignore_ascii_case("real") || palavra.eq_ignore_ascii_case("reais")
}

/// Dígitos (sem os pontos de milhar), centavos e o fim do número que começa em `i`.
fn numero(c: &[char], i: usize) -> Option<(String, Option<String>, usize)> {
    let digitos = |de: usize| -> String {
        c.get(de..)
            .unwrap_or_default()
            .iter()
            .take_while(|x| x.is_ascii_digit())
            .collect()
    };
    let mut inteiro = digitos(i);
    if inteiro.is_empty() {
        return None;
    }
    let mut fim = i + inteiro.len();
    let agrupado = inteiro.len() <= 3;
    while c.get(fim) == Some(&'.') {
        let grupo = digitos(fim + 1);
        if grupo.is_empty() {
            break;
        }
        // "1.23" ou "48750.000": não dá para saber o que o modelo quis escrever.
        if grupo.len() != 3 || !agrupado {
            return None;
        }
        inteiro.push_str(&grupo);
        fim += 4;
    }
    let mut centavos = None;
    if c.get(fim) == Some(&',') {
        let cc = digitos(fim + 1);
        match cc.len() {
            0 => {}
            2 => {
                fim += 3;
                centavos = Some(cc);
            }
            _ => return None,
        }
    }
    let colado = c
        .get(fim)
        .is_some_and(|x| x.is_alphanumeric() || matches!(x, '%' | 'ª' | 'º' | '/'));
    let hora = c.get(fim) == Some(&':') && c.get(fim + 1).is_some_and(char::is_ascii_digit);
    (!colado && !hora).then_some((inteiro, centavos, fim))
}

fn com_milhar(digitos: &str) -> String {
    let mut saida = String::new();
    for (i, d) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(d);
    }
    saida
}

fn pular_espacos(c: &[char], i: usize) -> usize {
    i + c
        .get(i..)
        .unwrap_or_default()
        .iter()
        .take_while(|x| x.is_whitespace())
        .count()
}

/// Nada antes, ou algo que não é letra, dígito nem o meio de um número ("1.500", "R$50").
fn comeca_palavra(c: &[char], i: usize) -> bool {
    let anterior = |n: usize| i.checked_sub(n).and_then(|j| c.get(j));
    match anterior(1) {
        None => true,
        Some('.' | ',' | ':' | '/') => !anterior(2).is_some_and(char::is_ascii_digit),
        Some(x) => !x.is_alphanumeric() && *x != '$',
    }
}

/// Fala de dinheiro? Vale "R$ 50", "1.500 reais", "dois milhões de reais" e também o que pode
/// ser um valor mal escrito: "real 1500", "R 1500", "48.750,00". Marcar a mais só custa uma
/// conferência; marcar a menos deixa passar um número errado.
pub fn tem_valor(texto: &str) -> bool {
    let palavras: Vec<String> = texto
        .split_whitespace()
        .map(|p| {
            p.trim_matches(|x: char| !x.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|p| !p.is_empty())
        .collect();
    let dinheiro = |(i, p): (usize, &String)| {
        let antes = match palavras[..i] {
            [.., ref n, ref de] if de == "de" => Some(n),
            [.., ref n] => Some(n),
            [] => None,
        };
        let algarismo_depois = palavras.get(i + 1).is_some_and(|n| algarismo(n));
        tem_centavos(p)
            || (p == "r" && algarismo_depois)
            || (e_real(p) && (algarismo_depois || antes.is_some_and(|n| e_numero(n))))
    };
    texto.contains('$') || palavras.iter().enumerate().any(dinheiro)
}

/// "48.750,00" ou "R48750,00".
fn tem_centavos(palavra: &str) -> bool {
    palavra.rsplit_once(',').is_some_and(|(inteiro, cc)| {
        cc.len() == 2
            && cc.chars().all(|x| x.is_ascii_digit())
            && inteiro.ends_with(|x: char| x.is_ascii_digit())
    })
}

fn algarismo(palavra: &str) -> bool {
    palavra.starts_with(|x: char| x.is_ascii_digit())
}

fn e_numero(palavra: &str) -> bool {
    const POR_EXTENSO: &[&str] = &[
        "um",
        "dois",
        "três",
        "quatro",
        "cinco",
        "seis",
        "sete",
        "oito",
        "nove",
        "dez",
        "onze",
        "doze",
        "treze",
        "quatorze",
        "catorze",
        "quinze",
        "dezesseis",
        "dezessete",
        "dezoito",
        "dezenove",
        "vinte",
        "trinta",
        "quarenta",
        "cinquenta",
        "sessenta",
        "setenta",
        "oitenta",
        "noventa",
        "cem",
        "cento",
        "duzentos",
        "trezentos",
        "quatrocentos",
        "quinhentos",
        "seiscentos",
        "setecentos",
        "oitocentos",
        "novecentos",
        "mil",
        "milhão",
        "milhões",
        "bilhão",
        "bilhões",
    ];
    algarismo(palavra) || POR_EXTENSO.contains(&palavra)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escreve_os_valores_direito() {
        for (ouvido, certo) in [
            // As cinco saídas reais do modelo para "R$ 48.750,00".
            (
                "O valor da causa de real 48750,00, com multa de 2% ao mês.",
                "O valor da causa de R$ 48.750,00, com multa de 2% ao mês.",
            ),
            (
                "é de R48.750,00 $, com multa",
                "é de R$ 48.750,00, com multa",
            ),
            ("é de real 487150,00, com", "é de R$ 487.150,00, com"),
            ("é de real R48750,00, com", "é de R$ 48.750,00, com"),
            ("é de real R$48.750,00 com", "é de R$ 48.750,00 com"),
            ("paguei 48.750,00 reais ontem", "paguei R$ 48.750,00 ontem"),
            ("1500 reais.", "R$ 1.500."),
            ("R$ 50", "R$ 50"),
            ("R$ 1.234.567,89?", "R$ 1.234.567,89?"),
            ("R 48 $ e só", "R$ 48 e só"),
            ("são R$ 50, 60 ou 70", "são R$ 50, 60 ou 70"),
        ] {
            assert_eq!(arrumar(ouvido), certo);
        }
    }

    #[test]
    fn o_que_nao_e_valor_fica_igual() {
        for igual in [
            "2 mil reais",
            "3 milhões de reais",
            "R$ 2 milhões",
            "real",
            "R2D2",
            "BR101",
            "Rua 7",
            "2027",
            "2%",
            "18h30",
            "R18h30",
            "real 1ª",
            "o plano real 1994",
            "real 1.23.4,00",
            "Ação às 10h: não há",
            "às 10:30 reais",
            "R$ 1.23",
            "",
        ] {
            assert_eq!(arrumar(igual), igual);
        }
    }

    #[test]
    fn acha_dinheiro_escrito_de_qualquer_jeito() {
        for sim in [
            "custa R$ 50",
            "custa R$50",
            "1.500 reais",
            "dois mil reais",
            "Três milhões de reais.",
            "um real",
            "o valor é de real 1500",
            "R 1500 de multa",
            "são 48.750,00, com multa",
        ] {
            assert!(tem_valor(sim), "{sim}");
        }
        for nao in [
            "o plano real",
            "juros de 1,5 ao mês",
            "fatos reais",
            "casos de reais danos",
            "Rua 7",
            "",
        ] {
            assert!(!tem_valor(nao), "{nao}");
        }
    }
}
