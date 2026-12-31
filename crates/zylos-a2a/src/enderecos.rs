//! Endereços que o zylos não alcança nem a pedido do operador (F34.15): link-local e
//! metadados de nuvem. Loopback e rede local passam, porque é onde ficam as máquinas de casa.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};

/// O IPv4 que um IPv6 carrega: mapeado (`::ffff:a.b.c.d`), compatível (`::a.b.c.d`),
/// NAT64 (`64:ff9b::/96` e `64:ff9b:1::/48`) ou 6to4 (`2002::/16`).
pub fn ipv4_embutido(v6: Ipv6Addr) -> Option<Ipv4Addr> {
    if v6.is_loopback() || v6.is_unspecified() {
        return None;
    }
    let de = |a: u16, b: u16| Ipv4Addr::from((u32::from(a) << 16) | u32::from(b));
    match v6.segments() {
        [0, 0, 0, 0, 0, 0 | 0xffff, a, b]
        | [0x64, 0xff9b, 0, 0, 0, 0, a, b]
        | [0x64, 0xff9b, 1, _, _, _, a, b]
        | [0x2002, a, b, ..] => Some(de(a, b)),
        _ => None,
    }
}

pub fn link_local_ou_metadados(ip: IpAddr) -> bool {
    match ip {
        // O 100.100.100.200 é o serviço de metadados da Alibaba; o 169.254.169.254, dos outros.
        IpAddr::V4(v4) => v4.is_link_local() || v4 == Ipv4Addr::new(100, 100, 100, 200),
        IpAddr::V6(v6) => match ipv4_embutido(v6) {
            Some(v4) => link_local_ou_metadados(v4.into()),
            None => {
                (v6.segments()[0] & 0xffc0) == 0xfe80
                    // Metadados da AWS em IPv6.
                    || v6 == Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254)
            }
        },
    }
}

/// `true` quando o host da URL é um IP proibido escrito direto. O reqwest não chama o
/// resolvedor nesse caso, então quem usa o [`ResolvedorSeguro`] confere isto antes.
pub fn ip_literal_proibido(u: &reqwest::Url) -> bool {
    u.host_str()
        .map(|h| h.trim_start_matches('[').trim_end_matches(']'))
        .and_then(|h| h.parse().ok())
        .is_some_and(link_local_ou_metadados)
}

/// Resolve o nome e recusa se algum endereço for proibido. O reqwest conecta nos endereços
/// devolvidos aqui, sem resolver de novo.
pub struct ResolvedorSeguro;

impl Resolve for ResolvedorSeguro {
    fn resolve(&self, nome: Name) -> Resolving {
        Box::pin(async move {
            let enderecos: Vec<_> = tokio::net::lookup_host((nome.as_str(), 0)).await?.collect();
            if enderecos.iter().any(|e| link_local_ou_metadados(e.ip())) {
                return Err(format!(
                    "{} aponta para um endereço link-local ou de metadados",
                    nome.as_str()
                )
                .into());
            }
            Ok(Box::new(enderecos.into_iter()) as Addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_link_local_e_metadados_do_resto() {
        for (ip, esperado) in [
            ("169.254.169.254", true),
            ("100.100.100.200", true),
            ("fe80::1", true),
            ("fd00:ec2::254", true),
            ("::ffff:169.254.169.254", true),
            ("::169.254.169.254", true),
            ("64:ff9b::169.254.169.254", true),
            ("64:ff9b:1::169.254.169.254", true),
            ("2002:a9fe:a9fe::", true),
            ("127.0.0.1", false),
            ("::1", false),
            ("10.0.0.1", false),
            ("192.168.1.1", false),
            ("fd00::1", false),
            ("93.184.216.34", false),
            ("64:ff9b::93.184.216.34", false),
        ] {
            assert_eq!(
                link_local_ou_metadados(ip.parse().unwrap()),
                esperado,
                "{ip}"
            );
        }
    }

    #[test]
    fn ip_escrito_na_url() {
        let proibido = |u: &str| ip_literal_proibido(&reqwest::Url::parse(u).unwrap());
        assert!(proibido("http://169.254.169.254/latest"));
        assert!(
            proibido("http://2852039166/"),
            "decimal vira 169.254.169.254"
        );
        assert!(proibido("http://[fe80::1]:80/"));
        assert!(!proibido("http://192.168.0.10:3000/"));
        assert!(!proibido("https://exemplo.dev/"));
    }
}
