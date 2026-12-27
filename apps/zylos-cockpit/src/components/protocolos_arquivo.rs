//! Arquivo escolhido na tela e área de transferência, para a aba Protocolos (F86).

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

pub(crate) async fn ler_arquivo(ev: &web_sys::Event) -> Option<(String, js_sys::Uint8Array)> {
    let alvo = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())?;
    let arquivos = alvo.files()?;
    let arquivo = arquivos.get(0)?;
    let nome = arquivo.name();
    let buffer = JsFuture::from(arquivo.array_buffer()).await.ok()?;
    let bytes = js_sys::Uint8Array::new(&buffer);
    Some((nome, bytes))
}

/// Põe o texto na área de transferência. Sem permissão do navegador, nada acontece.
pub(crate) fn copiar(texto: &str) {
    if let Some(janela) = web_sys::window() {
        let _ = janela.navigator().clipboard().write_text(texto);
    }
}
