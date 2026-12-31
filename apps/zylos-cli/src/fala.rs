//! `zylos fala`: fala para texto nesta máquina (F97), sem o gateway e sem internet.

use std::path::PathBuf;

use anyhow::Result;
use clap::Subcommand;

use zylos_rag::fala::{baixar, pasta, presente};

#[derive(Subcommand)]
pub enum FalaAcao {
    /// Baixa o modelo de fala (34 MB), conferindo o SHA-256
    Baixar,
    /// Mostra se o modelo está baixado e onde fica
    Estado,
    /// Transcreve um áudio ou vídeo e mostra o texto com o tempo de cada fala
    Transcrever { arquivo: PathBuf },
}

pub async fn rodar(
    json: bool,
    acao: FalaAcao,
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Result<()> {
    let pasta = pasta(ambiente);
    match acao {
        FalaAcao::Baixar => {
            baixar(&pasta).await.map_err(anyhow::Error::msg)?;
            println!("Modelo de fala pronto em {}", pasta.display());
        }
        FalaAcao::Estado => {
            let baixado = presente(&pasta);
            if json {
                let v = serde_json::json!({
                    "modelo": "tinyasr", "baixado": baixado, "pasta": pasta,
                });
                println!("{v:#}");
            } else {
                println!(
                    "Modelo de fala: {}\nPasta: {}",
                    if baixado { "baixado" } else { "não baixado" },
                    pasta.display()
                );
            }
        }
        FalaAcao::Transcrever { arquivo } => {
            let segmentos = tokio::task::spawn_blocking(move || {
                zylos_gravacao::rapida::transcrever(&pasta, &arquivo, &|| false)
            })
            .await??;
            print!("{}", zylos_gravacao::transcricao::texto(&segmentos));
        }
    }
    Ok(())
}
