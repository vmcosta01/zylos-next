//! Selo dos argumentos consultados: o sha256 dos argumentos canônicos fica guardado
//! quando a pessoa é consultada e é recalculado antes de executar; diferente, nega.
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.
use serde_json::json;
use std::collections::BTreeMap;
use zylos_pensar::conversa::ChamadaFerramenta;

use crate::{valores_secretos, Execucao};

/// Selo de uma chamada: sha256 do JSON canônico de nome e argumentos.
pub fn selo(c: &ChamadaFerramenta) -> String {
    crate::governanca::hash_canonico(&json!({"nome": c.nome, "argumentos": c.argumentos}))
}

/// Sela todas as chamadas: id da chamada -> selo.
pub fn selar(cs: &[ChamadaFerramenta]) -> BTreeMap<String, String> {
    cs.iter().map(|c| (c.id.clone(), selo(c))).collect()
}

/// Nomes das chamadas cujo selo é diferente ou não está no mapa.
/// Mapa vazio = execução gravada antes da 72.4: devolve vazio.
pub fn mudaram(cs: &[ChamadaFerramenta], selos: &BTreeMap<String, String>) -> Vec<String> {
    if selos.is_empty() {
        return Vec::new();
    }
    cs.iter()
        .filter(|c| selos.get(&c.id).is_none_or(|s| *s != selo(c)))
        .map(|c| c.nome.clone())
        .collect()
}

/// Sela as pendentes como a pessoa as vê: o que foi digitado em campo de senha entra
/// escondido, para o selo não guardar pista da senha e valer também depois de reabrir.
pub fn da_execucao(e: &Execucao) -> BTreeMap<String, String> {
    selar(&valores_secretos::chamadas(
        &e.pendentes,
        &e.valores_secretos,
    ))
}

/// True se não há selo para esse id ou se o selo é igual ao atual.
pub fn confere(c: &ChamadaFerramenta, e: &Execucao) -> bool {
    let Some(s) = e.selos_aprovacao.get(&c.id) else {
        return true;
    };
    valores_secretos::chamadas(std::slice::from_ref(c), &e.valores_secretos)
        .iter()
        .all(|c| *s == selo(c))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_pensar::conversa::ChamadaFerramenta;

    fn chamada(id: &str, nome: &str, argumentos: serde_json::Value) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: id.to_string(),
            nome: nome.to_string(),
            argumentos,
        }
    }

    fn execucao() -> Execucao {
        Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    #[test]
    fn ordem_das_chaves_nao_muda_o_selo() {
        let a = chamada("1", "ler", json!({"a": 1, "b": 2}));
        let b = chamada("1", "ler", json!({"b": 2, "a": 1}));
        assert_eq!(selo(&a), selo(&b));
    }

    #[test]
    fn argumento_trocado_e_pego() {
        let a = chamada("1", "ler", json!({"a": 1}));
        let b = chamada("1", "ler", json!({"a": 2}));
        let selos = selar(&[a]);
        assert_eq!(mudaram(&[b], &selos), vec!["ler".to_string()]);
        let mut e = execucao();
        e.selos_aprovacao = selos;
        assert!(!confere(&chamada("1", "ler", json!({"a": 2})), &e));
    }

    #[test]
    fn nome_trocado_e_pego() {
        let a = chamada("1", "ler", json!({"a": 1}));
        let b = chamada("1", "escrever", json!({"a": 1}));
        let selos = selar(&[a]);
        assert_eq!(mudaram(&[b], &selos), vec!["escrever".to_string()]);
    }

    #[test]
    fn id_desconhecido_e_pego() {
        let a = chamada("1", "ler", json!({"a": 1}));
        let selos = selar(&[a]);
        assert_eq!(
            mudaram(&[chamada("2", "ler", json!({"a": 1}))], &selos),
            vec!["ler".to_string()]
        );
    }

    #[test]
    fn mapa_vazio_nao_acusa() {
        let a = chamada("1", "ler", json!({"a": 1}));
        let vazio = BTreeMap::new();
        assert!(mudaram(&[a], &vazio).is_empty());
        let e = execucao();
        assert!(confere(&chamada("1", "ler", json!({"a": 99})), &e));
    }

    #[test]
    fn a_senha_nao_entra_no_selo_e_ele_vale_depois_de_reabrir() {
        let c = chamada("1", "digitar", json!({"texto": "Abrico#7"}));
        let mut e = execucao();
        e.pendentes = vec![c.clone()];
        let com_senha = selar(&e.pendentes);
        e.valores_secretos = vec!["Abrico#7".into()];
        e.selos_aprovacao = da_execucao(&e);
        assert_ne!(e.selos_aprovacao, com_senha);
        assert!(confere(&c, &e));
        assert!(!confere(
            &chamada("1", "digitar", json!({"texto": "outra"})),
            &e
        ));

        // Como volta do banco: sem a senha, nem na lista nem na chamada.
        valores_secretos::na_execucao(&mut e);
        e.valores_secretos.clear();
        assert!(mudaram(&e.pendentes, &e.selos_aprovacao).is_empty());
        assert!(confere(&e.pendentes[0], &e));
    }
}
