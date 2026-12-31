//! Tempo gasto em cada parte da passada, somado desde o início do processo.
//!
//! Serve para saber onde vai o tempo de cada palavra (especialistas, GDN,
//! atenção, mistura dos fluxos...) antes de decidir o que passar para a placa.
//! Custa duas leituras de relógio por parte e por camada.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Partes da passada que o cronômetro separa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parte {
    /// Fusão PLE (projeção e soma nos fluxos).
    Ple,
    /// Mistura de entrada e saída das hiperconexões.
    Fluxos,
    /// Camadas GDN: projeções, recorrência e saída.
    Gdn,
    /// Camadas de atenção (com o índice QSA).
    Atencao,
    /// MoE: roteador, compartilhado e especialistas.
    Moe,
    /// Cabeça: mistura final e logits.
    Cabeca,
}

/// Todas as partes, na ordem de [`somas`].
pub const PARTES: [Parte; 6] = [
    Parte::Ple,
    Parte::Fluxos,
    Parte::Gdn,
    Parte::Atencao,
    Parte::Moe,
    Parte::Cabeca,
];

static NANOS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

impl Parte {
    fn indice(self) -> usize {
        self as usize
    }

    /// Nome curto, para relatórios.
    pub fn nome(self) -> &'static str {
        match self {
            Parte::Ple => "ple",
            Parte::Fluxos => "fluxos",
            Parte::Gdn => "gdn",
            Parte::Atencao => "atencao",
            Parte::Moe => "moe",
            Parte::Cabeca => "cabeca",
        }
    }
}

/// Soma `nanos` à parte.
pub fn somar(parte: Parte, nanos: u64) {
    NANOS[parte.indice()].fetch_add(nanos, Ordering::Relaxed);
}

/// Roda `f` e soma o tempo dela à parte.
pub fn medir<T>(parte: Parte, f: impl FnOnce() -> T) -> T {
    let inicio = Instant::now();
    let saida = f();
    somar(parte, nanos_desde(inicio));
    saida
}

/// Nanossegundos desde `inicio`.
pub fn nanos_desde(inicio: Instant) -> u64 {
    u64::try_from(inicio.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Total de cada parte, em nanossegundos, na ordem de [`PARTES`].
pub fn somas() -> [u64; 6] {
    std::array::from_fn(|i| NANOS[i].load(Ordering::Relaxed))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn medir_soma_na_parte_certa() {
        let antes = somas();
        let v = medir(Parte::Cabeca, || {
            std::thread::sleep(std::time::Duration::from_millis(2));
            7
        });
        assert_eq!(v, 7);
        let depois = somas();
        assert!(depois[Parte::Cabeca.indice()] - antes[Parte::Cabeca.indice()] >= 2_000_000);
    }
}
