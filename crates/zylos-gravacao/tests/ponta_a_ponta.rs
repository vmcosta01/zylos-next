//! Do arquivo gravado ao roteiro, com o ffmpeg de verdade e um whisper.cpp de mentira, que escreve
//! o mesmo JSON. Sem ffmpeg na máquina, os testes avisam e passam.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use zylos_gravacao::marcas;
use zylos_gravacao::midia::Programas;
use zylos_gravacao::processar::{processar, Ouvinte, Pedido};
use zylos_gravacao::roteiro::Marca;

const FALA: &str = r#"{"transcription":[
{"offsets":{"from":0,"to":1500},"text":" Abro a planilha de teste.","tokens":[{"text":" Abro","p":0.98,"id":1}]},
{"offsets":{"from":5000,"to":6500},"text":" Clico em salvar.","tokens":[{"text":" Clico","p":0.97,"id":2}]}
]}"#;

fn ffmpeg(args: &[&str], saida: &Path) -> bool {
    let feito = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y"])
        .args(args)
        .arg(saida)
        .status();
    match feito {
        Ok(status) => {
            assert!(status.success(), "o ffmpeg não montou a mídia de teste");
            true
        }
        Err(_) => {
            eprintln!("sem ffmpeg nesta máquina: teste pulado");
            false
        }
    }
}

fn programas(pasta: &Path) -> Programas {
    let whisper = pasta.join("whisper-cli");
    let roteiro = format!(
        "#!/bin/sh\nwhile [ $# -gt 0 ]; do\n  case \"$1\" in\n    -f) test -s \"$2\" || exit 3; shift;;\n    -of) saida=\"$2\"; shift;;\n  esac\n  shift\ndone\ncat > \"$saida.json\" <<'FIM'\n{FALA}\nFIM\n"
    );
    std::fs::write(&whisper, roteiro).unwrap();
    std::fs::set_permissions(&whisper, std::fs::Permissions::from_mode(0o755)).unwrap();
    Programas {
        ffmpeg: PathBuf::from("ffmpeg"),
        whisper,
        modelo: PathBuf::from("modelo-de-teste"),
    }
}

#[test]
fn pasta_gravada_vira_roteiro_com_fala_cliques_e_fotos() {
    let pasta = tempfile::tempdir().unwrap();
    let gravacao = pasta.path().join("gravacao");
    std::fs::create_dir(&gravacao).unwrap();
    let fontes = [
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=5:duration=8",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=300:duration=8",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-c:a",
        "aac",
    ];
    if !ffmpeg(&fontes, &gravacao.join("gravacao.mkv")) {
        return;
    }
    let clique = Marca::Clique {
        em_ms: 5400,
        x: 40,
        y: 60,
        alvo: Some("Planilha de teste".to_string()),
    };
    marcas::gravar(&gravacao.join("marcas.jsonl"), &[clique]).unwrap();
    let saida = pasta.path().join("saida");

    let pedido = Pedido {
        entrada: &gravacao,
        saida: &saida,
        titulo: "Salvar a planilha",
    };
    let feito = processar(&pedido, &Ouvinte::Whisper(programas(pasta.path())), &|| {
        false
    })
    .unwrap();

    assert_eq!((feito.passos, feito.fotos, feito.duvidosos), (2, 2, 0));
    let texto = std::fs::read_to_string(&feito.arquivo).unwrap();
    assert_eq!(texto, feito.roteiro);
    let segundo = texto.find("## Passo 2").unwrap();
    assert!(texto.find("Abro a planilha").unwrap() < segundo);
    assert!(texto.find("Clico em salvar").unwrap() > segundo);
    assert!(
        texto.find("Planilha de teste").unwrap() > segundo,
        "{texto}"
    );
    for foto in ["fotos/foto-001.png", "fotos/foto-002.png"] {
        assert!(texto.contains(foto), "{texto}");
        assert!(saida.join(foto).metadata().unwrap().len() > 0);
    }

    // Rodar de novo na mesma pasta não apaga o roteiro que a pessoa pode ter corrigido.
    processar(&pedido, &Ouvinte::Whisper(programas(pasta.path())), &|| {
        false
    })
    .unwrap_err();
}

#[test]
fn so_audio_vira_roteiro_sem_fotos() {
    let pasta = tempfile::tempdir().unwrap();
    let audio = pasta.path().join("fala.wav");
    if !ffmpeg(&["-f", "lavfi", "-i", "sine=duration=7"], &audio) {
        return;
    }
    let pedido = Pedido {
        entrada: &audio,
        saida: &pasta.path().join("saida"),
        titulo: "Só voz",
    };
    let feito = processar(&pedido, &Ouvinte::Whisper(programas(pasta.path())), &|| {
        false
    })
    .unwrap();
    assert_eq!((feito.passos, feito.fotos), (2, 0));
}

#[test]
fn video_mudo_nao_chama_o_whisper() {
    let pasta = tempfile::tempdir().unwrap();
    let video = pasta.path().join("mudo.mkv");
    let fonte = ["-f", "lavfi", "-i", "testsrc=size=64x64:rate=5:duration=1"];
    if !ffmpeg(&fonte, &video) {
        return;
    }
    let mut programas = programas(pasta.path());
    programas.whisper = PathBuf::from("whisper-que-nao-existe");
    let pedido = Pedido {
        entrada: &video,
        saida: &pasta.path().join("saida"),
        titulo: "Mudo",
    };
    assert_eq!(
        processar(&pedido, &Ouvinte::Whisper(programas), &|| false)
            .unwrap()
            .passos,
        0
    );
}
