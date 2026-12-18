//! F49.10: servidor TURN/STUN embutido para a sala de reunião.
//!
//! Sem ele, quem está atrás de outro roteador (rede de casa, 4G, empresa) não consegue
//! trocar mídia: o navegador nem descobre o próprio endereço público. O STUN resolve a
//! maioria dos casos; o TURN retransmite quando a rede não deixa passar direto.
//!
//! - Liga só com `ZYLOS_TURN_IP_PUBLICO` (o IP que os clientes enxergam). Opcionais:
//!   `ZYLOS_TURN_PORTA` (padrão 3478, UDP e TCP), `ZYLOS_TURN_PORTAS` (faixa de
//!   retransmissão, padrão `49160-49559`) e `ZYLOS_TURN_SO_RETRANSMISSAO=1` (toda mídia
//!   passa pelo servidor, então ninguém vê o IP de ninguém).
//! - TURN por TLS ([`tcp`]), para redes que só deixam sair HTTPS: `ZYLOS_TURN_TLS_DOMINIO`,
//!   `ZYLOS_TURN_TLS_CERT` e `ZYLOS_TURN_TLS_CHAVE` (PEM do certificado desse domínio) e
//!   `ZYLOS_TURN_TLS_PORTA` (padrão 443; a porta precisa estar livre).
//! - Credenciais de vida curta, uma por pessoa ([`cota`]): usuário = `<expira>:<sala>/<id>`,
//!   senha = HMAC do usuário com um segredo sorteado a cada subida do gateway. Só quem foi
//!   aprovado na sala recebe; vencida, o servidor recusa. Cada pessoa ocupa no máximo
//!   [`cota::LIMITE_POR_PESSOA`] portas de retransmissão.
//! - Nunca retransmite para rede interna (loopback, privada, link-local, CGNAT…), senão o
//!   TURN viraria porta de entrada para a rede do servidor. A única exceção é outra porta de
//!   retransmissão do próprio servidor (as duas pontas usando TURN).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use rand::RngCore;
use serde_json::{json, Value};
use turn::relay::relay_range::RelayAddressGeneratorRanges;
use turn::relay::RelayAddressGenerator;
use turn::server::config::{ConnConfig, ServerConfig};
use turn::server::Server;
use util::vnet::net::Net;
use util::Conn;

pub mod cota;
pub mod tcp;

use cota::{credenciais, Autorizacao, ConexaoComCota, Cota, LIMITE_POR_PESSOA};
use tcp::ConexaoTcp;

/// Porta padrão do STUN/TURN.
pub const PORTA_PADRAO: u16 = 3478;
/// Faixa padrão das portas de retransmissão. Cada pessoa usa uma porta por participante
/// com quem fala (malha P2P), então 8 pessoas só por retransmissão já ocupam 56.
pub const PORTAS_PADRAO: (u16, u16) = (49160, 49559);

/// Configuração do TURN da sala.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigTurn {
    /// IP que os clientes enxergam (vai nas URLs e nos endereços de retransmissão).
    pub ip_publico: IpAddr,
    /// Porta UDP do STUN/TURN.
    pub porta: u16,
    /// Primeira porta de retransmissão.
    pub portas_min: u16,
    /// Última porta de retransmissão.
    pub portas_max: u16,
    /// Toda mídia pela retransmissão (esconde o IP de cada participante).
    pub so_retransmissao: bool,
    /// TURN por TLS (porta 443), se configurado.
    pub tls: Option<ConfigTls>,
    /// Porta UDP do SFU da sala (F49.6, `ZYLOS_SFU_PORTA`): quem só sai pelo TURN precisa
    /// chegar até ela no próprio servidor.
    pub porta_sfu: Option<u16>,
}

/// TURN por TLS: o navegador confere o certificado pelo nome, então precisa de domínio.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigTls {
    /// Domínio do certificado (vai na URL `turns:`).
    pub dominio: String,
    /// Porta TCP (padrão 443).
    pub porta: u16,
    /// Certificado em PEM (cadeia completa).
    pub cert: PathBuf,
    /// Chave privada em PEM.
    pub chave: PathBuf,
}

impl ConfigTurn {
    /// Lê do ambiente; sem `ZYLOS_TURN_IP_PUBLICO` não há TURN.
    pub fn do_ambiente() -> Option<ConfigTurn> {
        de_valores(|chave| std::env::var(chave).ok())
    }
}

/// Monta a configuração a partir dos valores das variáveis (função pura, para teste).
/// Valor inválido desliga o TURN em vez de subir com algo diferente do pedido.
pub fn de_valores(ler: impl Fn(&str) -> Option<String>) -> Option<ConfigTurn> {
    let ip_publico: IpAddr = ler("ZYLOS_TURN_IP_PUBLICO")?.trim().parse().ok()?;
    let porta = match ler("ZYLOS_TURN_PORTA") {
        Some(v) => v.trim().parse().ok().filter(|p| *p != 0)?,
        None => PORTA_PADRAO,
    };
    let (portas_min, portas_max) = match ler("ZYLOS_TURN_PORTAS") {
        Some(faixa) => {
            let (a, b) = faixa.split_once('-')?;
            let (a, b): (u16, u16) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
            if a == 0 || b < a {
                return None;
            }
            (a, b)
        }
        None => PORTAS_PADRAO,
    };
    let so_retransmissao = ler("ZYLOS_TURN_SO_RETRANSMISSAO").is_some_and(|v| v.trim() == "1");
    let tls = match (
        ler("ZYLOS_TURN_TLS_DOMINIO"),
        ler("ZYLOS_TURN_TLS_CERT"),
        ler("ZYLOS_TURN_TLS_CHAVE"),
    ) {
        (None, None, None) => None,
        (Some(dominio), Some(cert), Some(chave)) => {
            let porta = match ler("ZYLOS_TURN_TLS_PORTA") {
                Some(v) => v.trim().parse().ok().filter(|p| *p != 0)?,
                None => 443,
            };
            let dominio = dominio.trim().to_string();
            let valido = !dominio.is_empty()
                && dominio
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
            if !valido {
                return None;
            }
            Some(ConfigTls {
                dominio,
                porta,
                cert: PathBuf::from(cert.trim()),
                chave: PathBuf::from(chave.trim()),
            })
        }
        // Meio configurado: melhor não subir do que subir sem o que foi pedido.
        _ => return None,
    };
    if tls.as_ref().is_some_and(|t| t.porta == porta) {
        return None;
    }
    Some(ConfigTurn {
        ip_publico,
        porta,
        portas_min,
        portas_max,
        so_retransmissao,
        porta_sfu: ler("ZYLOS_SFU_PORTA").and_then(|v| v.trim().parse().ok()),
        tls,
    })
}

fn v4_interno(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_broadcast()
        || ip.is_documentation()
        || a == 0
        || (a == 100 && (b & 0xc0) == 64) // CGNAT 100.64.0.0/10
        || (a == 198 && (b & 0xfe) == 18) // testes de rede 198.18.0.0/15
        || a >= 240 // reservado
}

/// O TURN pode retransmitir para `destino`?
pub fn destino_permitido(destino: SocketAddr, cfg: &ConfigTurn) -> bool {
    let ip = match destino.ip() {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4),
        v4 => v4,
    };
    if ip == cfg.ip_publico {
        return (cfg.portas_min..=cfg.portas_max).contains(&destino.port())
            || cfg.porta_sfu == Some(destino.port());
    }
    match ip {
        IpAddr::V4(v4) => !v4_interno(v4),
        IpAddr::V6(v6) => {
            let s0 = v6.segments()[0];
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s0 & 0xfe00) == 0xfc00 // ULA fc00::/7
                || (s0 & 0xffc0) == 0xfe80 // link-local fe80::/10
                || s0 == 0x2001 && v6.segments()[1] == 0x0db8 // documentação
                || s0 == 0x0064 && v6.segments()[1] == 0xff9b) // NAT64 (leva ao v4 interno)
        }
    }
}

/// Conexão de retransmissão que recusa destinos internos.
struct ConexaoFiltrada {
    interna: Arc<dyn Conn + Send + Sync>,
    cfg: Arc<ConfigTurn>,
}

fn bloqueado() -> util::Error {
    util::Error::Other("destino bloqueado".into())
}

#[async_trait]
impl Conn for ConexaoFiltrada {
    async fn connect(&self, addr: SocketAddr) -> util::Result<()> {
        if !destino_permitido(addr, &self.cfg) {
            return Err(bloqueado());
        }
        self.interna.connect(addr).await
    }

    async fn recv(&self, buf: &mut [u8]) -> util::Result<usize> {
        self.interna.recv(buf).await
    }

    async fn recv_from(&self, buf: &mut [u8]) -> util::Result<(usize, SocketAddr)> {
        self.interna.recv_from(buf).await
    }

    async fn send(&self, buf: &[u8]) -> util::Result<usize> {
        match self.interna.remote_addr() {
            Some(addr) if destino_permitido(addr, &self.cfg) => self.interna.send(buf).await,
            _ => Err(bloqueado()),
        }
    }

    async fn send_to(&self, buf: &[u8], target: SocketAddr) -> util::Result<usize> {
        if !destino_permitido(target, &self.cfg) {
            return Err(bloqueado());
        }
        self.interna.send_to(buf, target).await
    }

    fn local_addr(&self) -> util::Result<SocketAddr> {
        self.interna.local_addr()
    }

    fn remote_addr(&self) -> Option<SocketAddr> {
        self.interna.remote_addr()
    }

    async fn close(&self) -> util::Result<()> {
        self.interna.close().await
    }

    fn as_any(&self) -> &(dyn std::any::Any + Send + Sync) {
        self
    }
}

/// Gera as portas de retransmissão já com o filtro de destino.
struct GeradorFiltrado {
    interno: RelayAddressGeneratorRanges,
    cfg: Arc<ConfigTurn>,
}

#[async_trait]
impl RelayAddressGenerator for GeradorFiltrado {
    fn validate(&self) -> Result<(), turn::Error> {
        self.interno.validate()
    }

    fn supports_family(&self, use_ipv4: bool) -> bool {
        self.interno.supports_family(use_ipv4)
    }

    async fn allocate_conn(
        &self,
        use_ipv4: bool,
        requested_port: u16,
    ) -> Result<(Arc<dyn Conn + Send + Sync>, SocketAddr), turn::Error> {
        let (interna, endereco) = self.interno.allocate_conn(use_ipv4, requested_port).await?;
        let filtrada = ConexaoFiltrada {
            interna,
            cfg: Arc::clone(&self.cfg),
        };
        Ok((Arc::new(filtrada), endereco))
    }
}

/// Servidor TURN/STUN em execução.
pub struct Turn {
    servidor: Server,
    segredo: String,
    cfg: Arc<ConfigTurn>,
}

/// Escuta do servidor com o filtro de destino e a cota já aplicados.
fn escuta(
    conn: Arc<dyn Conn + Send + Sync>,
    cfg: &Arc<ConfigTurn>,
    cota: &Arc<Cota>,
    endereco: &str,
) -> ConnConfig {
    ConnConfig {
        conn: Arc::new(ConexaoComCota::new(conn, Arc::clone(cota))),
        relay_addr_generator: Box::new(GeradorFiltrado {
            interno: RelayAddressGeneratorRanges {
                relay_address: cfg.ip_publico,
                min_port: cfg.portas_min,
                max_port: cfg.portas_max,
                max_retries: 0,
                address: endereco.to_string(),
                net: Arc::new(Net::new(None)),
            },
            cfg: Arc::clone(cfg),
        }),
    }
}

/// Lê o certificado e a chave em PEM.
fn config_tls(tls: &ConfigTls) -> Result<Arc<rustls::ServerConfig>, String> {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    let certs = CertificateDer::pem_file_iter(&tls.cert)
        .and_then(|i| i.collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("TURN TLS: certificado ilegível: {e}"))?;
    let chave = PrivateKeyDer::from_pem_file(&tls.chave)
        .map_err(|e| format!("TURN TLS: chave ilegível: {e}"))?;
    let provedor = Arc::new(rustls::crypto::ring::default_provider());
    let cfg = rustls::ServerConfig::builder_with_provider(provedor)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("TURN TLS: {e}"))?
        .with_no_client_auth()
        .with_single_cert(certs, chave)
        .map_err(|e| format!("TURN TLS: certificado e chave não combinam: {e}"))?;
    Ok(Arc::new(cfg))
}

impl Turn {
    /// Sobe o STUN/TURN na porta configurada (UDP e TCP) e, se configurado, o TLS.
    pub async fn iniciar(cfg: ConfigTurn) -> Result<Turn, String> {
        let mut bytes = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut bytes);
        let segredo = hex::encode(bytes);
        let endereco = if cfg.ip_publico.is_ipv4() {
            "0.0.0.0"
        } else {
            "::"
        };
        let escutar = |porta: u16| {
            SocketAddr::new(
                endereco
                    .parse()
                    .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
                porta,
            )
        };
        let udp = tokio::net::UdpSocket::bind(escutar(cfg.porta))
            .await
            .map_err(|e| format!("TURN: não consegui ouvir a porta UDP {}: {e}", cfg.porta))?;
        let tcp = ConexaoTcp::ouvir(escutar(cfg.porta), None)
            .await
            .map_err(|e| format!("TURN: não consegui ouvir a porta TCP {}: {e}", cfg.porta))?;
        let cfg = Arc::new(cfg);
        let cota = Arc::new(Cota::new(LIMITE_POR_PESSOA));
        let mut escutas = vec![
            escuta(Arc::new(udp), &cfg, &cota, endereco),
            escuta(tcp, &cfg, &cota, endereco),
        ];
        if let Some(dados) = cfg.tls.as_ref() {
            let conn = ConexaoTcp::ouvir(escutar(dados.porta), Some(config_tls(dados)?))
                .await
                .map_err(|e| {
                    format!("TURN: não consegui ouvir a porta TLS {}: {e}", dados.porta)
                })?;
            escutas.push(escuta(conn, &cfg, &cota, endereco));
        }
        let (fechadas_tx, fechadas) = tokio::sync::mpsc::channel(1024);
        Arc::clone(&cota).vigiar_fechamentos(fechadas);
        let servidor = Server::new(ServerConfig {
            conn_configs: escutas,
            realm: "zylos".to_string(),
            auth_handler: Arc::new(Autorizacao::new(segredo.clone())),
            channel_bind_timeout: Duration::ZERO,
            alloc_close_notify: Some(fechadas_tx),
        })
        .await
        .map_err(|e| format!("TURN: falha ao iniciar: {e}"))?;
        Ok(Turn {
            servidor,
            segredo,
            cfg,
        })
    }

    /// Mensagem `{"tipo":"ice",…}` com STUN e a credencial TURN própria de `quem`,
    /// válida por `vida`.
    pub fn servidores_ice(&self, quem: &str, vida: Duration) -> Value {
        let agora = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        servidores_ice(&self.cfg, &self.segredo, quem, agora + vida.as_secs())
    }

    /// Para o servidor.
    pub async fn parar(&self) {
        let _ = self.servidor.close().await;
    }
}

fn servidores_ice(cfg: &ConfigTurn, segredo: &str, quem: &str, expira: u64) -> Value {
    let endereco = SocketAddr::new(cfg.ip_publico, cfg.porta);
    let (usuario, senha) = credenciais(segredo, quem, expira);
    let mut urls = vec![
        format!("turn:{endereco}?transport=udp"),
        format!("turn:{endereco}?transport=tcp"),
    ];
    if let Some(tls) = &cfg.tls {
        urls.push(format!("turns:{}:{}?transport=tcp", tls.dominio, tls.porta));
    }
    let servidores = json!([
        { "urls": [format!("stun:{endereco}")] },
        { "urls": urls, "username": usuario, "credential": senha },
    ]);
    let politica = if cfg.so_retransmissao { "relay" } else { "all" };
    json!({ "tipo": "ice", "politica": politica, "servidores": servidores })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cfg(ip: &str) -> ConfigTurn {
        ConfigTurn {
            ip_publico: ip.parse().unwrap(),
            porta: PORTA_PADRAO,
            portas_min: 49160,
            portas_max: 49559,
            so_retransmissao: false,
            tls: None,
            porta_sfu: None,
        }
    }

    fn pode(destino: &str, cfg: &ConfigTurn) -> bool {
        destino_permitido(destino.parse().unwrap(), cfg)
    }

    #[test]
    fn recusa_rede_interna_v4() {
        let c = cfg("203.0.113.10");
        for d in [
            "127.0.0.1:3000",
            "10.0.0.2:53",
            "172.16.4.4:80",
            "192.168.1.5:5000",
            "169.254.169.254:80",
            "100.64.0.1:5000",
            "100.127.255.1:5000",
            "0.1.2.3:5000",
            "224.0.0.1:5000",
            "255.255.255.255:5000",
            "198.18.0.1:5000",
            "240.0.0.1:5000",
        ] {
            assert!(!pode(d, &c), "{d} deveria ser recusado");
        }
        assert!(pode("100.128.0.1:5000", &c), "fora do CGNAT");
        assert!(pode("8.8.8.8:5000", &c));
    }

    #[test]
    fn proprio_servidor_so_nas_portas_de_retransmissao() {
        let c = cfg("203.0.113.10");
        assert!(pode("203.0.113.10:49160", &c));
        assert!(pode("203.0.113.10:49559", &c));
        assert!(!pode("203.0.113.10:49159", &c));
        assert!(!pode("203.0.113.10:40100", &c));
        let com_sfu = ConfigTurn {
            porta_sfu: Some(40100),
            ..cfg("203.0.113.10")
        };
        assert!(pode("203.0.113.10:40100", &com_sfu), "porta do SFU");
        assert!(!pode("203.0.113.10:40101", &com_sfu));
        assert!(!pode("203.0.113.10:49560", &c));
        assert!(!pode("203.0.113.10:22", &c));
        // Mesmo num teste local (IP público = loopback), só as portas da faixa passam.
        let local = cfg("127.0.0.1");
        assert!(pode("127.0.0.1:49170", &local));
        assert!(!pode("127.0.0.1:3000", &local));
    }

    #[test]
    fn recusa_rede_interna_v6_e_v4_mapeado() {
        let c = cfg("2001:4860::10");
        for d in [
            "[::1]:5000",
            "[::]:5000",
            "[fc00::2]:5000",
            "[fd12::1]:5000",
            "[fe80::3]:5000",
            "[ff02::1]:5000",
            "[2001:db8::1]:5000",
            "[64:ff9b::a00:1]:5000",
            "[::ffff:192.168.1.1]:5000",
            "[::ffff:127.0.0.1]:5000",
        ] {
            assert!(!pode(d, &c), "{d} deveria ser recusado");
        }
        assert!(pode("[2606:4700::1111]:5000", &c));
        assert!(pode("[::ffff:8.8.8.8]:5000", &c));
    }

    #[test]
    fn le_o_ambiente() {
        assert_eq!(de_valores(|_| None), None);
        let so_ip = de_valores(|c| (c == "ZYLOS_TURN_IP_PUBLICO").then(|| "203.0.113.10".into()));
        assert_eq!(so_ip, Some(cfg("203.0.113.10")));

        let tudo = de_valores(|c| {
            match c {
                "ZYLOS_TURN_IP_PUBLICO" => Some("2001:4860::1"),
                "ZYLOS_TURN_PORTA" => Some("5349"),
                "ZYLOS_TURN_PORTAS" => Some("60000-60100"),
                "ZYLOS_TURN_SO_RETRANSMISSAO" => Some("1"),
                _ => None,
            }
            .map(String::from)
        })
        .unwrap();
        assert_eq!(tudo.porta, 5349);
        assert_eq!((tudo.portas_min, tudo.portas_max), (60000, 60100));
        assert!(tudo.so_retransmissao);
        assert_eq!(tudo.tls, None);

        let com_tls = de_valores(|c| {
            match c {
                "ZYLOS_TURN_IP_PUBLICO" => Some("203.0.113.10"),
                "ZYLOS_TURN_TLS_DOMINIO" => Some("turn.exemplo.com"),
                "ZYLOS_TURN_TLS_CERT" => Some("/certs/turn.pem"),
                "ZYLOS_TURN_TLS_CHAVE" => Some("/certs/turn.key"),
                _ => None,
            }
            .map(String::from)
        })
        .unwrap();
        let tls = com_tls.tls.unwrap();
        assert_eq!((tls.dominio.as_str(), tls.porta), ("turn.exemplo.com", 443));

        // Valor inválido desliga em vez de subir diferente do pedido.
        for (chave, valor) in [
            ("ZYLOS_TURN_IP_PUBLICO", "não-é-ip"),
            ("ZYLOS_TURN_PORTA", "0"),
            ("ZYLOS_TURN_PORTAS", "50000-40000"),
            ("ZYLOS_TURN_PORTAS", "abc"),
            // TLS só pela metade.
            ("ZYLOS_TURN_TLS_DOMINIO", "turn.exemplo.com"),
            ("ZYLOS_TURN_TLS_CERT", "/certs/turn.pem"),
        ] {
            let lido = de_valores(|c| match c {
                c if c == chave => Some(valor.into()),
                "ZYLOS_TURN_IP_PUBLICO" => Some("203.0.113.10".into()),
                _ => None,
            });
            assert_eq!(lido, None, "{chave}={valor}");
        }
    }

    #[test]
    fn cada_pessoa_recebe_a_propria_credencial_e_o_servidor_aceita() {
        let mut c = cfg("203.0.113.10");
        c.tls = Some(ConfigTls {
            dominio: "turn.exemplo.com".into(),
            porta: 443,
            cert: PathBuf::new(),
            chave: PathBuf::new(),
        });
        let agora = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let ice = servidores_ice(&c, "segredo", "sala1/ana", agora + 600);
        assert_eq!(ice["tipo"], "ice");
        assert_eq!(ice["politica"], "all");
        assert_eq!(ice["servidores"][0]["urls"][0], "stun:203.0.113.10:3478");
        let turn = &ice["servidores"][1];
        assert_eq!(
            turn["urls"],
            json!([
                "turn:203.0.113.10:3478?transport=udp",
                "turn:203.0.113.10:3478?transport=tcp",
                "turns:turn.exemplo.com:443?transport=tcp",
            ])
        );
        let usuario = turn["username"].as_str().unwrap();
        assert_eq!(usuario, format!("{}:sala1/ana", agora + 600));
        let outra = servidores_ice(&c, "segredo", "sala1/bia", agora + 600);
        assert_ne!(outra["servidores"][1]["credential"], turn["credential"]);

        use turn::auth::AuthHandler;
        let origem: SocketAddr = "8.8.8.8:1".parse().unwrap();
        let aut = Autorizacao::new("segredo".into());
        assert!(aut.auth_handle(usuario, "zylos", origem).is_ok());
    }

    #[test]
    fn ipv6_vai_entre_colchetes_e_so_retransmissao_vira_relay() {
        let mut c = cfg("2001:4860::10");
        c.so_retransmissao = true;
        let ice = servidores_ice(&c, "s", "x", 1);
        assert_eq!(ice["politica"], "relay");
        assert_eq!(ice["servidores"][0]["urls"][0], "stun:[2001:4860::10]:3478");
    }
}
