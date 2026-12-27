//! O comprovante em PDF, de uma página, no jeito que o cenário manda.

use crate::cenario::TipoRecibo;
use crate::estado::Protocolada;
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};

/// Os acentos do português têm o mesmo número no WinAnsi e no Unicode.
fn winansi(texto: &str) -> Object {
    let bytes = texto
        .chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
        .collect::<Vec<u8>>();
    Object::string_literal(bytes)
}

fn linhas(p: &Protocolada, numero: &str) -> Vec<String> {
    let mut linhas = vec![
        "Comprovante de protocolo".to_string(),
        format!("Processo: {numero}"),
        format!(
            "Data do protocolo: {}",
            p.quando.format("%d/%m/%Y às %H:%M:%S")
        ),
        format!("ID do documento: {}", p.id_documento),
        format!("Tipo: {}", p.minuta.tipo),
        "Arquivos:".to_string(),
    ];
    linhas.extend(p.minuta.principal.iter().map(|a| a.nome.clone()));
    linhas.extend(p.minuta.anexos.iter().map(|a| a.arquivo.nome.clone()));
    linhas
}

fn conteudo(p: &Protocolada, tipo: TipoRecibo) -> Vec<Operation> {
    let numero = match tipo {
        TipoRecibo::SoImagem => {
            return vec![
                Operation::new("g", vec![0.8.into()]),
                Operation::new("re", vec![72.into(), 500.into(), 400.into(), 200.into()]),
                Operation::new("f", vec![]),
            ]
        }
        TipoRecibo::OutroProcesso => crate::OUTRO_PROCESSO,
        TipoRecibo::Legivel | TipoRecibo::Nenhum => crate::PROCESSO,
    };
    // Um bloco por linha: num bloco só, os leitores de PDF emendam uma linha na outra.
    (0i64..)
        .zip(linhas(p, numero))
        .flat_map(|(i, linha)| {
            [
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 12.into()]),
                Operation::new("Td", vec![72.into(), (720 - 18 * i).into()]),
                Operation::new("Tj", vec![winansi(&linha)]),
                Operation::new("ET", vec![]),
            ]
        })
        .collect()
}

pub(crate) fn pdf(p: &Protocolada, tipo: TipoRecibo) -> Result<Vec<u8>, lopdf::Error> {
    let mut doc = Document::with_version("1.5");
    let operations = conteudo(p, tipo);
    let texto = doc.add_object(Stream::new(
        dictionary! {},
        Content { operations }.encode()?,
    ));
    let fonte = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let paginas = doc.new_object_id();
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => paginas,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => texto,
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
    });
    doc.set_object(
        paginas,
        dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 },
    );
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => paginas });
    doc.trailer.set("Root", catalogo);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::estado::Minuta;

    fn texto(tipo: TipoRecibo) -> String {
        let p = Protocolada {
            id_documento: 70010001,
            quando: chrono::NaiveDateTime::default(),
            minuta: Minuta {
                tipo: "Petição (outras)".to_string(),
                ..Default::default()
            },
        };
        let doc = Document::load_mem(&pdf(&p, tipo).unwrap()).unwrap();
        doc.extract_text(&[1]).unwrap()
    }

    #[test]
    fn o_zylos_le_o_recibo_do_simulado() {
        let lido = zylos_juridico::recibo_pje::ler(&texto(TipoRecibo::Legivel), crate::PROCESSO);
        let lido = lido.unwrap();
        assert_eq!(lido.quando, chrono::NaiveDateTime::default());
        assert_eq!(lido.identificador.as_deref(), Some("70010001"));
        assert!(texto(TipoRecibo::Legivel).contains("Petição (outras)"));
    }

    #[test]
    fn recibo_ruim_e_recusado_pelo_zylos() {
        assert!(texto(TipoRecibo::SoImagem).trim().is_empty());
        let outro = texto(TipoRecibo::OutroProcesso);
        assert!(zylos_juridico::recibo_pje::ler(&outro, crate::PROCESSO).is_err());
    }
}
