//! O registro da ponte que já existe no Windows. Ele é um só por pessoa, e não por perfil do
//! navegador: a suíte grava o dela por cima e, no fim, devolve o que estava lá.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::Result;

const CHAVES: [&str; 2] = [
    r"HKCU\Software\Google\Chrome\NativeMessagingHosts\com.zylos.ponte",
    r"HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.zylos.ponte",
];

/// Devolve tudo ao sair de cena, também quando um teste falha.
pub struct Guardado {
    pasta: tempfile::TempDir,
}

impl Guardado {
    pub fn novo() -> Result<Self> {
        let guardado = Self {
            pasta: tempfile::tempdir()?,
        };
        for (n, chave) in CHAVES.iter().enumerate() {
            // Sem a chave, não sai arquivo, e no fim não há o que devolver.
            reg(&["export", chave, &guardado.copia(n).to_string_lossy(), "/y"]);
        }
        Ok(guardado)
    }

    fn copia(&self, n: usize) -> PathBuf {
        self.pasta.path().join(format!("{n}.reg"))
    }
}

impl Drop for Guardado {
    fn drop(&mut self) {
        for (n, chave) in CHAVES.iter().enumerate() {
            reg(&["delete", chave, "/f"]);
            let copia = self.copia(n);
            if copia.is_file() && !reg(&["import", &copia.to_string_lossy()]) {
                eprintln!("não devolvi o registro da ponte: reinstale a extensão nas Preferências");
            }
        }
    }
}

fn reg(argumentos: &[&str]) -> bool {
    Command::new("reg.exe")
        .args(argumentos)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
