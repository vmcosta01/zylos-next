//! Cria um .docx novo: do texto de uma minuta (F83.7) ou de blocos com imagens (o guia, 65.17).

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

/// Estilos do documento feito de blocos: letra sem serifa, títulos azuis, texto à esquerda.
const STYLES_BLOCOS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style><w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:qFormat/><w:rPr><w:b/><w:color w:val="1F3864"/><w:sz w:val="44"/><w:szCs w:val="44"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="240"/></w:pPr><w:rPr><w:b/><w:color w:val="1F3864"/><w:sz w:val="28"/><w:szCs w:val="28"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="ListBullet"><w:name w:val="List Bullet"/><w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:style></w:styles>"#;

/// Um pedaço do documento, na ordem em que aparece.
#[derive(Debug, Clone, PartialEq)]
pub enum Bloco {
    Titulo(String),
    /// Título de seção; fica na mesma página que o bloco seguinte.
    Secao(String),
    Texto(String),
    /// Texto que começa com um rótulo em negrito: "Confira: …".
    Rotulo(String, String),
    Item(String),
    /// Imagem PNG, com o texto que o leitor de tela diz.
    Figura {
        png: Vec<u8>,
        alternativo: String,
    },
}

/// A folha A4 com as margens, e o fim do documento.
const PAGINA: &str = "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1701\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1701\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>";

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
    xml.push_str(&runs(linha));
    xml.push_str("</w:p>");
    xml
}

/// O texto em pedaços, com as lacunas em amarelo.
fn runs(texto: &str) -> String {
    let mut xml = String::new();
    let mut resto = texto;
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
    xml.push_str(PAGINA);
    xml
}

fn escrever(
    writer: &mut zip::ZipWriter<std::io::Cursor<Vec<u8>>>,
    nome: &str,
    dados: &[u8],
) -> Result<(), String> {
    writer
        .start_file(nome, SimpleFileOptions::default())
        .map_err(|e| format!("falha ao abrir {nome} no zip: {e}"))?;
    writer
        .write_all(dados)
        .map_err(|e| format!("falha ao escrever {nome} no zip: {e}"))?;
    Ok(())
}

fn fechar(writer: zip::ZipWriter<std::io::Cursor<Vec<u8>>>) -> Result<Vec<u8>, String> {
    let fim = writer.finish();
    Ok(fim
        .map_err(|e| format!("falha ao fechar o zip: {e}"))?
        .into_inner())
}

/// Cria um .docx a partir de texto, com a primeira linha como título.
pub fn de_texto(texto: &str) -> Result<Vec<u8>, String> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let partes = [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELS),
        ("word/_rels/document.xml.rels", DOC_RELS),
        ("word/styles.xml", STYLES),
        ("word/document.xml", &documento(texto)),
    ];
    for (nome, dados) in partes {
        escrever(&mut writer, nome, dados.as_bytes())?;
    }
    fechar(writer)
}

/// Parágrafo de um bloco: cada linha do texto, com quebra entre elas. Vazio não gera nada.
fn bloco_de_texto(estilo: &str, rotulo: &str, texto: &str) -> String {
    let linhas: Vec<String> = texto.lines().map(limpar).collect();
    if linhas.iter().all(|l| l.trim().is_empty()) {
        return String::new();
    }
    let mut xml = format!("<w:p><w:pPr><w:pStyle w:val=\"{estilo}\"/></w:pPr>");
    if !rotulo.is_empty() {
        let rotulo = escapar(&limpar(rotulo));
        let dois_pontos = if rotulo.ends_with(['?', ':', '.']) {
            ""
        } else {
            ":"
        };
        xml.push_str(&format!(
            "<w:r><w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">{rotulo}{dois_pontos} </w:t></w:r>"
        ));
    }
    if estilo == "ListBullet" {
        xml.push_str("<w:r><w:t>•</w:t><w:tab/></w:r>");
    }
    let linhas: Vec<String> = linhas.iter().map(|l| runs(l)).collect();
    xml.push_str(&linhas.join("<w:r><w:br/></w:r>"));
    xml.push_str("</w:p>");
    xml
}

/// Largura e altura do PNG, lidas do cabeçalho IHDR.
fn tamanho_png(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let largura = u32::from_be_bytes(png[16..20].try_into().ok()?);
    let altura = u32::from_be_bytes(png[20..24].try_into().ok()?);
    if largura == 0 || altura == 0 {
        return None;
    }
    Some((largura, altura))
}

/// Largura e altura em EMU: cabe em 16 cm × 19 cm e não passa de 96 pontos por polegada.
fn tamanho_emu(largura: u32, altura: u32) -> (u64, u64) {
    const LARGURA: u64 = 16 * 360_000;
    const ALTURA: u64 = 19 * 360_000;
    let (mut x, mut y) = (u64::from(largura) * 9525, u64::from(altura) * 9525);
    if x > LARGURA {
        (x, y) = (LARGURA, y * LARGURA / x);
    }
    if y > ALTURA {
        (x, y) = (x * ALTURA / y, ALTURA);
    }
    (x.max(1), y.max(1))
}

/// A figura `n`, centralizada, com borda cinza fina.
fn figura(n: usize, (x, y): (u64, u64), alternativo: &str) -> String {
    let alternativo = escapar(&limpar(alternativo));
    format!(
        "<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:drawing>\
         <wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
         <wp:extent cx=\"{x}\" cy=\"{y}\"/>\
         <wp:docPr id=\"{n}\" name=\"imagem{n}\" descr=\"{alternativo}\"/>\
         <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
         <pic:pic><pic:nvPicPr><pic:cNvPr id=\"{n}\" name=\"imagem{n}.png\"/><pic:cNvPicPr/></pic:nvPicPr>\
         <pic:blipFill><a:blip r:embed=\"imagem{n}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
         <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{x}\" cy=\"{y}\"/></a:xfrm>\
         <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>\
         <a:ln w=\"9525\"><a:solidFill><a:srgbClr val=\"BFBFBF\"/></a:solidFill></a:ln></pic:spPr>\
         </pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"
    )
}

/// Cria um .docx a partir de blocos.
pub fn de_blocos(blocos: &[Bloco]) -> Result<Vec<u8>, String> {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:body>");
    let mut relacoes = String::new();
    let mut imagens: Vec<&[u8]> = Vec::new();
    for (i, bloco) in blocos.iter().enumerate() {
        let mut parte = match bloco {
            Bloco::Titulo(t) => bloco_de_texto("Title", "", t),
            Bloco::Secao(t) => bloco_de_texto("Heading1", "", t),
            Bloco::Texto(t) => bloco_de_texto("Normal", "", t),
            Bloco::Rotulo(rotulo, t) => bloco_de_texto("Normal", rotulo, t),
            Bloco::Item(t) => bloco_de_texto("ListBullet", "", t),
            Bloco::Figura { png, alternativo } => {
                imagens.push(png);
                let n = imagens.len();
                let (largura, altura) =
                    tamanho_png(png).ok_or_else(|| format!("a imagem {n} não é um PNG"))?;
                relacoes.push_str(&format!("<Relationship Id=\"imagem{n}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/imagem{n}.png\"/>"));
                figura(n, tamanho_emu(largura, altura), alternativo)
            }
        };
        // A explicação fica na mesma página que a figura dela.
        if matches!(blocos.get(i + 1), Some(Bloco::Figura { .. })) {
            parte = parte.replacen("</w:pPr>", "<w:keepNext/></w:pPr>", 1);
        }
        xml.push_str(&parte);
    }
    xml.push_str(PAGINA);
    let tipos = CONTENT_TYPES.replacen(
        "<Default ",
        "<Default Extension=\"png\" ContentType=\"image/png\"/><Default ",
        1,
    );
    let relacoes = DOC_RELS.replace("</Relationships>", &format!("{relacoes}</Relationships>"));
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let partes = [
        ("[Content_Types].xml", tipos.as_str()),
        ("_rels/.rels", RELS),
        ("word/_rels/document.xml.rels", &relacoes),
        ("word/styles.xml", STYLES_BLOCOS),
        ("word/document.xml", &xml),
    ];
    for (nome, dados) in partes {
        escrever(&mut writer, nome, dados.as_bytes())?;
    }
    for (i, png) in imagens.iter().enumerate() {
        escrever(&mut writer, &format!("word/media/imagem{}.png", i + 1), png)?;
    }
    fechar(writer)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Read;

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

    fn png(largura: u32, altura: u32) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        v.extend_from_slice(&13u32.to_be_bytes());
        v.extend_from_slice(b"IHDR");
        v.extend_from_slice(&largura.to_be_bytes());
        v.extend_from_slice(&altura.to_be_bytes());
        v.extend_from_slice(&[8, 2, 0, 0, 0]);
        v.extend_from_slice(&[0, 0, 0, 0]);
        v
    }

    fn ler_zip(bytes: &[u8], nome: &str) -> Vec<u8> {
        let mut arq = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
        let mut entrada = arq.by_name(nome).unwrap();
        let mut dados = Vec::new();
        entrada.read_to_end(&mut dados).unwrap();
        dados
    }

    #[test]
    fn documento_com_todos_os_blocos() -> Result<(), String> {
        let imagem = png(1280, 720);
        let blocos = vec![
            Bloco::Titulo("Contrato".to_string()),
            Bloco::Secao("Preço".to_string()),
            Bloco::Texto("Texto com [FALTA: prazo] e\nquebra.".to_string()),
            Bloco::Rotulo("Confira".to_string(), "valor".to_string()),
            Bloco::Item("primeiro".to_string()),
            Bloco::Figura {
                png: imagem.clone(),
                alternativo: "foto <x>".to_string(),
            },
        ];
        let bytes = de_blocos(&blocos)?;
        let lido = crate::ler_texto(&bytes)?;
        for pedaco in [
            "Contrato",
            "Preço",
            "Texto com",
            "Confira:",
            "valor",
            "primeiro",
        ] {
            assert!(lido.contains(pedaco), "{lido}");
        }
        assert_eq!(ler_zip(&bytes, "word/media/imagem1.png"), imagem);
        let rels = String::from_utf8(ler_zip(&bytes, "word/_rels/document.xml.rels")).unwrap();
        assert!(rels.contains(r#"Id="imagem1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/imagem1.png""#));
        Ok(())
    }

    #[test]
    fn tamanho_png_aceita_cabecalho_e_rejeita_lixo() {
        assert_eq!(tamanho_png(&png(1280, 720)), Some((1280, 720)));
        assert_eq!(tamanho_png(b"lixo"), None);
        assert_eq!(tamanho_png(&png(0, 720)), None);
    }

    #[test]
    fn figura_cabe_na_pagina_sem_deformar_nem_ampliar() {
        assert_eq!(tamanho_emu(1280, 720), (5_760_000, 3_240_000));
        assert_eq!(tamanho_emu(720, 3000), (1_641_600, 6_840_000));
        assert_eq!(tamanho_emu(100, 50), (952_500, 476_250));
    }
}
