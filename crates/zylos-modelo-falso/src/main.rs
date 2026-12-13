//! `zylos-modelo-falso`: sobe o servidor OpenAI/vLLM falso para testar à mão o cockpit, a CLI
//! ou o ciclo de dormir/acordar sem GPU. Mostra o endereço `/v1` e fica no ar até Ctrl+C.
//!
//! `ZYLOS_MODELO_FALSO_CARGA_MS` simula o tempo de carga (503 enquanto carrega).

#![forbid(unsafe_code)]

use std::time::Duration;

use zylos_modelo_falso::{Config, ModeloFalso};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let carga_ms = std::env::var("ZYLOS_MODELO_FALSO_CARGA_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let falso = ModeloFalso::iniciar(Config {
        tempo_carga: Duration::from_millis(carga_ms),
        ..Default::default()
    })
    .await?;
    println!("{}", falso.endereco_v1());
    tokio::signal::ctrl_c().await?;
    Ok(())
}
