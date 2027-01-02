//! Lê documentos para texto: Markdown e texto puro, HTML, DOCX, PDF, planilhas (XLSX e CSV/TSV)
//! e apresentações (PPTX) (F47.5).
//!
//! O PDF é lido pelo `zylos-pdf`, em Rust puro. A página que é só imagem passa pelo
//! OCR do `tesseract`, se estiver instalado, e o texto dela sai marcado [`MARCA_OCR`]. XLSX e PPTX são ZIP com XML e são lidos aqui mesmo, sem dependência nova.

use std::collections::HashMap;
use std::io::Read;
use std::time::{Duration, Instant};

use crate::descrever::Enxergar;
use crate::marcar::{vaga, Figura};
use zylos_pdf::modelo::Releitura;
use zylos_pdf::ocr::{self, ErroOcr, Leitor};
use zylos_word::figura;
use zylos_word::xml::Elemento;

/// O maior arquivo descompactado de dentro de uma planilha ou apresentação.
const MAX_XML: u64 = 50 * 1024 * 1024;

/// O tipo pelo nome do arquivo.
pub fn tipo(nome: &str) -> &'static str {
    let ext = nome.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" | "xhtml" => "html",
        "docx" => "docx",
        "pdf" => "pdf",
        "csv" | "tsv" => "csv",
        "xlsx" | "xlsm" => "xlsx",
        "pptx" => "pptx",
        _ => "texto",
    }
}

/// O que saiu de um arquivo: o texto, com uma vaga no lugar de cada figura.
#[derive(Default)]
struct Lido {
    texto: String,
    figuras: Vec<Figura>,
    /// Só formatos com página ou leiaute ganham as marcas: Markdown e planilha ficam como são.
    marcar: bool,
}

impl Lido {
    fn texto(self) -> String {
        if self.marcar {
            crate::marcar::marcar(&self.texto, &self.figuras)
        } else {
            self.texto
        }
    }
}

/// O texto de um documento, sem olhar dentro das figuras: delas ficam a legenda e o que o
/// próprio arquivo diz. Para importar, use [`ler_documento`].
pub fn ler(nome: &str, bytes: &[u8]) -> Result<String, String> {
    ler_tudo(nome, bytes, &Leitor::novo("tesseract")).map(Lido::texto)
}

/// O texto de um documento para o índice (34.7): cada tabela, figura e equação num bloco
/// marcado, com a legenda. As figuras passam pelo OCR local e, se houver, por `olhos`; a página
/// escaneada difícil passa pelo modelo do computador, se ele estiver ligado (F114.4).
pub async fn ler_documento(
    nome: &str,
    bytes: Vec<u8>,
    olhos: Option<&dyn Enxergar>,
) -> Result<String, String> {
    let n = nome.to_string();
    let mut lido =
        tokio::task::spawn_blocking(move || ler_tudo(&n, &bytes, &Leitor::do_ambiente()))
            .await
            .map_err(|e| format!("{nome}: a leitura parou no meio: {e}"))??;
    if !lido.figuras.is_empty() {
        crate::descrever::descrever(&mut lido.figuras, "tesseract", olhos).await;
    }
    Ok(lido.texto())
}

fn ler_tudo(nome: &str, bytes: &[u8], leitor: &Leitor) -> Result<Lido, String> {
    let puro = |texto: String| Lido {
        texto,
        ..Default::default()
    };
    match tipo(nome) {
        "html" => Ok(Lido {
            texto: html_com_tabelas(&String::from_utf8_lossy(bytes)),
            marcar: true,
            ..Default::default()
        }),
        "docx" => docx(bytes),
        "pdf" => pdf(bytes, leitor),
        "csv" => csv(nome, bytes).map(puro),
        "xlsx" => xlsx(bytes).map(puro),
        "pptx" => pptx(bytes),
        _ => {
            if bytes.iter().take(8000).any(|b| *b == 0) {
                return Err(format!(
                    "{nome} parece binário; mande texto, HTML, PDF ou um arquivo do Word, do Excel ou do PowerPoint"
                ));
            }
            Ok(puro(String::from_utf8_lossy(bytes).into_owned()))
        }
    }
}

fn entidades(s: &str) -> String {
    let mut out = s
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'");
    // Numéricas: &#233; e &#xE9;
    while let Some(i) = out.find("&#") {
        let Some(f) = out[i..].find(';').map(|f| i + f) else {
            break;
        };
        let num = &out[i + 2..f];
        let c = if let Some(h) = num.strip_prefix(['x', 'X']) {
            u32::from_str_radix(h, 16).ok()
        } else {
            num.parse().ok()
        }
        .and_then(char::from_u32);
        match c {
            Some(c) => out.replace_range(i..=f, &c.to_string()),
            None => out.replace_range(i..=f, ""),
        }
    }
    out.replace("&amp;", "&")
}

/// HTML para texto com títulos em Markdown, sem scripts e estilos.
pub fn html_para_texto(html: &str) -> String {
    converter_html(html, false)
}

/// Igual, com as tabelas de dados em Markdown, para o corte repetir o cabeçalho (F74.4).
pub fn html_com_tabelas(html: &str) -> String {
    converter_html(html, true)
}

fn converter_html(html: &str, tabelas: bool) -> String {
    let mut s = html.to_string();
    for tag in ["script", "style", "noscript", "svg", "head"] {
        loop {
            let baixo = s.to_ascii_lowercase();
            let Some(i) = baixo.find(&format!("<{tag}")) else {
                break;
            };
            let fim = baixo[i..]
                .find(&format!("</{tag}>"))
                .map(|f| i + f + tag.len() + 3)
                .unwrap_or(s.len());
            s.replace_range(i..fim, " ");
        }
    }
    if tabelas {
        s = tabelas_em_markdown(&s);
    }
    let mut out = String::new();
    let mut resto = s.as_str();
    while let Some(i) = resto.find('<') {
        out.push_str(&resto[..i]);
        let Some(f) = resto[i..].find('>') else {
            resto = "";
            break;
        };
        let tag = resto[i + 1..i + f].trim().to_ascii_lowercase();
        let nome: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        let fecha = tag.starts_with('/');
        match nome.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if !fecha => {
                let n = nome[1..].parse::<usize>().unwrap_or(1);
                out.push_str(&format!("\n\n{} ", "#".repeat(n)));
            }
            "p" | "div" | "section" | "article" | "table" | "ul" | "ol" | "pre" | "blockquote"
            | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => out.push_str("\n\n"),
            "br" | "tr" => out.push('\n'),
            "li" if !fecha => out.push_str("\n- "),
            "td" | "th" => out.push(' '),
            _ => {}
        }
        resto = &resto[i + f + 1..];
    }
    out.push_str(resto);
    let texto = entidades(&out);
    // Espaços simples nas linhas e no máximo uma linha em branco seguida.
    let mut limpo = String::new();
    let mut brancas = 0;
    for l in texto.lines() {
        let l = l.split_whitespace().collect::<Vec<_>>().join(" ");
        if l.is_empty() {
            brancas += 1;
            if brancas == 1 && !limpo.is_empty() {
                limpo.push('\n');
            }
        } else {
            brancas = 0;
            limpo.push_str(&l);
            limpo.push('\n');
        }
    }
    limpo.trim().to_string()
}

fn tabelas_em_markdown(html: &str) -> String {
    let baixo = html.to_ascii_lowercase();
    let mut out = String::new();
    let (mut feito, mut desde) = (0, 0);
    for (f, fecho) in baixo.match_indices("</table>") {
        let fim = f + fecho.len();
        // A abertura mais perto do fecho: tabela dentro de tabela vira Markdown, a de fora não.
        if let Some(i) = baixo[desde..f].rfind("<table").map(|i| desde + i) {
            if let Some(t) = crate::tabela::html_para_markdown(&html[i..fim]) {
                out.push_str(&html[feito..i]);
                out.push_str(&format!("\n\n{t}\n\n"));
                feito = fim;
            }
        }
        desde = fim;
    }
    out.push_str(&html[feito..]);
    out
}

fn u16_em(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize)
}

fn u32_em(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}

/// Um arquivo de dentro de um ZIP (só "store" e "deflate", que é o que os formatos do Office usam).
pub fn arquivo_do_zip(zip: &[u8], caminho: &str) -> Result<Vec<u8>, String> {
    let ruim = || "o arquivo não é um ZIP válido".to_string();
    // Fim do diretório central: assinatura 0x06054b50, nos últimos 64 KiB.
    let ini_busca = zip.len().saturating_sub(65_557);
    let eocd = (ini_busca..zip.len().saturating_sub(21))
        .rev()
        .find(|&i| zip[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])
        .ok_or_else(ruim)?;
    let n = u16_em(zip, eocd + 10).ok_or_else(ruim)?;
    let mut p = u32_em(zip, eocd + 16).ok_or_else(ruim)?;
    for _ in 0..n {
        if zip.get(p..p + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            return Err(ruim());
        }
        let metodo = u16_em(zip, p + 10).ok_or_else(ruim)?;
        let comprimido = u32_em(zip, p + 20).ok_or_else(ruim)?;
        let tam = u32_em(zip, p + 24).ok_or_else(ruim)?;
        let nl = u16_em(zip, p + 28).ok_or_else(ruim)?;
        let el = u16_em(zip, p + 30).ok_or_else(ruim)?;
        let cl = u16_em(zip, p + 32).ok_or_else(ruim)?;
        let local = u32_em(zip, p + 42).ok_or_else(ruim)?;
        let nome = zip.get(p + 46..p + 46 + nl).ok_or_else(ruim)?;
        if nome == caminho.as_bytes() {
            if zip.get(local..local + 4) != Some(&[0x50, 0x4b, 0x03, 0x04]) {
                return Err(ruim());
            }
            let lnl = u16_em(zip, local + 26).ok_or_else(ruim)?;
            let lel = u16_em(zip, local + 28).ok_or_else(ruim)?;
            let ini = local + 30 + lnl + lel;
            let dados = zip.get(ini..ini + comprimido).ok_or_else(ruim)?;
            if tam as u64 > MAX_XML {
                return Err(format!("{caminho} grande demais"));
            }
            return match metodo {
                0 => Ok(dados.to_vec()),
                8 => {
                    let mut out = Vec::with_capacity(tam);
                    flate2::read::DeflateDecoder::new(dados)
                        .take(MAX_XML)
                        .read_to_end(&mut out)
                        .map_err(|e| format!("ZIP: {e}"))?;
                    Ok(out)
                }
                m => Err(format!("ZIP: compressão {m} não suportada")),
            };
        }
        p += 46 + nl + el + cl;
    }
    Err(format!("o ZIP não tem {caminho}"))
}

/// Os nomes dos arquivos do diretório central do ZIP.
pub fn nomes_do_zip(zip: &[u8]) -> Vec<String> {
    let ini_busca = zip.len().saturating_sub(65_557);
    let Some(eocd) = (ini_busca..zip.len().saturating_sub(21))
        .rev()
        .find(|&i| zip.get(i..i + 4) == Some(&[0x50, 0x4b, 0x05, 0x06]))
    else {
        return Vec::new();
    };
    let Some(n) = u16_em(zip, eocd + 10) else {
        return Vec::new();
    };
    let mut nomes = Vec::new();
    let mut p = match u32_em(zip, eocd + 16) {
        Some(p) => p,
        None => return nomes,
    };
    for _ in 0..n {
        if zip.get(p..p + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            break;
        }
        let nl = u16_em(zip, p + 28).unwrap_or(0);
        let el = u16_em(zip, p + 30).unwrap_or(0);
        let cl = u16_em(zip, p + 32).unwrap_or(0);
        if let Some(nome) = zip.get(p + 46..p + 46 + nl) {
            nomes.push(String::from_utf8_lossy(nome).into_owned());
        }
        p += 46 + nl + el + cl;
    }
    nomes
}

/// O texto do `.docx`, com alterações marcadas, comentários e números das cláusulas
/// ([`zylos_word`]), e as figuras.
fn docx(bytes: &[u8]) -> Result<Lido, String> {
    let (texto, figuras) = zylos_word::ler_com_figuras(bytes).map_err(|e| format!("DOCX: {e}"))?;
    let figuras = figuras.into_iter();
    Ok(Lido {
        texto,
        figuras: figuras.map(|(f, bytes)| com_bytes(f, bytes)).collect(),
        marcar: true,
    })
}

fn com_bytes(f: figura::Figura, bytes: Option<Vec<u8>>) -> Figura {
    Figura {
        mime: f.parte.as_deref().map(mime).unwrap_or_default().into(),
        bytes: bytes.unwrap_or_default(),
        alternativo: f.alternativo,
        ..Default::default()
    }
}

/// O tipo da imagem pelo nome do arquivo; vazio = formato que ninguém aqui lê (EMF, WMF).
fn mime(arquivo: &str) -> &'static str {
    let fim = arquivo.rsplit('.').next().unwrap_or_default();
    match fim.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        _ => "",
    }
}

/// O que quem importou o documento precisa saber antes de usar o texto: alterações marcadas,
/// comentários e texto oculto de um arquivo do Word.
pub fn avisos(texto: &str) -> Vec<String> {
    let linhas = zylos_word::texto::avisos(texto);
    linhas.into_iter().map(str::to_string).collect()
}

/// Fecha um registro do CSV: entra se tiver algum campo preenchido.
fn fechar(campos: &mut Vec<String>, registros: &mut Vec<String>) {
    if campos.iter().any(|f| !f.is_empty()) {
        registros.push(campos.join(" | "));
    }
    campos.clear();
}

/// O texto de um CSV/TSV: cada registro vira os campos unidos por " | ".
pub fn csv(nome: &str, bytes: &[u8]) -> Result<String, String> {
    if bytes.iter().take(8000).any(|b| *b == 0) {
        return Err(format!("{nome} parece binário; mande um CSV de texto"));
    }
    let texto = String::from_utf8_lossy(bytes)
        .trim_start_matches('\u{feff}')
        .to_string();
    let sep = if nome
        .rsplit('.')
        .next()
        .unwrap_or("")
        .eq_ignore_ascii_case("tsv")
    {
        '\t'
    } else {
        let primeira = texto.lines().next().unwrap_or("");
        if primeira.matches(';').count() > primeira.matches(',').count() {
            ';'
        } else {
            ','
        }
    };
    let mut registros = Vec::new();
    let mut campos: Vec<String> = Vec::new();
    let mut campo = String::new();
    let mut em_aspas = false;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        if em_aspas {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    campo.push('"');
                    chars.next();
                } else {
                    em_aspas = false;
                }
            } else {
                campo.push(c);
            }
        } else if c == '"' && campo.is_empty() {
            em_aspas = true;
        } else if c == sep {
            campos.push(std::mem::take(&mut campo).trim().to_string());
        } else if c == '\n' {
            campos.push(std::mem::take(&mut campo).trim().to_string());
            fechar(&mut campos, &mut registros);
        } else {
            campo.push(c);
        }
    }
    if !campo.is_empty() || !campos.is_empty() {
        campos.push(campo.trim().to_string());
        fechar(&mut campos, &mut registros);
    }
    Ok(registros.join("\n"))
}

/// O valor de `nome="..."` no texto de uma tag. Exige espaço antes do nome, para `r` não casar
/// com `r:id` nem `Id` com `sheetId`.
fn atributo(tag: &str, nome: &str) -> Option<String> {
    let tag = format!(" {tag}");
    let chave = format!(" {nome}=\"");
    let i = tag.find(&chave)? + chave.len();
    let fim = tag[i..].find('"')?;
    Some(entidades(&tag[i..i + fim]))
}

/// A coluna da referência `C5` (A = 0).
fn coluna(r: &str) -> usize {
    r.chars()
        .take_while(char::is_ascii_uppercase)
        .fold(0, |n, c| n * 26 + (c as usize - 'A' as usize + 1))
        .saturating_sub(1)
}

/// Os textos de todas as tags `<tag>` (ou `<tag atributos>`, não `<tagab/>`) do pedaço, juntos.
fn textos_com(pedaco: &str, tag: &str) -> String {
    let abre = format!("<{tag}");
    let fecha = format!("</{tag}>");
    let mut out = String::new();
    let mut resto = pedaco;
    while let Some(i) = resto.find(&abre) {
        let depois = &resto[i + abre.len()..];
        let Some(f) = depois.find('>') else { break };
        let cabeca = &depois[..f];
        if !(cabeca.is_empty() || cabeca.starts_with(' ')) || cabeca.ends_with('/') {
            resto = &depois[f..];
            continue;
        }
        let corpo = &depois[f + 1..];
        let Some(fim) = corpo.find(&fecha) else { break };
        out.push_str(&corpo[..fim]);
        resto = &corpo[fim..];
    }
    entidades(&out)
}

/// O texto dentro de `<v>...</v>`.
fn texto_v(corpo: &str) -> String {
    let Some(i) = corpo.find("<v>") else {
        return String::new();
    };
    let c = &corpo[i + 3..];
    c.find("</v>")
        .map(|fim| entidades(c[..fim].trim()))
        .unwrap_or_default()
}

/// O texto de dentro de cada tag `<nome ...>` do XML.
fn tags<'a>(xml: &'a str, nome: &str) -> Vec<&'a str> {
    xml.split(&format!("<{nome} "))
        .skip(1)
        .filter_map(|p| p.find('>').map(|f| p[..f].trim_end_matches('/')))
        .collect()
}

/// As células de uma linha `<row>`, com campos vazios nas colunas puladas.
fn celulas(linha: &str, compartilhadas: &[String]) -> Vec<String> {
    let mut campos: Vec<String> = Vec::new();
    let mut resto = linha;
    while let Some(i) = resto.find("<c") {
        let depois = &resto[i + 2..];
        let Some(f) = depois.find('>') else { break };
        let tag = &depois[..f];
        resto = &depois[f + 1..];
        // `<c ...>` ou `<c/>`, não `<col>` nem `<cols>`.
        if !(tag.is_empty() || tag.starts_with(' ') || tag == "/") {
            continue;
        }
        let corpo = if tag.ends_with('/') {
            ""
        } else {
            let Some(fim) = resto.find("</c>") else { break };
            &resto[..fim]
        };
        let valor = match atributo(tag, "t").as_deref() {
            Some("s") => texto_v(corpo)
                .parse::<usize>()
                .ok()
                .and_then(|i| compartilhadas.get(i).cloned())
                .unwrap_or_default(),
            Some("inlineStr") => textos_com(corpo, "t"),
            Some("b") => if texto_v(corpo) == "1" {
                "VERDADEIRO"
            } else {
                "FALSO"
            }
            .to_string(),
            _ => texto_v(corpo),
        };
        let valor = valor.trim().to_string();
        // O Excel vai até a coluna XFD (16.384); referência maior é arquivo estragado.
        let col = atributo(tag, "r")
            .map(|r| coluna(&r))
            .filter(|c| *c < 16_384)
            .unwrap_or(campos.len());
        if col >= campos.len() {
            campos.resize(col + 1, String::new());
        }
        campos[col] = valor;
    }
    campos
}

/// O texto de um XLSX: `## Aba: nome` e uma linha por linha da planilha, células unidas por
/// ` | `. Fórmulas entram pelo último valor calculado que o arquivo guarda; cada gráfico, numa
/// linha depois das células.
pub fn xlsx(bytes: &[u8]) -> Result<String, String> {
    const MAX_LINHAS: usize = 100_000;
    let ler_xml = |c: &str| {
        arquivo_do_zip(bytes, c)
            .map(|x| String::from_utf8_lossy(&x).into_owned())
            .map_err(|e| format!("XLSX: {e}"))
    };
    let livro = ler_xml("xl/workbook.xml")?;
    let rels = ler_xml("xl/_rels/workbook.xml.rels")?;
    let alvos: Vec<(String, String)> = tags(&rels, "Relationship")
        .into_iter()
        .filter_map(|t| Some((atributo(t, "Id")?, atributo(t, "Target")?)))
        .collect();
    let compartilhadas: Vec<String> = ler_xml("xl/sharedStrings.xml")
        .map(|x| {
            x.split("</si>")
                .filter(|si| si.contains("<si"))
                .map(|si| textos_com(si, "t"))
                .collect()
        })
        .unwrap_or_default();
    let mut secoes = Vec::new();
    for tag in tags(&livro, "sheet") {
        let (Some(nome), Some(id)) = (atributo(tag, "name"), atributo(tag, "r:id")) else {
            continue;
        };
        let Some((_, alvo)) = alvos.iter().find(|(i, _)| *i == id) else {
            continue;
        };
        let caminho = match alvo.strip_prefix('/') {
            Some(a) => a.to_string(),
            None => format!("xl/{alvo}"),
        };
        let mut secao = format!("## Aba: {nome}");
        let Ok(xml) = ler_xml(&caminho) else {
            secao.push_str("\n(aba ilegível)");
            secoes.push(secao);
            continue;
        };
        let linhas = xml.split("</row>").filter(|l| l.contains("<row"));
        for (n, linha) in linhas.enumerate() {
            if n == MAX_LINHAS {
                secao.push_str("\n(mais linhas cortadas)");
                break;
            }
            let campos = celulas(linha, &compartilhadas);
            if campos.iter().any(|c| !c.is_empty()) {
                secao.push('\n');
                secao.push_str(&campos.join(" | "));
            }
        }
        for grafico in graficos_da_aba(bytes, &caminho, &xml) {
            secao.push('\n');
            secao.push_str(&grafico);
        }
        secoes.push(secao);
    }
    Ok(secoes.join("\n\n"))
}

/// O texto de cada gráfico da aba. O que falta no arquivo ou não abre fica de fora: as células
/// valem mais.
fn graficos_da_aba(zip: &[u8], caminho: &str, xml: &str) -> Vec<String> {
    let desenho = tags(xml, "drawing")
        .first()
        .and_then(|t| atributo(t, "r:id"))
        .and_then(|id| relacoes_de(zip, caminho).remove(&id));
    let Some(desenho) = desenho else {
        return Vec::new();
    };
    let conteudo = arquivo_do_zip(zip, &desenho).unwrap_or_default();
    let conteudo = String::from_utf8_lossy(&conteudo);
    let relacoes = relacoes_de(zip, &desenho);
    tags(&conteudo, "c:chart")
        .into_iter()
        .filter_map(|t| xml_do_zip(zip, relacoes.get(&atributo(t, "r:id")?)?))
        .map(|raiz| figura::grafico(&raiz))
        .collect()
}

/// `Id` → caminho no pacote, das relações de uma parte.
fn relacoes_de(zip: &[u8], parte: &str) -> HashMap<String, String> {
    let (pasta, arquivo) = parte.rsplit_once('/').unwrap_or(("", parte));
    let rels = xml_do_zip(zip, &format!("{pasta}/_rels/{arquivo}.rels"));
    figura::relacoes(rels.as_ref(), pasta)
}

fn xml_do_zip(zip: &[u8], caminho: &str) -> Option<Elemento> {
    let bytes = arquivo_do_zip(zip, caminho).ok()?;
    Some(zylos_word::xml::ler(&bytes).ok()?.raiz)
}

/// O texto de um PPTX: `## Slide N` e um parágrafo por linha, na ordem dos slides, com uma vaga
/// no lugar de cada imagem, gráfico e diagrama.
fn pptx(bytes: &[u8]) -> Result<Lido, String> {
    let mut slides: Vec<(usize, String)> = nomes_do_zip(bytes)
        .into_iter()
        .filter_map(|n| {
            let num = n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?;
            Some((num.parse().ok()?, n))
        })
        .collect();
    if slides.is_empty() {
        return Err("PPTX: nenhum slide encontrado".into());
    }
    slides.sort();
    let mut figuras = Vec::new();
    let mut secoes = Vec::new();
    for (num, caminho) in slides {
        let xml = arquivo_do_zip(bytes, &caminho).and_then(|x| zylos_word::xml::ler(&x));
        let mut slide = Slide {
            zip: bytes,
            relacoes: relacoes_de(bytes, &caminho),
            linhas: vec![format!("## Slide {num}")],
            figuras: &mut figuras,
        };
        slide.ler(&xml.map_err(|e| format!("PPTX: {e}"))?.raiz);
        secoes.push(slide.linhas.join("\n").trim_end().to_string());
    }
    Ok(Lido {
        texto: secoes.join("\n\n"),
        figuras,
        marcar: true,
    })
}

/// Um slide sendo lido.
struct Slide<'a> {
    zip: &'a [u8],
    relacoes: HashMap<String, String>,
    linhas: Vec<String>,
    /// As figuras do arquivo todo, na ordem das vagas.
    figuras: &'a mut Vec<Figura>,
}

impl Slide<'_> {
    fn ler(&mut self, e: &Elemento) {
        match e.nome.as_str() {
            "a:p" => {
                let mut texto = String::new();
                juntar_textos(e, &mut texto);
                if !texto.trim().is_empty() {
                    self.linhas.push(texto.trim().to_string());
                }
            }
            // Cada caixa é um bloco: assim a legenda numa caixa própria se junta à figura.
            "p:sp" => {
                let antes = self.linhas.len();
                self.ler_filhos(e);
                if self.linhas.len() > antes {
                    self.linha_em_branco();
                }
            }
            "p:pic" | "p:graphicFrame" if self.ler_figura(e) => {}
            // O mesmo conteúdo em duas versões: a segunda é para programas mais antigos.
            "mc:AlternateContent" => {
                let antes = self.linhas.len();
                for versao in ["mc:Choice", "mc:Fallback"] {
                    if self.linhas.len() == antes {
                        if let Some(v) = e.filho(versao) {
                            self.ler(v);
                        }
                    }
                }
            }
            _ => self.ler_filhos(e),
        }
    }

    fn ler_filhos(&mut self, e: &Elemento) {
        for filho in e.elementos() {
            self.ler(filho);
        }
    }

    /// Põe a vaga da figura; `false` quando o elemento não é uma.
    fn ler_figura(&mut self, e: &Elemento) -> bool {
        let dados = e.filho("a:graphic").and_then(|g| g.filho("a:graphicData"));
        if dados.is_some_and(|d| d.filho("a:tbl").is_some()) {
            return false;
        }
        let abrir = |parte: &str| xml_do_zip(self.zip, parte);
        let Some(lida) = figura::ler(e, &self.relacoes, &abrir) else {
            return false;
        };
        let parte = lida.parte.as_deref();
        let bytes = parte.and_then(|p| arquivo_do_zip(self.zip, p).ok());
        self.linha_em_branco();
        self.linhas.push(vaga(self.figuras.len()));
        self.linha_em_branco();
        self.figuras.push(com_bytes(lida, bytes));
        true
    }

    fn linha_em_branco(&mut self) {
        if self.linhas.last().is_some_and(|l| !l.is_empty()) {
            self.linhas.push(String::new());
        }
    }
}

fn juntar_textos(e: &Elemento, texto: &mut String) {
    if e.nome == "a:t" {
        texto.push_str(&e.texto());
    }
    for filho in e.elementos() {
        juntar_textos(filho, texto);
    }
}

/// O texto do PDF, com as páginas separadas por `\x0c`. Cada página decide por si: a escaneada vai
/// inteira para o OCR, e o resto passa pela leitura das posições, que acha títulos, tabelas e
/// figuras.
fn pdf(bytes: &[u8], leitor: &Leitor) -> Result<Lido, String> {
    let pdf = zylos_pdf::Pdf::abrir(bytes.to_vec()).map_err(|e| format!("PDF: {e}"))?;
    let paginas: Vec<_> = (0..pdf.paginas()).map(|i| pdf.pagina(i)).collect();
    let mut corrido: Vec<String> = paginas
        .iter()
        .map(|p| match p {
            Ok(p) => p.corrido(),
            // Sem isto, a página some do texto e ninguém fica sabendo.
            Err(e) => format!("[a página não pôde ser lida: {e}]"),
        })
        .collect();
    let letras = |p: &zylos_pdf::Pagina| p.corrido().chars().filter(|c| !c.is_whitespace()).count();
    let so_imagem = paginas.iter().flatten().map(letras).sum::<usize>() < MIN_TEXTO_PDF;
    let mut paginas: Vec<_> = paginas.into_iter().map(|p| p.unwrap_or_default()).collect();
    // Da página escaneada vai só a imagem, sem o carimbo por cima e sem perder nitidez.
    let pedidos: Vec<(usize, bool)> = (0..paginas.len())
        .map(|i| (i, ocr::escaneada(&pdf, i, &paginas[i])))
        .filter(|&(_, escaneada)| escaneada || so_imagem)
        .collect();
    let prazo = Instant::now() + PRAZO_DO_MODELO;
    let mut lidas = ocr::ler_paginas(leitor, &pdf, &pedidos, None);
    let mut relidas = Vec::new();
    for (pedido, lida) in pedidos.iter().zip(&mut lidas) {
        let Some(Ok(l)) = lida.as_mut().filter(|_| leitor.tem_modelo()) else {
            continue;
        };
        if !l.incerta() {
            continue;
        }
        match leitor.reler(&pdf, *pedido, l.firmes, prazo) {
            // O modelo também troca número de vez em quando: o aviso de conferir continua.
            Releitura::Lida(texto) => {
                l.texto = texto;
                relidas.push(pedido.0);
            }
            Releitura::Fica(e) | Releitura::Depois(e) => {
                tracing::warn!("página {} sem o modelo de leitura: {e}", pedido.0 + 1);
            }
        }
    }
    if so_imagem && !lidas.iter().any(|l| matches!(l, Some(Ok(_)))) {
        return Err(match corrido.join("\n").trim() {
            "" => SEM_OCR.to_string(),
            t => format!("{SEM_OCR} (o PDF só tem {t:?})"),
        });
    }
    for (&(i, so_imagens), lida) in pedidos.iter().zip(lidas) {
        let do_ocr = match lida {
            Some(Ok(l)) if l.legivel() || so_imagem || relidas.contains(&i) => {
                let duvida = if l.incerta() { INCERTA } else { "" };
                format!("{MARCA_OCR}{duvida}\n\n{}", l.texto)
            }
            // Foto ou desenho: segue como figura.
            Some(Ok(_)) => continue,
            Some(Err(ErroOcr::Falhou(e))) => format!("[a página em imagem não pôde ser lida: {e}]"),
            Some(Err(ErroOcr::SemPrograma)) | None => {
                "[página em imagem, não lida: instale o tesseract para ler por OCR]".to_string()
            }
        };
        let texto = &mut corrido[i];
        // O texto do arquivo nesta página é só o carimbo; no OCR da folha inteira ele já vem junto.
        *texto = match texto.trim() {
            t if !t.is_empty() && so_imagens => format!("{t}\n\n{do_ocr}"),
            _ => do_ocr,
        };
        // Já lida, a folha não vira figura.
        paginas[i] = zylos_pdf::Pagina::default();
    }
    let paginas: Vec<_> = paginas.iter().map(crate::pdf_xml::de).collect();
    let (texto, achadas) = crate::pdf_pagina::compor(&corrido.join("\n\x0c"), &paginas);
    let figuras = achadas.into_iter().map(|(pagina, caixa)| Figura {
        mime: "image/png".into(),
        // Imagem que não abre ainda vale pela legenda.
        bytes: pdf.figura(pagina, caixa).unwrap_or_default(),
        ..Default::default()
    });
    Ok(Lido {
        texto,
        figuras: figuras.collect(),
        marcar: !so_imagem,
    })
}

/// Menos que isto de letras no PDF inteiro = PDF de imagem, em que toda página vai para o OCR.
const MIN_TEXTO_PDF: usize = 20;

/// Marca antes do texto de cada página que veio do OCR (pode ter erros de leitura).
pub const MARCA_OCR: &str = "[texto via OCR]";

/// Ao lado da marca, na página que saiu com muita palavra duvidosa.
const INCERTA: &str = " [leitura incerta: confira os valores no original]";

/// Até quando vale começar mais uma página no modelo: a importação inteira tem 10 minutos.
const PRAZO_DO_MODELO: Duration = Duration::from_secs(480);

const SEM_OCR: &str = "PDF sem texto (escaneado): instale o tesseract para ler por OCR";

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Um ZIP mínimo com um arquivo comprimido (deflate).
    pub(crate) fn zip_com(caminho: &str, conteudo: &[u8]) -> Vec<u8> {
        zip_com_varios(&[(caminho, conteudo)])
    }

    /// Um ZIP mínimo com vários arquivos comprimidos (deflate).
    pub(crate) fn zip_com_varios(arquivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = Vec::new();
        let mut central = Vec::new();
        for (caminho, conteudo) in arquivos {
            let mut enc =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            enc.write_all(conteudo).unwrap();
            let dados = enc.finish().unwrap();
            let nome = caminho.as_bytes();
            let local = z.len() as u32;
            // Cabeçalho local.
            z.extend([0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
            let mut crc = flate2::Crc::new();
            crc.update(conteudo);
            z.extend(crc.sum().to_le_bytes());
            z.extend((dados.len() as u32).to_le_bytes());
            z.extend((conteudo.len() as u32).to_le_bytes());
            z.extend((nome.len() as u16).to_le_bytes());
            z.extend(0u16.to_le_bytes());
            z.extend(nome);
            z.extend(&dados);
            central.extend([0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
            central.extend(crc.sum().to_le_bytes());
            central.extend((dados.len() as u32).to_le_bytes());
            central.extend((conteudo.len() as u32).to_le_bytes());
            central.extend((nome.len() as u16).to_le_bytes());
            central.extend([0u8; 12]);
            central.extend(local.to_le_bytes()); // offset do cabeçalho local
            central.extend(nome);
        }
        let cd = z.len();
        z.extend(&central);
        let n = (arquivos.len() as u16).to_le_bytes();
        z.extend([0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, n[0], n[1], n[0], n[1]]);
        z.extend((central.len() as u32).to_le_bytes());
        z.extend((cd as u32).to_le_bytes());
        z.extend([0, 0]);
        z
    }

    #[test]
    fn docx_com_titulo_e_paragrafos() {
        let xml = r#"<w:document><w:body>
            <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Contrato</w:t></w:r></w:p>
            <w:p><w:r><w:t xml:space="preserve">Prazo de </w:t></w:r><w:r><w:tab/><w:t>12 meses &amp; multa.</w:t></w:r></w:p>
            </w:body></w:document>"#;
        let z = zip_com("word/document.xml", xml.as_bytes());
        let t = ler("x.docx", &z).unwrap();
        assert_eq!(t, "# Contrato\n\nPrazo de 12 meses & multa.");
        assert!(avisos(&t).is_empty());
        assert!(ler("x.docx", b"nada").is_err());
    }

    #[test]
    fn docx_com_alteracao_marcada_avisa() {
        let marcado = include_bytes!("../../zylos-word/tests/dados/contrato-marcado.docx");
        let t = ler("contrato.docx", marcado).unwrap();
        assert!(t.contains(r#"[alterado por Outra Parte em 10/12/2026: "2%" → "20%"]"#));
        assert!(avisos(&t)[0].contains("por Outra Parte"));
    }

    #[test]
    fn tabela_do_html_so_vira_markdown_quando_pedem() {
        let h = "<p>Preços: é só</p><table><tr><td><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table></td></tr></table><p>Fim</p>";
        let t = html_com_tabelas(h);
        assert!(t.contains("| A | B |\n|---|---|\n| 1 | 2 |"), "{t}");
        assert!(t.starts_with("Preços: é só") && t.ends_with("Fim"));
        assert!(!html_para_texto(h).contains('|'));
    }

    #[test]
    fn html_e_texto() {
        let h = "<html><head><title>t</title><style>x{}</style></head><body><h2>Preços</h2><p>Plano &amp; básico: R$&nbsp;10</p><script>alert(1)</script><ul><li>um</li><li>dois</li></ul></body></html>";
        let t = ler("p.html", h.as_bytes()).unwrap();
        assert!(t.starts_with("## Preços"), "{t}");
        assert!(t.contains("Plano & básico: R$ 10"), "{t}");
        assert!(t.contains("- um\n- dois"), "{t}");
        assert!(!t.contains("alert"));
        assert_eq!(ler("a.md", "# Oi".as_bytes()).unwrap(), "# Oi");
        assert!(ler("a.bin", &[0, 1, 2]).is_err());
        assert_eq!(entidades("&#233;&#xE9;"), "éé");
    }

    #[test]
    fn csv_tsv_e_nomes_do_zip() {
        assert_eq!(tipo("a.csv"), "csv");
        assert_eq!(tipo("a.tsv"), "csv");
        assert_eq!(tipo("a.xlsx"), "xlsx");
        assert_eq!(tipo("a.xlsm"), "xlsx");
        assert_eq!(tipo("a.pptx"), "pptx");
        let c = "nome;nota\r\n\"Ana; X\";\"10\"\n\"d\"\"ois\";3\n;\n";
        assert_eq!(
            csv("x.csv", c.as_bytes()).unwrap(),
            "nome | nota\nAna; X | 10\nd\"ois | 3"
        );
        assert_eq!(
            csv("x.tsv", "a\tb\nc\td".as_bytes()).unwrap(),
            "a | b\nc | d"
        );
        assert_eq!(csv("x.csv", "a,b\n,,".as_bytes()).unwrap(), "a | b");
        assert!(csv("x.csv", &[0, 1, 2]).is_err());
        let z = zip_com("word/document.xml", b"<w:document/>");
        assert_eq!(nomes_do_zip(&z), vec!["word/document.xml"]);
        assert!(nomes_do_zip(b"nada").is_empty());
    }

    #[test]
    fn xlsx_com_duas_abas() {
        let livro = br#"<workbook><sheets><sheet name="Vendas" sheetId="1" r:id="rId1"/><sheet name="Notas &amp; mais" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
        let rels = br#"<Relationships><Relationship Id="rId2" Type="x" Target="/xl/worksheets/sheet2.xml"/><Relationship Id="rId1" Type="x" Target="worksheets/sheet1.xml"/></Relationships>"#;
        let comp = r#"<sst><si><t>Produto</t></si><si><r><t>Ca</t></r><r><t xml:space="preserve">fé </t></r></si></sst>"#.as_bytes();
        let aba1 = br#"<worksheet><cols><col min="1"/></cols><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="inlineStr"><is><t>Total</t></is></c></row><row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2"><f>3*4</f><v>12</v></c></row><row r="3"><c r="A3"/></row><row r="4"><c r="A4" t="b"><v>1</v></c><c r="C4" t="b"><v>0</v></c></row></sheetData></worksheet>"#;
        let aba2 = br#"<worksheet><sheetData><row r="1"><c r="B1" t="str"><v>x &lt; y</v></c></row></sheetData></worksheet>"#;
        let z = zip_com_varios(&[
            ("xl/workbook.xml", livro),
            ("xl/_rels/workbook.xml.rels", rels),
            ("xl/sharedStrings.xml", comp),
            ("xl/worksheets/sheet1.xml", aba1),
            ("xl/worksheets/sheet2.xml", aba2),
        ]);
        assert_eq!(
            ler("p.xlsx", &z).unwrap(),
            "## Aba: Vendas\nProduto | Total\nCafé | 12\nVERDADEIRO |  | FALSO\n\n## Aba: Notas & mais\n | x < y"
        );
        assert!(xlsx(&zip_com("a.txt", b"x"))
            .unwrap_err()
            .starts_with("XLSX: "));
    }

    #[test]
    fn pptx_na_ordem_dos_slides() {
        let s = |t: &str| {
            format!("<p:sld><a:p><a:r><a:t>{t}</a:t></a:r><a:r><a:t xml:space=\"preserve\"> fim</a:t></a:r></a:p><a:p><a:pPr/></a:p></p:sld>")
        };
        let (s2, s10) = (s("Dois"), s("Dez &amp; tal"));
        let z = zip_com_varios(&[
            ("ppt/slides/slide10.xml", s10.as_bytes()),
            ("ppt/slides/_rels/slide2.xml.rels", b"<x/>"),
            ("ppt/slides/slide2.xml", s2.as_bytes()),
        ]);
        assert_eq!(
            ler("a.pptx", &z).unwrap(),
            "## Slide 2\nDois fim\n\n## Slide 10\nDez & tal fim"
        );
        assert!(pptx(&zip_com("a.txt", b"x")).is_err());
    }

    const GRAFICO: &[u8] = br#"<c:chartSpace><c:chart><c:title><c:tx><c:rich><a:p><a:r><a:t>Vendas</a:t></a:r></a:p></c:rich></c:tx></c:title><c:plotArea><c:barChart><c:ser><c:tx><c:strRef><c:strCache><c:pt idx="0"><c:v>2025</c:v></c:pt></c:strCache></c:strRef></c:tx><c:cat><c:strRef><c:strCache><c:pt idx="0"><c:v>Jan</c:v></c:pt><c:pt idx="1"><c:v>Fev</c:v></c:pt></c:strCache></c:strRef></c:cat><c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>12</c:v></c:pt><c:pt idx="1"><c:v>30</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;

    #[test]
    fn pptx_guarda_imagens_e_graficos() {
        let slide = r#"<p:sld>
            <p:sp><a:p><a:r><a:t>Obra</a:t></a:r></a:p></p:sp>
            <p:pic><p:nvPicPr><p:cNvPr id="2" name="f" descr="A planta da casa"/></p:nvPicPr><p:blipFill><a:blip r:embed="r1"/></p:blipFill></p:pic>
            <p:sp><a:p><a:r><a:t>Figura 1: Planta</a:t></a:r></a:p></p:sp>
            <p:graphicFrame><a:graphic><a:graphicData><c:chart r:id="r2"/></a:graphicData></a:graphic></p:graphicFrame>
            <p:graphicFrame><a:graphic><a:graphicData><a:tbl><a:tr><a:tc><a:p><a:r><a:t>Total</a:t></a:r></a:p><a:tcPr><a:blipFill><a:blip r:embed="r1"/></a:blipFill></a:tcPr></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>
        </p:sld>"#;
        let rels = br#"<Relationships><Relationship Id="r1" Target="../media/image1.png"/><Relationship Id="r2" Target="../charts/chart1.xml"/></Relationships>"#;
        let z = zip_com_varios(&[
            ("ppt/slides/slide1.xml", slide.as_bytes()),
            ("ppt/slides/_rels/slide1.xml.rels", rels),
            ("ppt/media/image1.png", b"png"),
            ("ppt/charts/chart1.xml", GRAFICO),
        ]);
        assert_eq!(
            ler("a.pptx", &z).unwrap(),
            "## Slide 1\nObra\n\n[Figura] Figura 1: Planta\nDescrição no documento: A planta da casa\n\n[Figura]\nDescrição no documento: Gráfico de barras \"Vendas\". 2025: Jan = 12; Fev = 30.\n\nTotal"
        );
        let figuras = pptx(&z).unwrap().figuras;
        assert_eq!(figuras[0].mime, "image/png");
        assert_eq!(figuras[0].bytes, b"png");
    }

    /// O PowerPoint guarda o mesmo conteúdo em duas versões.
    #[test]
    fn pptx_le_uma_so_das_versoes_alternativas() {
        let slide = "<p:sld>
            <mc:AlternateContent><mc:Choice><p:sp/></mc:Choice><mc:Fallback><p:sp><a:p><a:t>Só na antiga</a:t></a:p></p:sp></mc:Fallback></mc:AlternateContent>
            <mc:AlternateContent><mc:Choice><p:sp><a:p><a:t>Nas duas</a:t></a:p></p:sp></mc:Choice><mc:Fallback><p:sp><a:p><a:t>Nas duas</a:t></a:p></p:sp></mc:Fallback></mc:AlternateContent>
        </p:sld>";
        let z = zip_com("ppt/slides/slide1.xml", slide.as_bytes());
        assert_eq!(
            ler("a.pptx", &z).unwrap(),
            "## Slide 1\nSó na antiga\n\nNas duas"
        );
    }

    #[test]
    fn xlsx_traz_os_graficos_depois_das_celulas() {
        let livro = br#"<workbook><sheets><sheet name="Mes" r:id="r1"/></sheets></workbook>"#;
        let aba = br#"<worksheet><sheetData><row r="1"><c r="A1"><v>7</v></c></row></sheetData><drawing r:id="r1"/></worksheet>"#;
        let desenho = br#"<xdr:wsDr><c:chart r:id="r9"/><c:chart r:id="r1"/></xdr:wsDr>"#;
        let z = zip_com_varios(&[
            ("xl/workbook.xml", livro),
            ("xl/_rels/workbook.xml.rels", br#"<Relationships><Relationship Id="r1" Target="worksheets/sheet1.xml"/></Relationships>"#),
            ("xl/worksheets/sheet1.xml", aba),
            ("xl/worksheets/_rels/sheet1.xml.rels", br#"<Relationships><Relationship Id="r1" Target="../drawings/drawing1.xml"/></Relationships>"#),
            ("xl/drawings/drawing1.xml", desenho),
            ("xl/drawings/_rels/drawing1.xml.rels", br#"<Relationships><Relationship Id="r1" Target="../charts/chart1.xml"/></Relationships>"#),
            ("xl/charts/chart1.xml", GRAFICO),
        ]);
        assert_eq!(
            ler("p.xlsx", &z).unwrap(),
            "## Aba: Mes\n7\nGráfico de barras \"Vendas\". 2025: Jan = 12; Fev = 30."
        );
    }

    /// Grava um script executável por um processo filho. Aberto para escrita aqui, ele poderia ser
    /// herdado pelo fork de outro teste, e rodá-lo daria "Text file busy" (ETXTBSY).
    #[cfg(unix)]
    fn programa_falso(pasta: &std::path::Path, nome: &str, corpo: &str) -> std::path::PathBuf {
        let p = pasta.join(nome);
        let gravou = std::process::Command::new("sh")
            .args([
                "-c",
                r#"printf '#!/bin/sh\n%s\n' "$2" > "$1" && chmod 755 "$1""#,
                "sh",
            ])
            .arg(&p)
            .arg(corpo)
            .status()
            .unwrap();
        assert!(gravou.success());
        p
    }

    /// Um PDF de duas páginas sem texto, a segunda maior que a primeira.
    #[cfg(unix)]
    fn escaneado() -> Vec<u8> {
        b"%PDF-1.4
1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj
2 0 obj <</Type /Pages /Kids [3 0 R 4 0 R] /Count 2>> endobj
3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 100 100]>> endobj
4 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 800]>> endobj
trailer <</Root 1 0 R>>"
            .to_vec()
    }

    /// Um tesseract de mentira: lê `curta` na página pequena e `longa` na outra.
    #[cfg(unix)]
    fn tesseract_falso(pasta: &std::path::Path, curta: &str, longa: &str) -> Leitor {
        let linha = |t: &str| format!("5\\t1\\t1\\t1\\t1\\t1\\t0\\t0\\t9\\t9\\t96\\t{t}\\n");
        let corpo = format!(
            "if [ $(wc -c) -lt 7000000 ]; then printf '{}'; else printf '{}'; fi",
            linha(curta),
            linha(longa)
        );
        Leitor::novo(programa_falso(pasta, "tesseract", &corpo).to_string_lossy())
    }

    #[cfg(unix)]
    #[cfg_attr(
        miri,
        ignore = "o Miri não abre processos; no CI normal este teste roda"
    )]
    #[test]
    fn pdf_escaneado_passa_pelo_ocr() {
        let d = tempfile::tempdir().unwrap();
        let leitor = tesseract_falso(d.path(), "pagina um", "pagina dois");
        let lido = pdf(&escaneado(), &leitor).unwrap();
        assert_eq!(
            lido.texto(),
            format!("{MARCA_OCR}\n\npagina um\n\x0c{MARCA_OCR}\n\npagina dois")
        );
        let erro = pdf(&escaneado(), &Leitor::novo("/nao/existe/tesseract"));
        assert!(erro.err().unwrap().contains("tesseract"));
    }

    /// A folha escaneada com carimbo do tribunal por cima, entre páginas de texto.
    #[cfg(unix)]
    fn misto(carimbo: &str) -> Vec<u8> {
        let mut pdf = "%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj\n\
             2 0 obj <</Type /Pages /Kids [3 0 R 4 0 R] /Count 2>> endobj\n\
             3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Contents 5 0 R \
             /Resources <</Font <</F1 7 0 R>>>>>> endobj\n\
             4 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Contents 6 0 R \
             /Resources <</Font <</F1 7 0 R>> /XObject <</I 8 0 R>>>>>> endobj\n\
             7 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica>> endobj\n"
            .to_string()
            .into_bytes();
        let conteudos = [
            "BT /F1 12 Tf 50 700 Td (Esta pagina tem texto de verdade.) Tj ET".to_string(),
            format!("q 600 0 0 800 0 0 cm /I Do Q BT /F1 3 Tf 20 10 Td ({carimbo}) Tj ET"),
        ];
        for (i, c) in conteudos.iter().enumerate() {
            let n = c.len();
            let objeto = format!(
                "{} 0 obj <</Length {n}>> stream\n{c}\nendstream endobj\n",
                i + 5
            );
            pdf.extend(objeto.as_bytes());
        }
        pdf.extend(
            b"8 0 obj <</Type /XObject /Subtype /Image /Width 300 /Height 400 \
              /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 120000>> stream\n",
        );
        pdf.extend((0..120_000).map(|i| {
            if i / 300 % 20 < 6 && i % 9 < 5 {
                0
            } else {
                255u8
            }
        }));
        pdf.extend(b"\nendstream endobj\ntrailer <</Root 1 0 R>>");
        pdf
    }

    #[cfg(unix)]
    #[cfg_attr(
        miri,
        ignore = "o Miri não abre processos; no CI normal este teste roda"
    )]
    #[test]
    fn pagina_escaneada_nao_some_atras_do_carimbo() {
        let d = tempfile::tempdir().unwrap();
        let declaracao = "Declaro que paguei. ".repeat(100);
        let leitor = tesseract_falso(d.path(), "", declaracao.trim());
        // Com 200 letras ou mais de carimbo, a página sumia; com menos, era cortada.
        for carimbo in [
            "Assinado eletronicamente".to_string(),
            "Carimbo ".repeat(40),
        ] {
            let lido = pdf(&misto(&carimbo), &leitor).unwrap();
            assert!(lido.figuras.is_empty());
            let texto = lido.texto();
            assert!(texto.contains("texto de verdade"), "{texto}");
            assert!(texto.contains(carimbo.trim()), "{texto}");
            assert_eq!(texto.matches("paguei").count(), 100);
            assert_eq!(texto.matches(MARCA_OCR).count(), 1);
        }
        let sem = pdf(&misto("x"), &Leitor::novo("/nao/existe/tesseract")).unwrap();
        assert!(sem.texto().contains("não lida: instale o tesseract"));
    }
}
