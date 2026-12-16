//! 63.6 — Gancho que falha fica quieto e o laço segue.
//!
//! - Desligar por arquivo: `ganchos-desligados.txt` na casa do zylos, um nome de gancho por
//!   linha (`#` comenta). O agente não grava nele (defesa fixa em `zylos-agente`).
//! - Tempo medido por gancho: cada disparo sai com o tempo de cada gancho, e o conjunto
//!   guarda vezes, total, pior tempo e falhas seguidas para mostrar.
//! - Fica quieto: um gancho cuja falha não barra nada e que falhou
//!   [`FALHAS_PARA_CALAR`] vezes seguidas é pulado no resto da sessão, com um aviso só.
//!   Gancho que barra quando falha nunca é calado (regra que não roda não vira "passa").

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Nome do arquivo de desligamento, na casa do zylos.
pub const ARQUIVO_DESLIGADOS: &str = "ganchos-desligados.txt";

/// Falhas seguidas até um gancho que não barra ser calado na sessão.
pub const FALHAS_PARA_CALAR: u32 = 3;

pub fn arquivo_desligados(casa_zylos: &Path) -> PathBuf {
    casa_zylos.join(ARQUIVO_DESLIGADOS)
}

/// Os nomes desligados. Arquivo que não existe ou não se lê = nenhum desligado.
pub fn ler_desligados(arquivo: &Path) -> HashSet<String> {
    std::fs::read_to_string(arquivo)
        .map(|t| de_texto(&t))
        .unwrap_or_default()
}

fn de_texto(t: &str) -> HashSet<String> {
    t.lines()
        .map(|l| l.split('#').next().unwrap_or_default().trim())
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Tempo de um gancho num disparo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TempoGancho {
    pub nome: String,
    pub ms: u64,
    pub falhou: bool,
}

/// O que se sabe de um gancho na sessão.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Medida {
    pub vezes: u64,
    pub total_ms: u64,
    pub pior_ms: u64,
    pub falhas_seguidas: u32,
    pub calado: bool,
}

impl Medida {
    pub fn media_ms(&self) -> u64 {
        self.total_ms.checked_div(self.vezes).unwrap_or(0)
    }
}

/// Medidas de todos os ganchos, por nome.
#[derive(Debug, Default)]
pub(crate) struct Painel {
    pub(crate) medidas: HashMap<String, Medida>,
}

impl Painel {
    /// Anota um disparo. Devolve `true` quando o gancho acabou de ser calado.
    pub(crate) fn anotar(&mut self, nome: &str, ms: u64, falhou: bool, pode_calar: bool) -> bool {
        let m = self.medidas.entry(nome.to_string()).or_default();
        m.vezes += 1;
        m.total_ms = m.total_ms.saturating_add(ms);
        m.pior_ms = m.pior_ms.max(ms);
        if falhou {
            m.falhas_seguidas += 1;
        } else {
            m.falhas_seguidas = 0;
        }
        if pode_calar && !m.calado && m.falhas_seguidas >= FALHAS_PARA_CALAR {
            m.calado = true;
            return true;
        }
        false
    }

    pub(crate) fn calado(&self, nome: &str) -> bool {
        self.medidas.get(nome).is_some_and(|m| m.calado)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arquivo_de_desligados_aceita_comentario_e_linha_vazia() {
        let d = de_texto("lento # pesado demais\n\n  # só comentário\n outro \n");
        assert_eq!(d.len(), 2);
        assert!(d.contains("lento") && d.contains("outro"));
        assert!(ler_desligados(Path::new("/nao/existe/ganchos-desligados.txt")).is_empty());
    }

    #[test]
    fn cala_depois_de_falhas_seguidas_so_se_pode() {
        let mut p = Painel::default();
        assert!(!p.anotar("a", 10, true, true));
        assert!(!p.anotar("a", 30, false, true));
        assert!(!p.anotar("a", 10, true, true));
        assert!(!p.anotar("a", 10, true, true));
        assert!(p.anotar("a", 10, true, true));
        assert!(p.calado("a"));
        let m = &p.medidas["a"];
        assert_eq!((m.vezes, m.pior_ms, m.media_ms()), (5, 30, 14));
        for _ in 0..5 {
            assert!(!p.anotar("barra", 1, true, false));
        }
        assert!(!p.calado("barra"));
    }
}
