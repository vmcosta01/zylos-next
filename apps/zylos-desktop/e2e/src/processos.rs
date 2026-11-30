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

/// Memória residente (bytes) do processo e de todos os descendentes (WebView, gateway).
pub fn memoria_da_arvore(raiz: u32) -> (u64, Vec<(String, u64)>) {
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
    let mut partes: Vec<(String, u64)> = dentro
        .iter()
        .filter_map(|pid| s.process(*pid))
        .map(|p| (p.name().to_string_lossy().into_owned(), p.memory()))
        .collect();
    partes.sort_by_key(|a| std::cmp::Reverse(a.1));
    (partes.iter().map(|p| p.1).sum(), partes)
}
