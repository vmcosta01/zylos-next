//! Grava uma tela de mentira (Xvfb), nunca a de quem roda o teste.
#![cfg(target_os = "linux")]

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use zylos_gravacao::capturar::{gravar, Opcoes};
use zylos_gravacao::midia::faixas;

struct Tela(Child);

impl Drop for Tela {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn grava_a_tela_e_para_quando_pedem() {
    let ffmpeg = std::path::PathBuf::from("ffmpeg");
    let numero = format!(":{}", 200 + std::process::id() % 5000);
    let tela = Command::new("Xvfb")
        .args([&numero, "-screen", "0", "321x241x24", "-nolisten", "tcp"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let tem_ffmpeg = Command::new(&ffmpeg)
        .arg("-version")
        .stdout(Stdio::null())
        .status()
        .is_ok();
    let Ok(tela) = tela else {
        eprintln!("sem Xvfb nesta máquina: teste pulado");
        return;
    };
    let _tela = Tela(tela);
    if !tem_ffmpeg {
        eprintln!("sem ffmpeg nesta máquina: teste pulado");
        return;
    }
    let porta = format!("/tmp/.X11-unix/X{}", &numero[1..]);
    let limite = Instant::now() + Duration::from_secs(10);
    while !std::path::Path::new(&porta).exists() && Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(50));
    }
    // Só este teste vive neste executável, então mudar a variável não atrapalha outro.
    std::env::set_var("DISPLAY", &numero);

    let pasta = tempfile::tempdir().unwrap();
    let opcoes = Opcoes {
        ffmpeg: ffmpeg.clone(),
        pasta: pasta.path().to_path_buf(),
        microfone: None,
    };
    let inicio = Instant::now();
    let cliques = gravar(&opcoes, &|| inicio.elapsed() > Duration::from_secs(3)).unwrap();

    assert_eq!(cliques, 0);
    let video = pasta.path().join("gravacao.mkv");
    assert!(faixas(&ffmpeg, &video).unwrap().video);
    assert!(pasta.path().join("marcas.jsonl").exists());
}
