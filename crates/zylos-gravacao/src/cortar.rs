//! Corta um trecho da gravação e ajusta as marcas.

use std::path::Path;
use std::process::Command;

use crate::marcas;
use crate::midia::{duracao, faixas, rodar};
use crate::roteiro::Marca;
use crate::Erro;

/// Tira de `de_ms` até `ate_ms` do vídeo da pasta e devolve a nova duração em ms.
pub fn cortar(
    ffmpeg: &Path,
    pasta: &Path,
    de_ms: u64,
    ate_ms: u64,
    parar: &dyn Fn() -> bool,
) -> Result<u64, Erro> {
    let video = pasta.join("gravacao.mkv");
    if !video.is_file() {
        return Err(Erro::Formato(format!(
            "{} não tem gravacao.mkv",
            pasta.display()
        )));
    }
    let total = duracao(ffmpeg, &video)?;
    let ate_ms = ate_ms.min(total);
    if de_ms >= ate_ms {
        return Err(Erro::Formato(format!(
            "corte de {} ms até {} ms não deixa trecho nenhum",
            de_ms, ate_ms
        )));
    }
    if total.saturating_sub(ate_ms) + de_ms < 500 {
        return Err(Erro::Formato(format!(
            "cortar de {} ms até {} ms deixa menos de 500 ms de {} ms",
            de_ms, ate_ms, total
        )));
    }
    let faixas = faixas(ffmpeg, &video)?;
    let nova = pasta.join("gravacao.nova.mkv");
    let _ = std::fs::remove_file(&nova);
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(&video)
        .arg("-filter_complex")
        .arg(filtro(de_ms, ate_ms, total, faixas.audio))
        .arg("-map")
        .arg("[v]")
        .args(if faixas.audio {
            &["-map", "[a]", "-c:a", "aac"][..]
        } else {
            &[]
        })
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("ultrafast")
        .arg("-crf")
        .arg("28")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg("-vsync")
        .arg("vfr")
        .arg(&nova);
    let marcas_arquivo = pasta.join("marcas.jsonl");
    let marcas_nova = pasta.join("marcas.nova.jsonl");
    let tem_marcas = marcas_arquivo.is_file();
    let preparar = || {
        rodar(cmd, "ffmpeg", parar)?;
        if tem_marcas {
            let ficam = sem_o_trecho(marcas::ler(&marcas_arquivo)?, de_ms, ate_ms);
            marcas::gravar(&marcas_nova, &ficam)?;
        }
        duracao(ffmpeg, &nova)
    };
    // O original só é trocado depois que tudo o que é novo está pronto.
    let nova_duracao = preparar().inspect_err(|_| {
        let _ = std::fs::remove_file(&nova);
        let _ = std::fs::remove_file(&marcas_nova);
    })?;
    std::fs::rename(&nova, &video).map_err(Erro::arquivo(&nova))?;
    if tem_marcas {
        std::fs::rename(&marcas_nova, &marcas_arquivo).map_err(Erro::arquivo(&marcas_nova))?;
    }
    // O que saiu do vídeo antigo pode mostrar o trecho cortado.
    for nome in [
        "roteiro.md",
        "guia.json",
        "guia.docx",
        "guia.pdf",
        "tarja.json",
    ] {
        let _ = std::fs::remove_file(pasta.join(nome));
    }
    let _ = std::fs::remove_dir_all(pasta.join("fotos"));
    Ok(nova_duracao)
}

/// Filtro que junta o que fica: a parte de antes e a de depois do trecho cortado.
fn filtro(de_ms: u64, ate_ms: u64, total: u64, tem_audio: bool) -> String {
    let segundos = |ms: u64| format!("{}.{:03}", ms / 1000, ms % 1000);
    let mut filtro = String::new();
    let mut nomes = String::new();
    let mut n = 0;
    for (inicio, fim) in [(0, de_ms), (ate_ms, total)] {
        // Sobra menor que um quadro o ffmpeg recusa.
        if fim.saturating_sub(inicio) < 100 {
            continue;
        }
        let (a, b) = (segundos(inicio), segundos(fim));
        filtro.push_str(&format!("[0:v]trim={a}:{b},setpts=PTS-STARTPTS[v{n}];"));
        nomes.push_str(&format!("[v{n}]"));
        if tem_audio {
            filtro.push_str(&format!("[0:a]atrim={a}:{b},asetpts=PTS-STARTPTS[a{n}];"));
            nomes.push_str(&format!("[a{n}]"));
        }
        n += 1;
    }
    let (som, saida) = if tem_audio { (1, "[v][a]") } else { (0, "[v]") };
    format!("{filtro}{nomes}concat=n={n}:v=1:a={som}{saida}")
}

/// Tira as marcas em `[de, ate)` e anda as de depois para trás de `ate - de`.
fn sem_o_trecho(marcas: Vec<Marca>, de: u64, ate: u64) -> Vec<Marca> {
    marcas
        .into_iter()
        .filter(|m| !(de..ate).contains(&m.em_ms()))
        .map(|mut m| {
            let (Marca::Clique { em_ms, .. }
            | Marca::Tecla { em_ms, .. }
            | Marca::Foto { em_ms, .. }
            | Marca::Pausa { em_ms, .. }) = &mut m;
            if *em_ms >= ate {
                *em_ms -= ate.saturating_sub(de);
            }
            m
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roteiro::Marca;

    fn clique(em_ms: u64) -> Marca {
        Marca::Clique {
            em_ms,
            x: 1,
            y: 2,
            alvo: None,
        }
    }

    fn video_de_6_s(ffmpeg: &Path, video: &Path) {
        let mut cmd = Command::new(ffmpeg);
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=6:size=320x240:rate=30",
        ])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=6"])
        .args(["-c:v", "libx264", "-c:a", "aac"])
        .arg(video);
        rodar(cmd, "ffmpeg", &|| false).unwrap();
    }

    #[test]
    fn sem_o_trecho_tira_dentro_e_anda_depois() {
        let marcas = vec![
            clique(100),
            clique(2000),
            clique(3999),
            clique(4000),
            clique(5000),
        ];
        let resultado = sem_o_trecho(marcas, 2000, 4000);
        let tempos: Vec<u64> = resultado.iter().map(|m| m.em_ms()).collect();
        assert_eq!(tempos, vec![100, 2000, 3000]);
    }

    #[test]
    fn sem_o_trecho_sem_corte() {
        let marcas = vec![clique(100), clique(5000)];
        let resultado = sem_o_trecho(marcas, 2000, 2000);
        let tempos: Vec<u64> = resultado.iter().map(|m| m.em_ms()).collect();
        assert_eq!(tempos, vec![100, 5000]);
    }

    #[test]
    fn corta_com_ffmpeg_de_verdade() {
        let ffmpeg = crate::midia::achar_ffmpeg();
        if Command::new(&ffmpeg).arg("-version").output().is_err() {
            eprintln!("sem ffmpeg: pulando teste de corte");
            return;
        }
        let pasta = tempfile::tempdir().unwrap();
        let video = pasta.path().join("gravacao.mkv");
        video_de_6_s(&ffmpeg, &video);
        let marcas = vec![clique(5000)];
        crate::marcas::gravar(&pasta.path().join("marcas.jsonl"), &marcas).unwrap();
        std::fs::write(pasta.path().join("roteiro.md"), "# antigo\n").unwrap();
        let antes = std::fs::read(&video).unwrap();
        let duracao = cortar(&ffmpeg, pasta.path(), 2000, 4000, &|| false).unwrap();
        assert!((3600..=4400).contains(&duracao));
        let lidas = crate::marcas::ler(&pasta.path().join("marcas.jsonl")).unwrap();
        assert_eq!(lidas.len(), 1);
        assert_eq!(lidas[0].em_ms(), 3000);
        assert!(!pasta.path().join("roteiro.md").exists());
        assert_ne!(std::fs::read(&video).unwrap(), antes);
    }

    #[test]
    fn corte_invalido_deixa_original_intacto() {
        let ffmpeg = crate::midia::achar_ffmpeg();
        if Command::new(&ffmpeg).arg("-version").output().is_err() {
            eprintln!("sem ffmpeg: pulando teste de corte");
            return;
        }
        let pasta = tempfile::tempdir().unwrap();
        let video = pasta.path().join("gravacao.mkv");
        video_de_6_s(&ffmpeg, &video);
        let antes = std::fs::read(&video).unwrap();
        let erro = cortar(&ffmpeg, pasta.path(), 4000, 2000, &|| false);
        assert!(erro.is_err());
        assert_eq!(std::fs::read(&video).unwrap(), antes);
    }
}
