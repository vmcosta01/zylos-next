//! Tempo controlado para o zylos (F62.1 e F62.4).
//!
//! - **Dois relógios.** [`Relogio::acordado`] não anda enquanto o computador dorme;
//!   [`Relogio::total`] anda também no sono. A diferença diz quanto o PC dormiu, e o
//!   [vigia de travamento](vigia) desconta esse tempo: notebook fechado não é travamento.
//! - **Relógio falso.** [`RelogioFalso`] só anda quando o teste manda (`avancar`, `dormir`).
//! - **Sementes.** [`semente::para_cada`] roda um teste com sementes em sequência e, se uma
//!   falhar, diz como repetir só ela (`ZYLOS_SEED=<n> ITERATIONS=1`). Regra (F62.1): teste
//!   instável se reproduz pela semente antes de corrigir; nunca se aumenta repetição para
//!   esconder falha.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

pub mod semente;
pub mod vigia;

/// Os dois relógios lidos juntos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leitura {
    /// Tempo com o computador acordado.
    pub acordado: Duration,
    /// Tempo total, contando o sono.
    pub total: Duration,
}

impl Leitura {
    /// Quanto o computador dormiu entre `antes` e esta leitura (nunca negativo).
    pub fn dormido_desde(&self, antes: Leitura) -> Duration {
        let total = self.total.saturating_sub(antes.total);
        total.saturating_sub(self.acordado.saturating_sub(antes.acordado))
    }
}

/// Fonte de tempo monotônica com os dois relógios, a partir de uma origem qualquer.
pub trait Relogio: Send + Sync {
    /// Não anda enquanto o computador dorme.
    fn acordado(&self) -> Duration;
    /// Anda também durante o sono.
    fn total(&self) -> Duration;
    /// Lê os dois de uma vez.
    fn ler(&self) -> Leitura {
        Leitura {
            acordado: self.acordado(),
            total: self.total(),
        }
    }
}

/// Os relógios do sistema operacional.
#[derive(Clone, Copy, Debug, Default)]
pub struct RelogioSistema;

impl Relogio for RelogioSistema {
    fn acordado(&self) -> Duration {
        plataforma::acordado()
    }
    fn total(&self) -> Duration {
        plataforma::total()
    }
}

#[cfg(unix)]
mod plataforma {
    use std::time::Duration;

    #[cfg(any(target_os = "linux", target_os = "android"))]
    const ACORDADO: libc::clockid_t = libc::CLOCK_MONOTONIC;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const TOTAL: libc::clockid_t = libc::CLOCK_BOOTTIME;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    const ACORDADO: libc::clockid_t = libc::CLOCK_UPTIME_RAW;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    const TOTAL: libc::clockid_t = libc::CLOCK_MONOTONIC_RAW;
    // Outros unix: sem relógio que conte o sono à parte; os dois ficam iguais.
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios"
    )))]
    const ACORDADO: libc::clockid_t = libc::CLOCK_MONOTONIC;
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios"
    )))]
    const TOTAL: libc::clockid_t = libc::CLOCK_MONOTONIC;

    #[allow(
        unsafe_code,
        reason = "clock_gettime da libc só escreve no timespec que passamos"
    )]
    fn ler(relogio: libc::clockid_t) -> Duration {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` é um timespec válido na pilha e o relógio existe nesta plataforma.
        let r = unsafe { libc::clock_gettime(relogio, &mut ts) };
        if r != 0 {
            return Duration::ZERO;
        }
        Duration::new(
            u64::try_from(ts.tv_sec).unwrap_or(0),
            u32::try_from(ts.tv_nsec).unwrap_or(0),
        )
    }

    pub fn acordado() -> Duration {
        ler(ACORDADO)
    }
    pub fn total() -> Duration {
        ler(TOTAL)
    }
}

#[cfg(windows)]
mod plataforma {
    use std::time::Duration;
    use windows_sys::Win32::System::WindowsProgramming::{
        QueryInterruptTime, QueryUnbiasedInterruptTime,
    };

    /// As duas contagens vêm em unidades de 100 ns.
    fn de_100ns(valor: u64) -> Duration {
        Duration::from_nanos(valor.saturating_mul(100))
    }

    #[allow(
        unsafe_code,
        reason = "QueryUnbiasedInterruptTime só escreve no u64 que passamos"
    )]
    pub fn acordado() -> Duration {
        let mut v = 0u64;
        // SAFETY: `v` é um u64 válido na pilha; a função só escreve nele.
        unsafe { QueryUnbiasedInterruptTime(&mut v) };
        de_100ns(v)
    }

    #[allow(
        unsafe_code,
        reason = "QueryInterruptTime só escreve no u64 que passamos"
    )]
    pub fn total() -> Duration {
        let mut v = 0u64;
        // SAFETY: `v` é um u64 válido na pilha; a função só escreve nele.
        unsafe { QueryInterruptTime(&mut v) };
        de_100ns(v)
    }
}

#[cfg(not(any(unix, windows)))]
mod plataforma {
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    // wasm e afins: não há como saber do sono; os dois relógios ficam iguais.
    fn desde_origem() -> Duration {
        static ORIGEM: OnceLock<Instant> = OnceLock::new();
        ORIGEM.get_or_init(Instant::now).elapsed()
    }
    pub fn acordado() -> Duration {
        desde_origem()
    }
    pub fn total() -> Duration {
        desde_origem()
    }
}

/// Relógio de teste: parado até o teste mandar andar. Cópias compartilham o mesmo tempo.
#[derive(Clone, Debug, Default)]
pub struct RelogioFalso {
    agora: Arc<Mutex<Leitura>>,
}

impl RelogioFalso {
    pub fn new() -> Self {
        Self::default()
    }

    /// O computador fica acordado por `d`: os dois relógios andam.
    pub fn avancar(&self, d: Duration) {
        let mut agora = self.agora.lock().unwrap_or_else(PoisonError::into_inner);
        agora.acordado += d;
        agora.total += d;
    }

    /// O computador dorme por `d`: só o relógio total anda.
    pub fn dormir(&self, d: Duration) {
        self.agora
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .total += d;
    }
}

impl Relogio for RelogioFalso {
    fn acordado(&self) -> Duration {
        self.ler().acordado
    }
    fn total(&self) -> Duration {
        self.ler().total
    }
    fn ler(&self) -> Leitura {
        *self.agora.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn falso_conta_o_sono_so_no_total() {
        let r = RelogioFalso::new();
        let antes = r.ler();
        r.avancar(Duration::from_secs(10));
        r.dormir(Duration::from_secs(5));
        r.avancar(Duration::from_secs(1));
        let depois = r.ler();
        assert_eq!(
            depois,
            Leitura {
                acordado: Duration::from_secs(11),
                total: Duration::from_secs(16)
            }
        );
        assert_eq!(depois.dormido_desde(antes), Duration::from_secs(5));
        assert_eq!(antes.dormido_desde(antes), Duration::ZERO);
    }

    #[test]
    fn copias_do_falso_andam_juntas() {
        let r = RelogioFalso::new();
        let copia = r.clone();
        r.avancar(Duration::from_millis(7));
        assert_eq!(copia.acordado(), Duration::from_millis(7));
    }

    #[test]
    fn sistema_anda_e_total_nunca_fica_atras() {
        let r = RelogioSistema;
        let a = r.ler();
        std::thread::sleep(Duration::from_millis(5));
        let b = r.ler();
        assert!(b.acordado > a.acordado);
        assert!(b.total >= a.total);
        // Com o PC acordado durante o teste, quase nada conta como sono.
        assert!(b.dormido_desde(a) < Duration::from_secs(1));
    }
}
