//! Porta do celular (29.B4, ADR-F29-3): um segundo listener, desligado por padrão, que serve
//! o mesmo roteador com TLS 1.3 e a camada [`super::acesso::so_celular`].
//!
//! - `ZYLOS_CELULAR=1` liga (o desktop liga pela chave "Permitir acesso do celular").
//! - `ZYLOS_CELULAR_ENDERECO` muda o endereço (padrão `0.0.0.0:3918`).
//! - `ZYLOS_CELULAR_DIR` muda a pasta do certificado (padrão `~/.zylos/celular`).

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::{body::Body, extract::ConnectInfo, Router};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

/// Porta padrão do celular.
pub const PORTA_PADRAO: u16 = 3918;

/// Quanto o aperto de mão TLS pode demorar antes de largar a conexão.
const PRAZO_TLS: Duration = Duration::from_secs(10);

/// `true` com `ZYLOS_CELULAR` = `1`/`true`/`sim`/`ligado`.
pub fn ligada() -> bool {
    chave_ligada("ZYLOS_CELULAR")
}

/// Variável de ambiente da porta do celular; vazia se não existe.
pub(super) fn ambiente(nome: &str) -> String {
    std::env::var(nome).unwrap_or_default()
}

/// Lê uma chave de ambiente como liga/desliga (`1`/`true`/`sim`/`ligado`).
pub(super) fn chave_ligada(nome: &str) -> bool {
    matches!(
        ambiente(nome).trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "sim" | "ligado"
    )
}

/// `ZYLOS_CELULAR_ENDERECO`, senão `0.0.0.0:3918`. Valor inválido cai no padrão com aviso.
pub fn endereco() -> SocketAddr {
    let padrao = SocketAddr::from(([0, 0, 0, 0], PORTA_PADRAO));
    match std::env::var("ZYLOS_CELULAR_ENDERECO") {
        Ok(v) if !v.trim().is_empty() => v.trim().parse().unwrap_or_else(|_| {
            tracing::warn!(valor = %v, "ZYLOS_CELULAR_ENDERECO inválido; usando {padrao}");
            padrao
        }),
        _ => padrao,
    }
}

/// Atende conexões TLS em `listener` com `app` (já com `so_celular` por fora) até `parar`.
///
/// Cada conexão roda na própria tarefa; erro de aperto de mão (certificado recusado pelo
/// app, cliente que não fala TLS) só fecha aquela conexão. O endereço do socket vai como
/// `ConnectInfo`, igual à porta principal (pareamento e limite por IP usam).
///
/// Cancelamento: ao cancelar `parar`, para de aceitar; conexões abertas terminam sozinhas.
pub async fn servir(
    listener: TcpListener,
    tls: Arc<rustls::ServerConfig>,
    app: Router,
    parar: CancellationToken,
) {
    loop {
        let (tcp, quem) = tokio::select! {
            _ = parar.cancelled() => break,
            r = listener.accept() => match r {
                Ok(v) => v,
                Err(e) => {
                    tracing::warn!(erro = %e, "celular: accept falhou");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            },
        };
        let _ = tcp.set_nodelay(true);
        tokio::spawn(atender(tcp, tls.clone(), app.clone(), quem, None));
    }
}

/// Atende uma conexão TLS já aceita (ou a aceitar) com `app`, com prazo de aperto de mão
/// e upgrades. `tunel` marca a conexão como vinda do túnel QUIC (extensão `PeloTunel`).
pub(super) async fn atender<
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
>(
    io: S,
    tls: Arc<rustls::ServerConfig>,
    app: Router,
    quem: SocketAddr,
    tunel: Option<super::fora::PeloTunel>,
) {
    let aceitador = tokio_rustls::TlsAcceptor::from(tls);
    let tls = match tokio::time::timeout(PRAZO_TLS, aceitador.accept(io)).await {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            tracing::debug!(%quem, erro = %e, "celular: aperto de mão TLS falhou");
            return;
        }
        Err(_) => return,
    };
    let servico =
        hyper::service::service_fn(move |mut req: hyper::Request<hyper::body::Incoming>| {
            req.extensions_mut().insert(ConnectInfo(quem));
            if let Some(t) = &tunel {
                req.extensions_mut().insert(t.clone());
            }
            let app = app.clone();
            async move {
                Ok::<_, Infallible>(
                    app.oneshot(req.map(Body::new))
                        .await
                        .unwrap_or_else(|e| match e {}),
                )
            }
        });
    if let Err(e) = hyper::server::conn::http1::Builder::new()
        .serve_connection(TokioIo::new(tls), servico)
        .with_upgrades()
        .await
    {
        tracing::debug!(%quem, erro = %e, "celular: conexão terminou com erro");
    }
}
