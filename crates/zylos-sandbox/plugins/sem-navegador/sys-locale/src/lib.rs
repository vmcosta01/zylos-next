//! No lugar do `sys-locale` (ver `../wasm-bindgen`): no wasm ele pergunta o idioma ao navegador.

// peça solta: quem chama são as peças da storytold, que não estão neste repositório
pub fn get_locale() -> Option<String> {
    None
}

// peça solta: quem chama são as peças da storytold, que não estão neste repositório
pub fn get_locales() -> impl Iterator<Item = String> {
    std::iter::empty()
}
