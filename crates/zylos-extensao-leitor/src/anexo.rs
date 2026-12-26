//! Pôr arquivo num campo de anexo: só o que a pessoa conferiu, e a página não pode trocá-lo.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{DataTransfer, File, FilePropertyBag, HtmlInputElement, Window};
use zylos_extensao_nucleo::acao::{Arquivo, Desfecho};

use crate::campos::{avisar, esperar};

/// Um arquivo que entra na página ou sai dela, com o resumo do que tem dentro.
#[derive(Serialize, Deserialize)]
pub(crate) struct Conteudo {
    pub(crate) nome: String,
    pub(crate) tipo: String,
    pub(crate) sha256: String,
    pub(crate) base64: String,
}

pub(crate) async fn anexar(
    janela: &Window,
    campo: &HtmlInputElement,
    pedidos: &[Arquivo],
    conteudos: &[Conteudo],
) -> Desfecho {
    let nao = |motivo: &str| Desfecho::NaoFeito {
        motivo: motivo.to_string(),
    };
    if pedidos.is_empty() || pedidos.len() != conteudos.len() {
        return nao("falta escolher o arquivo");
    }
    if pedidos.len() > 1 && !campo.multiple() {
        return nao("este campo aceita um arquivo só");
    }
    let mut prontos = Vec::new();
    for (pedido, conteudo) in pedidos.iter().zip(conteudos) {
        match conferir(pedido, conteudo) {
            Some(bytes) => prontos.push(bytes),
            None => {
                let nome = &pedido.nome;
                return nao(&format!("o arquivo {nome} não é o que foi conferido"));
            }
        }
    }
    if por(campo, pedidos, &prontos).is_err() {
        return nao("o navegador não deixou pôr o arquivo");
    }
    esperar(janela).await;
    if campo.files().is_none_or(|f| f.length() == 0) {
        // Há página que pega o arquivo e limpa o campo.
        return Desfecho::Incerto {
            motivo: "a página já recebeu o arquivo; confira".to_string(),
        };
    }
    if !os_mesmos(campo, pedidos).await {
        campo.set_value("");
        return Desfecho::Incerto {
            motivo: "a página trocou o arquivo, e eu limpei o campo; confira".to_string(),
        };
    }
    let nomes: Vec<&str> = pedidos.iter().map(|p| p.nome.as_str()).collect();
    Desfecho::Feito {
        lido: nomes.join(", "),
    }
}

/// O resumo em hexadecimal, em letra minúscula.
pub(crate) fn resumo(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn conferir(pedido: &Arquivo, conteudo: &Conteudo) -> Option<Vec<u8>> {
    let bytes = STANDARD.decode(&conteudo.base64).ok()?;
    let certo = pedido.nome == conteudo.nome
        && pedido.sha256 == conteudo.sha256
        && resumo(&bytes) == pedido.sha256;
    certo.then_some(bytes)
}

fn por(campo: &HtmlInputElement, pedidos: &[Arquivo], prontos: &[Vec<u8>]) -> Result<(), JsValue> {
    let dados = DataTransfer::new()?;
    for (pedido, bytes) in pedidos.iter().zip(prontos) {
        let partes = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes.as_slice()));
        let opcoes = FilePropertyBag::new();
        opcoes.set_type(&pedido.tipo);
        let arquivo = File::new_with_u8_array_sequence_and_options(&partes, &pedido.nome, &opcoes)?;
        dados.items().add_with_file(&arquivo)?;
    }
    campo.set_files(dados.files().as_ref());
    avisar(campo);
    Ok(())
}

async fn os_mesmos(campo: &HtmlInputElement, pedidos: &[Arquivo]) -> bool {
    let Some(arquivos) = campo.files() else {
        return false;
    };
    if arquivos.length() as usize != pedidos.len() {
        return false;
    }
    for (i, pedido) in (0..).zip(pedidos) {
        let Some(arquivo) = arquivos.get(i) else {
            return false;
        };
        let Ok(corpo) = JsFuture::from(arquivo.array_buffer()).await else {
            return false;
        };
        let bytes = js_sys::Uint8Array::new(&corpo).to_vec();
        if arquivo.name() != pedido.nome || resumo(&bytes) != pedido.sha256 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_passa_o_arquivo_conferido() {
        let bytes = b"%PDF-1.7 exemplo".as_slice();
        let pedido = Arquivo {
            nome: "peticao.pdf".to_string(),
            tipo: "application/pdf".to_string(),
            sha256: resumo(bytes),
            rota: String::new(),
        };
        let conteudo = |nome: &str, sha256: &str, bytes: &[u8]| Conteudo {
            nome: nome.to_string(),
            tipo: pedido.tipo.clone(),
            sha256: sha256.to_string(),
            base64: STANDARD.encode(bytes),
        };
        let certo = &pedido.sha256;
        let passa = conteudo("peticao.pdf", certo, bytes);
        assert_eq!(conferir(&pedido, &passa).as_deref(), Some(bytes));
        let trocado = b"%PDF-1.7 outro".as_slice();
        for ruim in [
            conteudo("peticao.pdf", certo, trocado),
            conteudo("peticao.pdf", &resumo(trocado), trocado),
            conteudo("outra.pdf", certo, bytes),
        ] {
            assert_eq!(conferir(&pedido, &ruim), None);
        }
    }
}
