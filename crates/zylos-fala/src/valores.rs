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

/// O valor que começa em `i`, já escrito e com os centavos falados à parte, e onde ele termina.
fn valor_em(c: &[char], i: usize) -> Option<(String, usize)> {
    let (_, inicio) = marcadores(c, i);
    if let Some((cc, fim)) = centavos_falados(c, inicio) {
        // Em "20 a 35 centavos" e "dois reais e 35 centavos", escrever só o fim confunde.
        return (!depois_de_ligacao(c, i)).then(|| (format!("R$ 0,{cc:02}"), fim));
    }
    let (valor, fim) = reais_em(c, i)?;
    if valor.contains(',') {
        return Some((valor, fim));
    }
    let mut resto = pular_espacos(c, fim);
    let (ligacao, depois) = palavra_em(c, resto);
    if ligacao == "e" {
        resto = pular_espacos(c, depois);
    }
    Some(match centavos_falados(c, resto) {
        Some((cc, fim)) => (format!("{valor},{cc:02}"), fim),
        None => (valor, fim),
    })
}

/// "35 centavos" em `i`: quantos e onde termina.
fn centavos_falados(c: &[char], i: usize) -> Option<(u8, usize)> {
    let (digitos, None, fim) = numero(c, i)? else {
        return None;
    };
    let cc: u8 = digitos.parse().ok()?;
    let (palavra, fim) = palavra_em(c, pular_espacos(c, fim));
    ((1..100).contains(&cc) && e_centavo(&palavra)).then_some((cc, fim))
}

fn e_centavo(palavra: &str) -> bool {
    matches!(palavra, "centavo" | "centavos")
}

/// A palavra antes de `i` é "e", "a" ou "ou"?
fn depois_de_ligacao(c: &[char], i: usize) -> bool {
    let antes: String = c[i.saturating_sub(10)..i].iter().collect();
    let ultima = antes.split_whitespace().next_back().unwrap_or_default();
    matches!(ultima.to_lowercase().as_str(), "e" | "a" | "ou")
}

/// O valor em reais que começa em `i`, sem os centavos falados à parte.
fn reais_em(c: &[char], i: usize) -> Option<(String, usize)> {
    let (antes, inicio) = marcadores(c, i);
    if inicio == i && parte_de_numero(c, i) {
        return None;
    }
    if let Some((total, fim)) = com_escala(c, inicio) {
        return Some((format!("R$ {}", com_milhar(&total.to_string())), fim));
    }
    let (numero, centavos, mut fim) = numero(c, inicio)?;
    let depois = pular_espacos(c, fim);
    let mut palavra_depois = false;
    let mut cifrao_depois = false;
    if let Some(f) = palavra_real(c, depois) {
        palavra_depois = true;
        fim = f;
    } else if c.get(depois) == Some(&'$') && !c.get(depois + 1).is_some_and(char::is_ascii_digit) {
        cifrao_depois = true;
        fim = depois + 1;
    }
    let vale = antes.cifrao
        || palavra_depois
        || cifrao_depois
        || (antes.r && centavos.is_some())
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

/// "87 mil reais", "1 milhão e 200 mil reais", "3 milhões de reais": o total e onde termina.
fn com_escala(c: &[char], mut i: usize) -> Option<(u64, usize)> {
    let mut total = 0u64;
    let mut menor = u64::MAX;
    loop {
        let (digitos, centavos, fim) = numero(c, i)?;
        let valor: u64 = digitos.parse().ok()?;
        let (palavra, depois) = palavra_em(c, pular_espacos(c, fim));
        let escala = escala(&palavra);
        // Cada parte cabe na anterior: em "20 mil e 30 mil reais" são dois valores.
        let parte = valor.checked_mul(escala.unwrap_or(1))?;
        let ano = escala.is_some() && (1900..2100).contains(&valor); // "em 2026 mil reais"
        if centavos.is_some() || valor == 0 || ano || parte >= menor {
            return None;
        }
        total = total.checked_add(parte)?;
        let Some(escala) = escala else {
            return (menor < u64::MAX && e_real(&palavra)).then_some((total, depois));
        };
        menor = escala;
        i = pular_espacos(c, depois);
        let (ligacao, depois) = palavra_em(c, i);
        if ligacao == "de" || ligacao == "e" {
            i = pular_espacos(c, depois);
        }
        if let Some(fim) = palavra_real(c, i) {
            return Some((total, fim));
        }
    }
}

fn escala(palavra: &str) -> Option<u64> {
    match palavra {
        "mil" => Some(1_000),
        "milhão" | "milhões" => Some(1_000_000),
        "bilhão" | "bilhões" => Some(1_000_000_000),
        _ => None,
    }
}

/// O número em `i` continua o que veio antes ("dois mil e 500 reais", "2 a 3 mil reais",
/// "US 500 $")? Escrever só ele mudaria o valor.
fn parte_de_numero(c: &[char], i: usize) -> bool {
    let antes: String = c[i.saturating_sub(40)..i].iter().collect();
    let mut palavras = antes.split_whitespace().rev().map(str::to_lowercase);
    let Some(ultima) = palavras.next() else {
        return false;
    };
    let ligacao = matches!(ultima.as_str(), "e" | "a" | "ou");
    let numero = if ligacao {
        palavras.next()
    } else {
        Some(ultima.clone())
    };
    let Some(numero) = numero else {
        return false;
    };
    if escala(&numero).is_some() || numero == "us" {
        return ultima != "a" && ultima != "ou";
    }
    // "2 a 3 mil": o "mil" vale para os dois.
    let Some((_, _, fim)) = self::numero(c, i) else {
        return false;
    };
    ligacao && algarismo(&numero) && escala(&palavra_em(c, pular_espacos(c, fim)).0).is_some()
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
    let (palavra, fim) = palavra_em(c, i);
    e_real(&palavra).then_some(fim)
}

/// A palavra que começa em `i`, em minúsculas, e onde ela termina.
fn palavra_em(c: &[char], i: usize) -> (String, usize) {
    let palavra: String = c
        .get(i..)
        .unwrap_or_default()
        .iter()
        .take_while(|x| x.is_alphanumeric())
        .collect();
    let fim = i + palavra.chars().count();
    (palavra.to_lowercase(), fim)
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
/// ser um valor mal escrito: "real 1500", "R 1500", "48.750,00", e o que é só em centavos. Marcar a mais só custa uma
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
            || e_centavo(p)
            || (p.strip_prefix('r').is_some_and(algarismo)
                && palavras.get(i + 1).is_some_and(|n| escala(n).is_some()))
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
        // "um milhão e meio de reais", "mil e poucos reais", "trinta e tantos reais".
        "meio",
        "poucos",
        "tantos",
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
            // Saídas do modelo no teste do PC.
            ("custou 1 milhão e 200 mil reais.", "custou R$ 1.200.000."),
            ("são 87 mil reais", "são R$ 87.000"),
            ("de R150 mil reais", "de R$ 150.000"),
            ("foi 17500 $, à vista", "foi R$ 17.500, à vista"),
            ("3 milhões de reais", "R$ 3.000.000"),
            ("vale 1500 mil reais", "vale R$ 1.500.000"),
            ("sai por 35 centavos.", "sai por R$ 0,35."),
            ("R$ 35 centavos", "R$ 0,35"),
            ("1 centavo", "R$ 0,01"),
            ("20 reais e 35 centavos", "R$ 20,35"),
            ("87 mil reais e 5 centavos", "R$ 87.000,05"),
            ("R$ 20 e 35 pessoas", "R$ 20 e 35 pessoas"),
            ("20 mil e 500 reais", "R$ 20.500"),
            ("R$ 150 mil reais", "R$ 150.000"),
            ("entre 20 mil ou 30 mil reais", "entre 20 mil ou R$ 30.000"),
        ] {
            assert_eq!(arrumar(ouvido), certo);
        }
    }

    #[test]
    fn o_que_nao_e_valor_fica_igual() {
        for igual in [
            "de 2 a 3 mil reais",
            "2 ou 3 mil reais",
            "dois mil e 500 reais",
            "um milhão e 200 mil reais",
            "20 mil e 30 mil reais",
            "1,5 milhão de reais",
            "87 mil pessoas reais",
            "em 2026 mil reais",
            "de 20 a 35 centavos",
            "dois reais e 35 centavos",
            "150 centavos",
            "1 milhão e meio de reais",
            "0 mil e 500 reais",
            "US 500 $",
            "500 $50",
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
            "sai por 35 centavos",
            "um centavo",
            "de R150 mil",
            "1 milhão e meio de reais",
            "mil e poucos reais",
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
