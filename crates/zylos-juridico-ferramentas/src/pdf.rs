//! O texto do PDF página por página, pelo `pdftotext` (poppler). Nada sai da máquina.

use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

/// O `pdftotext` existe neste computador?
pub fn instalado() -> bool {
    Command::new("pdftotext").arg("-v").output().is_ok()
}

/// O texto de cada página (o `pdftotext` separa as páginas com form feed).
pub fn paginas(arquivo: &Path) -> Result<Vec<String>> {
    // Nome começando com "-" seria lido como opção do pdftotext.
    let arquivo = if arquivo.is_relative() {
        Path::new(".").join(arquivo)
    } else {
        arquivo.to_path_buf()
    };
    let saida = Command::new("pdftotext")
        .args(["-layout", "-enc", "UTF-8"])
        .arg(&arquivo)
        .arg("-")
        .output()
        .context("não achei o pdftotext: instale o poppler")?;
    if !saida.status.success() {
        bail!(
            "o pdftotext falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    let texto = String::from_utf8_lossy(&saida.stdout);
    let mut v: Vec<String> = texto.split('\u{c}').map(str::to_string).collect();
    // O form feed final deixa uma "página" vazia no fim.
    if v.last().is_some_and(|p| p.trim().is_empty()) {
        v.pop();
    }
    Ok(v)
}
