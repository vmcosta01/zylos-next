//! Baixa o modelo local de embeddings para `ZYLOS_MODELOS_DIR` (ou `~/.zylos/modelos`),
//! conferindo o tamanho e o SHA-256 de cada arquivo. Usado pelo job `rag-modelo` do CI;
//! quem usa o zylos roda `zylos modelos baixar`, que faz o mesmo.
//!
//! `cargo run --release -p zylos-rag --example baixar_modelo`

#[tokio::main]
async fn main() {
    let amb = |k: &str| std::env::var(k).ok();
    match zylos_rag::baixar_modelo_local(&amb).await {
        Ok(ps) => ps
            .iter()
            .for_each(|p| println!("modelo pronto em {}", p.display())),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
