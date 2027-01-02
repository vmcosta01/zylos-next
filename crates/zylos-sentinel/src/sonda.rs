//! Uso de processador e memória do computador em Windows, Linux e macOS (F100.1).
//!
//! A leitura antiga (`/proc`) só existia no Linux: no Windows as duas medidas vinham vazias e
//! as regras delas nunca disparavam.

use std::time::Instant;

use sysinfo::System;

use crate::metrics::SystemProbe;

/// Lê o computador com `sysinfo`.
#[derive(Debug, Default)]
pub struct SondaDoSistema {
    sistema: System,
    ultima_cpu: Option<Instant>,
}

impl SystemProbe for SondaDoSistema {
    fn cpu_percent(&mut self) -> Option<f64> {
        if self
            .ultima_cpu
            .is_some_and(|u| u.elapsed() < sysinfo::MINIMUM_CPU_UPDATE_INTERVAL)
        {
            return None;
        }
        self.sistema.refresh_cpu_usage();
        // O uso sai da diferença entre duas leituras: a primeira só marca o ponto de partida.
        self.ultima_cpu.replace(Instant::now())?;
        let uso = f64::from(self.sistema.global_cpu_usage());
        uso.is_finite().then(|| uso.clamp(0.0, 100.0))
    }

    fn memory_percent(&mut self) -> Option<f64> {
        self.sistema.refresh_memory();
        porcento_usado(self.sistema.total_memory(), self.sistema.available_memory())
    }
}

fn porcento_usado(total: u64, disponivel: u64) -> Option<f64> {
    (total > 0).then(|| total.saturating_sub(disponivel) as f64 / total as f64 * 100.0)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;

    #[test]
    fn porcento_usado_nos_limites() {
        assert_eq!(porcento_usado(0, 0), None);
        assert_eq!(porcento_usado(100, 50), Some(50.0));
        assert_eq!(porcento_usado(100, 150), Some(0.0));
    }

    /// Roda também no CI do Windows, onde a leitura antiga vinha vazia.
    #[test]
    fn le_o_computador_de_verdade() {
        let mut s = SondaDoSistema::default();
        assert_eq!(s.cpu_percent(), None);
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL + Duration::from_millis(50));
        for v in [s.cpu_percent(), s.memory_percent()] {
            assert!(v.is_some_and(|v| (0.0..=100.0).contains(&v)), "{v:?}");
        }
    }
}
