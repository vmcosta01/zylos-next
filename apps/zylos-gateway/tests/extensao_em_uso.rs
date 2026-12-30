//! Reinstalar a extensão no Windows com um arquivo dela, ou a pasta, aberto por outro programa.
//! Fica aqui, e não junto da ponte, porque o CI do Windows testa este pacote.
#![cfg(windows)]

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;

use zylos_extensao_ponte::instalar::{instalar, Pacote, Registro};
use zylos_extensao_ponte::integridade::{conferir, Conferencia};
use zylos_extensao_ponte::repasse::Pastas;

struct SemRegistro;

impl Registro for SemRegistro {
    fn por(&self, _: &Path) -> io::Result<()> {
        Ok(())
    }

    fn tirar(&self) -> io::Result<()> {
        Ok(())
    }
}

fn pacote(raiz: &Path, versao: &str, arquivos: &[&str]) -> Pacote {
    fs::create_dir_all(raiz.join(versao).join("extensao")).unwrap();
    let pacote = Pacote::ao_lado_de(&raiz.join(versao));
    for nome in arquivos {
        fs::write(pacote.arquivos.join(nome), versao).unwrap();
    }
    fs::write(&pacote.programa, versao).unwrap();
    pacote
}

/// Abre para ler e não deixa apagar nem trocar de lugar.
fn segurar(caminho: &Path) -> File {
    const LER_E_ESCREVER: u32 = 3;
    const ACEITA_PASTA: u32 = 0x0200_0000;
    OpenOptions::new()
        .read(true)
        .share_mode(LER_E_ESCREVER)
        .custom_flags(ACEITA_PASTA)
        .open(caminho)
        .unwrap()
}

/// Reinstala por cima, com `preso` aberto por `quanto`, ou até o fim.
fn reinstala_com(preso: &str, quanto: Option<Duration>) {
    let raiz = tempfile::tempdir().unwrap();
    let pastas = Pastas::em(raiz.path().join("dados"));
    let v1 = pacote(
        raiz.path(),
        "v1",
        &["fundo.js", "manifest.json", "velho.js"],
    );
    let v2 = pacote(raiz.path(), "v2", &["fundo.js", "manifest.json"]);
    instalar(&v1, &pastas, &SemRegistro).unwrap();
    let mut aberto = Some(segurar(&pastas.arquivos.join(preso)));
    let quem_solta = quanto.map(|quanto| {
        let aberto = aberto.take();
        std::thread::spawn(move || {
            std::thread::sleep(quanto);
            drop(aberto);
        })
    });
    instalar(&v2, &pastas, &SemRegistro).unwrap();
    let igual = conferir(&pastas.arquivos, &pastas.registro).unwrap();
    assert_eq!(igual, Conferencia::Igual);
    assert!(!v2.e_outra_versao(&pastas).unwrap());
    if let Some(quem_solta) = quem_solta {
        quem_solta.join().unwrap();
    }
}

#[test]
fn arquivo_solto_logo_depois() {
    reinstala_com("fundo.js", Some(Duration::from_millis(500)));
}

#[test]
fn arquivo_que_ninguem_solta() {
    reinstala_com("fundo.js", None);
}

#[test]
fn pasta_que_ninguem_solta() {
    reinstala_com("", None);
}
