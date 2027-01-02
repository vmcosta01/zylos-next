//! F65.15: dado extraído por LLM só fica se estiver na página. O pedaço de outro número não conta
//! (290): "1" não está em "14.1.0-1", nem 500 em "1500".

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Number, Value};

/// Minúsculas, espaços colapsados e pontas aparadas.
fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A página sem a numeração que o zylos põe nos links (298): ` [1]` ao lado do texto e a lista
/// "Links:" do fim. Número escrito pelo zylos não prova nada.
fn sem_numeros_dos_links(pagina: &str) -> String {
    static MARCA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r" \[(\d+)\]").expect("regex fixa"));
    let Some((corpo, lista)) = pagina.rsplit_once("\n\nLinks:\n") else {
        return pagina.to_string();
    };
    let links = lista.lines().filter(|l| l.starts_with('[')).count();
    MARCA
        .replace_all(corpo, |c: &regex::Captures| match c[1].parse::<usize>() {
            Ok(n) if (1..=links).contains(&n) => String::new(),
            _ => c[0].to_string(),
        })
        .into_owned()
}

/// O texto da página nas duas formas em que um dado é procurado.
struct Pagina {
    /// Como o modelo leu, com os endereços dos links: vale para texto.
    lida: String,
    /// Sem a numeração dos links: vale para tudo, e é a única que vale para número.
    limpa: String,
}

/// Devolve o JSON com só o que aparece na página e quantos campos viraram `null`.
pub fn ancorar(valor: &Value, pagina: &str) -> (Value, usize) {
    let pag = Pagina {
        lida: normalizar(pagina),
        limpa: normalizar(&sem_numeros_dos_links(pagina)),
    };
    let mut removidos = 0usize;
    let novo = percorrer(valor, &pag, &mut removidos);
    (novo, removidos)
}

/// Percorre recursivamente; arrays e objetos mantêm a forma.
fn percorrer(v: &Value, pag: &Pagina, removidos: &mut usize) -> Value {
    match v {
        Value::Array(itens) => {
            Value::Array(itens.iter().map(|x| percorrer(x, pag, removidos)).collect())
        }
        Value::Object(campos) => {
            let mut mapa = Map::new();
            for (chave, x) in campos {
                mapa.insert(chave.clone(), percorrer(x, pag, removidos));
            }
            Value::Object(mapa)
        }
        Value::String(s) => {
            let n = normalizar(s);
            let tem_letra = n.contains(char::is_alphabetic);
            if n.is_empty()
                || texto_na_pagina(&n, &pag.limpa)
                || tem_letra && texto_na_pagina(&n, &pag.lida)
            {
                v.clone()
            } else {
                *removidos += 1;
                Value::Null
            }
        }
        Value::Number(n) => {
            if numero_na_pagina(n, &pag.limpa) {
                v.clone()
            } else {
                *removidos += 1;
                Value::Null
            }
        }
        _ => v.clone(),
    }
}

/// O texto aparece na página? O curto (até 2 letras) só como palavra inteira, e o que começa ou
/// termina em algarismo, só com o número inteiro.
fn texto_na_pagina(s: &str, pag: &str) -> bool {
    let curto = s.chars().count() <= 2;
    let comeca = s.starts_with(|c: char| c.is_ascii_digit());
    let termina = s.ends_with(|c: char| c.is_ascii_digit());
    let so_numero = !s.contains(char::is_alphabetic);
    pag.match_indices(s).any(|(i, _)| {
        let (antes, depois) = (&pag[..i], &pag[i + s.len()..]);
        let colado = antes.ends_with(char::is_alphanumeric) && s.starts_with(char::is_alphanumeric)
            || depois.starts_with(char::is_alphanumeric) && s.ends_with(char::is_alphanumeric);
        !(curto && colado
            || comeca && numero_segue_antes(antes)
            || termina && numero_segue_depois(depois)
            || comeca && termina && so_numero && dentro_de_versao(pag, i, s.len()))
    })
}

/// O que vem antes ainda é do mesmo número (`1` em `21`, `5` em `1,5`) ou é o nome que o leva
/// (`1` em `libgcc-s1`). "nº5" e "USD20" são números de verdade.
fn numero_segue_antes(antes: &str) -> bool {
    if antes.ends_with(char::is_alphabetic) {
        return !["º", "ª", "brl", "usd", "eur"]
            .iter()
            .any(|p| antes.ends_with(p));
    }
    let antes = antes.strip_suffix(['.', ',']).unwrap_or(antes);
    antes.ends_with(|c: char| c.is_ascii_digit())
}

/// O que vem depois ainda é do mesmo número (`1` em `12`, `19` em `19,90`).
fn numero_segue_depois(depois: &str) -> bool {
    let depois = depois.strip_prefix(['.', ',']).unwrap_or(depois);
    depois.starts_with(|c: char| c.is_ascii_digit())
}

/// A palavra onde o trecho está é uma versão ou um endereço (`14.1.0-1`, `10.0.0.5`), e o trecho
/// é só um pedaço dela?
fn dentro_de_versao(pag: &str, inicio: usize, tamanho: usize) -> bool {
    let fim = inicio + tamanho;
    let comeco = pag[..inicio].rfind(' ').map_or(0, |i| i + 1);
    let final_ = pag[fim..].find(' ').map_or(pag.len(), |i| fim + i);
    let palavra = &pag[comeco..final_];
    palavra
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|p| p.trim_matches('.'))
        .any(|p| {
            let grupos: Vec<&str> = p.split('.').collect();
            let milhar = grupos[1..].iter().all(|g| g.len() == 3);
            grupos.len() >= 3 && !milhar && !pag[inicio..fim].contains(p)
        })
}

/// O número está inteiro na página nesta forma? Zeros depois da vírgula não mudam o valor: 20 é
/// "20,00", e 19.9 é "19,90". "1.000" não é 1.
fn forma_na_pagina(forma: &str, com_decimal: bool, pag: &str) -> bool {
    pag.match_indices(forma).any(|(i, _)| {
        let depois = &pag[i + forma.len()..];
        let resto = if com_decimal {
            depois.trim_start_matches('0')
        } else {
            match depois.strip_prefix(['.', ',']) {
                Some(d) => {
                    let sem_zeros = d.trim_start_matches('0');
                    match d.len() - sem_zeros.len() {
                        0 | 3 => depois,
                        _ => sem_zeros,
                    }
                }
                None => depois,
            }
        };
        !numero_segue_antes(&pag[..i])
            && !numero_segue_depois(resto)
            && !dentro_de_versao(pag, i, forma.len())
    })
}

/// O número aparece na página (direto, com vírgula decimal ou com separador de milhar)?
fn numero_na_pagina(n: &Number, pag: &str) -> bool {
    let texto = n.to_string();
    // O modelo escreve 20.0 para "20".
    let texto = texto.strip_suffix(".0").unwrap_or(&texto).to_string();
    if forma_na_pagina(&texto, texto.contains('.'), pag) {
        return true;
    }
    let (sinal, sem_sinal) = match texto.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", texto.as_str()),
    };
    let (inteira, decimal) = match sem_sinal.split_once('.') {
        Some((i, d)) => (i, Some(d)),
        None => (sem_sinal, None),
    };
    if !inteira.bytes().all(|b| b.is_ascii_digit()) {
        return false; // notação científica e afins: só a forma direta vale
    }
    // (milhar, decimal): 1.234,5 / 1,234.5 / 1 234,5; sem milhar abaixo de 1000.
    let formas: &[(Option<char>, char)] = &[
        (None, ','),
        (Some('.'), ','),
        (Some(','), '.'),
        (Some(' '), ','),
        (Some(' '), '.'),
    ];
    formas.iter().any(|&(sep, dec)| {
        let parte = match sep {
            Some(_) if inteira.len() <= 3 => return false,
            Some(sep) => milhar(inteira, sep),
            None => inteira.to_string(),
        };
        let forma = match decimal {
            Some(d) => format!("{sinal}{parte}{dec}{d}"),
            None if sep.is_none() => return false,
            None => format!("{sinal}{parte}"),
        };
        forma_na_pagina(&forma, decimal.is_some(), pag)
    })
}

/// Junta os dígitos em grupos de 3 com o separador.
fn milhar(digitos: &str, sep: char) -> String {
    let len = digitos.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn ancorar_anula_ausentes_e_mantem_ancorados() {
        let pagina = "Preço: R$ 19,90 — Estoque 1.234 unidades. Marca  ACME  Ltda";
        let valor = json!({
            "nome": "Acme ltda", "preco": 19.9, "estoque": 1234, "cor": "azul",
            "novo": true, "tags": ["acme", "xyz"], "moeda": "R$", "un": "ok", "nota": ""
        });
        let (saida, nulos) = ancorar(&valor, pagina);
        assert_eq!(saida["nome"], json!("Acme ltda"));
        assert_eq!(saida["preco"], json!(19.9));
        assert_eq!(saida["estoque"], json!(1234));
        assert!(saida["cor"].is_null());
        assert_eq!(saida["novo"], json!(true));
        assert_eq!(saida["tags"], json!(["acme", null]));
        assert_eq!(saida["moeda"], json!("R$"));
        assert_eq!(saida["nota"], json!(""));
        assert!(
            saida["un"].is_null(),
            "a sigla também precisa estar na página"
        );
        assert_eq!(nulos, 3);
    }

    #[test]
    fn numero_ausente_vira_nulo_e_conta_um() {
        let (saida, nulos) = ancorar(&json!(42), "Oferta especial sem números");
        assert!(saida.is_null());
        assert_eq!(nulos, 1);
    }

    /// 290: com uma página real do Ubuntu, o modelo inventou preço 1 e downloads 1.
    #[test]
    fn pedaco_de_outro_numero_nao_conta() {
        for (valor, pagina) in [
            (json!(1), "pacote ripgrep 14.1.0-1 para amd64"),
            (json!(14), "versão 14.1.0-1ubuntu2"),
            (json!(500), "são 1500 itens"),
            (json!(1), "total 1.000 itens"),
            (json!(1), "total 1.234 itens"),
            (json!(19), "custa 19,90"),
            (json!(9.5), "nota 19,5"),
            (json!(1.5), "fica a 1,55 m"),
            (json!("500"), "são 1500 itens"),
            (json!("1"), "pacote 14.1.0-1"),
            (json!("sp"), "espaço"),
            (json!(1), "dep: libgcc-s1"),
            (json!("500"), "modelo x500"),
        ] {
            assert!(ancorar(&valor, pagina).0.is_null(), "{valor} em {pagina:?}");
        }
        for (valor, pagina) in [
            (json!(1), "nota 1."),
            (json!(20), "custa R$ 20,00 à vista"),
            (json!(20.0), "custa R$20."),
            (json!(19.9), "custa 19,90"),
            (json!(1234), "total 1.234,00"),
            (json!(1234567), "de 1.234.567-1.999.999"),
            (json!(2024), "em 05/01/2024"),
            (json!(10), "de 10-20, 10kg"),
            (json!(5), "processo nº5, às 10h"),
            (json!(20), "custa R$20 ou USD20"),
            (json!("14.1.0-1"), "pacote 14.1.0-1 para amd64"),
            (json!("14.1.0"), "pacote 14.1.0-1"),
            (json!("SP"), "São Paulo/SP"),
            (json!("05/01/2024"), "em 05/01/2024"),
        ] {
            assert_eq!(ancorar(&valor, pagina), (valor, 0), "{pagina:?}");
        }
    }

    /// 298: o "1" inventado era o `[1]` que o zylos põe ao lado do primeiro link.
    #[test]
    fn numero_do_link_nao_e_da_pagina() {
        let pagina = "dep: libc6 [1] (>= 2.39), nota [7]\n\ndep: libpcre2 [2]\n\nLinks:\n\
                      [1] https://x.example/libc6/5\n[2] https://x.example/pcre\n";
        let (saida, nulos) = ancorar(
            &json!([
                1,
                "1",
                "[2]",
                5,
                2.39,
                7,
                "libc6 (>= 2.39)",
                "https://x.example/pcre"
            ]),
            pagina,
        );
        assert_eq!(
            saida,
            json!([
                null,
                null,
                null,
                null,
                2.39,
                7,
                "libc6 (>= 2.39)",
                "https://x.example/pcre"
            ])
        );
        assert_eq!(nulos, 4);
    }

    #[test]
    fn numeros_com_milhar_decimal_e_sinal() {
        let pagina = "Total R$ 1.234,56; saldo -1.234.567; área 12 345,5 m²";
        let (saida, nulos) = ancorar(&json!([1234.56, -1234567, 12345.5, 99.5]), pagina);
        assert_eq!(saida, json!([1234.56, -1234567, 12345.5, null]));
        assert_eq!(nulos, 1);
    }
}
