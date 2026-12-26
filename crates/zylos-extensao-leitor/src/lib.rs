//! Leitor da página da extensão do navegador (F87). Roda dentro da aba, no mundo isolado.
//!
//! Anda pela página, separa o que a pessoa vê do que está escondido e entrega a `Pagina` já
//! montada pelo núcleo: valor de senha, código e cartão não sai da aba.

mod pdf;
mod percurso;
mod visivel;

use wasm_bindgen::prelude::*;
use web_sys::{Document, Range, Window};
use zylos_extensao_nucleo::pagina::montar;

/// Lê a página, ou só o trecho selecionado, e devolve a `Pagina` em JSON. De um PDF vêm os
/// bytes, para o zylos tirar o texto.
#[wasm_bindgen]
pub async fn ler(so_trecho: bool) -> Result<String, String> {
    let janela = web_sys::window().ok_or("sem janela")?;
    let documento = janela.document().ok_or("sem documento")?;
    let url = janela.location().href().map_err(|_| "sem endereço")?;
    if documento.content_type() == "application/pdf" {
        if so_trecho {
            return Err("num PDF não dá para ler só o trecho; use a página inteira".to_string());
        }
        let mut pagina = montar(&url, &titulo(&documento), &[]);
        pagina.pdf = Some(pdf::baixar(&janela, &url).await?);
        return serde_json::to_string(&pagina).map_err(|e| e.to_string());
    }
    let trecho = if so_trecho {
        Some(selecao(&janela).ok_or("nada está selecionado")?)
    } else {
        None
    };
    let lido = percurso::ler(&janela, &documento, trecho.as_ref());
    let mut pagina = montar(&url, &titulo(&documento), &lido.blocos);
    pagina.cortada |= lido.cortada;
    serde_json::to_string(&pagina).map_err(|e| e.to_string())
}

fn selecao(janela: &Window) -> Option<Range> {
    let selecao = janela.get_selection().ok()??;
    if selecao.is_collapsed() {
        return None;
    }
    selecao.get_range_at(0).ok()
}

fn titulo(documento: &Document) -> String {
    documento
        .title()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
