//! Leitor da página da extensão do navegador (F87). Roda dentro da aba, no mundo isolado.
//!
//! Anda pela página, separa o que a pessoa vê do que está escondido e entrega a `Pagina` já
//! montada pelo núcleo: valor de senha, código e cartão não sai da aba.

mod agir;
mod anexo;
mod campos;
mod controles;
mod pdf;
mod percurso;
mod visivel;

use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlElement, Range, Window};
use zylos_extensao_nucleo::acao::{montar_tela, Tela};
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

/// A tela como está agora, em JSON: os controles que a pessoa vê, sem os sensíveis.
#[wasm_bindgen]
pub fn olhar() -> Result<String, String> {
    let (janela, documento) = quadro()?;
    let (tela, _) = tela_de(&janela, &documento);
    serde_json::to_string(&tela).map_err(|e| e.to_string())
}

/// Faz um passo: recebe um `agir::Pedido` e devolve um `Desfecho`, os dois em JSON.
#[wasm_bindgen]
pub async fn agir(pedido: String) -> Result<String, String> {
    let pedido: agir::Pedido = serde_json::from_str(&pedido).map_err(|e| e.to_string())?;
    let (janela, documento) = quadro()?;
    let desfecho = agir::agir(&janela, &documento, &pedido).await;
    serde_json::to_string(&desfecho).map_err(|e| e.to_string())
}

fn quadro() -> Result<(Window, Document), String> {
    let janela = web_sys::window().ok_or("sem janela")?;
    if !quadro_a_mostra(&janela) {
        return Err("este quadro não está à mostra".to_string());
    }
    let documento = janela.document().ok_or("sem documento")?;
    Ok((janela, documento))
}

/// A página de cima, ou um quadro do mesmo endereço que a pessoa enxerga.
fn quadro_a_mostra(janela: &Window) -> bool {
    let mut janela = janela.clone();
    loop {
        match janela.parent() {
            Ok(Some(pai)) if pai != janela => {
                // De outro endereço, o navegador não diz qual é o elemento.
                let Ok(Some(elemento)) = janela.frame_element() else {
                    return false;
                };
                if !visivel::Visao::de(&pai, &elemento).is_some_and(|v| v.mostra(&pai, &elemento)) {
                    return false;
                }
                janela = pai;
            }
            Ok(_) => return true,
            Err(_) => return false,
        }
    }
}

/// A tela e os elementos dela, na mesma ordem de `tela.controles`.
pub(crate) fn tela_de(janela: &Window, documento: &Document) -> (Tela, Vec<Element>) {
    let achados = controles::achar(janela, documento);
    let (elementos, brutos): (Vec<_>, Vec<_>) = achados
        .itens
        .into_iter()
        .map(|a| (a.elemento, a.bruto))
        .unzip();
    let texto = documento
        .body()
        .map(|c| HtmlElement::inner_text(&c))
        .unwrap_or_default();
    let url = janela.location().href().unwrap_or_default();
    let (tela, posicoes) = montar_tela(&url, &titulo(documento), &texto, &brutos, achados.cortada);
    let elementos = posicoes
        .into_iter()
        .filter_map(|i| elementos.get(i).cloned())
        .collect();
    (tela, elementos)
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
