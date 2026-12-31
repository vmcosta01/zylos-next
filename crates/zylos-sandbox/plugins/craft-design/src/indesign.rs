use std::collections::BTreeSet;

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use craft_idml::{value, El, Node, Package};

use crate::{invalido, Falha, Lido};

pub fn ler_indd(arquivo: &[u8]) -> Result<Lido, Falha> {
    let idml = craft_indd::convert(arquivo, "a.indd").map_err(invalido)?;
    let mut lido = ler_idml(&idml.idml)?;
    lido.avisos
        .extend(idml.warnings.iter().map(ToString::to_string));
    lido.imagem = lido.imagem.or_else(|| miniatura(arquivo));
    if lido.imagem.is_some() {
        lido.avisos.retain(|a| a != SEM_IMAGEM);
    }
    Ok(lido)
}

const SEM_IMAGEM: &str = "o arquivo não traz a imagem das páginas";

pub fn ler_idml(arquivo: &[u8]) -> Result<Lido, Falha> {
    let doc = Package::open(arquivo)
        .and_then(|mut p| p.document())
        .map_err(invalido)?;
    let mut lido = Lido {
        avisos: doc.warnings.clone(),
        imagem: doc.metadata.as_deref().and_then(|m| miniatura(m.as_bytes())),
        ..Default::default()
    };
    let todos = |nome: &'static str| doc.top.iter().filter(move |e| e.is(nome));

    let camadas: String = todos("Layer")
        .map(|c| {
            let oculta = c.attr("Visible") == Some("false");
            let marca = if oculta { " (oculta)" } else { "" };
            format!("- {}{marca}\n", c.attr("Name").unwrap_or_default())
        })
        .collect();
    if !camadas.is_empty() {
        lido.texto.push_str(&format!("# Camadas\n\n{camadas}"));
    }

    // Cada história aparece na primeira página em que tem um quadro.
    let mut vistas = BTreeSet::new();
    let mut historia = |id: &str| -> Option<String> {
        let h = todos("Story").find(|h| h.attr("Self") == Some(id))?;
        if !vistas.insert(id.to_string()) {
            return None;
        }
        let mut t = String::new();
        escrever(h, &mut t);
        Some(t.trim().to_string()).filter(|t| !t.is_empty())
    };
    for (secao, tipo) in [("Páginas", "Spread"), ("Páginas-mestre", "MasterSpread")] {
        for folha in todos(tipo) {
            let nomes: Vec<&str> = folha
                .children("Page")
                .filter_map(|p| p.attr("Name"))
                .collect();
            let quadros = folha.find_all("TextFrame");
            let textos: Vec<String> = quadros
                .filter_map(|q| historia(q.attr("ParentStory")?))
                .collect();
            if !textos.is_empty() {
                let nomes = nomes.join(" e ");
                lido.texto
                    .push_str(&format!("\n# {secao} {nomes}\n\n{}\n", textos.join("\n\n")));
            }
        }
    }
    let ids: Vec<&str> = todos("Story").filter_map(|h| h.attr("Self")).collect();
    let soltas: Vec<String> = ids.into_iter().filter_map(&mut historia).collect();
    if !soltas.is_empty() {
        lido.texto
            .push_str(&format!("\n# Outros textos\n\n{}\n", soltas.join("\n\n")));
    }

    let ligados: BTreeSet<String> = doc
        .top
        .iter()
        .flat_map(|e| e.find_all("Link"))
        .filter_map(|l| l.attr("LinkResourceURI"))
        .filter_map(|u| u.rsplit('/').next())
        .map(|n| value::percent_decode(n).to_string())
        .collect();
    if !ligados.is_empty() {
        let nomes: Vec<String> = ligados.into_iter().collect();
        lido.avisos.push(format!(
            "arquivos ligados, que ficam fora deste: {}",
            nomes.join(", ")
        ));
    }
    if lido.imagem.is_none() {
        lido.avisos.push(SEM_IMAGEM.into());
    }
    Ok(lido)
}

fn escrever(el: &El, saida: &mut String) {
    for no in &el.children {
        match no {
            Node::El(e) if e.is("Content") => {
                // O InDesign usa separadores próprios para linha e parágrafo.
                saida.push_str(&e.text().replace(['\u{2028}', '\u{2029}'], "\n"));
            }
            Node::El(e) if e.is("Br") => saida.push('\n'),
            Node::El(e) if e.is("Table") => tabela(e, saida),
            // Texto apagado com o controle de alterações.
            Node::El(e) if e.is("Change") && e.attr("ChangeType") == Some("DeletedText") => {}
            Node::El(e) if e.is("Properties") => {}
            Node::El(e) => escrever(e, saida),
            _ => {}
        }
    }
}

/// As células vêm soltas, com o nome "coluna:linha".
fn tabela(el: &El, saida: &mut String) {
    let mut celulas: Vec<(usize, usize, String)> = el
        .children("Cell")
        .filter_map(|c| {
            let (coluna, linha) = c.attr("Name")?.split_once(':')?;
            let mut texto = String::new();
            escrever(c, &mut texto);
            let texto = texto.trim().replace('\n', " ").replace('|', "\\|");
            Some((linha.parse().ok()?, coluna.parse().ok()?, texto))
        })
        .collect();
    celulas.sort();
    let colunas = celulas.iter().map(|c| c.1 + 1).max().unwrap_or(0);
    if colunas == 0 || colunas > 1000 {
        return;
    }
    saida.push('\n');
    for (i, linha) in celulas.chunk_by(|a, b| a.0 == b.0).enumerate() {
        let mut textos = vec![""; colunas];
        for (_, c, texto) in linha {
            textos[*c] = texto;
        }
        saida.push_str(&format!("| {} |\n", textos.join(" | ")));
        if i == 0 {
            saida.push_str(&format!("|{}\n", " --- |".repeat(colunas)));
        }
    }
    saida.push('\n');
}

/// A primeira miniatura que o InDesign guardou nos metadados, em JPEG.
fn miniatura(bytes: &[u8]) -> Option<Vec<u8>> {
    const ABRE: &[u8] = b"<xmpGImg:image>";
    let de = bytes.windows(ABRE.len()).position(|j| j == ABRE)? + ABRE.len();
    let ate = de + bytes[de..].iter().position(|b| *b == b'<')?;
    let texto = std::str::from_utf8(&bytes[de..ate]).ok()?;
    let texto = texto.replace("&#xA;", "").replace("&#10;", "");
    let limpo: String = texto.split_whitespace().collect();
    let jpeg = B64.decode(limpo).ok()?;
    jpeg.starts_with(b"\xFF\xD8").then_some(jpeg)
}
