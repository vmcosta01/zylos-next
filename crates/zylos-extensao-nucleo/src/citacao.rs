//! Confere se uma citação aparece na página, palavra por palavra.

/// Diz se `citacao` aparece em `pagina`, palavra por palavra.
///
/// Tolerância só para espaços e quebras diferentes, e para aspas e
/// traços tipográficos, e para maiúscula ou minúscula na primeira letra, que muda quando o
/// trecho entra no meio de uma frase. Citação vazia é `false`.
pub fn conferir(citacao: &str, pagina: &str) -> bool {
    let citacao = normalizar(citacao);
    if citacao.is_empty() {
        return false;
    }
    let pagina = normalizar(pagina);
    aparece(&citacao, &pagina) || aparece(&trocar_primeira(&citacao), &pagina)
}

fn aparece(citacao: &str, pagina: &str) -> bool {
    pagina.match_indices(citacao).any(|(inicio, _)| {
        let antes = pagina[..inicio].chars().next_back();
        let depois = pagina[inicio + citacao.len()..].chars().next();
        !corta_palavra(antes, citacao.chars().next())
            && !corta_palavra(citacao.chars().next_back(), depois)
    })
}

/// A primeira letra no outro tamanho: "O prazo" vira "o prazo", e o contrário.
fn trocar_primeira(texto: &str) -> String {
    let mut letras = texto.chars();
    let Some(primeira) = letras.next() else {
        return String::new();
    };
    let trocada: String = if primeira.is_uppercase() {
        primeira.to_lowercase().collect()
    } else {
        primeira.to_uppercase().collect()
    };
    trocada + letras.as_str()
}

/// Dois caracteres vizinhos que são parte da mesma palavra.
fn corta_palavra(a: Option<char>, b: Option<char>) -> bool {
    a.is_some_and(char::is_alphanumeric) && b.is_some_and(char::is_alphanumeric)
}

/// Junta espaços e quebras num espaço só e troca aspas e traços tipográficos pelos comuns.
fn normalizar(texto: &str) -> String {
    texto
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{02BC}' => '\'',
            '\u{201C}' | '\u{201D}' => '"',
            '\u{2010}'..='\u{2015}' => '-',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_a_citacao_palavra_por_palavra() {
        for (citacao, pagina) in [
            ("rato roeu", "O rato roeu, enfim, a roupa."),
            ("o rato\nroeu", "o   rato roeu"),
            ("disse \u{201C}oi\u{201D}", "ele disse \"oi\"."),
            ("A multa", "e a multa é alta"),
            ("bem-vindo", "bem\u{2013}vindo"),
        ] {
            assert!(conferir(citacao, pagina), "{citacao}");
        }
    }

    #[test]
    fn recusa_o_que_a_pagina_nao_diz() {
        for (citacao, pagina) in [
            ("", "o rato roeu"),
            (" \n", "o rato roeu"),
            ("o rato comeu", "o rato roeu"),
            ("roeu o rato", "o rato roeu"),
            ("o rato", "o ratoeiro"),
            ("procedente o pedido", "julgo improcedente o pedido"),
        ] {
            assert!(!conferir(citacao, pagina), "{citacao}");
        }
    }
}
