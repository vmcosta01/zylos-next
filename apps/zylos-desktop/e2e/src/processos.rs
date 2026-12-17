//! Processos de verdade: o app, o gateway embutido, a WebView e a memória deles.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use sysinfo::{Pid, ProcessesToUpdate, System};

pub const GATEWAY: &str = "zylos-gateway";

fn sistema() -> System {
    let mut s = System::new();
    s.refresh_processes(ProcessesToUpdate::All, true);
    s
}

/// O nome sem `.exe`.
fn base(nome: &std::ffi::OsStr) -> String {
    let n = nome.to_string_lossy().to_lowercase();
    n.strip_suffix(".exe").map(str::to_string).unwrap_or(n)
}

/// O nome do processo (sem `.exe`), se ele existe.
pub fn nome(pid: u32) -> Option<String> {
    sistema()
        .process(Pid::from_u32(pid))
        .map(|p| base(p.name()))
}

/// Processos com esse nome (sem `.exe`; no Linux o nome vem cortado em 15 letras).
pub fn com_nome(nome: &str) -> Vec<u32> {
    let alvo = nome.to_lowercase();
    sistema()
        .processes()
        .iter()
        .filter(|(_, p)| {
            let n = base(p.name());
            n == alvo || (n.len() == 15 && alvo.starts_with(&n))
        })
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

/// Os pids dos processos cujo nome tem o pedaço.
pub fn pids_com(pedaco: &str) -> Vec<u32> {
    let p = pedaco.to_lowercase();
    sistema()
        .processes()
        .iter()
        .filter(|(_, x)| base(x.name()).contains(&p))
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

/// Os processos cujo nome tem algum dos pedaços, como "nome (pid)", para o diagnóstico.
pub fn listar(pedacos: &[&str]) -> Vec<String> {
    let mut l: Vec<String> = sistema()
        .processes()
        .iter()
        .filter_map(|(pid, p)| {
            let n = base(p.name());
            pedacos
                .iter()
                .any(|x| n.contains(x))
                .then(|| format!("{n} ({pid})"))
        })
        .collect();
    l.sort();
    l
}

pub fn vivo(pid: u32) -> bool {
    sistema().process(Pid::from_u32(pid)).is_some()
}

pub fn matar(pid: u32) -> bool {
    sistema()
        .process(Pid::from_u32(pid))
        .map(|p| p.kill())
        .unwrap_or(false)
}

/// Espera até não sobrar nenhum processo com o nome.
pub async fn esperar_sumir(nome: &str, tempo: Duration) -> Result<()> {
    let fim = Instant::now() + tempo;
    loop {
        let l = com_nome(nome);
        if l.is_empty() {
            return Ok(());
        }
        if Instant::now() >= fim {
            bail!("{} processo(s) {nome} continuam rodando: {l:?}", l.len());
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

/// Espera aparecer um processo com o nome que não está em `fora`.
pub async fn esperar_novo(nome: &str, fora: &[u32], tempo: Duration) -> Result<u32> {
    let fim = Instant::now() + tempo;
    loop {
        if let Some(p) = com_nome(nome).into_iter().find(|p| !fora.contains(p)) {
            return Ok(p);
        }
        if Instant::now() >= fim {
            bail!("nenhum processo {nome} novo em {tempo:?}");
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

/// A memória do app com todos os descendentes (WebView, gateway).
pub struct Arvore {
    /// Soma da memória residente (no Windows, o working set). Conta mais de uma vez as
    /// páginas divididas entre os processos da WebView2.
    pub residente: u64,
    /// Soma da memória privada (no Windows, o "private bytes" de cada processo); `None`
    /// fora do Windows.
    pub privada: Option<u64>,
    /// Cada processo com a residente e a privada, da maior para a menor.
    pub partes: Vec<(String, u64, Option<u64>)>,
}

/// A memória do processo e de todos os descendentes.
pub fn memoria_da_arvore(raiz: u32) -> Arvore {
    let s = sistema();
    let mut dentro: HashSet<Pid> = HashSet::from([Pid::from_u32(raiz)]);
    // Os filhos aparecem em qualquer ordem: repete até não crescer mais.
    loop {
        let antes = dentro.len();
        for (pid, p) in s.processes() {
            if p.parent().is_some_and(|pai| dentro.contains(&pai)) {
                dentro.insert(*pid);
            }
        }
        if dentro.len() == antes {
            break;
        }
    }
    let mut partes: Vec<(String, u64, Option<u64>)> = dentro
        .iter()
        .filter_map(|pid| s.process(*pid).map(|p| (pid.as_u32(), p)))
        .map(|(pid, p)| {
            (
                p.name().to_string_lossy().into_owned(),
                p.memory(),
                memoria_privada(pid),
            )
        })
        .collect();
    partes.sort_by_key(|a| std::cmp::Reverse(a.1));
    Arvore {
        residente: partes.iter().map(|p| p.1).sum(),
        privada: partes.iter().map(|p| p.2).sum(),
        partes,
    }
}

/// A memória privada do processo (o "private bytes" do Windows).
#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "estrutura zerada com cb do próprio tamanho e handle fechado logo depois"
)]
pub fn memoria_privada(pid: u32) -> Option<u64> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: o handle só é usado se não for nulo e é fechado logo depois; a estrutura é
    // zerada e tem o `cb` do próprio tamanho, como a API pede.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut c: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let ok = GetProcessMemoryInfo(
            h,
            &mut c as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS,
            c.cb,
        );
        CloseHandle(h);
        (ok != 0).then_some(c.PrivateUsage as u64)
    }
}

/// Fora do Windows a residente já é a medida.
#[cfg(not(windows))]
pub fn memoria_privada(_pid: u32) -> Option<u64> {
    None
}
