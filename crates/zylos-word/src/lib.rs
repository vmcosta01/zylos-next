//! Contratos em Word (F83).
//!
//! Lê o `.docx` como ele é (o que foi incluído, excluído e movido, por quem, os comentários, as
//! notas e os números automáticos das cláusulas) e devolve o arquivo com marcas de revisão.

pub mod alertas;
pub mod comparar;
pub mod diferenca;
pub mod edicao;
mod equacao;
pub mod figura;
pub mod leitura;
mod marcar;
pub mod novo;
pub mod numeracao;
pub mod pacote;
pub mod pdf;
pub mod resolver;
pub mod texto;
pub mod vista;
pub mod xml;

/// O texto do `.docx`, com cada alteração marcada dita por extenso e um aviso no começo.
pub fn ler_texto(bytes: &[u8]) -> Result<String, String> {
    let pacote = pacote::Pacote::abrir(bytes)?;
    Ok(texto::texto(&leitura::ler(&pacote)?))
}

/// O que há numa figura e os bytes da imagem, quando ela é uma imagem.
pub type FiguraLida = (figura::Figura, Option<Vec<u8>>);

/// Como [`ler_texto`], com uma vaga `\u{FFFC}N\u{FFFC}` no lugar de cada figura (34.7).
pub fn ler_com_figuras(bytes: &[u8]) -> Result<(String, Vec<FiguraLida>), String> {
    let pacote = pacote::Pacote::abrir(bytes)?;
    let (documento, figuras) = leitura::ler_com_figuras(&pacote)?;
    let figuras = figuras.into_iter().map(|f| {
        let bytes = f.parte.as_deref().and_then(|p| pacote.parte(p));
        let bytes = bytes.map(|b| b.to_vec());
        (f, bytes)
    });
    Ok((texto::texto(&documento), figuras.collect()))
}
