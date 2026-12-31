//! Limpa um texto de conversa (Markdown, símbolos, números) para ser falado.

use super::leitura::ler_numeros;
use super::numeros::{cardinal, romano};

/// O texto só com palavras e pontuação, uma linha por parágrafo.
pub fn por_extenso(texto: &str) -> String {
    let texto = palavras(&sem_marcacao(texto));
    simbolos(&ler_numeros(&texto))
}

/// Tira o Markdown. Bloco de código não é lido, só anunciado.
fn sem_marcacao(texto: &str) -> String {
    let mut saida: Vec<String> = Vec::new();
    let mut em_codigo = false;
    for linha in texto.lines().map(str::trim) {
        if linha.starts_with("```") {
            em_codigo = !em_codigo;
            if em_codigo {
                saida.push("Trecho de código.".into());
            }
            continue;
        }
        let so_moldura = linha
            .chars()
            .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '*'));
        if em_codigo || so_moldura {
            continue;
        }
        let mut linha = linha.trim_start_matches('#').trim_start();
        for marcador in ["> ", "- ", "* ", "+ "] {
            linha = linha.strip_prefix(marcador).unwrap_or(linha);
        }
        let linha = links(linha)
            .replace("**", "")
            .replace("__", "")
            .replace('`', "");
        let celulas: Vec<&str> = linha
            .split('|')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        let mut linha = celulas.join(", ");
        if !linha.ends_with(['.', ',', ';', ':', '!', '?']) {
            linha.push('.');
        }
        saida.push(linha);
    }
    saida.join("\n")
}

/// `[texto](endereço)` vira o texto.
fn links(linha: &str) -> String {
    let mut saida = String::new();
    let mut resto = linha;
    while let Some((antes, depois)) = resto.split_once('[') {
        let link = depois
            .split_once("](")
            .filter(|(nome, _)| !nome.contains('['))
            .and_then(|(nome, r)| Some((nome, r.split_once(')')?.1)));
        saida.push_str(
            antes
                .strip_suffix('!')
                .filter(|_| link.is_some())
                .unwrap_or(antes),
        );
        resto = match link {
            Some((nome, r)) => {
                saida.push_str(nome);
                r
            }
            None => depois,
        };
    }
    saida + resto
}

/// Endereços, abreviações e números romanos, palavra a palavra.
fn palavras(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut romano_a_seguir = false;
    for com_espaco in texto.split_inclusive(char::is_whitespace) {
        let escrita = com_espaco.trim_end();
        let espaco = &com_espaco[escrita.len()..];
        let nua = escrita.trim_start_matches(['(', '"', '“']);
        saida.push_str(&escrita[..escrita.len() - nua.len()]);
        let sem_sinal = nua.trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '"', '”']);
        let sinal = &nua[sem_sinal.len()..];
        let numero = romano(sem_sinal).filter(|_| romano_a_seguir);
        if sem_sinal.starts_with("http://") || sem_sinal.starts_with("https://") {
            saida.push_str("endereço de internet");
            saida.push_str(sinal);
        } else if let Some(n) = numero {
            saida.push_str(&cardinal(n, false));
            saida.push_str(sinal);
        } else if let Some((extenso, resto)) = abreviacao(nua) {
            saida.push_str(extenso);
            // "etc." no fim da linha: o ponto era dos dois.
            let fecha = resto.is_empty() && sinal.starts_with('.') && espaco != " ";
            saida.push_str(if fecha { "." } else { resto });
        } else {
            saida.push_str(nua);
        }
        saida.push_str(espaco);
        romano_a_seguir = matches!(
            nua.to_lowercase().as_str(),
            "inciso" | "incisos" | "inc." | "capítulo" | "título" | "século"
        );
    }
    saida
}

/// A abreviação no começo da palavra, por extenso, e o que sobra dela.
fn abreviacao(palavra: &str) -> Option<(&'static str, &str)> {
    let abreviacoes = [
        ("art.", "artigo"),
        ("arts.", "artigos"),
        ("inc.", "inciso"),
        ("§§", "parágrafos "),
        ("§", "parágrafo "),
        ("nº", "número"),
        ("n.º", "número"),
        ("n°", "número"),
        ("fls.", "folhas"),
        ("fl.", "folha"),
        ("dr.", "doutor"),
        ("dra.", "doutora"),
        ("sr.", "senhor"),
        ("sra.", "senhora"),
        ("etc.", "etcétera"),
        ("c/c", "combinado com"),
    ];
    abreviacoes.into_iter().find_map(|(curta, extenso)| {
        let n: usize = palavra
            .chars()
            .take(curta.chars().count())
            .map(char::len_utf8)
            .sum();
        let (inicio, resto) = palavra.split_at_checked(n)?;
        (inicio.to_lowercase() == curta).then_some((extenso, resto))
    })
}

fn simbolos(texto: &str) -> String {
    let t: Vec<char> = texto.chars().collect();
    let mut saida = String::with_capacity(texto.len());
    for (i, &c) in t.iter().enumerate() {
        let antes = i.checked_sub(1).and_then(|a| t.get(a)).copied();
        let depois = t.get(i + 1).copied();
        let solto = antes == Some(' ') && depois == Some(' ');
        let trecho = match c {
            '&' => " e ",
            '+' if solto => "mais",
            '=' if solto => "igual a",
            '→' | '—' | '–' => ", ",
            '/' if antes.is_some_and(char::is_alphabetic) => " ",
            ' ' | '\n' | '\u{300}'..='\u{36f}' => {
                saida.push(c);
                continue;
            }
            _ if c.is_whitespace() => " ",
            _ if c.is_alphanumeric() || ".,;:!?()\"'%-".contains(c) => {
                saida.push(c);
                continue;
            }
            _ => "",
        };
        saida.push_str(trecho);
    }
    let linhas: Vec<String> = saida
        .lines()
        .map(|l| {
            let mut linha = l.split_whitespace().collect::<Vec<_>>().join(" ");
            for sinal in [',', '.', ';', ':', '!', '?'] {
                linha = linha.replace(&format!(" {sinal}"), &sinal.to_string());
            }
            linha
        })
        .filter(|l| l.contains(char::is_alphanumeric))
        .collect();
    linhas.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversa_vira_fala() {
        for (entrada, esperado) in [
            ("**Olá**, veja o `teste`", "Olá, veja o teste."),
            ("# Título", "Título."),
            ("- item um\n\n- item dois", "item um.\nitem dois."),
            ("veja [o site](https://a.b/c)!", "veja o site!"),
            ("nota [1] e ![foto](a.png)", "nota um e foto."),
            ("abra https://a.b/x?y=1.", "abra endereço de internet."),
            (
                "antes\n```rust\nlet x = 1;\n```\ndepois",
                "antes.\nTrecho de código.\ndepois.",
            ),
            (
                "| Nome | Valor |\n|---|---|\n| Ana | 2 |",
                "Nome, Valor.\nAna, dois.",
            ),
            (
                "art. 5º, inciso XII, da CF",
                "artigo quinto, inciso doze, da CF.",
            ),
            (
                "Arts. 12 e 13 (inc. IV)",
                "artigos doze e treze (inciso quatro).",
            ),
            ("§ 2º e §3º", "parágrafo segundo e parágrafo terceiro."),
            ("o nº 7, fls. 21", "o número sete, folhas vinte e um."),
            ("Dr. João e a Dra. Ana", "doutor João e a doutora Ana."),
            ("Papéis, notas etc.", "Papéis, notas etcétera."),
            ("notas etc. e mais", "notas etcétera e mais."),
            (
                "O título I explica; I é letra",
                "O título um explica; I é letra.",
            ),
            ("autor e/ou réu", "autor e ou réu."),
            ("pronto ✅", "pronto."),
            ("a → b — c", "a, b, c."),
            ("2 + 2 = 4", "dois mais dois igual a quatro."),
            ("smart. Dr.", "smart. doutor."),
            (
                "R$ 48.750,00 até 23/01/2027, às 18h30",
                "quarenta e oito mil setecentos e cinquenta reais até vinte e três de janeiro \
                 de dois mil e vinte e sete, às dezoito horas e trinta minutos.",
            ),
            ("", ""),
            ("---", ""),
        ] {
            assert_eq!(por_extenso(entrada), esperado, "{entrada}");
        }
    }
}
