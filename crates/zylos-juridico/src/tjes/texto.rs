//! Tira o HTML dos textos que o tribunal devolve.

/// Texto corrido, com as quebras de parágrafo e sem marcas nem entidades.
pub(super) fn sem_html(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some((antes, depois)) = resto.split_once('<') {
        saida.push_str(antes);
        let marca = depois
            .split_once('>')
            .filter(|_| depois.starts_with(|c: char| c.is_ascii_alphabetic() || "/!".contains(c)));
        let Some((marca, seguinte)) = marca else {
            // "valor < 10": é texto.
            saida.push('<');
            resto = depois;
            continue;
        };
        let nome = nome(marca);
        resto = match nome.as_str() {
            "script" | "style" => depois_de_fechar(seguinte, &nome),
            _ => seguinte,
        };
        if matches!(nome.as_str(), "p" | "div" | "br" | "li" | "tr") {
            saida.push('\n');
        }
    }
    saida.push_str(resto);
    juntar_espacos(&sem_entidades(&saida))
}

fn nome(marca: &str) -> String {
    marca
        .trim_start_matches('/')
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
}

/// O que vem depois de `</nome>`; sem fechamento, nada.
fn depois_de_fechar<'a>(texto: &'a str, elemento: &str) -> &'a str {
    let mut resto = texto;
    while let Some((_, depois)) = resto.split_once("</") {
        resto = depois;
        if nome(depois) == elemento {
            return depois.split_once('>').map_or("", |(_, r)| r);
        }
    }
    ""
}

fn sem_entidades(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some((antes, depois)) = resto.split_once('&') {
        saida.push_str(antes);
        let lida = depois
            .split_once(';')
            .and_then(|(e, seguinte)| Some((entidade(e)?, seguinte)));
        resto = match lida {
            Some((c, seguinte)) => {
                saida.push(c);
                seguinte
            }
            None => {
                saida.push('&');
                depois
            }
        };
    }
    saida + resto
}

fn entidade(nome: &str) -> Option<char> {
    if let Some(numero) = nome.strip_prefix('#') {
        let codigo = match numero.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16),
            None => numero.parse(),
        };
        return char::from_u32(codigo.ok()?);
    }
    Some(match nome {
        "nbsp" => ' ',
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "ordm" => 'º',
        "ordf" => 'ª',
        "sect" => '§',
        "deg" => '°',
        "ndash" => '–',
        "mdash" => '—',
        "ldquo" => '“',
        "rdquo" => '”',
        "lsquo" => '‘',
        "rsquo" => '’',
        "hellip" => '…',
        "bull" => '•',
        _ => return letra_acentuada(nome),
    })
}

/// `ccedil`, `Atilde`...: a letra e o nome do acento.
fn letra_acentuada(nome: &str) -> Option<char> {
    const ACENTOS: [(&str, &str, &str); 6] = [
        ("acute", "aeiouAEIOU", "áéíóúÁÉÍÓÚ"),
        ("grave", "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        ("circ", "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        ("tilde", "anoANO", "ãñõÃÑÕ"),
        ("uml", "aeiouAEIOU", "äëïöüÄËÏÖÜ"),
        ("cedil", "cC", "çÇ"),
    ];
    let mut letras = nome.chars();
    let letra = letras.next()?;
    let (_, simples, acentuadas) = ACENTOS.iter().find(|(a, _, _)| *a == letras.as_str())?;
    let posicao = simples.chars().position(|c| c == letra)?;
    acentuadas.chars().nth(posicao)
}

/// Um espaço entre palavras e no máximo uma linha em branco entre parágrafos.
fn juntar_espacos(texto: &str) -> String {
    let mut linhas: Vec<String> = Vec::new();
    for linha in texto.lines() {
        let linha = linha.split_whitespace().collect::<Vec<_>>().join(" ");
        if !linha.is_empty() || linhas.last().is_some_and(|l| !l.is_empty()) {
            linhas.push(linha);
        }
    }
    linhas.join("\n").trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::sem_html;

    #[test]
    fn html_vira_texto_corrido() {
        let html = "<style>p{}</style><p align=\"left\">A&Ccedil;&Atilde;O&nbsp; <b>civil</b></p>\
                    <p></p><p></p><P>art.&#160;206, &sect; 3&ordm; &#xE9; claro</P><script>a<b</script>fim";
        assert_eq!(sem_html(html), "AÇÃO civil\n\nart. 206, § 3º é claro\nfim");
    }

    #[test]
    fn sinal_de_menor_e_e_comercial_soltos_ficam() {
        let texto = "valor < 10 e Silva & Cia; ver <b>x</b> &foo; <";
        assert_eq!(sem_html(texto), "valor < 10 e Silva & Cia; ver x &foo; <");
    }
}
