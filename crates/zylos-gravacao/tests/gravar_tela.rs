//! Grava uma tela de mentira (Xvfb), nunca a de quem roda o teste.
#![cfg(target_os = "linux")]

use std::cell::Cell;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use zylos_gravacao::capturar::{gravar, Opcoes, Ordem};
use zylos_gravacao::midia::faixas;

const GRAVAR: Duration = Duration::from_secs(2);
const PAUSA: Duration = Duration::from_secs(5);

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
        ignorar_janela: None,
    };
    let inicio = Instant::now();
    // Cada pedaço dura 2 s contados do arquivo, e não do pedido: numa máquina carregada, o
    // ffmpeg demora a abrir a tela.
    let gravou = |n: u32, desde: &Cell<Option<Instant>>| {
        if desde.get().is_none() && pasta.path().join(format!("trecho-00{n}.mkv")).exists() {
            desde.set(Some(Instant::now()));
        }
        desde.get().is_some_and(|d| d.elapsed() >= GRAVAR)
    };
    let (primeiro, segundo) = (Cell::new(None), Cell::new(None));
    let pausa: Cell<Option<Instant>> = Cell::new(None);
    let ordem = || {
        if inicio.elapsed() > Duration::from_secs(120) {
            return Ordem::Parar;
        }
        let Some(pausou) = pausa.get() else {
            if gravou(1, &primeiro) {
                pausa.set(Some(Instant::now()));
            }
            return Ordem::Gravar;
        };
        if pausou.elapsed() < PAUSA {
            Ordem::Pausar
        } else if gravou(2, &segundo) {
            Ordem::Parar
        } else {
            Ordem::Gravar
        }
    };
    let cliques = gravar(&opcoes, &ordem).unwrap();
    let levou = inicio.elapsed();

    assert_eq!(cliques, 0);
    let video = pasta.path().join("gravacao.mkv");
    assert!(faixas(&ffmpeg, &video).unwrap().video);
    assert!(pasta.path().join("marcas.jsonl").exists());
    let duracao = zylos_gravacao::midia::duracao(&ffmpeg, &video).unwrap();
    let sem_a_pausa = (levou - PAUSA).as_millis() as u64;
    assert!(
        (2500..=sem_a_pausa).contains(&duracao),
        "duração {duracao} ms fora de 2,5 s a {sem_a_pausa} ms"
    );
    let sobrou = std::fs::read_dir(pasta.path())
        .unwrap()
        .filter_map(Result::ok)
        .any(|e| e.file_name().to_string_lossy().starts_with("trecho-"));
    assert!(!sobrou, "sobrou trecho-*.mkv na pasta");
}
