//! Lê documentos para texto: Markdown e texto puro, HTML, DOCX, PDF, planilhas (XLSX e CSV/TSV)
//! e apresentações (PPTX) (F47.5).
//!
//! O PDF usa o `pdftotext` (poppler), se estiver instalado: leitores de PDF em Rust puro
//! ou trazem muitas dependências ou não passam da versão mínima do Rust do projeto. PDF que é
//! só imagem passa pelo OCR do `tesseract`, se estiver instalado, e o texto sai marcado
//! [`MARCA_OCR`]. XLSX e PPTX são ZIP com XML e são lidos aqui mesmo, sem dependência nova.

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;

use crate::descrever::Enxergar;
use crate::marcar::{vaga, Figura};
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
    ler_tudo(nome, bytes).map(Lido::texto)
}

/// O texto de um documento para o índice (34.7): cada tabela, figura e equação num bloco
/// marcado, com a legenda. As figuras passam pelo OCR local e, se houver, por `olhos`.
pub async fn ler_documento(
    nome: &str,
    bytes: Vec<u8>,
    olhos: Option<&dyn Enxergar>,
) -> Result<String, String> {
    let n = nome.to_string();
    let mut lido = tokio::task::spawn_blocking(move || ler_tudo(&n, &bytes))
        .await
        .map_err(|e| format!("{nome}: a leitura parou no meio: {e}"))??;
    if !lido.figuras.is_empty() {
        crate::descrever::descrever(&mut lido.figuras, "tesseract", olhos).await;
    }
    Ok(lido.texto())
}

fn ler_tudo(nome: &str, bytes: &[u8]) -> Result<Lido, String> {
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
        "pdf" => pdf(bytes),
        "csv" => csv(nome, bytes).map(puro),
        "xlsx" => xlsx(bytes).map(puro),
        "pptx" => pptx(bytes),
        _ => {
            if bytes.iter().take(8000).any(|b| *b == 0) {
                return Err(format!(
                    "{nome} parece binário; mande texto, HTML, DOCX, PDF, planilha (XLSX ou CSV) ou PPTX"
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

/// O texto do PDF, com as páginas separadas por `\x0c`. Só imagem (escaneado) vai para o OCR; o
/// resto passa pela leitura das posições, que acha títulos, tabelas e figuras.
fn pdf(bytes: &[u8]) -> Result<Lido, String> {
    let bruto = pdftotext(bytes)?;
    let texto = bruto.trim();
    if texto.chars().filter(|c| !c.is_whitespace()).count() < MIN_TEXTO_PDF {
        let lido = pdf_por_ocr(bytes, "pdftoppm", "tesseract").map_err(|e| {
            if texto.is_empty() {
                e
            } else {
                format!("{e} (o PDF só tem {texto:?})")
            }
        })?;
        return Ok(Lido {
            texto: lido,
            ..Default::default()
        });
    }
    // Sem o `pdftohtml`, ou com um que não gera XML, fica o texto corrido, como antes.
    let (texto, figuras) = com_posicoes(bytes, &bruto).unwrap_or_else(|e| {
        tracing::warn!("PDF sem tabelas nem figuras: {e}");
        (bruto, Vec::new())
    });
    Ok(Lido {
        texto,
        figuras,
        marcar: true,
    })
}

fn com_posicoes(bytes: &[u8], texto: &str) -> Result<(String, Vec<Figura>), String> {
    let pasta = Temporaria::nova("pdf")?;
    std::fs::write(pasta.0.join("doc.pdf"), bytes).map_err(|e| e.to_string())?;
    let ok = std::process::Command::new("pdftohtml")
        .args(["-xml", "-enc", "UTF-8", "-q", "doc.pdf", "saida"])
        .current_dir(&pasta.0)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("pdftohtml: {e}"))?
        .success();
    if !ok {
        return Err("o pdftohtml não leu o arquivo".to_string());
    }
    let xml = std::fs::read(pasta.0.join("saida.xml")).map_err(|e| e.to_string())?;
    let paginas = crate::pdf_xml::ler(&String::from_utf8_lossy(&xml));
    let (texto, arquivos) = crate::pdf_pagina::compor(texto, &paginas);
    let figuras = arquivos.iter().map(|a| Figura {
        mime: mime(a).into(),
        // Imagem que não abre ainda vale pela legenda.
        bytes: std::fs::read(pasta.0.join(a)).unwrap_or_default(),
        ..Default::default()
    });
    Ok((texto, figuras.collect()))
}

/// Pasta de trabalho que se apaga sozinha.
struct Temporaria(PathBuf);

impl Temporaria {
    fn nova(para: &str) -> Result<Self, String> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let nome = format!("zylos-{para}-{}-{agora}-{n}", std::process::id());
        let pasta = std::env::temp_dir().join(nome);
        std::fs::create_dir_all(&pasta).map_err(|e| format!("pasta temporária: {e}"))?;
        Ok(Temporaria(pasta))
    }
}

impl Drop for Temporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn pdftotext(bytes: &[u8]) -> Result<String, String> {
    let mut leitores = no_caminho("pdftotext");
    if cfg!(windows) {
        leitores.extend(leitores_do_git(&pastas_do_git()));
    }
    pdftotext_de(bytes, &leitores)
}

/// Todos os programas com esse nome no `PATH`, na ordem em que o sistema os acharia.
fn no_caminho(nome: &str) -> Vec<PathBuf> {
    let arquivo = format!("{nome}{}", std::env::consts::EXE_SUFFIX);
    let pastas = std::env::var_os("PATH").unwrap_or_default();
    let mut achados: Vec<PathBuf> = Vec::new();
    for p in std::env::split_paths(&pastas).filter(|p| p.is_absolute()) {
        let p = p.join(&arquivo);
        if p.is_file() && !achados.contains(&p) {
            achados.push(p);
        }
    }
    achados
}

/// Onde o Git para Windows costuma estar: ao lado do `git` do `PATH` e nas pastas do instalador.
fn pastas_do_git() -> Vec<PathBuf> {
    // `Git\cmd\git.exe` ou `Git\bin\git.exe`.
    let do_caminho = no_caminho("git")
        .into_iter()
        .filter_map(|g| Some(g.parent()?.parent()?.to_path_buf()));
    let instaladas = [
        ("ProgramFiles", "Git"),
        ("ProgramFiles(x86)", "Git"),
        ("LocalAppData", "Programs/Git"),
    ]
    .into_iter()
    .filter_map(|(variavel, git)| Some(PathBuf::from(std::env::var_os(variavel)?).join(git)))
    .filter(|p| p.is_absolute());
    do_caminho.chain(instaladas).collect()
}

/// O `pdftotext` que vem no Git para Windows, fora do `PATH`: lê o texto de quem não instalou o
/// poppler. Tabela, figura e PDF escaneado continuam precisando dele.
fn leitores_do_git(gits: &[PathBuf]) -> Vec<PathBuf> {
    let arquivo = format!("pdftotext{}", std::env::consts::EXE_SUFFIX);
    let mut achados: Vec<PathBuf> = Vec::new();
    for git in gits {
        for sistema in ["mingw64", "clangarm64", "mingw32"] {
            let p = git.join(sistema).join("bin").join(&arquivo);
            if p.is_file() && !achados.contains(&p) {
                achados.push(p);
            }
        }
    }
    achados
}

/// O texto pelo primeiro leitor que der conta. O Git para Windows traz um `pdftotext` que não é o
/// do poppler e costuma vir antes no `PATH`: ele não aceita o PDF pela entrada padrão, e por isso
/// a leitura e a escrita são em arquivo.
fn pdftotext_de(bytes: &[u8], leitores: &[PathBuf]) -> Result<String, String> {
    const INSTALE: &str = "instale o poppler (comando pdftotext) para ler PDFs, ou mande o texto";
    if leitores.is_empty() {
        return Err(format!("PDF: {INSTALE}"));
    }
    let pasta = Temporaria::nova("pdf")?;
    std::fs::write(pasta.0.join("doc.pdf"), bytes).map_err(|e| format!("PDF: {e}"))?;
    let mut motivo = None;
    for leitor in leitores {
        // Nomes curtos, a partir da pasta: caminho com acento atrapalha leitores antigos.
        let saida = std::process::Command::new(leitor)
            .args(["-enc", "UTF-8", "doc.pdf", "saida.txt"])
            .current_dir(&pasta.0)
            .stdin(std::process::Stdio::null())
            .output();
        let Ok(saida) = saida else { continue };
        if saida.status.success() {
            if let Ok(texto) = std::fs::read(pasta.0.join("saida.txt")) {
                return Ok(String::from_utf8_lossy(&texto).replace("\r\n", "\n"));
            }
        }
        // Quem mostra o manual de uso não entendeu o pedido; quem reclama do PDF diz algo útil.
        let erro = String::from_utf8_lossy(&saida.stderr);
        let linha = erro.lines().map(str::trim).find(|l| !l.is_empty());
        if let Some(l) = linha.filter(|_| motivo.is_none() && !erro.contains("Usage:")) {
            motivo = Some(l.to_string());
        }
    }
    Err(match motivo {
        Some(m) => format!("PDF: não consegui ler o arquivo ({m})"),
        None => format!("PDF: o pdftotext deste computador não serve para o zylos; {INSTALE}"),
    })
}

/// Menos que isto de letras no PDF inteiro = PDF de imagem, que vai para o OCR.
const MIN_TEXTO_PDF: usize = 20;

/// Marca no começo do texto que veio do OCR (pode ter erros de leitura).
pub const MARCA_OCR: &str = "[texto via OCR]";

/// O texto de um PDF escaneado: o `pdftoppm` (poppler) tira uma imagem por página e o
/// `tesseract` lê cada uma (português e inglês; sem esses idiomas instalados, o padrão dele).
fn pdf_por_ocr(bytes: &[u8], pdftoppm: &str, tesseract: &str) -> Result<String, String> {
    use std::process::{Command, Stdio};
    let sem_ocr = || {
        "PDF sem texto (escaneado): instale o tesseract e o poppler (pdftoppm) para ler por OCR"
            .to_string()
    };
    let pasta = Temporaria::nova("ocr")?;
    let pasta = &pasta.0;
    let pdf = pasta.join("doc.pdf");
    std::fs::write(&pdf, bytes).map_err(|e| format!("PDF (OCR): {e}"))?;
    let ok = Command::new(pdftoppm)
        .args(["-r", "300", "-gray", "-png"])
        .arg(&pdf)
        .arg(pasta.join("pag"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| sem_ocr())?
        .success();
    let mut paginas: Vec<(usize, std::path::PathBuf)> = std::fs::read_dir(pasta)
        .map_err(|e| format!("PDF (OCR): {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter_map(|p| {
            let nome = p.file_name()?.to_str()?;
            let n = nome
                .strip_prefix("pag-")?
                .strip_suffix(".png")?
                .parse()
                .ok()?;
            Some((n, p))
        })
        .collect();
    if !ok || paginas.is_empty() {
        return Err("PDF (OCR): o pdftoppm não gerou as imagens das páginas".to_string());
    }
    paginas.sort();
    let mut partes = Vec::new();
    for (_, img) in paginas {
        let ler = |idiomas: Option<&str>| {
            let mut c = Command::new(tesseract);
            c.arg(&img).arg("stdout");
            if let Some(l) = idiomas {
                c.args(["-l", l]);
            }
            c.stderr(Stdio::null()).output()
        };
        let mut saida = ler(Some("por+eng")).map_err(|_| sem_ocr())?;
        if !saida.status.success() {
            saida = ler(None).map_err(|_| sem_ocr())?;
        }
        if !saida.status.success() {
            return Err("PDF (OCR): o tesseract falhou numa página".to_string());
        }
        partes.push(String::from_utf8_lossy(&saida.stdout).trim().to_string());
    }
    Ok(format!("{MARCA_OCR}\n\n{}", partes.join("\x0c")))
}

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
    fn acha_o_pdftotext_que_vem_no_git() {
        let d = tempfile::tempdir().unwrap();
        let git = d.path().join("Git");
        let bin = git.join("mingw64").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        assert!(leitores_do_git(std::slice::from_ref(&git)).is_empty());
        let leitor = bin.join(format!("pdftotext{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&leitor, "").unwrap();
        // O mesmo Git achado por dois caminhos conta uma vez.
        assert_eq!(leitores_do_git(&[git.clone(), git]), [leitor]);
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
    fn programa_falso(pasta: &std::path::Path, nome: &str, corpo: &str) -> PathBuf {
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

    /// Leitores de mentira (scripts): o que não serve passa a vez, e o erro cabe numa linha.
    #[cfg(unix)]
    #[cfg_attr(
        miri,
        ignore = "o Miri não abre processos; no CI normal este teste roda"
    )]
    #[test]
    fn leitor_de_pdf_que_nao_serve_passa_a_vez() {
        let d = tempfile::tempdir().unwrap();
        let script = |nome: &str, corpo: &str| programa_falso(d.path(), nome, corpo);
        let manual = script(
            "manual",
            "echo 'pdftotext version 4.00' >&2; echo 'Usage: pdftotext [options]' >&2; exit 99",
        );
        let recusa = script("recusa", "echo; echo 'Incorrect password' >&2; exit 1");
        let mudo = script("mudo", "exit 0");
        let bom = script("bom", "cat \"$3\" > \"$4\"");
        let sumiu = d.path().join("sumiu");

        let ler = |leitores: &[&PathBuf]| {
            let leitores: Vec<PathBuf> = leitores.iter().map(|p| p.to_path_buf()).collect();
            pdftotext_de(b"o texto", &leitores)
        };
        assert_eq!(ler(&[&manual, &sumiu, &mudo, &bom]).unwrap(), "o texto");
        let senha = ler(&[&manual, &recusa]).unwrap_err();
        assert_eq!(
            senha,
            "PDF: não consegui ler o arquivo (Incorrect password)"
        );
        for leitores in [&[][..], &[&manual, &mudo][..]] {
            let erro = ler(leitores).unwrap_err();
            assert!(erro.contains("instale o poppler"), "{erro}");
            assert!(!erro.contains("Usage") && !erro.contains('\n'), "{erro}");
        }
    }

    /// OCR com programas de mentira (scripts): o texto sai marcado e na ordem das páginas.
    #[cfg(unix)]
    #[cfg_attr(
        miri,
        ignore = "o Miri não abre processos; no CI normal este teste roda"
    )]
    #[test]
    fn pdf_escaneado_passa_pelo_ocr() {
        let d = tempfile::tempdir().unwrap();
        let script = |nome: &str, corpo: &str| {
            let p = programa_falso(d.path(), nome, corpo);
            p.to_string_lossy().into_owned()
        };
        // pdftoppm ... <pdf> <prefixo>: cria as páginas 10 e 2 (a ordem tem que ser numérica).
        let ppm = script(
            "pdftoppm",
            "for p in 10 2; do echo img > \"$6-$p.png\"; done",
        );
        // tesseract <img> stdout [-l idiomas]: lê o nome da imagem.
        let tes = script(
            "tesseract",
            "case \"$1\" in *-10.png) echo 'pagina dez';; *) echo 'pagina dois';; esac",
        );
        assert_eq!(
            pdf_por_ocr(b"%PDF", &ppm, &tes).unwrap(),
            format!("{MARCA_OCR}\n\npagina dois\x0cpagina dez")
        );
        let erro = pdf_por_ocr(b"%PDF", "/nao/existe/pdftoppm", &tes).unwrap_err();
        assert!(erro.contains("tesseract"), "{erro}");
        let sem_paginas = script("vazio", "exit 0");
        assert!(pdf_por_ocr(b"%PDF", &sem_paginas, &tes).is_err());
    }
}
