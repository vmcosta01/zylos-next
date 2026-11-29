//! Cliente HTTP da CLI: todo pedido ao gateway leva o token, quando há um.
//!
//! O token vem de `--token` ou de `ZYLOS_TOKEN` (o `access_token` de `POST /api/v1/auth/login`).
//! Sem token, a CLI fala com o gateway no modo local (sem `ZYLOS_AUTH_SECRET`).

use std::sync::OnceLock;
use std::time::Duration;

use anyhow::Result;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};

static TOKEN: OnceLock<Option<String>> = OnceLock::new();

/// Guarda o token para todos os clientes criados depois. Só a primeira chamada vale.
pub fn definir_token(token: Option<String>) {
    let t = token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    let _ = TOKEN.set(t);
}

fn cabecalhos() -> Result<HeaderMap> {
    let mut h = HeaderMap::new();
    if let Some(Some(t)) = TOKEN.get() {
        let mut v = HeaderValue::from_str(&format!("Bearer {t}"))
            .map_err(|_| anyhow::anyhow!("o token tem caracteres inválidos"))?;
        v.set_sensitive(true);
        h.insert(AUTHORIZATION, v);
    }
    Ok(h)
}

/// Cliente com o tempo-limite pedido e o token (se houver).
pub fn cliente(tempo: Duration) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(tempo)
        .default_headers(cabecalhos()?)
        .build()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_vira_cabecalho_sensivel() {
        definir_token(Some("  abc.def  ".into()));
        let h = cabecalhos().unwrap();
        let v = h.get(AUTHORIZATION).unwrap();
        assert_eq!(v.to_str().unwrap(), "Bearer abc.def");
        assert!(v.is_sensitive());
    }
}
