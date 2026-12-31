//! Lê o que há num arquivo do Photoshop ou do InDesign (F94.6): devolve um Markdown com as camadas
//! e os textos, a imagem do conjunto e a lista do que não deu para ler.

mod indesign;
mod photoshop;

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::Deserialize;

type Falha = (String, String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entrada {
    arquivo_b64: String,
}

#[derive(Default)]
struct Lido {
    texto: String,
    /// PNG ou JPEG.
    imagem: Option<Vec<u8>>,
    avisos: Vec<String>,
}

fn falha(tipo: &str, mensagem: impl ToString) -> Falha {
    (tipo.into(), mensagem.to_string())
}

fn invalido(mensagem: impl ToString) -> Falha {
    falha("DocInvalidoError", mensagem)
}

pub fn chamar(entrada: &str) -> Result<String, Falha> {
    let e: Entrada = serde_json::from_str(entrada).map_err(|e| falha("ValueError", e))?;
    let arquivo = B64
        .decode(e.arquivo_b64)
        .map_err(|e| falha("ValueError", e))?;
    let lido = if arquivo.starts_with(b"8BPS") {
        photoshop::ler(&arquivo)?
    } else if craft_indd::is_indd(&arquivo) {
        indesign::ler_indd(&arquivo)?
    } else if arquivo.starts_with(b"PK") {
        indesign::ler_idml(&arquivo)?
    } else {
        return Err(invalido("não é um arquivo do Photoshop nem do InDesign"));
    };
    let saida = serde_json::json!({
        "texto": lido.texto,
        "imagem_b64": lido.imagem.map(|i| B64.encode(i)),
        "avisos": lido.avisos,
    });
    Ok(saida.to_string())
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    wit_bindgen::generate!({
        path: "../../wit/skill.wit",
        world: "skill",
    });

    struct Design;

    impl Guest for Design {
        fn chamar(entrada: String) -> Result<String, Erro> {
            crate::chamar(&entrada).map_err(|(tipo, mensagem)| Erro { tipo, mensagem })
        }
    }

    export!(Design);
}
