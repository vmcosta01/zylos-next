//! Documentos do Word sem o Word: lê .docx, .doc, .rtf e .odt e escreve o PDF (F94.2) ou o .docx
//! (F94.5).
//!
//! O sandbox não vê as fontes do computador. Por isso o PDF pede duas chamadas: `fontes` devolve
//! as que o documento usa; `pdf` recebe os arquivos delas.

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::Deserialize;
use wordcraft_doc::Document;
use wordcraft_fonts::FontDb;
use wordcraft_layout::{layout, LayoutCache};
use wordcraft_pdf::PdfOptions;

type Falha = (String, String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entrada {
    fazer: Fazer,
    arquivo_b64: String,
    /// Arquivos de fonte (TTF, OTF, TTC).
    #[serde(default)]
    fontes_b64: Vec<String>,
    /// Data do PDF quando o documento não tem a dele, em ISO 8601.
    #[serde(default)]
    agora: String,
    /// Mostra as alterações controladas: o incluído sublinhado, o excluído riscado.
    #[serde(default)]
    marcas: bool,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Fazer {
    Fontes,
    Pdf,
    Docx,
}

fn falha(tipo: &str, mensagem: impl ToString) -> Falha {
    (tipo.into(), mensagem.to_string())
}

fn bytes(b64: &str) -> Result<Vec<u8>, Falha> {
    B64.decode(b64).map_err(|e| falha("ValueError", e))
}

pub fn chamar(entrada: &str) -> Result<String, Falha> {
    let e: Entrada = serde_json::from_str(entrada).map_err(|e| falha("ValueError", e))?;
    let mut doc = ler(&bytes(&e.arquivo_b64)?)?;
    if e.fazer == Fazer::Docx {
        let docx = wordcraft_docx::write(&doc).map_err(|e| falha("DocxError", e))?;
        return Ok(serde_json::json!({ "docx_b64": B64.encode(docx) }).to_string());
    }
    for f in &e.fontes_b64 {
        FontDb::global().add_font(bytes(f)?);
    }
    if !wordcraft_pdf::reads_as_date(&doc.core.created) {
        doc.core.created = e.agora;
    }
    let opcoes = PdfOptions {
        include_markup: e.marcas,
        ..PdfOptions::default()
    };
    let paginado = layout(&doc, &mut LayoutCache::new(), &opcoes.layout_options());
    // Uma por estilo (negrito, itálico): basta saber a família.
    let trocadas: std::collections::BTreeSet<_> = paginado
        .substituted_fonts()
        .into_iter()
        .map(|(pedida, usada)| [pedida, usada.get().family.clone()])
        .collect();
    let mut saida = serde_json::json!({
        "paginas": paginado.pages.len(),
        "trocadas": trocadas,
        "alteracoes": doc.revisions.len(),
        "comentarios": doc.comments.len(),
    });
    if e.fazer == Fazer::Pdf {
        let pdf = wordcraft_pdf::export_layout(&doc, &paginado, &opcoes)
            .map_err(|e| falha("PdfError", e))?;
        saida["pdf_b64"] = B64.encode(pdf).into();
    }
    Ok(saida.to_string())
}

fn ler(arquivo: &[u8]) -> Result<Document, Falha> {
    let invalido = |e: &dyn std::fmt::Display| falha("DocInvalidoError", e);
    let mut doc = if arquivo.starts_with(b"\xD0\xCF\x11\xE0") {
        if wordcraft_docx::is_encrypted(arquivo) || wordcraft_docbin::is_encrypted(arquivo) {
            return Err(falha("SenhaError", "o documento tem senha"));
        }
        wordcraft_docbin::read(arquivo).map_err(|e| invalido(&e))?
    } else if arquivo.starts_with(b"{\\rtf") {
        wordcraft_formats::rtf::import(arquivo).map_err(|e| invalido(&e))?
    } else if arquivo.starts_with(b"PK") && arquivo.get(30..38) == Some(b"mimetype") {
        if wordcraft_formats::odt::is_encrypted(arquivo) {
            return Err(falha("SenhaError", "o documento tem senha"));
        }
        wordcraft_formats::odt::import(arquivo).map_err(|e| invalido(&e))?
    } else {
        wordcraft_docx::read(arquivo).map_err(|e| invalido(&e))?
    };
    doc.ensure_nonempty();
    let embutidas: Vec<_> = wordcraft_docx::embedded_fonts(&doc)
        .into_iter()
        .filter_map(|f| Some((wordcraft_fonts::decode_font_file(&f.data).ok()?, f.name)))
        .collect();
    FontDb::global().add_document_fonts(embutidas);
    Ok(doc)
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct Word;

    impl Guest for Word {
        fn chamar(entrada: String) -> Result<String, Erro> {
            crate::chamar(&entrada).map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(Word);
}
