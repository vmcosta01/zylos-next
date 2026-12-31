#![allow(
    unsafe_code,
    reason = "chamadas ao sistema (Windows/Unix) para ler disco e memória"
)]

//! Vigia de disco e memória do PC (F79.6).
//!
//! Disco cheio parou o trabalho 12 horas; vários compiladores juntos esgotaram a memória.
//! [`falta`] é pura: diz o que está abaixo do mínimo. [`ler`] lê o estado de verdade.
//! [`vigiar`] avisa uma vez quando passa do limite e uma quando volta; nada é apagado sozinho.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

/// Um disco (unidade no Windows, caminho no unix).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Disco {
    pub unidade: String,
    pub livre: u64,
    pub total: u64,
}

/// A memória do PC.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Memoria {
    pub livre: u64,
    pub total: u64,
}

/// Uma leitura de disco e memória.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Leitura {
    pub discos: Vec<Disco>,
    pub memoria: Option<Memoria>,
}

/// Os mínimos aceitáveis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limites {
    pub disco_pct: u8,
    pub memoria_pct: u8,
    pub espera: Duration,
}

impl Limites {
    /// `ZYLOS_DISCO_MIN_PCT` (padrão 10), `ZYLOS_MEMORIA_MIN_PCT` (padrão 15), 0 a 90,
    /// 0 = não olha; `ZYLOS_RECURSOS_ESPERA_S` (padrão 100, menos que os 120 s de folga das
    /// ferramentas pesadas, senão o motivo se perdia em "tempo esgotado"). Inválido = padrão.
    pub fn do_ambiente() -> Self {
        Self {
            disco_pct: pct("ZYLOS_DISCO_MIN_PCT", 10),
            memoria_pct: pct("ZYLOS_MEMORIA_MIN_PCT", 15),
            espera: Duration::from_secs(
                std::env::var("ZYLOS_RECURSOS_ESPERA_S")
                    .ok()
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .unwrap_or(100),
            ),
        }
    }
}

fn pct(nome: &str, padrao: u8) -> u8 {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.trim().parse::<u8>().ok())
        .filter(|n| *n <= 90)
        .unwrap_or(padrao)
}

/// Uma frase por limite passado; total 0 é ignorado.
pub fn falta(l: &Leitura, lim: &Limites) -> Vec<String> {
    let discos = l.discos.iter().map(|d| {
        let nome = format!("disco {}", d.unidade);
        (nome, d.livre, d.total, lim.disco_pct)
    });
    let memoria = l
        .memoria
        .iter()
        .map(|m| ("memória".to_string(), m.livre, m.total, lim.memoria_pct));
    discos
        .chain(memoria)
        .filter_map(|(nome, livre, total, minimo)| {
            let pct = (livre * 100).checked_div(total)?;
            (pct < u64::from(minimo)).then(|| {
                format!(
                    "{nome} com {pct}% livre ({} de {}); o mínimo é {minimo}%",
                    gb(livre),
                    gb(total)
                )
            })
        })
        .collect()
}

fn gb(bytes: u64) -> String {
    let gb = bytes as f64 / 1_073_741_824.0;
    if gb >= 10.0 {
        format!("{} GB", gb.round() as u64)
    } else {
        format!("{gb:.1} GB")
    }
}

/// Lê a memória e os discos da pasta atual, da temporária e dos dados do zylos. Leitura que
/// falha fica de fora; nunca trava o trabalho.
pub fn ler() -> Leitura {
    let pastas = [
        std::env::current_dir().ok(),
        Some(std::env::temp_dir()),
        std::env::var_os("ZYLOS_DADOS").map(PathBuf::from),
    ];
    let mut discos: Vec<Disco> = Vec::new();
    for disco in pastas.into_iter().flatten().filter_map(|p| disco_de(&p)) {
        if !discos.iter().any(|d| d.unidade == disco.unidade) {
            discos.push(disco);
        }
    }
    Leitura {
        discos,
        memoria: memoria(),
    }
}

#[cfg(windows)]
fn disco_de(caminho: &Path) -> Option<Disco> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let caminho = std::path::absolute(caminho).ok()?;
    let raiz = caminho.ancestors().last()?;
    let raiz_w: Vec<u16> = raiz.as_os_str().encode_wide().chain([0]).collect();
    let (mut livre, mut total) = (0u64, 0u64);
    // SAFETY: `raiz_w` termina em zero e vive até o fim da chamada; `livre` e `total` são
    // escritos só durante ela; o último ponteiro pode ser nulo.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            raiz_w.as_ptr(),
            &mut livre,
            &mut total,
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then(|| Disco {
        unidade: raiz.display().to_string(),
        livre,
        total,
    })
}

/// A unidade é a pasta mais alta ainda no mesmo sistema de arquivos (o ponto de montagem).
#[cfg(unix)]
fn disco_de(caminho: &Path) -> Option<Disco> {
    use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
    let caminho = caminho.canonicalize().ok()?;
    let dispositivo = caminho.metadata().ok()?.dev();
    let montagem = caminho
        .ancestors()
        .take_while(|p| p.metadata().is_ok_and(|m| m.dev() == dispositivo))
        .last()?;
    let nome = std::ffi::CString::new(montagem.as_os_str().as_bytes()).ok()?;
    // SAFETY: `statvfs` é só números; zerada é um valor válido.
    let mut vfs: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `nome` termina em zero e `vfs` é escrita só durante a chamada.
    if unsafe { libc::statvfs(nome.as_ptr(), &mut vfs) } != 0 {
        return None;
    }
    #[allow(
        clippy::unnecessary_cast,
        reason = "os campos são u32 no macOS e u64 no Linux"
    )]
    let bytes = |blocos| (blocos as u64).saturating_mul(vfs.f_frsize as u64);
    Some(Disco {
        unidade: montagem.display().to_string(),
        livre: bytes(vfs.f_bavail),
        total: bytes(vfs.f_blocks),
    })
}

#[cfg(windows)]
fn memoria() -> Option<Memoria> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: a struct é só números; zerada é um valor válido.
    let mut estado: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    estado.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: `estado` é um ponteiro válido e tem `dwLength` correto.
    let ok = unsafe { GlobalMemoryStatusEx(&mut estado) };
    if ok == 0 {
        return None;
    }
    Some(Memoria {
        livre: estado.ullAvailPhys,
        total: estado.ullTotalPhys,
    })
}

#[cfg(target_os = "linux")]
fn memoria() -> Option<Memoria> {
    let texto = std::fs::read_to_string("/proc/meminfo").ok()?;
    let campo = |nome: &str| {
        let linha = texto.lines().find_map(|l| l.strip_prefix(nome))?;
        let kb: u64 = linha.split_whitespace().next()?.parse().ok()?;
        Some(kb * 1024)
    };
    Some(Memoria {
        livre: campo("MemAvailable:")?,
        total: campo("MemTotal:")?,
    })
}

#[cfg(all(unix, not(target_os = "linux")))]
fn memoria() -> Option<Memoria> {
    None
}

/// O que mudou de um instante para o outro.
#[derive(Debug, Clone, PartialEq)]
pub enum Mudanca {
    Baixou(Vec<String>),
    Voltou,
}

/// Um passo da vigia: avisa uma vez quando passa do limite e uma quando volta;
/// enquanto continua baixo, `None`.
pub fn mudanca(aviso_dado: &mut bool, faltas: Vec<String>) -> Option<Mudanca> {
    let baixo = !faltas.is_empty();
    if baixo == *aviso_dado {
        return None;
    }
    *aviso_dado = baixo;
    Some(if baixo {
        Mudanca::Baixou(faltas)
    } else {
        Mudanca::Voltou
    })
}

/// Liga a vigia (uma por processo): confere a cada 60 s.
pub fn vigiar(ao_mudar: impl Fn(Mudanca) + Send + 'static) {
    static LIGADA: std::sync::Once = std::sync::Once::new();
    LIGADA.call_once(|| {
        tokio::spawn(async move {
            let mut aviso_dado = false;
            let mut relogio = tokio::time::interval(Duration::from_secs(60));
            loop {
                relogio.tick().await;
                let Ok(leitura) = tokio::task::spawn_blocking(ler).await else {
                    continue;
                };
                let lim = Limites::do_ambiente();
                if let Some(m) = mudanca(&mut aviso_dado, falta(&leitura, &lim)) {
                    ao_mudar(m);
                }
            }
        });
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    fn leitura(discos: Vec<Disco>, memoria: Option<Memoria>) -> Leitura {
        Leitura { discos, memoria }
    }

    fn disco(livre: u64, total: u64) -> Disco {
        Disco {
            unidade: "C:\\".to_string(),
            livre,
            total,
        }
    }

    fn lim(disco_pct: u8, memoria_pct: u8) -> Limites {
        Limites {
            disco_pct,
            memoria_pct,
            espera: Duration::from_secs(600),
        }
    }

    #[test]
    fn igual_ao_limite_nao_falta() {
        let l = leitura(
            vec![disco(10, 100)],
            Some(Memoria {
                livre: 15,
                total: 100,
            }),
        );
        assert!(falta(&l, &lim(10, 15)).is_empty());
    }

    #[test]
    fn abaixo_do_limite_falta() {
        let l = leitura(
            vec![disco(6, 100)],
            Some(Memoria {
                livre: 9,
                total: 100,
            }),
        );
        let f = falta(&l, &lim(10, 15));
        assert_eq!(f.len(), 2);
        assert!(f[0].contains("disco C:\\ com 6% livre"));
        assert!(f[0].contains("o mínimo é 10%"));
        assert!(f[1].contains("memória com 9% livre"));
        assert!(f[1].contains("o mínimo é 15%"));
    }

    #[test]
    fn zero_desliga() {
        let l = leitura(
            vec![disco(0, 100)],
            Some(Memoria {
                livre: 0,
                total: 100,
            }),
        );
        assert!(falta(&l, &lim(0, 0)).is_empty());
    }

    #[test]
    fn total_zero_ignorado() {
        let l = leitura(vec![disco(0, 0)], Some(Memoria { livre: 0, total: 0 }));
        assert!(falta(&l, &lim(10, 15)).is_empty());
    }

    #[test]
    fn mudanca_avisa_uma_vez_e_avisa_a_volta() {
        let mut aviso = false;
        assert_eq!(
            mudanca(&mut aviso, vec!["disco baixo".to_string()]),
            Some(Mudanca::Baixou(vec!["disco baixo".to_string()]))
        );
        assert_eq!(mudanca(&mut aviso, vec!["disco baixo".to_string()]), None);
        assert_eq!(mudanca(&mut aviso, vec![]), Some(Mudanca::Voltou));
        assert_eq!(mudanca(&mut aviso, vec![]), None);
    }

    #[test]
    fn ler_devolve_disco() {
        let l = ler();
        assert!(l.discos.iter().any(|d| d.total > 0), "{:?}", l.discos);
        #[cfg(any(target_os = "linux", windows))]
        assert!(l.memoria.is_some());
    }
}
