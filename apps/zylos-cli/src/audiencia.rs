//! `zylos audiencia`: transcreve o áudio de uma audiência com o whisper.cpp, **só no
//! processador** (`-ng`) e só nesta máquina (F64.7). A lógica está em
//! `zylos_juridico::audiencia`.
//!
//! Precisa do `ffmpeg` (converte para WAV 16 kHz mono) e do `whisper-cli` do whisper.cpp
//! (`ZYLOS_WHISPER` aponta outro executável) com um modelo ggml (`--modelo`). Com
//! `--saida-whisper <json>` processa uma saída `-ojf` já pronta, sem rodar nada.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Args;
use zylos_gravacao::midia::Programas;
use zylos_juridico::audiencia;

#[derive(Args)]
pub struct ArgsAudiencia {
    /// O áudio ou vídeo da audiência (ou, com --saida-whisper, ignorado)
    pub arquivo: PathBuf,
    /// O modelo ggml do whisper.cpp (ex.: ggml-large-v3.bin)
    #[arg(long, env = "ZYLOS_WHISPER_MODELO")]
    pub modelo: Option<PathBuf>,
    /// Usa uma saída `-ojf` do whisper-cli já pronta em vez de transcrever
    #[arg(long)]
    pub saida_whisper: Option<PathBuf>,
    /// Onde gravar a transcrição (padrão: ao lado do arquivo, em .txt)
    #[arg(long)]
    pub saida: Option<PathBuf>,
}

pub fn rodar(a: ArgsAudiencia) -> Result<()> {
    let json = match &a.saida_whisper {
        Some(p) => std::fs::read_to_string(p).with_context(|| format!("lendo {}", p.display()))?,
        None => Programas::do_ambiente(a.modelo)?.whisper_json(&a.arquivo, &|| false)?,
    };
    let segs = audiencia::juntar_repeticoes(
        audiencia::ler_whisper(&json).context("a saída do whisper não é o JSON esperado")?,
    );
    let texto = audiencia::texto(&segs);
    let destino = match a.saida {
        Some(d) => d,
        None => {
            let d = a.arquivo.with_extension("txt");
            if d.exists() {
                bail!("{} já existe: escolha outro nome com --saida", d.display());
            }
            d
        }
    };
    std::fs::write(&destino, &texto).with_context(|| format!("gravando {}", destino.display()))?;
    let duvidosos = segs.iter().filter(|s| s.duvidoso).count();
    println!(
        "{} trecho(s), {duvidosos} a revisar. Transcrição em {}",
        segs.len(),
        destino.display()
    );
    Ok(())
}
