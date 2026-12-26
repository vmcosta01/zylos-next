//! Marca de subagente: um processo filho sabe que foi delegado pelo zylos, sem
//! confundir com um programa sem relação que herdou a variável por acaso.

use std::collections::HashSet;

use sysinfo::{Pid, System};

/// Variável que carrega o PID do processo do zylos que delegou a tarefa.
pub const VARIAVEL: &str = "ZYLOS_NINHADA";

/// De onde veio o processo atual, segundo a marca de subagente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sessao {
    /// Sem marca, marca vazia, ilegível ou o próprio PID: é o topo da árvore.
    Topo,
    /// A marca aponta para um ancestral vivo: este processo foi delegado.
    Aninhada {
        /// PID do processo do zylos que delegou.
        pid: u32,
    },
    /// A marca aponta para quem não é ancestral (vazou para um programa sem relação,
    /// ou o dono já morreu): não é subagente, é só um ambiente herdado.
    Herdada,
}

impl Sessao {
    /// Só a delegação de verdade conta como aninhada; a herdada nunca.
    pub fn aninhada(self) -> bool {
        matches!(self, Sessao::Aninhada { .. })
    }
}

/// Decide a sessão a partir do valor da variável, do próprio PID e dos ancestrais.
pub fn avaliar(valor: Option<&str>, meu_pid: u32, ancestrais: &[u32]) -> Sessao {
    let Some(bruto) = valor else {
        return Sessao::Topo;
    };
    let Ok(pid) = bruto.trim().parse::<u32>() else {
        return Sessao::Topo;
    };
    if pid == 0 || pid == meu_pid {
        return Sessao::Topo;
    }
    if ancestrais.contains(&pid) {
        Sessao::Aninhada { pid }
    } else {
        Sessao::Herdada
    }
}

/// A sessão do processo atual, dado o valor de [`VARIAVEL`] no ambiente dele.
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

/// Põe a marca no comando, com o PID do processo atual.
pub fn marcar(c: &mut tokio::process::Command) {
    c.env(VARIAVEL, std::process::id().to_string());
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_marca_e_topo() {
        assert_eq!(avaliar(None, 100, &[1, 2]), Sessao::Topo);
        assert_eq!(avaliar(Some(""), 100, &[1, 2]), Sessao::Topo);
        assert_eq!(avaliar(Some("   "), 100, &[1, 2]), Sessao::Topo);
    }

    #[test]
    fn marca_ilegivel_e_topo() {
        assert_eq!(avaliar(Some("abc"), 100, &[1, 2]), Sessao::Topo);
        assert_eq!(avaliar(Some("-1"), 100, &[1, 2]), Sessao::Topo);
    }

    #[test]
    fn proprio_pid_e_topo() {
        assert_eq!(avaliar(Some("100"), 100, &[100, 1]), Sessao::Topo);
        assert_eq!(avaliar(Some("0"), 100, &[1]), Sessao::Topo);
    }

    #[test]
    fn ancestral_e_aninhada() {
        assert_eq!(
            avaliar(Some("42"), 100, &[42, 1]),
            Sessao::Aninhada { pid: 42 }
        );
        assert!(Sessao::Aninhada { pid: 42 }.aninhada());
    }

    #[test]
    fn nao_ancestral_e_herdada_e_nao_aninhada() {
        let s = avaliar(Some("42"), 100, &[7, 1]);
        assert_eq!(s, Sessao::Herdada);
        assert!(!s.aninhada());
    }

    #[test]
    fn marcar_poe_o_pid_atual() {
        let mut c = tokio::process::Command::new("true");
        marcar(&mut c);
        let marca = c
            .as_std()
            .get_envs()
            .find(|(k, _)| *k == VARIAVEL)
            .and_then(|(_, v)| v?.to_str().map(str::to_string));
        assert_eq!(marca, Some(std::process::id().to_string()));
    }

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
