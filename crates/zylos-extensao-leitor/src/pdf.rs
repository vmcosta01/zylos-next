//! O PDF aberto na aba: o navegador o mostra num visor fechado, então ele é buscado de novo, do
//! mesmo endereço e com a sessão da pessoa.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Response, Window};

/// Em base64 ainda cabe no maior pedido que a ponte aceita (8 MB).
const MAX_ARQUIVO: usize = 5 * 1024 * 1024;

const NAO_DEU: &str = "não deu para baixar o arquivo";

/// Os bytes do PDF em base64.
pub(crate) async fn baixar(janela: &Window, url: &str) -> Result<String, String> {
    let (bytes, _) = buscar(janela, url).await?;
    if !bytes.starts_with(b"%PDF") {
        return Err("o arquivo não é um PDF".to_string());
    }
    Ok(STANDARD.encode(bytes))
}

/// Os bytes de um endereço da própria página e o tipo deles.
pub(crate) async fn buscar(janela: &Window, url: &str) -> Result<(Vec<u8>, String), String> {
    let resposta = JsFuture::from(janela.fetch_with_str(url))
        .await
        .map_err(|_| NAO_DEU)?;
    let resposta: Response = resposta.dyn_into().map_err(|_| NAO_DEU)?;
    if !resposta.ok() {
        return Err(NAO_DEU.to_string());
    }
    let tipo = resposta.headers().get("content-type").ok().flatten();
    let corpo = resposta.array_buffer().map_err(|_| NAO_DEU)?;
    let corpo = JsFuture::from(corpo).await.map_err(|_| NAO_DEU)?;
    let bytes = js_sys::Uint8Array::new(&corpo).to_vec();
    if bytes.len() > MAX_ARQUIVO {
        return Err("o arquivo passa de 5 MB".to_string());
    }
    Ok((bytes, tipo.unwrap_or_default()))
}
