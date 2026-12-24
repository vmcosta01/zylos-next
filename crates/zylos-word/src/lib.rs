//! Contratos em Word (F83).
//!
//! Lê o `.docx` como ele é (o que foi incluído, excluído e movido, por quem, os comentários, as
//! notas e os números automáticos das cláusulas) e devolve o arquivo com marcas de revisão.

pub mod alertas;
pub mod comparar;
pub mod diferenca;
pub mod edicao;
pub mod leitura;
mod marcar;
pub mod novo;
pub mod numeracao;
pub mod pacote;
pub mod resolver;
pub mod texto;
pub mod vista;
pub mod xml;

/// O texto do `.docx`, com cada alteração marcada dita por extenso e um aviso no começo.
pub fn ler_texto(bytes: &[u8]) -> Result<String, String> {
    let pacote = pacote::Pacote::abrir(bytes)?;
    Ok(texto::texto(&leitura::ler(&pacote)?))
}
