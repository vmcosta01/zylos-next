//! Limite de bytes gravados por dia no SSD.
//!
//! Um SSD aguenta uma quantidade limitada de gravação. A conta do dia fica num arquivo,
//! então fechar e abrir o motor não a zera.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::foto::{gravar_atomico, ErroFoto};

/// O dia de hoje (UTC), contado desde 1970.
pub(crate) fn hoje() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// Quanto já foi gravado no dia, e o limite.
pub(crate) struct GravadoNoDia {
    arquivo: PathBuf,
    limite: u64,
    dia: u64,
    bytes: u64,
}

impl GravadoNoDia {
    /// Retoma a conta de `arquivo`; sem ele, começa do zero.
    pub(crate) fn abrir(arquivo: PathBuf, limite: u64) -> Self {
        let (dia, bytes) = fs::read_to_string(&arquivo)
            .ok()
            .and_then(|texto| {
                let (dia, bytes) = texto.split_once(' ')?;
                Some((dia.parse().ok()?, bytes.parse().ok()?))
            })
            .unwrap_or((0, 0));
        Self {
            arquivo,
            limite,
            dia,
            bytes,
        }
    }

    /// Bytes gravados no dia `hoje`. Se o relógio voltou, a conta continua.
    pub(crate) fn bytes(&self, hoje: u64) -> u64 {
        if hoje <= self.dia {
            self.bytes
        } else {
            0
        }
    }

    /// Conta `bytes` antes de gravá-los, ou recusa se passariam do limite do dia.
    pub(crate) fn reservar(&mut self, bytes: u64, hoje: u64) -> Result<(), ErroFoto> {
        let gravados = self.bytes(hoje);
        let total = gravados.saturating_add(bytes);
        if total > self.limite {
            return Err(ErroFoto::LimiteDoDia {
                gravados,
                bytes,
                limite: self.limite,
            });
        }
        gravar_atomico(&self.arquivo, format!("{hoje} {total}").as_bytes())?;
        (self.dia, self.bytes) = (hoje, total);
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limite_vale_no_dia_inteiro_e_sobrevive_a_reabrir() {
        let arquivo =
            std::env::temp_dir().join(format!("zylos-gravado-no-dia-{}", std::process::id()));
        let _ = fs::remove_file(&arquivo);
        let mut conta = GravadoNoDia::abrir(arquivo.clone(), 100);
        conta.reservar(60, 7).unwrap();
        assert!(matches!(
            conta.reservar(41, 7),
            Err(ErroFoto::LimiteDoDia {
                gravados: 60,
                bytes: 41,
                limite: 100
            })
        ));

        let mut conta = GravadoNoDia::abrir(arquivo.clone(), 100);
        assert_eq!(conta.bytes(7), 60);
        conta.reservar(40, 7).unwrap();
        // O relógio que volta não zera a conta; no dia seguinte ela recomeça.
        assert_eq!(conta.bytes(6), 100);
        assert_eq!(conta.bytes(8), 0);
        conta.reservar(100, 8).unwrap();
        fs::remove_file(&arquivo).unwrap();
    }
}
