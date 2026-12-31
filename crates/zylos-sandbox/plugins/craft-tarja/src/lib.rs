//! Apaga de um PDF o que está debaixo das marcas (F94.3).
//!
//! Entrada: `{"pdf_b64", "marcas": [{"pagina": 0, "x0", "y0", "x1", "y1"}]}`, em pontos da página
//! como ela aparece, a partir do canto de cima à esquerda. Saída: `{"pdf_b64", "letras",
//! "imagens", "comentarios"}`.
//!
//! O arquivo de saída é escrito do zero só com as páginas: marcadores, anexos, comentários,
//! metadados, formulário, ações, etiquetas de acessibilidade e versões antigas ficam de fora.

use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use pdfcraft_cos::{write_full, CosError, Dict, Document, Object, SaveOptions};
use pdfcraft_model::Page;
use pdfcraft_redact::{apply, sanitize::sanitize, ProofOptions, RedactError, Snapshot};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Entrada {
    pdf_b64: String,
    marcas: Vec<Marca>,
}

#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Marca {
    pub pagina: usize,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Serialize)]
struct Resposta {
    pdf_b64: String,
    letras: usize,
    imagens: usize,
    comentarios: usize,
}

pub struct Apagado {
    pub pdf: Vec<u8>,
    pub letras: usize,
    pub imagens: usize,
    pub comentarios: usize,
}

/// `(tipo, mensagem)` do erro.
pub type Falha = (String, String);

fn falha(tipo: &str, m: impl std::fmt::Display) -> Falha {
    (tipo.into(), m.to_string())
}

fn do_cos(e: CosError) -> Falha {
    falha("PdfInvalidoError", e)
}

fn do_redact(e: RedactError) -> Falha {
    falha("NaoApagadoError", e)
}

pub fn chamar(entrada: &str) -> Result<String, Falha> {
    let e: Entrada =
        serde_json::from_str(entrada).map_err(|e| falha("EntradaInvalidaError", e))?;
    let pdf = STANDARD
        .decode(e.pdf_b64)
        .map_err(|e| falha("EntradaInvalidaError", e))?;
    let a = apagar(pdf, &e.marcas)?;
    serde_json::to_string(&Resposta {
        pdf_b64: STANDARD.encode(a.pdf),
        letras: a.letras,
        imagens: a.imagens,
        comentarios: a.comentarios,
    })
    .map_err(|e| falha("SaidaError", e))
}

pub fn apagar(pdf: Vec<u8>, marcas: &[Marca]) -> Result<Apagado, Falha> {
    let mut doc = Document::open(Arc::new(pdf)).map_err(do_cos)?;
    marcar(&mut doc, marcas)?;
    let antes = Snapshot::capture(&doc, None).map_err(do_redact)?;
    let relatorio = apply(&mut doc, None).map_err(do_redact)?;
    sanitize(&mut doc).map_err(do_redact)?;
    so_as_paginas(&mut doc)?;
    let pdf = write_full(&doc, &SaveOptions::default()).map_err(do_cos)?;

    let mut antes = antes;
    antes
        .set_overlay_streams(&doc, &relatorio.overlays)
        .map_err(do_redact)?;
    let prova = antes.prove_saved(&pdf, None, &ProofOptions::default());
    if !prova.passed() {
        return Err(falha("SobrouError", prova.to_text()));
    }
    Ok(Apagado {
        pdf,
        letras: relatorio.glyphs,
        imagens: relatorio.images_removed + relatorio.images_cleared,
        comentarios: relatorio.annotations + relatorio.fields,
    })
}

/// Põe na página as marcas de tarja, que o PdfCraft aplica.
fn marcar(doc: &mut Document, marcas: &[Marca]) -> Result<(), Falha> {
    let paginas = pdfcraft_model::pages(doc);
    for (i, p) in paginas.iter().enumerate() {
        let daqui: Vec<Object> = marcas
            .iter()
            .filter(|m| m.pagina == i)
            .map(|m| marca(doc, p, m))
            .collect::<Vec<Dict>>()
            .into_iter()
            .map(|d| Object::Ref(doc.add(d)))
            .collect();
        if daqui.is_empty() {
            continue;
        }
        let atuais = p.dict.get(b"Annots").map(|a| doc.resolve(a));
        let mut todas = atuais
            .and_then(|a| a.as_array().cloned())
            .unwrap_or_default();
        todas.extend(daqui);
        doc.update_dict(p.obj, |d| d.set(b"Annots".to_vec(), Object::Array(todas)))
            .map_err(do_cos)?;
    }
    match marcas.iter().find(|m| m.pagina >= paginas.len()) {
        Some(m) => Err(falha(
            "EntradaInvalidaError",
            format!("a página {} não existe", m.pagina + 1),
        )),
        None => Ok(()),
    }
}

fn marca(doc: &Document, p: &Page, m: &Marca) -> Dict {
    let (_, altura) = p.display_size(doc);
    let v = p.view_matrix(doc);
    let ponto = |x: f64, y: f64| {
        let y = altura - y;
        [v[0] * x + v[2] * y + v[4], v[1] * x + v[3] * y + v[5]]
    };
    // Cima à esquerda, cima à direita, baixo à esquerda, baixo à direita.
    let cantos = [
        ponto(m.x0, m.y0),
        ponto(m.x1, m.y0),
        ponto(m.x0, m.y1),
        ponto(m.x1, m.y1),
    ];
    let borda = |eixo: usize, f: fn(f64, f64) -> f64| {
        cantos.iter().map(|c| c[eixo]).reduce(f).unwrap_or_default()
    };
    let numeros = |v: &[f64]| Object::Array(v.iter().map(|n| Object::Real(*n)).collect());
    let mut d = Dict::new();
    d.set(b"Type".to_vec(), Object::name("Annot"));
    d.set(b"Subtype".to_vec(), Object::name("Redact"));
    d.set(
        b"Rect".to_vec(),
        numeros(&[
            borda(0, f64::min),
            borda(1, f64::min),
            borda(0, f64::max),
            borda(1, f64::max),
        ]),
    );
    d.set(b"QuadPoints".to_vec(), numeros(cantos.as_flattened()));
    d.set(b"IC".to_vec(), numeros(&[0.0, 0.0, 0.0]));
    d
}

/// O que a página precisa para ser desenhada. O resto (ações, etiquetas,
/// dados de programas) não vai para a saída.
const DA_PAGINA: [&[u8]; 9] = [
    b"Type",
    b"Parent",
    b"Resources",
    b"Contents",
    b"MediaBox",
    b"CropBox",
    b"Rotate",
    b"UserUnit",
    b"Group",
];

fn so_as_paginas(doc: &mut Document) -> Result<(), Falha> {
    for p in pdfcraft_model::pages(doc) {
        doc.update_dict(p.obj, |d| deixar(d, &DA_PAGINA))
            .map_err(do_cos)?;
    }
    let raiz = doc
        .root()
        .ok_or_else(|| falha("PdfInvalidoError", "sem o objeto raiz"))?;
    // As camadas dizem o que aparece: sem elas, um texto escondido passaria a aparecer.
    doc.update_dict(raiz, |d| {
        deixar(d, &[b"Type", b"Pages", b"Version", b"OCProperties"]);
    })
    .map_err(do_cos)
}

fn deixar(d: &mut Dict, chaves: &[&[u8]]) {
    let fora: Vec<_> = d
        .iter()
        .map(|(k, _)| k.to_vec())
        .filter(|k| !chaves.contains(&k.as_slice()))
        .collect();
    for k in fora {
        d.remove(&k);
    }
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct Tarja;

    impl Guest for Tarja {
        fn chamar(entrada: String) -> Result<String, Erro> {
            crate::chamar(&entrada).map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(Tarja);
}
