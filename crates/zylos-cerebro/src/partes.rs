//! F89.16: a pergunta que são várias ("quem assinou e quando vence?") é dividida para cada parte
//! ter a sua busca. Só pelas palavras, sem modelo: na dúvida, a pergunta fica inteira.

use std::sync::LazyLock;

use regex::Regex;
use zylos_rag::raizes;

/// Mais que isto numa pergunta só: vai inteira.
const MAX_PARTES: usize = 4;

const PERGUNTA: &str = r"\b(?:qual|quais|quem|quando|quant[oa]s?|como|onde|o que|por ?que)\b";
static PERGUNTA_OU_QUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i){PERGUNTA}|\bque\b")).expect("regex"));

/// Onde começa outra pergunta: depois de `?` ou `;`, ou num "e" ou vírgula seguidos de quem
/// pergunta. "Que" sozinho não conta: em "disse que vem e que paga" ele só liga.
static COMECO: LazyLock<Regex> = LazyLock::new(|| {
    let com_preposicao = r"(?:(?:a|até|com|de|desde|em|para|por|sobre)\s+)?";
    let pergunta = PERGUNTA;
    let que = r"(?:a|com|de|em|para|por|sobre)\s+que\b";
    Regex::new(&format!(
        r"(?i)(?:[?;]\s*(?:e\s+)?|,?\s+e\s+|,\s+)({com_preposicao}{pergunta}|{que})"
    ))
    .expect("regex")
});

/// As partes da pergunta, na ordem. Vazia quando ela é uma só.
pub fn partes(pergunta: &str) -> Vec<&str> {
    let mut cortes = vec![(0, 0)];
    for c in COMECO.captures_iter(pergunta) {
        if let (Some(tudo), Some(comeco)) = (c.get(0), c.get(1)) {
            // "Para a reunião de quinta, quem...": antes da vírgula ainda não havia pergunta.
            let desde = cortes.last().map_or(0, |(_, i)| *i);
            if PERGUNTA_OU_QUE.is_match(&pergunta[desde..tudo.start()]) {
                cortes.push((tudo.start(), comeco.start()));
            }
        }
    }
    let fins = cortes.iter().skip(1).map(|(fim, _)| *fim);
    let partes: Vec<&str> = cortes
        .iter()
        .zip(fins.chain([pergunta.len()]))
        .map(|((_, i), f)| pergunta[*i..f].trim_matches(|c: char| " ?!.;,\n".contains(c)))
        .collect();
    let uma_so = partes.len() < 2
        || partes.len() > MAX_PARTES
        // "Quando e onde foi a reunião": a primeira não diz do que fala.
        || partes.iter().any(|p| assunto(p).is_empty());
    if uma_so {
        Vec::new()
    } else {
        partes
    }
}

/// As raízes que dizem do que a parte fala.
pub(crate) fn assunto(parte: &str) -> Vec<String> {
    let mut r = raizes(parte);
    r.retain(|r| !DE_PERGUNTAR.contains(r));
    r
}

static DE_PERGUNTAR: LazyLock<Vec<String>> = LazyLock::new(|| {
    raizes("qual quais quem quando quanto quanta quantos quantas como onde que por porque desde até sobre me diga")
});

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn divide_a_lista_fechada() {
        let lista: serde_json::Value =
            serde_json::from_str(include_str!("../../../evals/cerebro/partes.json")).unwrap();
        for p in lista["perguntas"].as_array().unwrap() {
            let pergunta = p["pergunta"].as_str().unwrap();
            assert_eq!(
                serde_json::json!(partes(pergunta)),
                p["partes"],
                "{pergunta}"
            );
        }
    }
}
