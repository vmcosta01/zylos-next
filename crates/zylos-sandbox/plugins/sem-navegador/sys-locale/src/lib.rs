//! No lugar do `sys-locale` (ver `../wasm-bindgen`): no wasm ele pergunta o idioma ao navegador.

pub fn get_locale() -> Option<String> {
    None
}

pub fn get_locales() -> impl Iterator<Item = String> {
    std::iter::empty()
}
