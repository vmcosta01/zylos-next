//! O texto do PDF página por página, com as colunas no lugar. Nada sai da máquina.

use std::path::Path;

use anyhow::{Context, Result};
use zylos_pdf::Pdf;

/// O texto de cada página. A que não pôde ser lida sai vazia, como a digitalizada.
pub fn paginas(arquivo: &Path) -> Result<Vec<String>> {
    let bytes = std::fs::read(arquivo).context("não consegui abrir o PDF")?;
    let pdf = Pdf::abrir(bytes).map_err(anyhow::Error::msg)?;
    let pagina = |i| match pdf.pagina(i) {
        Ok(p) => p.com_colunas(),
        Err(e) => {
            tracing::warn!("página {} do PDF não lida: {e}", i + 1);
            String::new()
        }
    };
    Ok((0..pdf.paginas()).map(pagina).collect())
}
