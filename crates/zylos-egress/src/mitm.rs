//! Módulo MITM para proxy de saída do zylos.
//! Gera CA efêmera e certificados de folha para interceptação HTTPS.

use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair,
    KeyUsagePurpose, SanType,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::ServerConfig;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// Autoridade certificadora efêmera para proxy de saída.
pub struct Autoridade {
    ca_cert: rcgen::Certificate,
    ca_key: KeyPair,
    cache: Mutex<HashMap<String, Arc<ServerConfig>>>,
}

impl Autoridade {
    /// Gera CA nova: CN "zylos proxy de saida (efemera)", is_ca Constrained(0),
    /// key usages KeyCertSign + CrlSign, validade de 1 dia antes até 30 dias depois de agora.
    pub fn nova() -> Result<Self, String> {
        // Sem SAN: a CA não é um site (um SAN com espaços é um nome DNS inválido).
        let mut params = CertificateParams::default();

        params
            .distinguished_name
            .push(DnType::CommonName, "zylos proxy de saida (efemera)");
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.key_usages = vec![
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
            KeyUsagePurpose::DigitalSignature,
        ];

        let agora = SystemTime::now();
        let (ano_antes, mes_antes, dia_antes) = data_offset_dias(agora, -1)?;
        let (ano_depois, mes_depois, dia_depois) = data_offset_dias(agora, 30)?;

        params.not_before = rcgen::date_time_ymd(ano_antes, mes_antes, dia_antes);
        params.not_after = rcgen::date_time_ymd(ano_depois, mes_depois, dia_depois);

        let ca_key =
            KeyPair::generate().map_err(|e| format!("Erro ao gerar chave da CA: {}", e))?;
        let ca_cert = params
            .self_signed(&ca_key)
            .map_err(|e| format!("Erro ao assinar CA: {}", e))?;

        Ok(Self {
            ca_cert,
            ca_key,
            cache: Mutex::new(HashMap::new()),
        })
    }

    /// PEM do certificado da CA (para gravar no arquivo que o sandbox confia).
    pub fn ca_pem(&self) -> String {
        self.ca_cert.pem()
    }

    /// DER do certificado da CA.
    pub fn ca_der(&self) -> Vec<u8> {
        self.ca_cert.der().to_vec()
    }

    /// Config TLS de servidor para `host` (sem porta, minúsculo), folha assinada pela CA,
    /// SAN = host (DnsName; se o host for IP, IpAddress), ALPN só "http/1.1".
    /// Cacheia por host; teto de 500 entradas (limpa o cache inteiro ao passar).
    pub fn config_para(&self, host: &str) -> Result<Arc<ServerConfig>, String> {
        let host_min = host.to_lowercase();

        {
            let cache = self
                .cache
                .lock()
                .map_err(|e| format!("Erro no lock: {}", e))?;
            if let Some(config) = cache.get(&host_min) {
                return Ok(config.clone());
            }
        }

        let mut params = CertificateParams::new(vec![host_min.clone()])
            .map_err(|e| format!("Erro ao criar params da folha: {}", e))?;

        params
            .distinguished_name
            .push(DnType::CommonName, &host_min);
        params.is_ca = IsCa::NoCa;
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyEncipherment,
        ];
        // O Python 3.13+ (VERIFY_X509_STRICT) recusa folha sem Authority Key Identifier
        // (medido no PC do Victor com o Python 3.14).
        params.use_authority_key_identifier_extension = true;

        let agora = SystemTime::now();
        let (ano_antes, mes_antes, dia_antes) = data_offset_dias(agora, -1)?;
        let (ano_depois, mes_depois, dia_depois) = data_offset_dias(agora, 30)?;

        params.not_before = rcgen::date_time_ymd(ano_antes, mes_antes, dia_antes);
        params.not_after = rcgen::date_time_ymd(ano_depois, mes_depois, dia_depois);

        if let Ok(ip) = host_min.parse::<IpAddr>() {
            params.subject_alt_names = vec![SanType::IpAddress(ip)];
        } else {
            let nome = host_min
                .clone()
                .try_into()
                .map_err(|e| format!("host inválido para certificado: {e}"))?;
            params.subject_alt_names = vec![SanType::DnsName(nome)];
        }

        let leaf_key =
            KeyPair::generate().map_err(|e| format!("Erro ao gerar chave da folha: {}", e))?;
        let leaf_cert = params
            .signed_by(&leaf_key, &self.ca_cert, &self.ca_key)
            .map_err(|e| format!("Erro ao assinar folha: {}", e))?;

        let cert_der = CertificateDer::from(leaf_cert.der().to_vec());
        let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(leaf_key.serialize_der()));

        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| format!("Erro ao criar builder: {}", e))?
            .with_no_client_auth()
            .with_single_cert(vec![cert_der], key_der)
            .map_err(|e| format!("Erro ao configurar certificado: {}", e))?;

        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        let config = Arc::new(config);

        let mut cache = self
            .cache
            .lock()
            .map_err(|e| format!("Erro no lock: {}", e))?;
        if cache.len() >= 500 {
            cache.clear();
        }
        cache.insert(host_min, config.clone());

        Ok(config)
    }

    /// Aceitador pronto para `host`.
    pub fn aceitador(&self, host: &str) -> Result<tokio_rustls::TlsAcceptor, String> {
        let config = self.config_para(host)?;
        Ok(tokio_rustls::TlsAcceptor::from(config))
    }
}

/// Calcula data civil (ano, mes, dia) a partir de SystemTime com offset em dias.
fn data_offset_dias(tempo: SystemTime, offset_dias: i64) -> Result<(i32, u8, u8), String> {
    let duracao = tempo
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| format!("Erro ao calcular duracao: {}", e))?;

    let dias_epoch = duracao.as_secs() / 86400;
    let dias_target = dias_epoch as i64 + offset_dias;

    // Algoritmo de conversão de dias desde epoch Unix para data civil
    let z = dias_target + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    Ok((y as i32, m as u8, d as u8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::pki_types::CertificateDer;
    use rustls::pki_types::ServerName;
    use rustls::RootCertStore;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsConnector;

    #[tokio::test]
    async fn teste_ca_pem_formato() {
        let auth = Autoridade::nova().unwrap();
        let pem = auth.ca_pem();
        assert!(pem.starts_with("-----BEGIN CERTIFICATE-----"));
    }

    #[tokio::test]
    async fn teste_config_para_cache() {
        let auth = Autoridade::nova().unwrap();
        let config1 = auth.config_para("example.com").unwrap();
        let config2 = auth.config_para("example.com").unwrap();
        assert!(Arc::ptr_eq(&config1, &config2));
    }

    #[tokio::test]
    async fn teste_aperto_de_mao_real() {
        let auth = Autoridade::nova().unwrap();
        let aceitador = auth.aceitador("localhost").unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let servidor = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut tls_stream = aceitador.accept(stream).await.unwrap();
            let mut buf = [0u8; 2];
            tls_stream.read_exact(&mut buf).await.unwrap();
            assert_eq!(&buf, b"oi");
        });

        let ca_der = auth.ca_der();
        let ca_cert = CertificateDer::from(ca_der);
        let mut root_store = RootCertStore::empty();
        root_store.add(ca_cert).unwrap();

        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cliente_config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        let connector = TlsConnector::from(Arc::new(cliente_config));
        let stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let server_name = ServerName::try_from("localhost").unwrap();
        let mut tls_stream = connector.connect(server_name, stream).await.unwrap();

        tls_stream.write_all(b"oi").await.unwrap();
        tls_stream.shutdown().await.unwrap();

        servidor.await.unwrap();
    }

    #[tokio::test]
    async fn teste_cliente_sem_ca_falha() {
        let auth = Autoridade::nova().unwrap();
        let aceitador = auth.aceitador("localhost").unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let _servidor = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let _ = aceitador.accept(stream).await;
        });

        let root_store = RootCertStore::empty();
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cliente_config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        let connector = TlsConnector::from(Arc::new(cliente_config));
        let stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let server_name = ServerName::try_from("localhost").unwrap();
        let resultado = connector.connect(server_name, stream).await;

        assert!(resultado.is_err());
    }
}
