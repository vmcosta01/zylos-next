//! F65.15: dado extraído por LLM só fica se estiver na página; página de desafio anti-robô
//! vira erro em vez de conteúdo.

use serde_json::{Map, Number, Value};

pub const ERRO_DESAFIO: &str = "página de desafio anti-robô: o site bloqueou a leitura automática";

/// Marcadores fortes: sozinhos já indicam desafio.
const FORTES: [&str; 6] = [
    "cf-chl-",
    "challenge-platform",
    "_incapsula_resource",
    "px-captcha",
    "ddos-guard",
    "/cdn-cgi/challenge",
];

/// Marcadores fracos: só valem com status suspeito ou página curta.
const FRACOS: [&str; 6] = [
    "just a moment...",
    "checking your browser",
    "verify you are human",
    "attention required! | cloudflare",
    "enable javascript and cookies to continue",
    "captcha",
];

/// Detecta página de desafio anti-robô (Cloudflare, Incapsula etc.).
pub fn desafio_anti_robo(status: u16, html: &str) -> bool {
    let minusculo = html.to_lowercase();
    if FORTES.iter().any(|m| minusculo.contains(m)) {
        return true;
    }
    if !FRACOS.iter().any(|m| minusculo.contains(m)) {
        return false;
    }
    matches!(status, 403 | 429 | 503) || html.len() < 20_000
}

/// Minúsculas, espaços colapsados e pontas aparadas.
fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Devolve o JSON com só o que aparece na página e quantos campos viraram `null`.
pub fn ancorar(valor: &Value, pagina: &str) -> (Value, usize) {
    let pag = normalizar(pagina);
    let mut removidos = 0usize;
    let novo = percorrer(valor, &pag, &mut removidos);
    (novo, removidos)
}

/// Percorre recursivamente; arrays e objetos mantêm a forma.
fn percorrer(v: &Value, pag: &str, removidos: &mut usize) -> Value {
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
            if n.chars().count() <= 2 || pag.contains(&n) {
                v.clone()
            } else {
                *removidos += 1;
                Value::Null
            }
        }
        Value::Number(n) => {
            if numero_na_pagina(n, pag) {
                v.clone()
            } else {
                *removidos += 1;
                Value::Null
            }
        }
        _ => v.clone(),
    }
}

/// O número aparece na página (direto, com vírgula decimal ou com separador de milhar)?
fn numero_na_pagina(n: &Number, pag: &str) -> bool {
    let texto = n.to_string();
    if pag.contains(&texto) {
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
        pag.contains(&forma)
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
    fn desafio_com_marcadores_da_verdadeiro() {
        let curta = "<html><head><title>Just a moment...</title></head><body>…</body></html>";
        assert!(desafio_anti_robo(503, curta));
        let forte = "<div data-ray=\"cf-chl-abc123\">consulte /cdn-cgi/challenge</div>";
        assert!(desafio_anti_robo(200, forte));
    }

    #[test]
    fn pagina_normal_grande_e_produto_limpo_dao_falso() {
        let html = format!("{}captcha{}", "a".repeat(15_000), "a".repeat(15_000));
        assert!(!desafio_anti_robo(200, &html));
        let produto = "<html><body><h1>Caneta</h1><p>R$ 3,50</p></body></html>";
        assert!(!desafio_anti_robo(200, produto));
    }

    #[test]
    fn ancorar_anula_ausentes_e_mantem_ancorados() {
        let pagina = "Preço: R$ 19,90 — Estoque 1.234 unidades. Marca  ACME  Ltda";
        let valor = json!({
            "nome": "Acme ltda", "preco": 19.9, "estoque": 1234, "cor": "azul",
            "novo": true, "tags": ["acme", "xyz"], "un": "ok"
        });
        let (saida, nulos) = ancorar(&valor, pagina);
        assert_eq!(saida["nome"], json!("Acme ltda"));
        assert_eq!(saida["preco"], json!(19.9));
        assert_eq!(saida["estoque"], json!(1234));
        assert!(saida["cor"].is_null());
        assert_eq!(saida["novo"], json!(true));
        assert_eq!(saida["tags"], json!(["acme", null]));
        assert_eq!(saida["un"], json!("ok"));
        assert_eq!(nulos, 2);
    }

    #[test]
    fn numero_ausente_vira_nulo_e_conta_um() {
        let (saida, nulos) = ancorar(&json!(42), "Oferta especial sem números");
        assert!(saida.is_null());
        assert_eq!(nulos, 1);
    }

    #[test]
    fn numeros_com_milhar_decimal_e_sinal() {
        let pagina = "Total R$ 1.234,56; saldo -1.234.567; área 12 345,5 m²";
        let (saida, nulos) = ancorar(&json!([1234.56, -1234567, 12345.5, 99.5]), pagina);
        assert_eq!(saida, json!([1234.56, -1234567, 12345.5, null]));
        assert_eq!(nulos, 1);
    }
}
