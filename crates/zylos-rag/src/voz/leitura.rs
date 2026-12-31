//! Troca os números de um texto em português por palavras.

use super::numeros::{cardinal, digitos, mes, ordinal};

/// O texto lido e a posição logo depois dele.
type Lido = Option<(String, usize)>;
type Leitor = fn(&[char], usize) -> Lido;

/// Do formato mais específico ao mais geral: o primeiro que casa vale.
const LEITORES: [Leitor; 10] = [
    dinheiro, documento, data, hora, ordem, versao, porcento, medida, razao, simples,
];

/// Palavras femininas que mudam o número que vem antes, no singular.
const FEMININAS: [&str; 17] = [
    "página",
    "folha",
    "hora",
    "pessoa",
    "vez",
    "semana",
    "parcela",
    "testemunha",
    "cláusula",
    "vara",
    "parte",
    "audiência",
    "tarefa",
    "mensagem",
    "conversa",
    "vezes",
    "mensagens",
];

const UNIDADES: [(&str, &str, &str); 11] = [
    ("km", "quilômetro", "quilômetros"),
    ("m²", "metro quadrado", "metros quadrados"),
    ("ms", "milissegundo", "milissegundos"),
    ("min", "minuto", "minutos"),
    ("m", "metro", "metros"),
    ("kg", "quilo", "quilos"),
    ("g", "grama", "gramas"),
    ("GB", "gigabyte", "gigabytes"),
    ("MB", "megabyte", "megabytes"),
    ("KB", "kilobyte", "kilobytes"),
    ("s", "segundo", "segundos"),
];

pub(super) fn ler_numeros(texto: &str) -> String {
    let t: Vec<char> = texto.chars().collect();
    let mut saida = String::with_capacity(texto.len() * 2);
    let mut i = 0;
    while let Some(&c) = t.get(i) {
        let antes = i.checked_sub(1).and_then(|a| t.get(a)).copied();
        let negativo = c == '-' && antes.is_none_or(char::is_whitespace);
        let inicio = if negativo { i + 1 } else { i };
        match LEITORES.iter().find_map(|ler| ler(&t, inicio)) {
            Some((lido, fim)) => {
                // "F49" vira "F quarenta e nove"; "10kW", "dez kW".
                if antes.is_some_and(char::is_alphabetic) {
                    saida.push(' ');
                }
                if negativo {
                    saida.push_str("menos ");
                }
                saida.push_str(&lido);
                if t.get(fim).is_some_and(|c| c.is_alphabetic()) {
                    saida.push(' ');
                }
                i = fim;
            }
            None => {
                saida.push(c);
                i += 1;
            }
        }
    }
    saida
}

/// Um número escrito, com os pontos de milhar conferidos.
struct Numero {
    /// Só dígitos.
    inteiro: String,
    /// As casas depois da vírgula, ou vazio.
    casas: String,
    fim: usize,
}

impl Numero {
    fn ler(t: &[char], i: usize) -> Option<Numero> {
        let (mut inteiro, mut fim) = corrida(t, i)?;
        if inteiro.len() <= 3 && !inteiro.starts_with('0') {
            while t.get(fim) == Some(&'.') {
                match corrida(t, fim + 1) {
                    Some((g, f)) if g.len() == 3 => {
                        inteiro.push_str(&g);
                        fim = f;
                    }
                    _ => break,
                }
            }
        }
        let mut casas = String::new();
        if t.get(fim) == Some(&',') {
            if let Some((c, f)) = corrida(t, fim + 1) {
                (casas, fim) = (c, f);
            }
        }
        Some(Numero {
            inteiro,
            casas,
            fim,
        })
    }

    fn valor(&self) -> Option<u64> {
        self.inteiro.parse().ok()
    }

    /// É exatamente 1? Só ele pede o singular.
    fn um(&self) -> bool {
        self.valor() == Some(1) && self.casas.is_empty()
    }

    fn falado(&self, feminino: bool) -> String {
        let inteiro = match self.valor() {
            Some(n)
                if self.inteiro.len() <= 15
                    && (self.inteiro == "0" || !self.inteiro.starts_with('0')) =>
            {
                cardinal(n, feminino)
            }
            _ => digitos(&self.inteiro),
        };
        if self.casas.is_empty() {
            return inteiro;
        }
        // "3,14" é "três vírgula quatorze", mas "0,05" precisa do zero, e casas demais
        // ninguém lê como um número só.
        let zeros = self.casas.len() - self.casas.trim_start_matches('0').len();
        let casas = match self.casas.parse() {
            Ok(n) if self.casas.len() <= 3 && zeros < self.casas.len() => {
                "zero ".repeat(zeros) + &cardinal(n, false)
            }
            _ => digitos(&self.casas),
        };
        format!("{inteiro} vírgula {casas}")
    }
}

/// Os dígitos seguidos a partir de `i`.
fn corrida(t: &[char], i: usize) -> Option<(String, usize)> {
    let d: String = t
        .get(i..)?
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    (!d.is_empty()).then(|| {
        let fim = i + d.len();
        (d, fim)
    })
}

/// Grupos de dígitos de tamanhos fixos com os separadores dados, sem dígito colado no fim.
fn molde(t: &[char], mut i: usize, molde: &[(usize, char)]) -> Option<(Vec<String>, usize)> {
    let mut grupos = Vec::new();
    for (k, &(tamanho, separador)) in molde.iter().enumerate() {
        let (g, fim) = corrida(t, i)?;
        if g.len() != tamanho {
            return None;
        }
        grupos.push(g);
        i = fim;
        if k + 1 < molde.len() {
            if t.get(i) != Some(&separador) {
                return None;
            }
            i += 1;
        }
    }
    Some((grupos, i))
}

/// Pula um espaço simples (ou inseparável), se houver.
fn um_espaco(t: &[char], i: usize) -> usize {
    i + usize::from(matches!(t.get(i), Some(' ' | '\u{a0}')))
}

/// A palavra que começa em `i`.
fn palavra(t: &[char], i: usize) -> String {
    t.get(i..)
        .unwrap_or_default()
        .iter()
        .take_while(|c| c.is_alphabetic())
        .collect()
}

/// A palavra antes da posição `i`, que vem logo depois de um espaço.
fn palavra_antes(t: &[char], i: usize) -> String {
    let antes: String = t.get(..i).unwrap_or_default().iter().collect();
    let ultima = antes.split_whitespace().next_back().unwrap_or_default();
    ultima.to_lowercase()
}

fn dinheiro(t: &[char], i: usize) -> Lido {
    let moedas = [
        ("R$", "real", "reais", "centavo", "centavos"),
        ("US$", "dólar", "dólares", "centavo", "centavos"),
        ("U$", "dólar", "dólares", "centavo", "centavos"),
        ("€", "euro", "euros", "centavo", "centavos"),
    ];
    let resto = t.get(i..)?;
    let (sinal, um, varios, centavo, centavos) = moedas
        .into_iter()
        .find(|m| resto.starts_with(&m.0.chars().collect::<Vec<_>>()))?;
    let n = Numero::ler(t, um_espaco(t, i + sinal.chars().count()))?;
    let depois = um_espaco(t, n.fim);
    let escala = palavra(t, depois);
    if matches!(
        escala.as_str(),
        "mil" | "milhão" | "milhões" | "bilhão" | "bilhões" | "trilhão" | "trilhões"
    ) {
        let de = if escala == "mil" { "" } else { " de" };
        let quantos = if escala == "mil" && n.um() {
            String::new()
        } else {
            n.falado(false) + " "
        };
        let texto = format!("{quantos}{escala}{de} {varios}");
        return Some((texto, depois + escala.chars().count()));
    }
    let valor = n.valor()?;
    let cents: u64 = match n.casas.len() {
        0 => 0,
        1 => n.casas.parse::<u64>().ok()? * 10,
        2 => n.casas.parse().ok()?,
        _ => return Some((format!("{} {varios}", n.falado(false)), n.fim)),
    };
    let mut partes = Vec::new();
    if valor > 0 || cents == 0 {
        let de = if valor >= 1_000_000 && valor % 1_000_000 == 0 {
            "de "
        } else {
            ""
        };
        let nome = if valor == 1 { um } else { varios };
        partes.push(format!("{} {de}{nome}", cardinal(valor, false)));
    }
    if cents > 0 {
        let nome = if cents == 1 { centavo } else { centavos };
        partes.push(format!("{} {nome}", cardinal(cents, false)));
    }
    Some((partes.join(" e "), n.fim))
}

/// Número de processo, CPF e CNPJ, dígito a dígito.
fn documento(t: &[char], i: usize) -> Lido {
    let moldes: [&[(usize, char)]; 3] = [
        &[(7, '-'), (2, '.'), (4, '.'), (1, '.'), (2, '.'), (4, ' ')],
        &[(3, '.'), (3, '.'), (3, '-'), (2, ' ')],
        &[(2, '.'), (3, '.'), (3, '/'), (4, '-'), (2, ' ')],
    ];
    let (grupos, fim) = moldes.iter().find_map(|m| molde(t, i, m))?;
    let falados: Vec<String> = grupos.iter().map(|g| digitos(g)).collect();
    Some((falados.join(", "), fim))
}

fn data(t: &[char], i: usize) -> Lido {
    if let Some((g, fim)) = molde(t, i, &[(4, '-'), (2, '-'), (2, ' ')]) {
        let [ano, m, d] = &g[..] else { return None };
        return Some((dia_mes_ano(d, m, Some(ano))?, fim));
    }
    let (d, barra) = corrida(t, i)?;
    if t.get(barra) != Some(&'/') {
        return None;
    }
    let (m, fim) = corrida(t, barra + 1)?;
    if t.get(fim) == Some(&'/') {
        let (ano, fim) = corrida(t, fim + 1)?;
        let ano = match ano.len() {
            4 => ano,
            2 if ano.as_str() < "50" => format!("20{ano}"),
            2 => format!("19{ano}"),
            _ => return None,
        };
        return Some((dia_mes_ano(&d, &m, Some(&ano))?, fim));
    }
    // "30/12" sozinho pode ser fração; a palavra de antes decide.
    let antes = palavra_antes(t, i);
    matches!(
        antes.as_str(),
        "dia" | "em" | "até" | "de" | "a" | "desde" | "no"
    )
    .then(|| Some((dia_mes_ano(&d, &m, None)?, fim)))?
}

fn dia_mes_ano(d: &str, m: &str, ano: Option<&str>) -> Option<String> {
    let dia: u64 = d.parse().ok().filter(|d| (1..=31).contains(d))?;
    let mes = mes(m.parse().ok()?)?;
    let dia = if dia == 1 {
        "primeiro".into()
    } else {
        cardinal(dia, false)
    };
    Some(match ano {
        Some(a) => format!("{dia} de {mes} de {}", cardinal(a.parse().ok()?, false)),
        None => format!("{dia} de {mes}"),
    })
}

fn hora(t: &[char], i: usize) -> Lido {
    let (h, sinal) = corrida(t, i)?;
    let horas: u64 = h.parse().ok().filter(|&n| n <= 24 && h.len() <= 2)?;
    let dois_pontos = match t.get(sinal)? {
        'h' => false,
        ':' => true,
        _ => return None,
    };
    let minutos = corrida(t, sinal + 1).filter(|(m, _)| m.len() == 2);
    let (minutos, fim) = match minutos {
        Some((m, fim)) => (m.parse().ok().filter(|&m: &u64| m < 60)?, fim),
        None if dois_pontos => return None,
        None => (0, sinal + 1),
    };
    // "10h30min": o "min" já foi dito.
    let fim = match palavra(t, fim).as_str() {
        "min" | "m" if minutos > 0 => fim + palavra(t, fim).len(),
        _ => fim,
    };
    // "10hz" não é hora, nem "14:30:05" ou "2:15,3".
    if t.get(fim).is_some_and(|c| {
        c.is_alphanumeric() || (matches!(c, ':' | ',') && corrida(t, fim + 1).is_some())
    }) {
        return None;
    }
    let nome = if horas == 1 { "hora" } else { "horas" };
    let mut s = format!("{} {nome}", cardinal(horas, true));
    if minutos > 0 {
        let nome = if minutos == 1 { "minuto" } else { "minutos" };
        s.push_str(&format!(" e {} {nome}", cardinal(minutos, false)));
    }
    Some((s, fim))
}

fn ordem(t: &[char], i: usize) -> Lido {
    let (n, fim) = corrida(t, i)?;
    let fim = fim + usize::from(t.get(fim) == Some(&'.'));
    let feminino = match t.get(fim)? {
        'º' | '°' => false,
        'ª' => true,
        _ => return None,
    };
    Some((ordinal(n.parse().ok()?, feminino)?, fim + 1))
}

/// "4.7.1" e "5.6": o ponto que não separa milhar é lido "ponto".
fn versao(t: &[char], i: usize) -> Lido {
    let (g, mut fim) = corrida(t, i)?;
    let mut grupos = vec![g];
    while t.get(fim) == Some(&'.') {
        let Some((g, f)) = corrida(t, fim + 1) else {
            break;
        };
        grupos.push(g);
        fim = f;
    }
    let milhar = grupos.iter().skip(1).all(|g| g.len() == 3);
    if grupos.len() < 2 || milhar {
        return None;
    }
    let falados: Vec<String> = grupos
        .iter()
        .map(|g| match g.parse() {
            Ok(n) if g == "0" || !g.starts_with('0') => cardinal(n, false),
            _ => digitos(g),
        })
        .collect();
    Some((falados.join(" ponto "), fim))
}

fn porcento(t: &[char], i: usize) -> Lido {
    let n = Numero::ler(t, i)?;
    let sinal = um_espaco(t, n.fim);
    (t.get(sinal) == Some(&'%')).then(|| (format!("{} por cento", n.falado(false)), sinal + 1))
}

fn medida(t: &[char], i: usize) -> Lido {
    let n = Numero::ler(t, i)?;
    let inicio = um_espaco(t, n.fim);
    let escrita: String = t
        .get(inicio..)?
        .iter()
        .take_while(|c| c.is_alphanumeric() || **c == '²')
        .collect();
    let (sigla, um, varios) = UNIDADES.into_iter().find(|u| u.0 == escrita)?;
    let nome = if n.um() { um } else { varios };
    Some((
        format!("{} {nome}", n.falado(false)),
        inicio + sigla.chars().count(),
    ))
}

/// "12/30", que não era data.
fn razao(t: &[char], i: usize) -> Lido {
    let (a, barra) = corrida(t, i)?;
    if t.get(barra) != Some(&'/') {
        return None;
    }
    let b = Numero::ler(t, barra + 1)?;
    let a = Numero {
        inteiro: a,
        casas: String::new(),
        fim: barra,
    };
    Some((
        format!("{} barra {}", a.falado(false), b.falado(false)),
        b.fim,
    ))
}

fn simples(t: &[char], i: usize) -> Lido {
    let n = Numero::ler(t, i)?;
    let seguinte = palavra(t, um_espaco(t, n.fim)).to_lowercase();
    let singular = seguinte.strip_suffix('s').unwrap_or(&seguinte);
    let feminino = FEMININAS.contains(&singular) || FEMININAS.contains(&seguinte.as_str());
    Some((n.falado(feminino), n.fim))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_lidos_como_gente_le() {
        for (entrada, esperado) in [
            (
                "R$ 48.750,00",
                "quarenta e oito mil setecentos e cinquenta reais",
            ),
            ("R$1,00", "um real"),
            ("R$ 0,50", "cinquenta centavos"),
            ("R$ 0,01", "um centavo"),
            ("R$ 0,00", "zero reais"),
            (
                "R$ 1.234,56",
                "mil duzentos e trinta e quatro reais e cinquenta e seis centavos",
            ),
            ("R$ 1.000.000,00.", "um milhão de reais."),
            ("R$ 1.500.000", "um milhão e quinhentos mil reais"),
            ("R$ 2,5 milhões", "dois vírgula cinco milhões de reais"),
            ("R$ 3 mil", "três mil reais"),
            ("R$ 1 mil", "mil reais"),
            ("R$ 1,5", "um real e cinquenta centavos"),
            ("10h30min", "dez horas e trinta minutos"),
            (
                "30/12/99",
                "trinta de dezembro de mil novecentos e noventa e nove",
            ),
            ("24:00", "vinte e quatro horas"),
            ("R$ 1 bilhão", "um bilhão de reais"),
            ("-R$ 10,00", "menos dez reais"),
            ("US$ 5 e € 1", "cinco dólares e um euro"),
            (
                "12.345.678/0001-95",
                "um dois, três quatro cinco, seis sete oito, zero zero zero um, nove cinco",
            ),
            (
                "123.456.789-09",
                "um dois três, quatro cinco seis, sete oito nove, zero nove",
            ),
            (
                "30/12/2026",
                "trinta de dezembro de dois mil e vinte e seis",
            ),
            (
                "01/02/27",
                "primeiro de fevereiro de dois mil e vinte e sete",
            ),
            (
                "2026-12-30",
                "trinta de dezembro de dois mil e vinte e seis",
            ),
            ("no dia 30/12", "no dia trinta de dezembro"),
            ("12/30", "doze barra trinta"),
            (
                "32/13/2026",
                "trinta e dois barra treze/dois mil e vinte e seis",
            ),
            ("14h30", "quatorze horas e trinta minutos"),
            ("14:30", "quatorze horas e trinta minutos"),
            ("às 18h.", "às dezoito horas."),
            ("1h", "uma hora"),
            ("2h01", "duas horas e um minuto"),
            ("21h00", "vinte e uma horas"),
            ("1º e 2ª", "primeiro e segunda"),
            ("21ª", "vigésima primeira"),
            ("5.º", "quinto"),
            ("10°", "décimo"),
            ("12,5%", "doze vírgula cinco por cento"),
            ("2 %", "dois por cento"),
            ("80 km", "oitenta quilômetros"),
            ("1 kg", "um quilo"),
            ("70m²", "setenta metros quadrados"),
            ("16 GB", "dezesseis gigabytes"),
            ("5 maçãs", "cinco maçãs"),
            ("4.7.1", "quatro ponto sete ponto um"),
            ("GPT 5.6", "GPT cinco ponto seis"),
            ("3,14", "três vírgula quatorze"),
            ("0,05", "zero vírgula zero cinco"),
            ("1,00", "um vírgula zero zero"),
            ("0,12345", "zero vírgula um dois três quatro cinco"),
            ("1.234", "mil duzentos e trinta e quatro"),
            ("007", "zero zero sete"),
            (
                "1234567890123456",
                "um dois três quatro cinco seis sete oito nove zero um dois três quatro cinco seis",
            ),
            ("99999999999999999999999", "nove ".repeat(23).trim_end()),
            ("-5 graus", "menos cinco graus"),
            ("2 páginas", "duas páginas"),
            ("200 pessoas", "duzentas pessoas"),
            ("21 vezes", "vinte e uma vezes"),
            ("em 2026.", "em dois mil e vinte e seis."),
            ("10, 20", "dez, vinte"),
            ("F49 e 10kW", "F quarenta e nove e dez kW"),
            ("sem número", "sem número"),
            ("R$ e 5.", "R$ e cinco."),
        ] {
            assert_eq!(ler_numeros(entrada), esperado, "{entrada}");
        }
    }

    #[test]
    fn numero_de_processo_vai_digito_a_digito() {
        // Montado aqui: nada parecido com um processo fica escrito no repositório.
        let processo = ["0001234", "-56.2026", ".8.08", ".0000"].concat();
        assert_eq!(
            ler_numeros(&processo),
            "zero zero zero um dois três quatro, cinco seis, dois zero dois seis, oito, zero oito, zero zero zero zero"
        );
    }
}
