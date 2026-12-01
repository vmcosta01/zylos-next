//! Regras de quem pode falar com a porta do celular (29.B2; a camada `so_celular` vem no 29.B4).
//!
//! O pareamento é a única rota sem token: o código é o segredo. Por isso ele só aceita origem
//! de rede privada (SEGURANCA E6) e no máximo [`PEDIDOS_POR_MINUTO`] pedidos por minuto por
//! endereço de origem (SEGURANCA S2), além do fechamento depois de 10 erros que fica no
//! [`crate::relay_api::RelayStore`].

use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Mutex;

/// Pedidos de pareamento aceitos por endereço de origem numa janela de 60 s (acerto ou erro).
pub const PEDIDOS_POR_MINUTO: usize = 5;

/// Origem que pode pedir pareamento: RFC 1918, 100.64/10 (Tailscale/CGNAT), link-local,
/// ULA `fc00::/7` e loopback (o próprio PC, `adb reverse` no emulador). IPv4 mapeado em IPv6
/// conta como o IPv4.
pub fn origem_privada(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            v6.is_loopback() || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80
        }
    }
}

/// Janela deslizante de pedidos por origem, em memória.
#[derive(Debug, Default)]
pub struct LimitePorOrigem {
    pedidos: Mutex<HashMap<IpAddr, VecDeque<u64>>>,
}

impl LimitePorOrigem {
    /// Registra um pedido de `ip` em `agora` (segundos). `false` se passou do limite; o
    /// pedido recusado não conta, para quem espera um minuto voltar a passar.
    pub fn permitir(&self, ip: IpAddr, agora: u64) -> bool {
        let mut mapa = self.pedidos.lock().unwrap_or_else(|p| p.into_inner());
        // Limpa origens paradas para o mapa não crescer sem fim.
        if mapa.len() > 1024 {
            mapa.retain(|_, v| v.back().is_some_and(|t| t + 60 > agora));
        }
        let fila = mapa.entry(ip.to_canonical()).or_default();
        while fila.front().is_some_and(|t| t + 60 <= agora) {
            fila.pop_front();
        }
        if fila.len() >= PEDIDOS_POR_MINUTO {
            return false;
        }
        fila.push_back(agora);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn pareamento_origem_publica_recusada() {
        for ok in [
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.0.10",
            "100.64.0.1",
            "100.127.255.254",
            "169.254.1.1",
            "127.0.0.1",
            "::1",
            "fd7a:115c:a1e0::1",
            "fe80::1",
            "::ffff:192.168.0.10",
        ] {
            assert!(origem_privada(ip(ok)), "{ok} devia ser privada");
        }
        for ruim in [
            "8.8.8.8",
            "172.32.0.1",
            "100.128.0.1",
            "100.63.255.255",
            "192.169.0.1",
            "2001:db8::1",
            "2800:3f0::1",
            "::ffff:8.8.8.8",
        ] {
            assert!(!origem_privada(ip(ruim)), "{ruim} devia ser pública");
        }
    }

    #[test]
    fn pareamento_limite_por_ip() {
        let l = LimitePorOrigem::default();
        let a = ip("192.168.0.5");
        for i in 0..PEDIDOS_POR_MINUTO as u64 {
            assert!(l.permitir(a, 100 + i));
        }
        assert!(
            !l.permitir(a, 110),
            "o sexto no mesmo minuto passa do limite"
        );
        assert!(
            l.permitir(ip("192.168.0.6"), 110),
            "outra origem tem a própria conta"
        );
        assert!(
            !l.permitir(ip("::ffff:192.168.0.5"), 110),
            "IPv4 mapeado conta como o mesmo"
        );
        assert!(l.permitir(a, 160), "o primeiro pedido saiu da janela");
        assert!(!l.permitir(a, 160));
    }
}
