//! F61.15: acordar um computador pela rede (Wake-on-LAN).
//!
//! O "pacote mágico" são 6 bytes `0xFF` seguidos do endereço físico (MAC) da placa de rede
//! repetido 16 vezes, mandado por UDP para o endereço de broadcast da rede local. Quem manda
//! precisa estar na mesma rede do PC desligado: um aparelho que fica ligado em casa (outro
//! computador, um Raspberry Pi, um celular velho com o zylos) recebe o pedido pelo Telegram ou
//! pela API e manda o pacote.
//!
//! Os computadores que podem ser acordados ficam em `ZYLOS_ACORDAR`, no formato
//! `nome=MAC[@broadcast[:porta]]` separados por `;`, por exemplo
//! `pc=AA:BB:CC:DD:EE:FF@192.168.0.255;notebook=11-22-33-44-55-66`. Sem broadcast vale
//! `255.255.255.255`; sem porta, 9.
//!
//! # Examples
//!
//! ```
//! use zylos_ferramentas::acordar::{alvos, pacote};
//! let a = alvos("pc=AA:BB:CC:DD:EE:FF@192.168.0.255").unwrap();
//! assert_eq!(a[0].nome, "pc");
//! let p = pacote(a[0].mac);
//! assert_eq!(&p[..6], &[0xFF; 6]);
//! assert_eq!(&p[6..12], &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
//! ```

use std::net::{Ipv4Addr, SocketAddrV4};

/// Porta padrão do Wake-on-LAN.
pub const PORTA: u16 = 9;
/// Quantas vezes o pacote sai (UDP pode perder um).
const REPETICOES: usize = 3;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroAcordar {
    #[error("MAC inválido: {0} (use AA:BB:CC:DD:EE:FF)")]
    Mac(String),
    #[error("entrada inválida em ZYLOS_ACORDAR: {0} (use nome=MAC[@broadcast[:porta]])")]
    Entrada(String),
    #[error("nome repetido em ZYLOS_ACORDAR: {0}")]
    Repetido(String),
    #[error("falha ao mandar o pacote: {0}")]
    Envio(String),
}

/// Um computador que pode ser acordado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alvo {
    pub nome: String,
    pub mac: [u8; 6],
    pub broadcast: Ipv4Addr,
    pub porta: u16,
}

/// `AA:BB:CC:DD:EE:FF`, `AA-BB-CC-DD-EE-FF` ou `AABBCCDDEEFF`.
pub fn mac(s: &str) -> Result<[u8; 6], ErroAcordar> {
    let hex: String = s
        .trim()
        .chars()
        .filter(|c| *c != ':' && *c != '-')
        .collect();
    if hex.len() != 12 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ErroAcordar::Mac(s.trim().to_string()));
    }
    let mut m = [0u8; 6];
    for (i, b) in m.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| ErroAcordar::Mac(s.trim().to_string()))?;
    }
    Ok(m)
}

/// O pacote mágico: 6 × `0xFF` e o MAC 16 vezes.
pub fn pacote(mac: [u8; 6]) -> [u8; 102] {
    let mut p = [0xFFu8; 102];
    for i in 0..16 {
        p[6 + i * 6..12 + i * 6].copy_from_slice(&mac);
    }
    p
}

/// Lê a lista de `ZYLOS_ACORDAR`.
pub fn alvos(texto: &str) -> Result<Vec<Alvo>, ErroAcordar> {
    let mut v: Vec<Alvo> = Vec::new();
    for parte in texto.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (nome, resto) = parte
            .split_once('=')
            .ok_or_else(|| ErroAcordar::Entrada(parte.into()))?;
        let nome = nome.trim();
        if nome.is_empty() || nome.chars().any(char::is_whitespace) {
            return Err(ErroAcordar::Entrada(parte.into()));
        }
        let (m, destino) = match resto.split_once('@') {
            Some((m, d)) => (m, Some(d.trim())),
            None => (resto, None),
        };
        let (broadcast, porta) = match destino {
            None => (Ipv4Addr::BROADCAST, PORTA),
            Some(d) => {
                let (ip, porta) = match d.split_once(':') {
                    Some((ip, p)) => (
                        ip,
                        p.parse::<u16>()
                            .ok()
                            .filter(|p| *p > 0)
                            .ok_or_else(|| ErroAcordar::Entrada(parte.into()))?,
                    ),
                    None => (d, PORTA),
                };
                let ip: Ipv4Addr = ip.parse().map_err(|_| ErroAcordar::Entrada(parte.into()))?;
                (ip, porta)
            }
        };
        if v.iter().any(|a| a.nome == nome) {
            return Err(ErroAcordar::Repetido(nome.into()));
        }
        v.push(Alvo {
            nome: nome.into(),
            mac: mac(m)?,
            broadcast,
            porta,
        });
    }
    Ok(v)
}

/// Os alvos de `ZYLOS_ACORDAR` (lista vazia se não definida).
pub fn alvos_do_ambiente() -> Result<Vec<Alvo>, ErroAcordar> {
    alvos(&std::env::var("ZYLOS_ACORDAR").unwrap_or_default())
}

/// Manda o pacote mágico ao alvo, três vezes. Cancelar no meio (soltar o future) só deixa de
/// mandar as repetições que faltam.
pub async fn enviar(alvo: &Alvo) -> Result<(), ErroAcordar> {
    let erro = |e: std::io::Error| ErroAcordar::Envio(e.to_string());
    let s = tokio::net::UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0))
        .await
        .map_err(erro)?;
    s.set_broadcast(true).map_err(erro)?;
    let p = pacote(alvo.mac);
    let destino = SocketAddrV4::new(alvo.broadcast, alvo.porta);
    for _ in 0..REPETICOES {
        s.send_to(&p, destino).await.map_err(erro)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_em_tres_formatos_e_recusa_lixo() {
        let m = [0xAA, 0xBB, 0xCC, 0x01, 0x02, 0x0F];
        assert_eq!(mac("aa:bb:cc:01:02:0f"), Ok(m));
        assert_eq!(mac("AA-BB-CC-01-02-0F"), Ok(m));
        assert_eq!(mac(" AABBCC01020F "), Ok(m));
        for ruim in [
            "",
            "AA:BB:CC:01:02",
            "AA:BB:CC:01:02:0G",
            "AABBCC01020F00",
            "+A:BB:CC:01:02:0F",
        ] {
            assert!(mac(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn pacote_tem_cabecalho_e_16_copias() {
        let m = [1, 2, 3, 4, 5, 6];
        let p = pacote(m);
        assert_eq!(&p[..6], &[0xFF; 6]);
        for i in 0..16 {
            assert_eq!(&p[6 + i * 6..12 + i * 6], &m, "cópia {i}");
        }
    }

    #[test]
    fn lista_com_broadcast_porta_e_padroes() {
        let a = alvos(" pc=AA:BB:CC:DD:EE:FF@192.168.0.255:7 ; note=112233445566 ;").unwrap();
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].broadcast, Ipv4Addr::new(192, 168, 0, 255));
        assert_eq!(a[0].porta, 7);
        assert_eq!(a[1].broadcast, Ipv4Addr::BROADCAST);
        assert_eq!(a[1].porta, PORTA);
        assert_eq!(alvos("").unwrap(), vec![]);
        for ruim in [
            "pc",
            "=AA:BB:CC:DD:EE:FF",
            "meu pc=AA:BB:CC:DD:EE:FF",
            "pc=AA:BB:CC:DD:EE:FF@rede",
            "pc=AA:BB:CC:DD:EE:FF@10.0.0.255:0",
            "pc=AA:BB:CC:DD:EE:FF@10.0.0.255:99999",
        ] {
            assert!(alvos(ruim).is_err(), "{ruim}");
        }
        assert_eq!(
            alvos("pc=112233445566;pc=665544332211"),
            Err(ErroAcordar::Repetido("pc".into()))
        );
    }

    #[tokio::test]
    async fn pacote_chega_por_udp() {
        let r = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let porta = r.local_addr().unwrap().port();
        let alvo = Alvo {
            nome: "pc".into(),
            mac: [9, 8, 7, 6, 5, 4],
            broadcast: Ipv4Addr::LOCALHOST,
            porta,
        };
        enviar(&alvo).await.unwrap();
        let mut buf = [0u8; 200];
        let n = r.recv(&mut buf).await.unwrap();
        assert_eq!(n, 102);
        assert_eq!(buf[..102], pacote([9, 8, 7, 6, 5, 4]));
    }
}
