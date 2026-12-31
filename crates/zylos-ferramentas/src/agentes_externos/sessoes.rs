//! F39.38: duas tarefas ao mesmo tempo não continuam a mesma sessão de um agente externo; a
//! segunda recebe uma recusa em vez de misturar as conversas.

use std::collections::BTreeSet;
use std::sync::{LazyLock, Mutex};

/// Sessões de agentes externos em uso, por chave (agente, sessão).
static EM_USO: LazyLock<Mutex<BTreeSet<(String, String)>>> =
    LazyLock::new(|| Mutex::new(BTreeSet::new()));

/// Guarda RAII de uma sessão ocupada: solta a chave ao cair.
pub struct Posse {
    chave: (String, String),
}

impl Drop for Posse {
    fn drop(&mut self) {
        let mut em_uso = EM_USO.lock().unwrap_or_else(|e| e.into_inner());
        em_uso.remove(&self.chave);
    }
}

/// Ocupa a sessão `sessao` do agente `agente`; `None` se já está em uso.
pub fn ocupar(agente: &str, sessao: &str) -> Option<Posse> {
    let chave = (agente.to_string(), sessao.to_string());
    let mut em_uso = EM_USO.lock().unwrap_or_else(|e| e.into_inner());
    if !em_uso.insert(chave.clone()) {
        return None;
    }
    Some(Posse { chave })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ocupar_duas_vezes_a_mesma_devolve_none_na_segunda() {
        let agente = "teste-ocupar-duas-vezes";
        let sessao = "sessao-1";
        let posse = ocupar(agente, sessao);
        assert!(posse.is_some());
        assert!(ocupar(agente, sessao).is_none());
        drop(posse);
    }

    #[test]
    fn soltar_no_drop_libera_a_sessao() {
        let agente = "teste-soltar-no-drop";
        let sessao = "sessao-1";
        drop(ocupar(agente, sessao));
        assert!(ocupar(agente, sessao).is_some());
    }

    #[test]
    fn soltar_em_panico_libera_a_sessao() {
        let agente = "teste-soltar-em-panico";
        let sessao = "sessao-1";
        let resultado = std::panic::catch_unwind(|| {
            let _posse = ocupar(agente, sessao).expect("primeira ocupação");
            panic!("simula pânico");
        });
        assert!(resultado.is_err());
        assert!(ocupar(agente, sessao).is_some());
    }

    #[test]
    fn sessoes_diferentes_nao_se_atrapalham() {
        let agente = "teste-sessoes-diferentes";
        let posse_a = ocupar(agente, "sessao-a");
        let posse_b = ocupar(agente, "sessao-b");
        assert!(posse_a.is_some());
        assert!(posse_b.is_some());
        drop(posse_a);
        drop(posse_b);
    }
}
