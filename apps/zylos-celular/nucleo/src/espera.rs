//! Espera com teto para reconexões: 1 s, 2 s, 4 s, ... até 60 s, depois fica em 60 s.
//! O canal e o vigia usam a mesma.

use std::time::Duration;

pub const MIN_ESPERA: Duration = Duration::from_secs(1);
pub const MAX_ESPERA: Duration = Duration::from_secs(60);

/// Por que uma conexão com o PC terminou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FimCanal {
    /// O app mandou parar.
    Parado,
    /// O PC não conhece mais este aparelho.
    Desconectado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Espera {
    atual: Duration,
}

impl Espera {
    pub fn nova() -> Self {
        Self { atual: MIN_ESPERA }
    }

    /// Começa por outro valor (testes com tempo curto).
    #[cfg(test)]
    pub fn de(atual: Duration) -> Self {
        Self { atual }
    }

    /// Espera atual e já avança para a próxima (dobra, com teto).
    pub fn proxima(&mut self) -> Duration {
        let d = self.atual;
        self.atual = self.atual.saturating_mul(2).min(MAX_ESPERA);
        d
    }

    /// Voltou a conectar: volta ao mínimo.
    pub fn reiniciar(&mut self) {
        self.atual = MIN_ESPERA;
    }
}

impl Default for Espera {
    fn default() -> Self {
        Self::nova()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dobra_ate_o_teto_e_fica() {
        let mut e = Espera::nova();
        let mut vistos = Vec::new();
        for _ in 0..10 {
            vistos.push(e.proxima().as_secs());
        }
        assert_eq!(vistos, vec![1, 2, 4, 8, 16, 32, 60, 60, 60, 60]);
    }

    #[test]
    fn reiniciar_volta_ao_minimo() {
        let mut e = Espera::nova();
        let _ = e.proxima();
        let _ = e.proxima();
        e.reiniciar();
        assert_eq!(e.proxima(), Duration::from_secs(1));
    }
}
