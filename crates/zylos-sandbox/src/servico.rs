//! F80.5: serviço que fica de pé na sandbox nativa (uma API, um banco) e escuta só em
//! 127.0.0.1, na porta combinada.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::saida::AoVivo;

#[derive(Clone)]
pub struct Servico {
    /// A única porta em que o programa pode escutar.
    pub porta: u16,
    /// Ligado, o zylos mata o serviço com tudo o que ele abriu.
    pub parar: Arc<AtomicBool>,
    pub ao_vivo: AoVivo,
}

impl std::fmt::Debug for Servico {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Servico")
            .field("porta", &self.porta)
            .finish_non_exhaustive()
    }
}

impl Servico {
    pub(crate) fn parou(&self) -> Option<String> {
        self.parar
            .load(Ordering::SeqCst)
            .then(|| "parado a pedido".to_string())
    }
}

#[cfg(target_os = "linux")]
pub(crate) use linux::porta_indevida;

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashSet;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    /// Um socket de `/proc/net/tcp` ou `/proc/net/tcp6`.
    #[derive(Debug, PartialEq, Eq)]
    struct Soquete {
        local: (IpAddr, u16),
        remoto: (IpAddr, u16),
        ouvindo: bool,
        inode: u64,
    }

    /// O Landlock limita a porta, mas não o endereço: aqui o zylos confere se o grupo só
    /// fala com 127.0.0.1. Devolve o motivo para matar o programa.
    ///
    /// É uma conferência por amostra (a cada volta da espera), não um bloqueio: ela corta a
    /// conexão logo depois de aberta.
    pub(crate) fn porta_indevida(grupo: i32, porta: u16, servico: bool) -> Option<String> {
        let suspeitos: Vec<Soquete> = ["/proc/net/tcp", "/proc/net/tcp6"]
            .iter()
            .filter_map(|c| std::fs::read_to_string(c).ok())
            .flat_map(|t| soquetes(&t))
            .filter(|s| indevido(s, porta, servico))
            .collect();
        if suspeitos.is_empty() {
            return None;
        }
        let donos = inodes_do_grupo(grupo);
        let s = suspeitos.iter().find(|s| donos.contains(&s.inode))?;
        Some(if s.ouvindo {
            format!(
                "abriu a porta {} em {}; um serviço só pode escutar em 127.0.0.1, na porta {porta}",
                s.local.1, s.local.0
            )
        } else {
            "tentou conectar fora deste computador".to_string()
        })
    }

    fn indevido(s: &Soquete, porta: u16, servico: bool) -> bool {
        if s.ouvindo {
            servico && (s.local.1 != porta || !deste_computador(s.local.0))
        } else {
            s.remoto.1 != 0 && !deste_computador(s.remoto.0)
        }
    }

    fn deste_computador(ip: IpAddr) -> bool {
        ip.to_canonical().is_loopback()
    }

    /// Lê a tabela do kernel: `sl local remoto estado filas timer retr uid timeout inode ...`.
    fn soquetes(texto: &str) -> Vec<Soquete> {
        texto.lines().filter_map(soquete).collect()
    }

    fn soquete(linha: &str) -> Option<Soquete> {
        let c: Vec<&str> = linha.split_whitespace().collect();
        Some(Soquete {
            local: endereco(c.get(1)?)?,
            remoto: endereco(c.get(2)?)?,
            ouvindo: *c.get(3)? == "0A",
            inode: c.get(9)?.parse().ok()?,
        })
    }

    /// `0100007F:1F40`: palavras de 32 bits na ordem da máquina, e a porta em hexadecimal.
    fn endereco(texto: &str) -> Option<(IpAddr, u16)> {
        let (ip, porta) = texto.split_once(':')?;
        let porta = u16::from_str_radix(porta, 16).ok()?;
        let palavra = |i: usize| {
            let p = u32::from_str_radix(ip.get(i * 8..i * 8 + 8)?, 16).ok()?;
            Some(p.to_ne_bytes())
        };
        let ip = match ip.len() {
            8 => IpAddr::V4(Ipv4Addr::from(palavra(0)?)),
            32 => {
                let mut b = [0u8; 16];
                for (i, pedaco) in b.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    *pedaco = palavra(i)?;
                }
                IpAddr::V6(Ipv6Addr::from(b))
            }
            _ => return None,
        };
        Some((ip, porta))
    }

    fn inodes_do_grupo(grupo: i32) -> HashSet<u64> {
        let mut inodes = HashSet::new();
        for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
            let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else {
                continue;
            };
            if grupo_de(&stat) != Some(grupo) {
                continue;
            }
            let fds = std::fs::read_dir(e.path().join("fd"));
            inodes.extend(fds.into_iter().flatten().flatten().filter_map(|fd| {
                let alvo = std::fs::read_link(fd.path()).ok()?;
                let alvo = alvo.to_str()?.strip_prefix("socket:[")?;
                alvo.strip_suffix(']')?.parse::<u64>().ok()
            }));
        }
        inodes
    }

    /// Grupo de um `/proc/<pid>/stat` (o nome, entre parênteses, pode ter espaços).
    fn grupo_de(stat: &str) -> Option<i32> {
        let (_, resto) = stat.rsplit_once(')')?;
        resto.split_whitespace().nth(2)?.parse().ok()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn linha(local: &str, remoto: &str, estado: &str) -> String {
            format!(
                " 0: {local} {remoto} {estado} 00000000:00000000 00:00000000 00000000  1000        0 12345 1 0000000000000000 100 0 0 10 0\n"
            )
        }

        #[test]
        fn cabecalho_nao_vira_soquete() {
            let t = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";
            assert!(soquetes(t).is_empty());
        }

        #[test]
        fn servico_so_escuta_em_casa_e_na_porta_dele() {
            let ler = |l: &str| soquetes(&linha(l, "00000000:0000", "0A")).remove(0);
            let casa = ler("0100007F:1F40");
            assert_eq!(casa.local, (IpAddr::V4(Ipv4Addr::LOCALHOST), 8000));
            assert_eq!(casa.inode, 12345);
            assert!(!indevido(&casa, 8000, true));
            assert!(indevido(&casa, 9000, true));
            assert!(indevido(&ler("00000000:1F40"), 8000, true));
        }

        #[test]
        fn ipv6_local_e_ipv4_mapeado_sao_de_casa() {
            let zero = "00000000000000000000000000000000:0000";
            for l in [
                "00000000000000000000000001000000:1F40",
                "0000000000000000FFFF00000100007F:1F40",
            ] {
                let s = soquetes(&linha(l, zero, "0A")).remove(0);
                assert!(!indevido(&s, 8000, true), "{s:?}");
            }
        }

        #[test]
        fn conexao_para_fora_e_indevida() {
            let para = |r: &str| soquetes(&linha("0100007F:9C40", r, "02")).remove(0);
            assert!(!indevido(&para("0100007F:1F40"), 8000, false));
            assert!(indevido(&para("08080808:1F40"), 8000, false));
        }
    }
}
