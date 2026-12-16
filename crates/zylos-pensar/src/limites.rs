//! 63.2 — Últimos cabeçalhos de limite de cada provedor.
//!
//! Cada resposta de provedor traz a cota que sobrou (`anthropic-ratelimit-*`,
//! `x-ratelimit-*`). Aqui fica só a última leva de cada provedor, com a hora, para o freio de
//! cota da evolução (`zylos_evolucao::cota`) gravar o `cota.json` sem ninguém medir à mão.
//! Só entram cabeçalhos com esses prefixos: nada de chave, cookie ou corpo.

use std::collections::BTreeMap;
use std::sync::Mutex;

use chrono::{DateTime, Utc};

/// Cabeçalhos guardados por resposta, no máximo (o resto é ignorado).
const MAX_CABECALHOS: usize = 40;

/// A última leva de cabeçalhos de limite de um provedor.
#[derive(Debug, Clone, PartialEq)]
pub struct Leva {
    pub provedor: String,
    pub quando: DateTime<Utc>,
    pub cabecalhos: Vec<(String, String)>,
}

fn guardados() -> &'static Mutex<BTreeMap<String, Leva>> {
    static G: std::sync::OnceLock<Mutex<BTreeMap<String, Leva>>> = std::sync::OnceLock::new();
    G.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// É cabeçalho de limite? (só esses saem daqui)
pub fn e_de_limite(nome: &str) -> bool {
    let n = nome.to_ascii_lowercase();
    n.starts_with("anthropic-ratelimit-") || n.starts_with("x-ratelimit-")
}

/// Guarda os cabeçalhos de limite da resposta (sem nenhum, não mexe no que havia).
pub fn anotar(provedor: &str, cab: &reqwest::header::HeaderMap) {
    let pares: Vec<(String, String)> = cab
        .iter()
        .filter(|(k, _)| e_de_limite(k.as_str()))
        .filter_map(|(k, v)| Some((k.as_str().to_string(), v.to_str().ok()?.to_string())))
        .take(MAX_CABECALHOS)
        .collect();
    anotar_pares(provedor, pares, Utc::now());
}

/// Como [`anotar`], com os pares já lidos (e a hora, para os testes).
pub fn anotar_pares(provedor: &str, pares: Vec<(String, String)>, quando: DateTime<Utc>) {
    let pares: Vec<_> = pares
        .into_iter()
        .filter(|(k, _)| e_de_limite(k))
        .take(MAX_CABECALHOS)
        .collect();
    if pares.is_empty() {
        return;
    }
    let mut g = guardados().lock().unwrap_or_else(|e| e.into_inner());
    g.insert(
        provedor.to_string(),
        Leva {
            provedor: provedor.to_string(),
            quando,
            cabecalhos: pares,
        },
    );
}

/// As últimas levas, uma por provedor.
pub fn ultimas() -> Vec<Leva> {
    guardados()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .cloned()
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_so_cabecalho_de_limite_e_a_ultima_leva() {
        let agora = Utc::now();
        anotar_pares(
            "teste-limites",
            vec![
                ("authorization".into(), "Bearer segredo".into()),
                ("anthropic-ratelimit-tokens-limit".into(), "100".into()),
                ("anthropic-ratelimit-tokens-remaining".into(), "40".into()),
            ],
            agora,
        );
        anotar_pares(
            "teste-limites",
            vec![("set-cookie".into(), "x".into())],
            agora,
        );
        let l = ultimas()
            .into_iter()
            .find(|l| l.provedor == "teste-limites")
            .unwrap();
        assert_eq!(l.cabecalhos.len(), 2);
        assert!(l.cabecalhos.iter().all(|(k, _)| e_de_limite(k)));
    }
}
