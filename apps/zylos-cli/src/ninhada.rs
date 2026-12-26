//! Lê a árvore de processos para saber se quem chamou o `zylos-cli` foi o próprio zylos.
//! Fica fora do `zylos-processos` porque o `sysinfo` não entra no anel 0 de confiança.

use std::collections::HashSet;

use sysinfo::{Pid, System};
use zylos_processos::ninhada::{avaliar, Sessao};

/// A sessão do processo atual, dado o valor de `ZYLOS_NINHADA` no ambiente dele.
pub fn atual(valor: Option<&str>) -> Sessao {
    let meu_pid = std::process::id();
    // Só sobe a árvore quando há marca de outro PID: ler a lista de processos
    // custa, e a maioria das sessões nem tem marca.
    let ancestrais = match valor.and_then(|v| v.trim().parse::<u32>().ok()) {
        Some(pid) if pid != 0 && pid != meu_pid => ancestrais(meu_pid),
        _ => Vec::new(),
    };
    avaliar(valor, meu_pid, &ancestrais)
}

/// Sobe por `Process::parent()` a partir de `pid`, no máximo 64 níveis e sem laço.
fn ancestrais(pid: u32) -> Vec<u32> {
    let mut sistema = System::new();
    sistema.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut vistos: HashSet<u32> = HashSet::new();
    let mut achados: Vec<u32> = Vec::new();
    let mut atual = Pid::from_u32(pid);
    for _ in 0..64 {
        if !vistos.insert(atual.as_u32()) {
            break;
        }
        let Some(processo) = sistema.process(atual) else {
            break;
        };
        let Some(pai) = processo.parent() else {
            break;
        };
        if pai.as_u32() == 0 {
            break;
        }
        achados.push(pai.as_u32());
        atual = pai;
    }
    achados
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_arvore_real_chega_ao_pai() {
        #[cfg(unix)]
        assert_eq!(
            ancestrais(std::process::id()).first().copied(),
            Some(std::os::unix::process::parent_id())
        );
        #[cfg(windows)]
        assert!(!ancestrais(std::process::id()).is_empty());
    }
}
