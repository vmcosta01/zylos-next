//! `zylos voz`: baixa as vozes do zylos e fala um texto num arquivo wav, sem o gateway.
//!
//! A pronúncia da Faber, da Grace e do Thiago vem do `espeak-ng`, um programa à parte que a
//! pessoa instala (`ZYLOS_ESPEAK` aponta outro executável).

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Subcommand;
use zylos_contrato::voz::{timbre, Timbre, TIMBRES};
use zylos_rag::voz::locutor::{self, Locutor};
use zylos_rag::voz::programa_espeak;

fn ler_voz(id: &str) -> Result<Timbre, String> {
    timbre(id).ok_or_else(|| {
        let ids = TIMBRES.map(|t| t.id).join(", ");
        format!("as vozes são: {ids}")
    })
}

#[derive(Subcommand)]
pub enum VozAcao {
    /// Baixa uma voz (a Faber tem ~100 MB; `estado` mostra as outras), conferindo o SHA-256
    Baixar {
        #[arg(default_value = "faber", value_parser = ler_voz)]
        voz: Timbre,
    },
    /// Mostra as vozes, quais já foram baixadas e qual espeak-ng seria usado
    Estado,
    /// Fala um texto e grava o áudio
    Falar {
        texto: String,
        #[arg(long, default_value = "faber", value_parser = ler_voz)]
        voz: Timbre,
        /// Onde gravar o áudio
        #[arg(long, default_value = "voz.wav")]
        saida: PathBuf,
    },
}

pub async fn rodar(
    json: bool,
    acao: VozAcao,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<()> {
    match acao {
        VozAcao::Baixar { voz } => {
            locutor::baixar(voz.programa, ambiente)
                .await
                .map_err(anyhow::Error::msg)?;
            println!("Voz {} pronta", voz.nome);
        }
        VozAcao::Estado => {
            let baixada = |t: &Timbre| locutor::presente(t.programa, ambiente);
            let espeak = programa_espeak(ambiente);
            if json {
                let vozes = TIMBRES.map(|t| {
                    serde_json::json!({
                        "voz": t.id,
                        "baixada": baixada(&t),
                        "megabytes": t.programa.megabytes(),
                        "pasta": locutor::pasta(t.programa, ambiente),
                    })
                });
                let v = serde_json::json!({ "vozes": vozes, "espeak": espeak });
                println!("{v:#}");
            } else {
                for t in TIMBRES {
                    let estado = if baixada(&t) {
                        "baixada".to_string()
                    } else {
                        format!("não baixada ({} MB)", t.programa.megabytes())
                    };
                    println!("{} ({}, {}): {estado}", t.nome, t.id, t.descricao);
                }
                println!("espeak-ng: {}", espeak.display());
            }
        }
        VozAcao::Falar { texto, voz, saida } => {
            let audio = tokio::task::block_in_place(|| {
                Locutor::carregar(voz.programa, ambiente)?.falar(voz, &texto)
            })?;
            std::fs::write(&saida, audio).with_context(|| format!("{}", saida.display()))?;
            println!("Áudio em {}", saida.display());
        }
    }
    Ok(())
}
