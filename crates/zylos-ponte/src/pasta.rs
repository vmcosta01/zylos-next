//! Onde cada ponte guarda o que sabe: `<dados>/pontes/<tenant>/<ponte>/`.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{de::DeserializeOwned, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum ErroPasta {
    #[error("nome inválido: {0:?} (use letras minúsculas, números, _ e -, até 40)")]
    Nome(String),
    #[error("a ponte guardou um arquivo que não dá para ler ({arquivo}): {motivo}")]
    Corrompido { arquivo: String, motivo: String },
    #[error("falha ao guardar os dados da ponte: {0}")]
    Io(#[from] std::io::Error),
}

/// A pasta de uma ponte. O nome é conferido, então nunca sai da raiz.
#[derive(Debug, Clone)]
pub struct Pasta(PathBuf);

fn nome_ok(n: &str) -> bool {
    (1..=40).contains(&n.len())
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

impl Pasta {
    /// Não cria nada no disco.
    pub fn nova(raiz: &Path, tenant: &str, ponte: &str) -> Result<Self, ErroPasta> {
        if !nome_ok(ponte) {
            return Err(ErroPasta::Nome(ponte.into()));
        }
        // O tenant vem do gateway e pode ter outros caracteres: vira hexadecimal quando precisa.
        let t = if nome_ok(tenant) {
            tenant.to_string()
        } else {
            format!("x{}", hex::encode(tenant))
        };
        Ok(Self(raiz.join(t).join(ponte)))
    }

    pub fn caminho(&self) -> &Path {
        &self.0
    }

    /// `None` = ainda não existe. Arquivo ilegível é erro, nunca "não existe".
    pub fn ler<T: DeserializeOwned>(&self, arquivo: &str) -> Result<Option<T>, ErroPasta> {
        let bytes = match std::fs::read(self.0.join(arquivo)) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| ErroPasta::Corrompido {
                arquivo: arquivo.into(),
                motivo: e.to_string(),
            })
    }

    pub fn gravar<T: Serialize>(&self, arquivo: &str, v: &T) -> Result<(), ErroPasta> {
        let t = serde_json::to_vec_pretty(v).map_err(std::io::Error::from)?;
        self.gravar_bytes(arquivo, &t)
    }

    /// Grava num temporário e troca: uma queda no meio deixa o arquivo antigo inteiro.
    pub fn gravar_bytes(&self, arquivo: &str, t: &[u8]) -> Result<(), ErroPasta> {
        std::fs::create_dir_all(&self.0)?;
        // O temporário nasce legível só pelo dono (0600 no Unix).
        let mut f = tempfile::NamedTempFile::new_in(&self.0)?;
        f.write_all(t)?;
        f.as_file().sync_all()?;
        f.persist(self.0.join(arquivo)).map_err(|e| e.error)?;
        Ok(())
    }

    pub fn apagar(&self, arquivo: &str) -> Result<(), ErroPasta> {
        match std::fs::remove_file(self.0.join(arquivo)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_nao_sai_da_raiz_e_corrompido_nao_vira_ausente() {
        let d = tempfile::tempdir().unwrap();
        for ruim in ["..", "a/b", "", "A", "a\\b"] {
            assert!(Pasta::nova(d.path(), "local", ruim).is_err(), "{ruim}");
        }
        let p = Pasta::nova(d.path(), "../fora", "clinica").unwrap();
        assert!(p.caminho().starts_with(d.path()) && !p.caminho().to_string_lossy().contains(".."));
        assert!(p.ler::<u32>("a.json").unwrap().is_none());
        p.gravar("a.json", &7u32).unwrap();
        assert_eq!(p.ler::<u32>("a.json").unwrap(), Some(7));
        p.gravar_bytes("a.json", b"{").unwrap();
        assert!(matches!(
            p.ler::<u32>("a.json"),
            Err(ErroPasta::Corrompido { .. })
        ));
    }
}
