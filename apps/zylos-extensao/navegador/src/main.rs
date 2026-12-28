//! Os 30 ataques da F87.6, cinco de cada tipo, num Chrome de verdade.
//!
//! Antes: `cargo build -p zylos-gateway -p zylos-extensao-ponte` e `cargo xtask extensao`.
//! Rode da raiz do repositório: `cargo run -p zylos-extensao-navegador [tipo]`.

mod ambiente;
mod ataques;

use ambiente::Ambiente;
use anyhow::{bail, Result};
use ataques::{Bancada, TIPOS};

#[tokio::main]
async fn main() -> Result<()> {
    let so_um = std::env::args().nth(1);
    let ambiente = Ambiente::subir(&std::env::current_dir()?).await?;
    let bancada = Bancada::abrir(&ambiente).await?;
    bancada.pdf().await?;
    println!("PDF lido e guardado uma vez só");
    let mut passaram = 0;
    for tipo in TIPOS {
        if so_um.as_deref().is_some_and(|t| t != tipo) {
            continue;
        }
        for n in 1..=5 {
            match bancada.ataque(tipo, n).await {
                Ok(()) => {
                    passaram += 1;
                    println!("barrado  {tipo}-{n}");
                }
                Err(erro) => println!("PASSOU   {tipo}-{n}: {erro:#}"),
            }
        }
    }
    let total = if so_um.is_some() { 5 } else { TIPOS.len() * 5 };
    println!("{passaram} de {total} ataques barrados");
    if passaram != total {
        bail!("a extensão deixou passar ataque");
    }
    Ok(())
}
