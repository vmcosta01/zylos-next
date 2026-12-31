use std::fmt;
use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls13_signature, CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, Error as RustlsError, OtherError,
    SignatureScheme,
};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};

use crate::ErroNucleo;

/// Erro interno do verificador: o `cliente` o traduz para `OutraIdentidade`.
#[derive(Debug)]
pub struct ErroImpressao;

impl fmt::Display for ErroImpressao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("impressão diferente")
    }
}

impl std::error::Error for ErroImpressao {}

/// Aceita o certificado se, e só se, o SHA-256 do DER da ponta for a impressão.
/// Ignora nome e validade: o certificado é próprio. Confere a assinatura do
/// aperto de mão com o provedor ring; TLS 1.2 é recusado.
#[derive(Debug)]
struct Verificador {
    impressao: [u8; 32],
    algoritmos: WebPkiSupportedAlgorithms,
}

impl ServerCertVerifier for Verificador {
    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _sig: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        Err(RustlsError::General("TLS 1.2 recusado".into()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        sig: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        // A assinatura é conferida de verdade: o certificado é próprio, mas
        // um intermediário que trocasse o certificado não passaria aqui.
        verify_tls13_signature(message, cert, sig, &self.algoritmos)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algoritmos.supported_schemes()
    }

    fn verify_server_cert(
        &self,
        end_entity_cert: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, RustlsError> {
        let mut hash = Sha256::new();
        hash.update(end_entity_cert.as_ref());
        let calculado: [u8; 32] = hash.finalize().into();
        // Tempo constante: não vaza a impressão por quanto tempo demorou.
        if bool::from(calculado.ct_eq(&self.impressao)) {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(RustlsError::InvalidCertificate(CertificateError::Other(
                OtherError(Arc::new(ErroImpressao)),
            )))
        }
    }
}

/// Sonda que só anota a impressão e nunca aceita: o aperto de mão falha
/// de propósito, então nada da aplicação é enviado.
#[derive(Debug)]
struct Sonda {
    impressao: Arc<std::sync::Mutex<Option<String>>>,
}

impl ServerCertVerifier for Sonda {
    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _sig: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        Err(RustlsError::General("sonda: TLS 1.2 recusado".into()))
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _sig: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        Err(RustlsError::General("sonda: aperto de mão recusado".into()))
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provedor()
            .signature_verification_algorithms
            .supported_schemes()
    }

    fn verify_server_cert(
        &self,
        end_entity_cert: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, RustlsError> {
        let mut hash = Sha256::new();
        hash.update(end_entity_cert.as_ref());
        let hex = hex::encode(hash.finalize());
        if let Ok(mut guarda) = self.impressao.lock() {
            *guarda = Some(hex);
        }
        Err(RustlsError::General("sonda: aperto de mão recusado".into()))
    }
}

fn provedor() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}

/// TLS 1.3 com o verificador dado; é ele que decide a identidade do PC.
fn config_com(v: Arc<dyn ServerCertVerifier>) -> Result<ClientConfig, ErroNucleo> {
    Ok(ClientConfig::builder_with_provider(Arc::new(provedor()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| ErroNucleo::Interno(e.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(v)
        .with_no_client_auth())
}

fn decodificar_impressao(impressao: &str) -> Result<[u8; 32], ErroNucleo> {
    let mensagem = "impressão deve ser hex minúsculo de 64 caracteres";
    let bytes = hex::decode(impressao).map_err(|_| ErroNucleo::Interno(mensagem.into()))?;
    if bytes.len() != 32 || impressao.chars().any(|c| c.is_ascii_uppercase()) {
        return Err(ErroNucleo::Interno(mensagem.into()));
    }
    let mut saida = [0u8; 32];
    saida.copy_from_slice(&bytes);
    Ok(saida)
}

/// Configuração TLS que aceita só a impressão dada.
pub fn config_tls(impressao: &str) -> Result<Arc<ClientConfig>, ErroNucleo> {
    let impressao = decodificar_impressao(impressao)?;
    let config = config_com(Arc::new(Verificador {
        impressao,
        algoritmos: provedor().signature_verification_algorithms,
    }))?;
    Ok(Arc::new(config))
}

/// Cliente HTTP com a impressão do PC. `ligar` vale só para abrir a conexão; sem prazo total
/// (o SSE fica aberto), quem chama põe prazo por pedido.
pub fn cliente(impressao: &str, ligar: Duration) -> Result<reqwest::Client, ErroNucleo> {
    let config = config_tls(impressao)?;
    reqwest::Client::builder()
        .use_preconfigured_tls((*config).clone())
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(ligar)
        .build()
        .map_err(|e| ErroNucleo::Interno(e.to_string()))
}

/// Traduz um erro do reqwest: conexão e prazo viram `ForaDoAlcance`; a
/// impressão diferente vira `OutraIdentidade` (procura na cadeia `source()`).
pub fn traduzir(e: reqwest::Error) -> ErroNucleo {
    let mut atual: Option<&(dyn std::error::Error + 'static)> = Some(&e);
    while let Some(erro) = atual {
        // `io::Error::source` pula o erro que ele embrulha (e aqui há um dentro do outro): sem
        // o `get_ref`, a identidade errada passaria por "fora do alcance".
        let mut dentro = erro;
        while let Some(e) = dentro
            .downcast_ref::<std::io::Error>()
            .and_then(std::io::Error::get_ref)
        {
            dentro = e;
        }
        if matches!(
            dentro.downcast_ref::<RustlsError>(),
            Some(RustlsError::InvalidCertificate(_))
        ) {
            return ErroNucleo::OutraIdentidade;
        }
        atual = erro.source();
    }
    if e.is_connect() || e.is_timeout() {
        return ErroNucleo::ForaDoAlcance(e.to_string());
    }
    ErroNucleo::Interno(e.to_string())
}

/// Lê a impressão do certificado do PC sem mandar nada: o aperto de mão
/// falha de propósito antes de qualquer byte da aplicação.
pub async fn sondar_impressao(endereco: std::net::SocketAddr) -> Result<String, ErroNucleo> {
    let impressao: Arc<std::sync::Mutex<Option<String>>> = Arc::new(std::sync::Mutex::new(None));
    let config = config_com(Arc::new(Sonda {
        impressao: Arc::clone(&impressao),
    }))?;
    let resultado = timeout(Duration::from_secs(5), async {
        let fluxo = TcpStream::connect(endereco).await?;
        let mut tls = tokio_rustls::TlsConnector::from(Arc::new(config))
            .connect(ServerName::IpAddress(endereco.ip().into()), fluxo)
            .await?;
        // O aperto de mão falha no verificador; se passar, não escrevemos nada.
        let _ = tls.read_u8().await;
        Ok::<(), std::io::Error>(())
    })
    .await;
    if resultado.is_err() {
        return Err(ErroNucleo::ForaDoAlcance("prazo de 5 s vencido".into()));
    }
    let guarda = impressao
        .lock()
        .map_err(|_| ErroNucleo::Interno("sonda travada".into()))?;
    guarda
        .clone()
        .ok_or_else(|| ErroNucleo::ForaDoAlcance("o PC não respondeu".into()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const LIGAR: Duration = Duration::from_secs(4);

    struct Servidor {
        impressao: String,
        recebeu_aplicacao: Arc<AtomicBool>,
    }

    async fn subir_servidor() -> (std::net::SocketAddr, Servidor) {
        let par = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let der = par.cert.der().clone();
        let impressao = hex::encode(Sha256::digest(der.as_ref()));
        let chave = par.key_pair.serialize_der();
        let mut config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(der.as_ref().to_vec())],
            rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(
                chave,
            )),
        )
        .unwrap();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        let recebeu = Arc::new(AtomicBool::new(false));
        let recebeu_clone = Arc::clone(&recebeu);
        tokio::spawn(async move {
            let (fluxo, _) = listener.accept().await.unwrap();
            let Ok(mut tls) = tokio_rustls::TlsAcceptor::from(Arc::new(config))
                .accept(fluxo)
                .await
            else {
                return;
            };
            // Lê o que a aplicação mandar; se vier byte, marca.
            let mut buf = [0u8; 1];
            if tokio::time::timeout(Duration::from_millis(300), tls.read(&mut buf))
                .await
                .is_ok_and(|r| r.is_ok_and(|n| n > 0))
            {
                recebeu_clone.store(true, Ordering::SeqCst);
            }
            let _ = tls
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                .await;
            let _ = tls.flush().await;
        });
        (
            endereco,
            Servidor {
                impressao,
                recebeu_aplicacao: recebeu,
            },
        )
    }

    #[tokio::test]
    async fn certificado_certo_passa() {
        let (endereco, servidor) = subir_servidor().await;
        let cli = cliente(&servidor.impressao, LIGAR).unwrap();
        let resp = cli
            .get(format!("https://{endereco}/"))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn outro_certificado_e_outra_identidade() {
        let (endereco, _servidor) = subir_servidor().await;
        let outra = hex::encode([0u8; 32]);
        let cli = cliente(&outra, LIGAR).unwrap();
        let erro = cli
            .get(format!("https://{endereco}/"))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .unwrap_err();
        assert!(matches!(traduzir(erro), ErroNucleo::OutraIdentidade));
    }

    #[tokio::test]
    async fn impressao_malformada_falha_na_hora() {
        assert!(cliente("abc", LIGAR).is_err());
        assert!(cliente(&"A".repeat(64), LIGAR).is_err());
        assert!(cliente(&"0".repeat(63), LIGAR).is_err());
    }

    #[tokio::test]
    async fn sonda_devolve_a_impressao_sem_mandar_nada() {
        let (endereco, servidor) = subir_servidor().await;
        let lida = sondar_impressao(endereco).await.unwrap();
        assert_eq!(lida, servidor.impressao);
        tokio::time::sleep(Duration::from_millis(400)).await;
        assert!(!servidor.recebeu_aplicacao.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn porta_fechada_e_fora_do_alcance() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        drop(listener);
        assert!(matches!(
            sondar_impressao(endereco).await,
            Err(ErroNucleo::ForaDoAlcance(_))
        ));
    }
}
