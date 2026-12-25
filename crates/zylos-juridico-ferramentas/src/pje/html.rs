//! Documento em HTML do PJe (decisão, despacho) para texto corrido.

/// Tira marcação e scripts; os blocos viram quebra de linha.
pub fn texto(html: &str) -> String {
    let mut saida = String::with_capacity(html.len());
    let mut resto = html;
    while let Some(i) = resto.find('<') {
        saida.push_str(&resto[..i]);
        resto = &resto[i..];
        if let Some(cauda) = resto.strip_prefix("<!--") {
            resto = cauda.find("-->").map_or("", |f| &cauda[f + 3..]);
            continue;
        }
        let Some(fim) = resto.find('>') else { break };
        let etiqueta = &resto[1..fim];
        let nome: String = etiqueta
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        let abre = !etiqueta.starts_with('/') && !etiqueta.ends_with('/');
        resto = &resto[fim + 1..];
        match nome.as_str() {
            "script" | "style" if abre => {
                resto = depois_do_fechamento(resto, &nome);
            }
            "td" | "th" => saida.push(' '),
            "a" | "abbr" | "b" | "big" | "em" | "font" | "i" | "o" | "s" | "small" | "span"
            | "strike" | "strong" | "sub" | "sup" | "u" => {}
            _ => saida.push('\n'),
        }
    }
    if !resto.starts_with('<') {
        saida.push_str(resto);
    }
    entidades(&saida)
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn depois_do_fechamento<'a>(texto: &'a str, nome: &str) -> &'a str {
    let fecho = format!("</{nome}");
    texto
        .match_indices("</")
        .find(|(i, _)| {
            texto
                .get(*i..*i + fecho.len())
                .is_some_and(|t| t.eq_ignore_ascii_case(&fecho))
        })
        .and_then(|(i, _)| texto[i..].find('>').map(|f| &texto[i + f + 1..]))
        .unwrap_or("")
}

fn entidades(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find('&') {
        saida.push_str(&resto[..i]);
        resto = &resto[i + 1..];
        let achada = resto
            .char_indices()
            .take(10)
            .find(|(_, c)| *c == ';')
            .and_then(|(f, _)| entidade(&resto[..f]).map(|c| (c, f)));
        match achada {
            Some((c, f)) => {
                saida.push(c);
                resto = &resto[f + 1..];
            }
            None => saida.push('&'),
        }
    }
    saida.push_str(resto);
    saida
}

fn entidade(nome: &str) -> Option<char> {
    if let Some(n) = nome.strip_prefix('#') {
        let codigo = match n.strip_prefix(['x', 'X']) {
            Some(h) => u32::from_str_radix(h, 16).ok()?,
            None => n.parse().ok()?,
        };
        return char::from_u32(codigo);
    }
    let fixa = match nome {
        "nbsp" => ' ',
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "ordf" => 'ª',
        "ordm" => 'º',
        "deg" => '°',
        "sect" => '§',
        "ndash" => '–',
        "mdash" => '—',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "hellip" => '…',
        _ => return acentuada(nome),
    };
    Some(fixa)
}

/// `aacute`, `Ccedil`: a letra e o acento, com a caixa da letra.
fn acentuada(nome: &str) -> Option<char> {
    let letra = nome.chars().next().filter(char::is_ascii_alphabetic)?;
    let (de, para) = match &nome[1..] {
        "acute" => ("aeiou", "áéíóú"),
        "grave" => ("aeiou", "àèìòù"),
        "circ" => ("aeiou", "âêîôû"),
        "uml" => ("aeiou", "äëïöü"),
        "tilde" => ("aon", "ãõñ"),
        "cedil" => ("c", "ç"),
        _ => return None,
    };
    let i = de.chars().position(|c| c == letra.to_ascii_lowercase())?;
    let c = para.chars().nth(i)?;
    if letra.is_ascii_uppercase() {
        c.to_uppercase().next()
    } else {
        Some(c)
    }
}

#[cfg(test)]
mod testes {
    use super::texto;

    #[test]
    fn html_vira_texto() {
        let html = "<html><!-- a > b --><head><STYLE>p{}</STYLE></head><body><p>Peti&ccedil;&atilde;o &amp; \
                    <b>ini</b>cial</p><script>if (a<b) alert(1)</Script ><p>R&eacute;u&nbsp;&#8211; &#xE1;rea &Aacute;</p>\
                    1 &lt; 2 & 3 &nada; fim</body></html>";
        assert_eq!(
            texto(html),
            "Petição & inicial\nRéu – área Á\n1 < 2 & 3 &nada; fim"
        );
    }

    #[test]
    fn html_estragado_nao_quebra() {
        assert_eq!(texto("ok<p"), "ok");
        assert_eq!(texto("a<script>sem fim"), "a");
        assert_eq!(texto("çã &é; <ção>x"), "çã &é;\nx");
    }
}
