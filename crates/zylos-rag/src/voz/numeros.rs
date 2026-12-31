//! Números por extenso em português do Brasil.

const ATE_19: [&str; 20] = [
    "zero",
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
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
];
const DEZENAS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const CENTENAS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];
/// Ordinais de unidade, dezena e centena, no masculino.
const ORDINAIS: [[&str; 10]; 3] = [
    [
        "", "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo",
        "nono",
    ],
    [
        "",
        "décimo",
        "vigésimo",
        "trigésimo",
        "quadragésimo",
        "quinquagésimo",
        "sexagésimo",
        "septuagésimo",
        "octogésimo",
        "nonagésimo",
    ],
    [
        "",
        "centésimo",
        "ducentésimo",
        "trecentésimo",
        "quadringentésimo",
        "quingentésimo",
        "sexcentésimo",
        "septingentésimo",
        "octingentésimo",
        "noningentésimo",
    ],
];
const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

fn de<'a>(tabela: &[&'a str], i: u64) -> &'a str {
    tabela.get(i as usize).copied().unwrap_or_default()
}

/// De 1 a 999.
fn grupo(n: u64, feminino: bool) -> String {
    if n == 100 {
        return "cem".into();
    }
    let mut partes = Vec::new();
    if n >= 100 {
        let c = de(&CENTENAS, n / 100);
        partes.push(match c.strip_suffix("os") {
            Some(raiz) if feminino => format!("{raiz}as"),
            _ => c.to_string(),
        });
    }
    let resto = n % 100;
    if resto >= 20 {
        partes.push(de(&DEZENAS, resto / 10).to_string());
    }
    let ultimo = if resto < 20 { resto } else { resto % 10 };
    match (ultimo, feminino) {
        (0, _) => {}
        (1, true) => partes.push("uma".into()),
        (2, true) => partes.push("duas".into()),
        _ => partes.push(de(&ATE_19, ultimo).to_string()),
    }
    partes.join(" e ")
}

/// Até 999 trilhões; daí em diante, dígito a dígito.
pub(super) fn cardinal(n: u64, feminino: bool) -> String {
    if n == 0 {
        return "zero".into();
    }
    if n >= 1_000_000_000_000_000 {
        return digitos(&n.to_string());
    }
    let escalas = [
        (1_000_000_000_000, " trilhão", " trilhões"),
        (1_000_000_000, " bilhão", " bilhões"),
        (1_000_000, " milhão", " milhões"),
        (1_000, " mil", " mil"),
        (1, "", ""),
    ];
    let mut saida = String::new();
    for (escala, um, varios) in escalas {
        let g = n / escala % 1000;
        if g == 0 {
            continue;
        }
        if !saida.is_empty() {
            // O "e" só liga o último grupo, e só quando ele é redondo ou menor que cem.
            let ultimo = n.is_multiple_of(escala);
            let liga = ultimo && (g < 100 || g % 100 == 0);
            saida.push_str(if liga { " e " } else { " " });
        }
        if g == 1 && escala == 1_000 {
            saida.push_str("mil");
        } else {
            saida.push_str(&grupo(g, feminino && escala <= 1_000));
            saida.push_str(if g == 1 { um } else { varios });
        }
    }
    saida
}

/// De 1 a 999.
pub(super) fn ordinal(n: u64, feminino: bool) -> Option<String> {
    if !(1..=999).contains(&n) {
        return None;
    }
    let [unidades, dezenas, centenas] = &ORDINAIS;
    let palavras: Vec<String> = [
        de(centenas, n / 100),
        de(dezenas, n / 10 % 10),
        de(unidades, n % 10),
    ]
    .iter()
    .filter(|p| !p.is_empty())
    .map(|p| match p.strip_suffix('o') {
        Some(raiz) if feminino => format!("{raiz}a"),
        _ => p.to_string(),
    })
    .collect();
    Some(palavras.join(" "))
}

/// Cada dígito por extenso; o que não é dígito é ignorado.
pub(super) fn digitos(texto: &str) -> String {
    let nomes: Vec<&str> = texto
        .chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| de(&ATE_19, d.into()))
        .collect();
    nomes.join(" ")
}

/// Número romano de 1 a 100, só na forma canônica.
pub(super) fn romano(texto: &str) -> Option<u64> {
    let unidades = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    let dezenas = ["", "X", "XX", "XXX", "XL", "L", "LX", "LXX", "LXXX", "XC"];
    if texto == "C" {
        return Some(100);
    }
    (1..100).find(|&n| texto == [de(&dezenas, n / 10), de(&unidades, n % 10)].concat())
}

pub(super) fn mes(n: u64) -> Option<&'static str> {
    MESES.get(usize::try_from(n).ok()?.checked_sub(1)?).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinal_tabela() {
        let casos: &[(u64, bool, &str)] = &[
            (0, false, "zero"),
            (1, false, "um"),
            (1, true, "uma"),
            (2, true, "duas"),
            (14, false, "quatorze"),
            (16, false, "dezesseis"),
            (17, false, "dezessete"),
            (19, false, "dezenove"),
            (21, true, "vinte e uma"),
            (100, false, "cem"),
            (101, false, "cento e um"),
            (200, true, "duzentas"),
            (500, true, "quinhentas"),
            (1000, false, "mil"),
            (1100, false, "mil e cem"),
            (1234, false, "mil duzentos e trinta e quatro"),
            (2005, false, "dois mil e cinco"),
            (48750, false, "quarenta e oito mil setecentos e cinquenta"),
            (1000000, false, "um milhão"),
            (1000001, false, "um milhão e um"),
            (2500000, false, "dois milhões e quinhentos mil"),
            (2000, true, "duas mil"),
            (2_000_002, true, "dois milhões e duas"),
            (1_234_000, false, "um milhão duzentos e trinta e quatro mil"),
            (800, true, "oitocentas"),
            (50, false, "cinquenta"),
            (999_999_999_999_999, false, "novecentos e noventa e nove trilhões novecentos e noventa e nove bilhões novecentos e noventa e nove milhões novecentos e noventa e nove mil novecentos e noventa e nove"),
        ];
        for (n, fem, esperado) in casos {
            assert_eq!(cardinal(*n, *fem), *esperado, "n={n}");
        }
    }

    #[test]
    fn ordinal_tabela() {
        let casos: &[(u64, bool, &str)] = &[
            (1, false, "primeiro"),
            (1, true, "primeira"),
            (2, false, "segundo"),
            (21, false, "vigésimo primeiro"),
            (21, true, "vigésima primeira"),
            (100, false, "centésimo"),
            (200, false, "ducentésimo"),
            (300, false, "trecentésimo"),
            (400, false, "quadringentésimo"),
            (500, false, "quingentésimo"),
            (600, false, "sexcentésimo"),
            (700, false, "septingentésimo"),
            (800, false, "octingentésimo"),
            (900, false, "noningentésimo"),
            (10, false, "décimo"),
            (20, false, "vigésimo"),
            (30, false, "trigésimo"),
            (40, false, "quadragésimo"),
            (50, false, "quinquagésimo"),
            (60, false, "sexagésimo"),
            (70, false, "septuagésimo"),
            (80, false, "octogésimo"),
            (90, false, "nonagésimo"),
            (111, true, "centésima décima primeira"),
        ];
        for (n, fem, esperado) in casos {
            assert_eq!(ordinal(*n, *fem).as_deref(), Some(*esperado), "n={n}");
        }
        assert_eq!(ordinal(0, false), None);
        assert_eq!(ordinal(1000, false), None);
    }

    #[test]
    fn digitos_tabela() {
        let casos: &[(&str, &str)] = &[
            ("123", "um dois três"),
            ("a1b2", "um dois"),
            ("", ""),
            ("abc", ""),
            ("0", "zero"),
            ("987", "nove oito sete"),
        ];
        for (entrada, esperado) in casos {
            assert_eq!(digitos(entrada), *esperado, "entrada={entrada}");
        }
    }

    #[test]
    fn romano_tabela() {
        let casos: &[(&str, Option<u64>)] = &[
            ("I", Some(1)),
            ("IV", Some(4)),
            ("IX", Some(9)),
            ("XIV", Some(14)),
            ("XL", Some(40)),
            ("XC", Some(90)),
            ("C", Some(100)),
            ("IIII", None),
            ("VX", None),
            ("", None),
            ("D", None),
            ("M", None),
            ("IL", None),
            ("IC", None),
            ("XM", None),
            ("XXXX", None),
            ("LL", None),
            ("VV", None),
            ("CC", None),
            ("XLIX", Some(49)),
        ];
        for (entrada, esperado) in casos {
            assert_eq!(romano(entrada), *esperado, "entrada={entrada}");
        }
    }

    #[test]
    fn mes_tabela() {
        let casos: &[(u64, Option<&str>)] = &[
            (1, Some("janeiro")),
            (2, Some("fevereiro")),
            (3, Some("março")),
            (4, Some("abril")),
            (5, Some("maio")),
            (6, Some("junho")),
            (7, Some("julho")),
            (8, Some("agosto")),
            (9, Some("setembro")),
            (10, Some("outubro")),
            (11, Some("novembro")),
            (12, Some("dezembro")),
            (0, None),
            (13, None),
        ];
        for (n, esperado) in casos {
            assert_eq!(mes(*n), *esperado, "n={n}");
        }
    }
}
