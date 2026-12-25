//! Arquivos de estado que não podem se perder numa queda: boletim, caderno, freio e troca.

use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Serialize;

/// Grava num temporário ao lado e renomeia por cima: ou fica o texto velho, ou o novo inteiro.
pub(crate) fn gravar_atomico(caminho: &Path, texto: &str) -> Result<(), String> {
    let mut temporario = caminho.as_os_str().to_os_string();
    temporario.push(".tmp");
    File::create(&temporario)
        .and_then(|mut arquivo| {
            arquivo.write_all(texto.as_bytes())?;
            arquivo.sync_all()
        })
        .and_then(|()| std::fs::rename(&temporario, caminho))
        .and_then(|()| firmar_pasta(caminho))
        .map_err(|e| format!("não consegui gravar {}: {e}", caminho.display()))
}

/// No Linux, a troca de nome só resiste a uma queda de energia depois de gravar a pasta.
#[cfg(unix)]
fn firmar_pasta(caminho: &Path) -> std::io::Result<()> {
    let pasta = caminho.parent().filter(|p| !p.as_os_str().is_empty());
    File::open(pasta.unwrap_or(Path::new(".")))?.sync_all()
}

#[cfg(not(unix))]
fn firmar_pasta(_caminho: &Path) -> std::io::Result<()> {
    Ok(())
}

pub(crate) fn gravar_json<T: Serialize>(caminho: &Path, valor: &T) -> Result<(), String> {
    let texto = serde_json::to_string_pretty(valor)
        .map_err(|e| format!("não consegui montar {}: {e}", caminho.display()))?;
    gravar_atomico(caminho, &texto)
}

/// Arquivo que não existe é o começo de tudo; arquivo estragado é erro, nunca "vazio".
pub(crate) fn ler_json<T: DeserializeOwned + Default>(caminho: &Path) -> Result<T, String> {
    match std::fs::read_to_string(caminho) {
        Ok(texto) => serde_json::from_str(&texto)
            .map_err(|e| format!("JSON inválido em {}: {e}", caminho.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(format!("não consegui ler {}: {e}", caminho.display())),
    }
}
