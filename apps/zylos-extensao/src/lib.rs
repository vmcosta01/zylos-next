//! Painel da extensão do navegador (F87): a conversa com o zylos ao lado da página aberta.
//!
//! Roda como página da própria extensão. Fala com o zylos só pela ponte (`canal`) e com o
//! navegador só por `navegador`; o que pode ser lido é decidido em `leitura`.

mod canal;
mod conversa;
mod fazer;
mod leitura;
mod login;
mod maos;
mod navegador;
mod painel;
mod passos;
mod tela;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

/// Põe o painel na página.
#[wasm_bindgen(start)]
pub fn iniciar() {
    console_error_panic_hook::set_once();
    let Some(lugar) = document().get_element_by_id("app") else {
        return;
    };
    lugar.set_text_content(None);
    leptos::mount::mount_to(lugar.unchecked_into(), painel::Painel).forget();
}
