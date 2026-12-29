//! No lugar do `web-time` (ver `../wasm-bindgen`): no wasm ele lê o relógio do navegador. Aqui o
//! relógio está parado; as peças só medem a própria demora com ele.

pub use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(Duration);

impl Instant {
    // peça solta: quem chama são as peças da storytold, que não estão neste repositório
    pub fn now() -> Instant {
        Instant(Duration::ZERO)
    }

    // peça solta: quem chama são as peças da storytold, que não estão neste repositório
    pub fn elapsed(&self) -> Duration {
        Duration::ZERO
    }

    pub fn duration_since(&self, antes: Instant) -> Duration {
        self.0.saturating_sub(antes.0)
    }

    // peça solta: quem chama são as peças da storytold, que não estão neste repositório
    pub fn saturating_duration_since(&self, antes: Instant) -> Duration {
        self.duration_since(antes)
    }

    pub fn checked_add(&self, d: Duration) -> Option<Instant> {
        self.0.checked_add(d).map(Instant)
    }
}

impl std::ops::Add<Duration> for Instant {
    type Output = Instant;

    fn add(self, d: Duration) -> Instant {
        Instant(self.0.saturating_add(d))
    }
}

impl std::ops::Sub<Instant> for Instant {
    type Output = Duration;

    fn sub(self, antes: Instant) -> Duration {
        self.duration_since(antes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemTime(Duration);

pub const UNIX_EPOCH: SystemTime = SystemTime(Duration::ZERO);

#[derive(Clone, Debug)]
pub struct SystemTimeError;

impl std::fmt::Display for SystemTimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("data anterior")
    }
}

impl std::error::Error for SystemTimeError {}

impl SystemTime {
    pub const UNIX_EPOCH: SystemTime = UNIX_EPOCH;

    // peça solta: quem chama são as peças da storytold, que não estão neste repositório
    pub fn now() -> SystemTime {
        UNIX_EPOCH
    }

    pub fn duration_since(&self, antes: SystemTime) -> Result<Duration, SystemTimeError> {
        self.0.checked_sub(antes.0).ok_or(SystemTimeError)
    }
}
