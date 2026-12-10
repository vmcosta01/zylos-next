//! Limite de mensagens por segundo dos canais (janela fixa de 1 s).

use super::ChannelError;

/// Conta os envios na janela de um segundo e recusa o que passar de `max_rps`.
pub(crate) struct RateLimiter {
    provider: &'static str,
    max_rps: u32,
    sent_in_window: u32,
    window_start: i64,
}

impl RateLimiter {
    pub(crate) fn new(provider: &'static str, max_rps: u32) -> Self {
        Self {
            provider,
            max_rps,
            sent_in_window: 0,
            window_start: chrono::Utc::now().timestamp(),
        }
    }

    pub(crate) fn check(&mut self) -> Result<(), ChannelError> {
        let now = chrono::Utc::now().timestamp();
        if now - self.window_start >= 1 {
            self.sent_in_window = 0;
            self.window_start = now;
        }
        if self.sent_in_window >= self.max_rps {
            return Err(ChannelError::RateLimited {
                provider: self.provider.to_string(),
                retry_after: 1,
            });
        }
        self.sent_in_window += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recusa_acima_do_limite_com_o_provedor() {
        let mut limiter = RateLimiter::new("wechat", 2);
        assert!(limiter.check().is_ok());
        assert!(limiter.check().is_ok());
        match limiter.check() {
            Err(ChannelError::RateLimited { provider, .. }) => assert_eq!(provider, "wechat"),
            outro => panic!("{outro:?}"),
        }
    }
}
