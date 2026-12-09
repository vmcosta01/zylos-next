//! Cliente de teste do celular (29.B6): fala com a porta do celular como o app vai falar,
//! fixando a impressão do certificado (SHA-256 do DER), sem confiar em autoridade nenhuma.

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// SHA-256 (hex) de um certificado DER.
pub fn impressao(der: &[u8]) -> String {
    Sha256::digest(der)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Debug)]
struct Fixado(String);

fn provedor() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

impl ServerCertVerifier for Fixado {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if impressao(cert) == self.0 {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General(
                "o PC respondeu com outra identidade".into(),
            ))
        }
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("só TLS 1.3".into()))
    }
    fn verify_tls13_signature(
        &self,
        msg: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            msg,
            cert,
            dss,
            &provedor().signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provedor()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Um pedido HTTP/1.1 pela porta do celular. Devolve (status, corpo JSON).
pub async fn pedir(
    addr: SocketAddr,
    impressao_esperada: &str,
    metodo: &str,
    caminho: &str,
    token: Option<&str>,
    corpo: Option<&serde_json::Value>,
) -> Result<(u16, serde_json::Value)> {
    let cfg = rustls::ClientConfig::builder_with_provider(provedor())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Fixado(impressao_esperada.into())))
        .with_no_client_auth();
    let tcp = tokio::net::TcpStream::connect(addr)
        .await
        .with_context(|| format!("porta do celular {addr}"))?;
    let mut s = tokio_rustls::TlsConnector::from(Arc::new(cfg))
        .connect(ServerName::try_from("zylos.local")?, tcp)
        .await
        .context("aperto de mão TLS com a impressão fixada")?;
    let corpo = corpo.map(|c| c.to_string()).unwrap_or_default();
    let mut cab = format!(
        "{metodo} {caminho} HTTP/1.1\r\nHost: zylos.local\r\nConnection: close\r\nContent-Length: {}\r\n",
        corpo.len()
    );
    if !corpo.is_empty() {
        cab.push_str("Content-Type: application/json\r\n");
    }
    if let Some(t) = token {
        cab.push_str(&format!("Authorization: Bearer {t}\r\n"));
    }
    cab.push_str("\r\n");
    s.write_all(cab.as_bytes()).await?;
    s.write_all(corpo.as_bytes()).await?;
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp).await;
    let resp = String::from_utf8_lossy(&resp);
    let status: u16 = resp
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .ok_or_else(|| anyhow!("resposta sem status: {resp:.200}"))?;
    let (_, corpo) = resp.split_once("\r\n\r\n").unwrap_or(("", ""));
    // Resposta pode vir em pedaços (chunked): pega do primeiro `{` ao último `}`.
    let json = match (corpo.find('{'), corpo.rfind('}')) {
        (Some(a), Some(b)) if b >= a => serde_json::from_str(&corpo[a..=b])
            .map_err(|e| anyhow!("corpo JSON ilegível ({e}): {corpo:.200}"))?,
        _ => serde_json::Value::Null,
    };
    Ok((status, json))
}
