//! Cria um .docx novo a partir do texto de uma minuta (F83.7).

use std::io::Write;
use zip::write::SimpleFileOptions;

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

const DOC_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:cs="Times New Roman"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style><w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:jc w:val="center"/></w:pPr><w:rPr><w:b/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/></w:pPr><w:rPr><w:b/></w:rPr></w:style></w:styles>"#;

fn escapar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '&' => saida.push_str("&amp;"),
            '<' => saida.push_str("&lt;"),
            '>' => saida.push_str("&gt;"),
            '"' => saida.push_str("&quot;"),
            _ => saida.push(c),
        }
    }
    saida
}

/// Só os caracteres que o XML 1.0 aceita.
fn limpar(texto: &str) -> String {
    texto
        .chars()
        .filter(|c| *c == '\t' || (*c >= ' ' && !matches!(c, '\u{FFFE}' | '\u{FFFF}')))
        .collect()
}

/// "3. PREÇO E PAGAMENTO" é título de cláusula.
fn e_titulo(linha: &str) -> bool {
    let Some((numero, resto)) = linha.split_once(". ") else {
        return false;
    };
    numero.parse::<u32>().is_ok()
        && resto.chars().any(char::is_alphabetic)
        && !resto.chars().any(char::is_lowercase)
}

fn run(texto: &str, destaque: bool) -> String {
    let mut xml = String::from("<w:r>");
    if destaque {
        xml.push_str("<w:rPr><w:highlight w:val=\"yellow\"/></w:rPr>");
    }
    xml.push_str("<w:t xml:space=\"preserve\">");
    xml.push_str(&escapar(texto));
    xml.push_str("</w:t></w:r>");
    xml
}

fn paragrafo(estilo: &str, linha: &str) -> String {
    let mut xml = String::from("<w:p><w:pPr><w:pStyle w:val=\"");
    xml.push_str(estilo);
    xml.push_str("\"/>");
    if estilo == "Normal" {
        xml.push_str("<w:jc w:val=\"both\"/>");
    }
    xml.push_str("</w:pPr>");
    let mut resto = linha;
    while let Some((antes, lacuna, depois)) = proxima_lacuna(resto) {
        if !antes.is_empty() {
            xml.push_str(&run(antes, false));
        }
        xml.push_str(&run(lacuna, true));
        resto = depois;
    }
    if !resto.is_empty() {
        xml.push_str(&run(resto, false));
    }
    xml.push_str("</w:p>");
    xml
}

/// O texto antes, a lacuna com os colchetes e o que vem depois.
fn proxima_lacuna(texto: &str) -> Option<(&str, &str, &str)> {
    let inicio = ["[FALTA:", "[PREENCHER:"]
        .iter()
        .filter_map(|marca| texto.find(marca))
        .min()?;
    let (antes, resto) = texto.split_at(inicio);
    let (lacuna, depois) = resto.split_at(resto.find(']')? + 1);
    Some((antes, lacuna, depois))
}

fn documento(texto: &str) -> String {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>");
    let mut primeiro = true;
    for linha in texto.lines() {
        let linha = limpar(linha);
        if linha.trim().is_empty() {
            continue;
        }
        let estilo = if primeiro {
            primeiro = false;
            "Title"
        } else if e_titulo(&linha) {
            "Heading1"
        } else {
            "Normal"
        };
        xml.push_str(&paragrafo(estilo, &linha));
    }
    xml.push_str("<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1701\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1701\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>");
    xml
}

fn escrever(
    writer: &mut zip::ZipWriter<std::io::Cursor<Vec<u8>>>,
    nome: &str,
    dados: &str,
) -> Result<(), String> {
    writer
        .start_file(nome, SimpleFileOptions::default())
        .map_err(|e| format!("falha ao abrir {nome} no zip: {e}"))?;
    writer
        .write_all(dados.as_bytes())
        .map_err(|e| format!("falha ao escrever {nome} no zip: {e}"))?;
    Ok(())
}

/// Cria um .docx a partir de texto, com a primeira linha como título.
pub fn de_texto(texto: &str) -> Result<Vec<u8>, String> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    escrever(&mut writer, "[Content_Types].xml", CONTENT_TYPES)?;
    escrever(&mut writer, "_rels/.rels", RELS)?;
    escrever(&mut writer, "word/_rels/document.xml.rels", DOC_RELS)?;
    escrever(&mut writer, "word/styles.xml", STYLES)?;
    escrever(&mut writer, "word/document.xml", &documento(texto))?;
    let bytes = writer
        .finish()
        .map_err(|e| format!("falha ao fechar o zip: {e}"))?
        .into_inner();
    Ok(bytes)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_minuta_volta_igual_e_a_lacuna_sai_amarela() -> Result<(), String> {
        let texto = "CONTRATO\n1. PREÇO & PRAZO\n1.1 Custa <R$ 10> e [FALTA: prazo]\u{0}.";
        let bytes = de_texto(texto)?;
        let lido = crate::ler_texto(&bytes)?;
        for pedaco in [
            "CONTRATO",
            "1. PREÇO & PRAZO",
            "1.1 Custa <R$ 10> e [FALTA: prazo].",
        ] {
            assert!(lido.contains(pedaco), "{lido}");
        }
        let xml = documento(texto);
        assert!(xml.contains(
            r#"<w:highlight w:val="yellow"/></w:rPr><w:t xml:space="preserve">[FALTA: prazo]</w:t>"#
        ));
        assert!(xml.contains(r#"<w:pStyle w:val="Heading1"/>"#));
        Ok(())
    }
}
