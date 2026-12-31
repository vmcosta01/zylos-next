//! `zylos voz`: baixa a voz do zylos e fala um texto num arquivo wav, sem o gateway.
//!
//! A pronúncia vem do `espeak-ng`, um programa à parte que a pessoa instala (`ZYLOS_ESPEAK`
//! aponta outro executável).

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Subcommand;
use zylos_rag::voz::{self, Voz};

#[derive(Subcommand)]
pub enum VozAcao {
    /// Baixa a voz Faber e os dados de pronúncia (~100 MB; ficam 64 MB), conferindo o SHA-256
    Baixar,
    /// Mostra se a voz está instalada e qual espeak-ng seria usado
    Estado,
    /// Fala um texto e grava o áudio
    Falar {
        texto: String,
        /// Onde gravar o áudio
        #[arg(long, default_value = "voz.wav")]
        saida: PathBuf,
    },
}

pub async fn rodar(
    json: bool,
    acao: VozAcao,
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Result<()> {
    let pasta = voz::pasta(ambiente);
    let programa = voz::programa_espeak(ambiente);
    match acao {
        VozAcao::Baixar => {
            voz::baixar(&pasta).await.map_err(anyhow::Error::msg)?;
            println!("Voz pronta em {}", pasta.display());
        }
        VozAcao::Estado => {
            let baixada = voz::presente(&pasta);
            if json {
                let v = serde_json::json!({
                    "voz": "faber", "baixada": baixada, "pasta": pasta, "espeak": programa,
                });
                println!("{v:#}");
            } else {
                println!(
                    "Voz Faber: {}\nPasta: {}\nespeak-ng: {}",
                    if baixada { "baixada" } else { "não baixada" },
                    pasta.display(),
                    programa.display()
                );
            }
        }
        VozAcao::Falar { texto, saida } => {
            let audio =
                tokio::task::spawn_blocking(move || Voz::carregar(&pasta, programa)?.falar(&texto))
                    .await??;
            std::fs::write(&saida, audio).with_context(|| format!("{}", saida.display()))?;
            println!("Áudio em {}", saida.display());
        }
    }
    Ok(())
}
