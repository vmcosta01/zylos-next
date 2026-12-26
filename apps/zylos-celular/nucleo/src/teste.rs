//! Um PC de mentira por TLS de verdade, para os testes do núcleo.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::service::TowerToHyperService;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;

/// Certificado novo a cada chamada: a configuração do servidor e a impressão dele.
pub fn identidade() -> (Arc<rustls::ServerConfig>, String) {
    let par = rcgen::generate_simple_self_signed(vec!["zylos".into()]).unwrap();
    let der = par.cert.der().clone();
    let impressao = hex::encode(Sha256::digest(der.as_ref()));
    let chave = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(par.key_pair.serialize_der()));
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![der], chave)
    .unwrap();
    (Arc::new(config), impressao)
}

/// Sobe o `app` numa porta livre com um certificado novo.
pub async fn pc_tls(app: Router) -> (SocketAddr, String) {
    let (config, impressao) = identidade();
    let ouvinte = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    let aceitador = tokio_rustls::TlsAcceptor::from(config);
    tokio::spawn(async move {
        while let Ok((tcp, _)) = ouvinte.accept().await {
            let (aceitador, app) = (aceitador.clone(), app.clone());
            tokio::spawn(async move {
                let Ok(tls) = aceitador.accept(tcp).await else {
                    return;
                };
                let _ = hyper_util::server::conn::auto::Builder::new(TokioExecutor::new())
                    .serve_connection_with_upgrades(
                        TokioIo::new(tls),
                        TowerToHyperService::new(app),
                    )
                    .await;
            });
        }
    });
    (endereco, impressao)
}
