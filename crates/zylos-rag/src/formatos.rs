//! Lê documentos para texto: Markdown e texto puro, HTML, DOCX e PDF.
//!
//! O PDF usa o `pdftotext` (poppler), se estiver instalado: leitores de PDF em Rust puro
//! ou trazem muitas dependências ou não passam da versão mínima do Rust do projeto.

use std::io::Read;

/// O maior arquivo descompactado que um DOCX pode ter.
const MAX_XML: u64 = 50 * 1024 * 1024;

/// O tipo pelo nome do arquivo.
pub fn tipo(nome: &str) -> &'static str {
    let ext = nome.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" | "xhtml" => "html",
        "docx" => "docx",
        "pdf" => "pdf",
        _ => "texto",
    }
}

/// O texto do arquivo `nome` (o tipo vem da extensão).
pub fn ler(nome: &str, bytes: &[u8]) -> Result<String, String> {
    match tipo(nome) {
        "html" => Ok(html_para_texto(&String::from_utf8_lossy(bytes))),
        "docx" => docx(bytes),
        "pdf" => pdf(bytes),
        _ => {
            if bytes.iter().take(8000).any(|b| *b == 0) {
                return Err(format!(
                    "{nome} parece binário; mande texto, HTML, DOCX ou PDF"
                ));
            }
            Ok(String::from_utf8_lossy(bytes).into_owned())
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

fn u16_em(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize)
}

fn u32_em(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}

/// Um arquivo de dentro de um ZIP (só "store" e "deflate", que é o que o DOCX usa).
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

/// O texto de um DOCX: parágrafos separados por linha em branco e títulos com `#`.
pub fn docx(bytes: &[u8]) -> Result<String, String> {
    let xml = arquivo_do_zip(bytes, "word/document.xml").map_err(|e| format!("DOCX: {e}"))?;
    let xml = String::from_utf8_lossy(&xml);
    let mut out = String::new();
    for par in xml.split("</w:p>") {
        let mut texto = String::new();
        let mut resto = par;
        while let Some(i) = resto.find("<w:t") {
            let depois = &resto[i + 4..];
            // <w:t> ou <w:t xml:space="preserve">, mas não <w:tab/> nem <w:tbl>.
            let Some(f) = depois.find('>') else { break };
            let cabeca = &depois[..f];
            if !(cabeca.is_empty() || cabeca.starts_with(' ')) || cabeca.ends_with('/') {
                resto = &depois[f..];
                continue;
            }
            let corpo = &depois[f + 1..];
            let Some(fim) = corpo.find("</w:t>") else {
                break;
            };
            texto.push_str(&corpo[..fim]);
            resto = &corpo[fim..];
        }
        if par.contains("<w:tab/>") && texto.is_empty() {
            continue;
        }
        let texto = entidades(texto.trim());
        if texto.is_empty() {
            continue;
        }
        let nivel = par
            .find("w:pStyle w:val=\"")
            .and_then(|i| {
                let v = &par[i + 16..];
                let estilo = &v[..v.find('"')?];
                let baixo = estilo.to_ascii_lowercase();
                let n = baixo
                    .strip_prefix("heading")
                    .or_else(|| baixo.strip_prefix("ttulo"))
                    .or_else(|| baixo.strip_prefix("titulo"))?;
                n.trim().parse::<usize>().ok().or(Some(1))
            })
            .or_else(|| par.contains("w:val=\"Title\"").then_some(1));
        if let Some(n) = nivel {
            out.push_str(&"#".repeat(n.clamp(1, 6)));
            out.push(' ');
        }
        out.push_str(&texto);
        out.push_str("\n\n");
    }
    Ok(out.trim().to_string())
}

/// O texto de um PDF pelo `pdftotext` (poppler).
pub fn pdf(bytes: &[u8]) -> Result<String, String> {
    use std::io::Write;
    let mut filho = std::process::Command::new("pdftotext")
        .args(["-enc", "UTF-8", "-", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|_| {
            "PDF: instale o poppler (comando pdftotext) para ler PDFs, ou mande o texto".to_string()
        })?;
    if let Some(mut entrada) = filho.stdin.take() {
        let b = bytes.to_vec();
        std::thread::spawn(move || {
            let _ = entrada.write_all(&b);
        });
    }
    let saida = filho.wait_with_output().map_err(|e| format!("PDF: {e}"))?;
    if !saida.status.success() {
        return Err(format!(
            "PDF: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        ));
    }
    // Páginas viram parágrafos.
    Ok(String::from_utf8_lossy(&saida.stdout)
        .replace('\u{c}', "\n\n")
        .trim()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Um ZIP mínimo com um arquivo comprimido (deflate).
    pub(crate) fn zip_com(caminho: &str, conteudo: &[u8]) -> Vec<u8> {
        let mut enc =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(conteudo).unwrap();
        let dados = enc.finish().unwrap();
        let mut z = Vec::new();
        let nome = caminho.as_bytes();
        // Cabeçalho local.
        z.extend([0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
        z.extend([0u8; 4]); // crc (não conferido)
        z.extend((dados.len() as u32).to_le_bytes());
        z.extend((conteudo.len() as u32).to_le_bytes());
        z.extend((nome.len() as u16).to_le_bytes());
        z.extend(0u16.to_le_bytes());
        z.extend(nome);
        z.extend(&dados);
        let cd = z.len();
        z.extend([0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
        z.extend([0u8; 4]);
        z.extend((dados.len() as u32).to_le_bytes());
        z.extend((conteudo.len() as u32).to_le_bytes());
        z.extend((nome.len() as u16).to_le_bytes());
        z.extend([0u8; 12]);
        z.extend(0u32.to_le_bytes()); // offset do cabeçalho local
        z.extend(nome);
        let tam_cd = z.len() - cd;
        z.extend([0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 1, 0, 1, 0]);
        z.extend((tam_cd as u32).to_le_bytes());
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
        assert!(ler("x.docx", b"nada").is_err());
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
}
