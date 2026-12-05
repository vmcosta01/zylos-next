//! 36.6 — Conferência contábil do laço: hashes de casos e verificação do relatório.

use crate::portao::{CasoAval, Laco};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// SHA-256 hex do JSON canônico dos casos ordenados por id.
/// Números não são mascarados: mudar um número muda o hash.
pub fn hash_casos(casos: &[CasoAval]) -> String {
    // Cada caso vira JSON; ordena por (id, JSON) para não depender da ordem de entrada nem
    // com ids repetidos. `CasoAval` só tem texto e booleanos: serializar não falha.
    let mut partes: Vec<(String, Vec<u8>)> = casos
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                serde_json::to_vec(c).unwrap_or_else(|_| c.id.clone().into_bytes()),
            )
        })
        .collect();
    partes.sort();
    let mut h = Sha256::new();
    for (_, bytes) in &partes {
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    }
    hex::encode(h.finalize())
}

/// O que se espera do laço antes de rodar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EsperadoLaco {
    pub candidatos: u32,
    pub composicoes: u32,
    pub heldout_hash: String,
}

/// O que o laço de fato produziu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelatorioLaco {
    pub rotulos: Vec<String>,
    pub composicoes: u32,
    pub heldout_hash: String,
}

/// Confere o relatório contra o esperado, listando TODOS os problemas.
pub fn conferir(esperado: &EsperadoLaco, feito: &RelatorioLaco) -> Result<(), Vec<String>> {
    let mut problemas = Vec::new();

    if feito.rotulos.len() as u32 != esperado.candidatos {
        problemas.push(format!(
            "quantidade de candidatos ≠: esperados {}, feitos {}",
            esperado.candidatos,
            feito.rotulos.len()
        ));
    }

    let mut vistos = std::collections::BTreeSet::new();
    for rot in &feito.rotulos {
        if !vistos.insert(rot.clone()) {
            problemas.push(format!("rótulo repetido: {}", rot));
        }
    }

    if feito.composicoes != esperado.composicoes {
        problemas.push(format!(
            "composições ≠: esperadas {}, feitas {}",
            esperado.composicoes, feito.composicoes
        ));
    }

    if feito.heldout_hash != esperado.heldout_hash {
        problemas.push(format!(
            "hash do held-out ≠: esperado {}, feito {}",
            esperado.heldout_hash, feito.heldout_hash
        ));
    }

    if problemas.is_empty() {
        Ok(())
    } else {
        Err(problemas)
    }
}

/// Registra o laço como incompleto na auditoria, sem mexer em `sem_ganho` nem `recusados`.
/// Substitui [`Laco::registrar`] nessa rodada (não chame os dois: a rodada contaria duas vezes).
pub fn registrar_incompleto(laco: &mut Laco, problemas: &[String]) {
    for p in problemas {
        laco.auditoria.push(format!("- incompleto: {}", p));
    }
    laco.rodada += 1;
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeSet;

    fn caso(id: &str, grupo: &str) -> CasoAval {
        CasoAval {
            id: id.into(),
            grupo: grupo.into(),
            separado: false,
            marcas: vec![],
        }
    }

    fn laco_novo() -> Laco {
        Laco::default()
    }

    #[test]
    fn dois_de_tres_candidatos_falha() {
        let esperado = EsperadoLaco {
            candidatos: 3,
            composicoes: 1,
            heldout_hash: "abc".into(),
        };
        let feito = RelatorioLaco {
            rotulos: vec!["c1".into(), "c2".into()],
            composicoes: 1,
            heldout_hash: "abc".into(),
        };
        let problemas = conferir(&esperado, &feito).unwrap_err();
        assert_eq!(problemas.len(), 1);
        assert!(problemas[0].contains("candidatos"));
    }

    #[test]
    fn rotulo_duplicado_falha() {
        let esperado = EsperadoLaco {
            candidatos: 2,
            composicoes: 1,
            heldout_hash: "abc".into(),
        };
        let feito = RelatorioLaco {
            rotulos: vec!["c1".into(), "c1".into()],
            composicoes: 1,
            heldout_hash: "abc".into(),
        };
        let problemas = conferir(&esperado, &feito).unwrap_err();
        assert!(problemas.iter().any(|p| p.contains("repetido")));
    }

    #[test]
    fn caso_alterado_muda_o_hash() {
        let mut a = caso("c1", "conta");
        a.marcas = vec!["conta 2+2".into()];
        let mut b = a.clone();
        b.marcas = vec!["conta 2+3".into()];
        let ha = hash_casos(std::slice::from_ref(&a));
        let hb = hash_casos(std::slice::from_ref(&b));
        assert_ne!(ha, hb);

        let esperado = EsperadoLaco {
            candidatos: 1,
            composicoes: 1,
            heldout_hash: ha,
        };
        let feito = RelatorioLaco {
            rotulos: vec!["c1".into()],
            composicoes: 1,
            heldout_hash: hb,
        };
        let problemas = conferir(&esperado, &feito).unwrap_err();
        assert!(problemas.iter().any(|p| p.contains("hash")));
    }

    #[test]
    fn hash_ignora_ordem_dos_casos() {
        let a = caso("c1", "g");
        let b = caso("c2", "g");
        let h1 = hash_casos(&[a.clone(), b.clone()]);
        let h2 = hash_casos(&[b, a]);
        assert_eq!(h1, h2);
    }

    #[test]
    fn tudo_certo_passa() {
        let esperado = EsperadoLaco {
            candidatos: 2,
            composicoes: 3,
            heldout_hash: "abc".into(),
        };
        let feito = RelatorioLaco {
            rotulos: vec!["c1".into(), "c2".into()],
            composicoes: 3,
            heldout_hash: "abc".into(),
        };
        assert!(conferir(&esperado, &feito).is_ok());
    }

    #[test]
    fn registrar_incompleto_nao_altera_sem_ganho_nem_recusados() {
        let mut laco = laco_novo();
        let antes_rodada = laco.rodada;
        registrar_incompleto(&mut laco, &["hash do held-out ≠".to_string()]);
        assert_eq!(laco.sem_ganho, 0);
        assert_eq!(laco.recusados, BTreeSet::new());
        assert_eq!(laco.rodada, antes_rodada + 1);
        assert!(laco
            .auditoria
            .iter()
            .any(|l| l.starts_with("- incompleto: hash do held-out")));
    }
}
