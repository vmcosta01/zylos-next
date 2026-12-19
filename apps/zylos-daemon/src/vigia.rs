//! 63.15 — Vigia do vigia, opcional.
//!
//! Com `ZYLOS_VIGIA_URL` configurada, o daemon manda um sinal de vida (um GET simples, como
//! os serviços de "dead man's switch" esperam) a cada `ZYLOS_VIGIA_SEGUNDOS` (padrão 300),
//! **só enquanto o gateway está saudável**. Se o daemon ou o gateway caem, o sinal para e o
//! serviço de fora avisa. Sem a variável, nada sai desta máquina. Falha ao enviar só vai
//! para o log: nunca para nem reinicia nada. O sinal não leva dado nenhum, só o endereço.

use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::sync::watch;
use tracing::{info, warn};

use crate::supervisor::{EstadoCompartilhado, EstadoSupervisor, Situacao};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigVigia {
    pub url: String,
    pub intervalo: Duration,
}

/// Lê do ambiente. `Ok(None)` = desligado (o padrão).
pub fn do_ambiente() -> Result<Option<ConfigVigia>, String> {
    let url = std::env::var("ZYLOS_VIGIA_URL").unwrap_or_default();
    let segundos = std::env::var("ZYLOS_VIGIA_SEGUNDOS").ok();
    configurar(url.trim(), segundos.as_deref())
}

fn configurar(url: &str, segundos: Option<&str>) -> Result<Option<ConfigVigia>, String> {
    if url.is_empty() {
        return Ok(None);
    }
    let local = ["http://127.0.0.1", "http://localhost", "http://[::1]"]
        .iter()
        .any(|p| {
            url.strip_prefix(p)
                .is_some_and(|r| r.is_empty() || r.starts_with([':', '/']))
        });
    if !url.starts_with("https://") && !local {
        return Err("ZYLOS_VIGIA_URL precisa ser https:// (ou http:// nesta máquina)".into());
    }
    let s = match segundos.map(str::trim).filter(|s| !s.is_empty()) {
        None => 300,
        Some(s) => s
            .parse::<u64>()
            .map_err(|_| format!("ZYLOS_VIGIA_SEGUNDOS inválido: {s:?}"))?,
    };
    Ok(Some(ConfigVigia {
        url: url.to_string(),
        intervalo: Duration::from_secs(s.clamp(30, 86_400)),
    }))
}

/// O gateway está de pé e respondeu ao health há pouco (até 3 intervalos)?
pub fn saudavel(e: &EstadoSupervisor, agora: DateTime<Utc>, intervalo: Duration) -> bool {
    let limite = chrono::Duration::from_std(intervalo * 3).unwrap_or(chrono::Duration::MAX);
    matches!(e.situacao, Situacao::Rodando)
        && e.ultima_saude_ok
            .is_some_and(|t| agora.signed_duration_since(t) <= limite)
}

/// Laço do sinal de vida, até `parar`.
pub async fn rodar(
    cfg: ConfigVigia,
    estado: EstadoCompartilhado,
    mut parar: watch::Receiver<bool>,
) {
    info!(
        "vigia do vigia ligado: sinal de vida a cada {} s",
        cfg.intervalo.as_secs()
    );
    let http = match reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            // Sem o cliente com prazo e sem redirecionar, não manda nada.
            warn!("vigia do vigia desligado: não montei o cliente HTTP: {e}");
            return;
        }
    };
    let mut relogio = tokio::time::interval(cfg.intervalo);
    loop {
        tokio::select! {
            r = parar.changed() => {
                if r.is_err() || *parar.borrow() { return; }
            }
            _ = relogio.tick() => {
                let ok = saudavel(&*estado.read().await, Utc::now(), cfg.intervalo);
                if !ok {
                    continue;
                }
                match http.get(&cfg.url).send().await {
                    Ok(r) if r.status().is_success() => {}
                    Ok(r) => warn!("vigia do vigia: o serviço respondeu {}", r.status()),
                    Err(e) => warn!("vigia do vigia: não deu para mandar o sinal: {}", e.without_url()),
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_url_nada_sai_e_so_https_ou_local() {
        assert_eq!(configurar("", None), Ok(None));
        let c = configurar("https://vigia.exemplo/ping/abc", None)
            .unwrap()
            .unwrap();
        assert_eq!(c.intervalo, Duration::from_secs(300));
        assert!(configurar("http://vigia.exemplo/ping", None).is_err());
        assert!(configurar("http://localhost.exemplo/ping", None).is_err());
        assert!(configurar("http://127.0.0.1:9000/ping", Some("10")).is_ok());
        assert_eq!(
            configurar("https://x.exemplo", Some("10"))
                .unwrap()
                .unwrap()
                .intervalo,
            Duration::from_secs(30),
            "piso de 30 s"
        );
        assert!(configurar("https://x.exemplo", Some("abc")).is_err());
    }

    #[test]
    fn so_manda_com_gateway_de_pe_e_saude_recente() {
        let base = crate::supervisor::estado_inicial();
        let mut e = base.try_read().unwrap().clone();
        let agora = Utc::now();
        let i = Duration::from_secs(60);
        assert!(!saudavel(&e, agora, i), "parado");
        e.situacao = Situacao::Rodando;
        assert!(!saudavel(&e, agora, i), "sem health ainda");
        e.ultima_saude_ok = Some(agora - chrono::Duration::seconds(30));
        assert!(saudavel(&e, agora, i));
        e.ultima_saude_ok = Some(agora - chrono::Duration::minutes(10));
        assert!(!saudavel(&e, agora, i), "health velho");
    }
}
