//! Identidade TLS da porta do celular e conteúdo do QR (29.B3, ADR-F29-3).
//!
//! O PC gera um certificado próprio (ECDSA P-256) uma vez e o guarda em
//! `ZYLOS_CELULAR_DIR` (senão `~/.zylos/celular`). O app não confia em nenhuma autoridade:
//! ele fixa o SHA-256 do certificado (DER) que veio no QR e recusa qualquer outro (SEGURANCA
//! S3). "Trocar identidade do PC" ([`IdentidadeTls::trocar`]) gera um par novo; quem chama
//! também invalida os aparelhos (SEGURANCA E5).
//!
//! QR: `zylos://parear?c=<código>&e=<ip:porta>,<ip:porta>&f=<sha256 hex>&n=<nome do PC>`.

use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};

const ARQ_CERT: &str = "certificado.der";
const ARQ_CHAVE: &str = "chave.der";

/// Erros da identidade TLS.
#[derive(Debug)]
pub enum ErroTls {
    Io(std::io::Error),
    Gerar(String),
    Rustls(String),
}

impl std::fmt::Display for ErroTls {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroTls::Io(e) => write!(f, "arquivo do certificado: {e}"),
            ErroTls::Gerar(e) => write!(f, "gerar certificado: {e}"),
            ErroTls::Rustls(e) => write!(f, "configurar TLS: {e}"),
        }
    }
}

impl std::error::Error for ErroTls {}

impl From<std::io::Error> for ErroTls {
    fn from(e: std::io::Error) -> Self {
        ErroTls::Io(e)
    }
}

/// Pasta da identidade: `ZYLOS_CELULAR_DIR`, senão `~/.zylos/celular`.
pub fn pasta_padrao() -> PathBuf {
    let amb = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    amb("ZYLOS_CELULAR_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(&amb).join("celular"))
}

/// Certificado e chave do PC.
#[derive(Clone)]
pub struct IdentidadeTls {
    cert_der: Vec<u8>,
    chave_der: Vec<u8>,
    /// SHA-256 do certificado DER, em hex minúsculo (vai no QR como `f=`).
    pub impressao: String,
}

impl std::fmt::Debug for IdentidadeTls {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Nunca imprime a chave.
        f.debug_struct("IdentidadeTls")
            .field("impressao", &self.impressao)
            .finish_non_exhaustive()
    }
}

/// SHA-256 (hex) de um certificado DER.
pub fn impressao_digital(cert_der: &[u8]) -> String {
    hex::encode(Sha256::digest(cert_der))
}

pub(super) fn gravar_privado(caminho: &Path, dados: &[u8]) -> std::io::Result<()> {
    let tmp = caminho.with_extension("tmp");
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(dados)?;
        f.sync_all()?;
    }
    #[cfg(windows)]
    {
        std::fs::write(&tmp, dados)?;
        if let Err(e) = restringir_ao_usuario(&tmp) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    }
    #[cfg(not(any(unix, windows)))]
    std::fs::write(&tmp, dados)?;
    std::fs::rename(&tmp, caminho)
}

/// Windows: tira a herança de permissões e deixa só o usuário atual com acesso (o equivalente
/// do 0600). Falhou, a chave não é gravada.
#[cfg(windows)]
fn restringir_ao_usuario(arquivo: &Path) -> std::io::Result<()> {
    let usuario = std::env::var("USERNAME")
        .ok()
        .filter(|u| !u.trim().is_empty())
        .ok_or_else(|| std::io::Error::other("USERNAME vazio; não dá para restringir a chave"))?;
    let saida = std::process::Command::new("icacls")
        .arg(arquivo)
        .args(["/inheritance:r", "/grant:r"])
        .arg(format!("{usuario}:F"))
        .output()?;
    if saida.status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "icacls falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        )))
    }
}

impl IdentidadeTls {
    /// Gera um par novo (não grava).
    pub fn gerar(nome_pc: &str) -> Result<Self, ErroTls> {
        let mut nomes = vec!["zylos.local".to_string()];
        if !nome_pc.trim().is_empty() {
            nomes.push(nome_pc.trim().to_string());
        }
        let ck =
            rcgen::generate_simple_self_signed(nomes).map_err(|e| ErroTls::Gerar(e.to_string()))?;
        let cert_der = ck.cert.der().to_vec();
        Ok(Self {
            impressao: impressao_digital(&cert_der),
            cert_der,
            chave_der: ck.key_pair.serialize_der(),
        })
    }

    /// Lê da pasta; se não houver (ou estiver corrompido), gera e grava um novo.
    pub fn carregar_ou_criar(pasta: &Path, nome_pc: &str) -> Result<Self, ErroTls> {
        let (c, k) = (pasta.join(ARQ_CERT), pasta.join(ARQ_CHAVE));
        if let (Ok(cert_der), Ok(chave_der)) = (std::fs::read(&c), std::fs::read(&k)) {
            let id = Self {
                impressao: impressao_digital(&cert_der),
                cert_der,
                chave_der,
            };
            if id.config_servidor().is_ok() {
                return Ok(id);
            }
            tracing::warn!(pasta = %pasta.display(), "celular: certificado ilegível, gerando outro");
        }
        Self::trocar(pasta, nome_pc)
    }

    /// Gera e grava um par novo, substituindo o anterior (botão "Trocar identidade do PC").
    pub fn trocar(pasta: &Path, nome_pc: &str) -> Result<Self, ErroTls> {
        std::fs::create_dir_all(pasta)?;
        let id = Self::gerar(nome_pc)?;
        gravar_privado(&pasta.join(ARQ_CHAVE), &id.chave_der)?;
        gravar_privado(&pasta.join(ARQ_CERT), &id.cert_der)?;
        Ok(id)
    }

    /// Certificado DER (público).
    pub fn certificado(&self) -> &[u8] {
        &self.cert_der
    }

    /// Configuração do servidor: só TLS 1.3, sem certificado do cliente (o cliente se
    /// identifica pelo token `zyl_cel_`).
    pub fn config_servidor(&self) -> Result<Arc<rustls::ServerConfig>, ErroTls> {
        use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
        let prov = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ServerConfig::builder_with_provider(prov)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| ErroTls::Rustls(e.to_string()))?
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(self.cert_der.clone())],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.chave_der.clone())),
            )
            .map_err(|e| ErroTls::Rustls(e.to_string()))?;
        Ok(Arc::new(cfg))
    }
}

/// Nome do PC para o QR (`n=`): `COMPUTERNAME`, `HOSTNAME`, `/etc/hostname` ou "PC".
pub fn nome_do_pc() -> String {
    let amb = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    amb("COMPUTERNAME")
        .or_else(|| amb("HOSTNAME"))
        .or_else(|| {
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "PC".into())
}

/// Codifica para a query do QR: letras, dígitos e `-._~` ficam; o resto vira `%XX`.
fn codificar(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Conteúdo do QR. Endereços IPv6 vão entre colchetes (`[fd7a::1]:3918`).
pub fn payload_qr(
    codigo: &str,
    enderecos: &[SocketAddr],
    impressao: &str,
    nome_pc: &str,
) -> String {
    let e: Vec<String> = enderecos.iter().map(|a| a.to_string()).collect();
    format!(
        "zylos://parear?c={}&e={}&f={}&n={}",
        codificar(codigo),
        codificar(&e.join(",")).replace("%2C", ","),
        impressao,
        codificar(nome_pc)
    )
}

/// IP da LAN pela rota padrão: um socket UDP "conectado" não manda nada pela rede, só
/// escolhe a interface de saída.
fn ip_da_rota_padrao() -> Option<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // TEST-NET-1: nunca roteado de verdade
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then_some(ip)
}

/// IPv4 do Tailscale, se o comando existir (100.64/10).
fn ip_do_tailscale() -> Option<IpAddr> {
    let saida = std::process::Command::new("tailscale")
        .args(["ip", "-4"])
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    String::from_utf8_lossy(&saida.stdout)
        .lines()
        .filter_map(|l| l.trim().parse::<IpAddr>().ok())
        .find(|ip| crate::celular::acesso::origem_privada(*ip) && !ip.is_loopback())
}

/// Endereços que vão no QR: `ZYLOS_CELULAR_ENDERECOS` (lista `ip` ou `ip:porta` separada por
/// vírgula) quando definido; senão o IP da LAN e o do Tailscale, nessa ordem, sem repetir.
pub fn enderecos_para_qr(porta: u16) -> Vec<SocketAddr> {
    if let Ok(lista) = std::env::var("ZYLOS_CELULAR_ENDERECOS") {
        return enderecos_da_lista(&lista, porta);
    }
    let mut v: Vec<SocketAddr> = [ip_da_rota_padrao(), ip_do_tailscale()]
        .into_iter()
        .flatten()
        .map(|ip| SocketAddr::new(ip, porta))
        .collect();
    v.dedup();
    v
}

fn enderecos_da_lista(lista: &str, porta: u16) -> Vec<SocketAddr> {
    let mut v = Vec::new();
    for item in lista.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let a = item.parse::<SocketAddr>().ok().or_else(|| {
            item.parse::<IpAddr>()
                .ok()
                .map(|ip| SocketAddr::new(ip, porta))
        });
        match a {
            Some(a) if !v.contains(&a) => v.push(a),
            Some(_) => {}
            None => tracing::warn!(item, "ZYLOS_CELULAR_ENDERECOS: endereço inválido ignorado"),
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificado_persiste_entre_reinicios() {
        let d = tempfile::tempdir().unwrap();
        let a = IdentidadeTls::carregar_ou_criar(d.path(), "pc-teste").unwrap();
        let b = IdentidadeTls::carregar_ou_criar(d.path(), "pc-teste").unwrap();
        assert_eq!(a.impressao, b.impressao);
        assert_eq!(a.impressao, impressao_digital(a.certificado()));
        assert_eq!(a.impressao.len(), 64);
        assert!(b.config_servidor().is_ok());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(d.path().join(ARQ_CHAVE))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(modo & 0o777, 0o600, "a chave só para o dono");
        }
        assert!(!format!("{a:?}").contains("chave_der"));
    }

    #[test]
    fn trocar_identidade_gera_outra_impressao() {
        let d = tempfile::tempdir().unwrap();
        let a = IdentidadeTls::carregar_ou_criar(d.path(), "pc").unwrap();
        let b = IdentidadeTls::trocar(d.path(), "pc").unwrap();
        assert_ne!(a.impressao, b.impressao);
        let c = IdentidadeTls::carregar_ou_criar(d.path(), "pc").unwrap();
        assert_eq!(b.impressao, c.impressao);
    }

    #[test]
    fn arquivo_corrompido_gera_novo() {
        let d = tempfile::tempdir().unwrap();
        let a = IdentidadeTls::carregar_ou_criar(d.path(), "pc").unwrap();
        std::fs::write(d.path().join(ARQ_CHAVE), b"lixo").unwrap();
        let b = IdentidadeTls::carregar_ou_criar(d.path(), "pc").unwrap();
        assert_ne!(a.impressao, b.impressao);
        assert!(b.config_servidor().is_ok());
    }

    #[test]
    fn payload_tem_enderecos_e_impressao() {
        let d = tempfile::tempdir().unwrap();
        let id = IdentidadeTls::carregar_ou_criar(d.path(), "pc").unwrap();
        let e = enderecos_da_lista(
            "192.168.0.10, 100.101.1.2:4000, fd7a::1, lixo, 192.168.0.10",
            3918,
        );
        assert_eq!(e.len(), 3);
        let p = payload_qr("ABCD-EFGH", &e, &id.impressao, "PC do Victor & cia");
        assert_eq!(
            p,
            format!(
                "zylos://parear?c=ABCD-EFGH&e=192.168.0.10%3A3918,100.101.1.2%3A4000,%5Bfd7a%3A%3A1%5D%3A3918&f={}&n=PC%20do%20Victor%20%26%20cia",
                id.impressao
            )
        );
    }
}
