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
    let f = match n.as_f64() {
        Some(f) if f.is_finite() => f,
        _ => return false,
    };
    if f.fract() != 0.0 {
        return pag.contains(&texto.replace('.', ","));
    }
    if f < 1000.0 {
        return false;
    }
    let digitos = if let Some(i) = n.as_i64() {
        i.to_string()
    } else if let Some(u) = n.as_u64() {
        u.to_string()
    } else {
        format!("{f:.0}")
    };
    pag.contains(&milhar(&digitos, '.')) || pag.contains(&milhar(&digitos, ','))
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
}
