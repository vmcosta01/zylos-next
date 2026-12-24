//! Mostra um .docx como o zylos o lê: `cargo run -p zylos-word --example ler_word -- contrato.docx`.

fn main() -> Result<(), String> {
    let caminho = std::env::args()
        .nth(1)
        .ok_or("uso: ler_word ARQUIVO.docx")?;
    let bytes = std::fs::read(&caminho).map_err(|e| format!("{caminho}: {e}"))?;
    println!("{}", zylos_word::ler_texto(&bytes)?);
    Ok(())
}
