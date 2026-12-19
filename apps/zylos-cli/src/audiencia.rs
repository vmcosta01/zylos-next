//! `zylos audiencia`: transcreve o áudio de uma audiência com o whisper.cpp, **só no
//! processador** (`-ng`) e só nesta máquina (F64.7). A lógica está em
//! `zylos_juridico::audiencia`.
//!
//! Precisa do `ffmpeg` (converte para WAV 16 kHz mono) e do `whisper-cli` do whisper.cpp
//! (`ZYLOS_WHISPER` aponta outro executável) com um modelo ggml (`--modelo`). Com
//! `--saida-whisper <json>` processa uma saída `-ojf` já pronta, sem rodar nada.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use clap::Args;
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

fn rodar_cmd(c: &mut Command, nome: &str) -> Result<()> {
    let out = c
        .output()
        .with_context(|| format!("não achei o {nome}: instale ou aponte o executável"))?;
    if !out.status.success() {
        bail!(
            "o {nome} falhou: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("")
        );
    }
    Ok(())
}

fn transcrever(arquivo: &Path, modelo: &Path, pasta: &Path) -> Result<String> {
    let wav = pasta.join("audio.wav");
    rodar_cmd(
        Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-i"])
            .arg(arquivo)
            .args(["-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le"])
            .arg(&wav),
        "ffmpeg",
    )?;
    let whisper = std::env::var("ZYLOS_WHISPER").unwrap_or_else(|_| "whisper-cli".into());
    let base = pasta.join("saida");
    // -ng: sem placa de vídeo, sempre.
    rodar_cmd(
        Command::new(&whisper)
            .arg("-m")
            .arg(modelo)
            .args(["-l", "pt", "-ng", "-ojf", "-np", "-f"])
            .arg(&wav)
            .arg("-of")
            .arg(&base),
        "whisper-cli",
    )?;
    std::fs::read_to_string(base.with_extension("json")).context("o whisper-cli não gravou o JSON")
}

pub fn rodar(a: ArgsAudiencia) -> Result<()> {
    let json = match &a.saida_whisper {
        Some(p) => std::fs::read_to_string(p).with_context(|| format!("lendo {}", p.display()))?,
        None => {
            let modelo = a
                .modelo
                .as_deref()
                .context("diga o modelo ggml do whisper.cpp com --modelo")?;
            let pasta = std::env::temp_dir().join(format!(
                "zylos-audiencia-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            std::fs::create_dir_all(&pasta).context("criando pasta temporária")?;
            let r = transcrever(&a.arquivo, modelo, &pasta);
            // O WAV da audiência não fica para trás, nem quando falha.
            let _ = std::fs::remove_dir_all(&pasta);
            r?
        }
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
