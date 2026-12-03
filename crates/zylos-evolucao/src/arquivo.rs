//! Leitura e escrita atômica dos arquivos de estado (JSON).

use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::erro::{ErroEvolucao, Resultado};

/// Lê um JSON; `None` se o arquivo não existe.
pub(crate) fn ler_json<T: DeserializeOwned>(caminho: &Path) -> Resultado<Option<T>> {
    match std::fs::read(caminho) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|e| ErroEvolucao::json(caminho, e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(ErroEvolucao::io(caminho, e)),
    }
}

/// Grava num temporário ao lado e renomeia: quem lê nunca vê meio arquivo.
pub(crate) fn gravar_json<T: Serialize>(caminho: &Path, valor: &T) -> Resultado<()> {
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai).map_err(|e| ErroEvolucao::io(pai, e))?;
    }
    let texto = serde_json::to_vec_pretty(valor).map_err(|e| ErroEvolucao::json(caminho, e))?;
    let tmp = caminho.with_extension("json.tmp");
    std::fs::write(&tmp, texto).map_err(|e| ErroEvolucao::io(&tmp, e))?;
    std::fs::rename(&tmp, caminho).map_err(|e| ErroEvolucao::io(caminho, e))
}
