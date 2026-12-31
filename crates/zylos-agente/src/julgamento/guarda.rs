//! Item 70.12: julgamento guardado e estimativa de custo.
//!
//! Guarda julgamentos por chave para não julgar duas vezes a mesma execução
//! e estima o custo de uma leva a partir dos julgamentos anteriores.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use sha2::Digest;

use crate::julgamento::{Conclusao, RespostaCriterio};

/// Um julgamento guardado em disco, com a chave que o identifica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guardado {
    /// Chave calculada por [`chave`].
    pub chave: String,
    /// Assinatura da rubrica usada no julgamento.
    pub rubrica: String,
    /// Modelo que fez o julgamento.
    pub modelo: String,
    /// Conclusão calculada a partir dos critérios.
    pub conclusao: Conclusao,
    /// Resposta do juiz para cada critério.
    pub criterios: Vec<RespostaCriterio>,
    /// Tokens gastos no julgamento.
    pub tokens: u64,
    /// Quando o julgamento foi feito.
    pub julgado_em: chrono::DateTime<chrono::Utc>,
}

/// Calcula a chave de um julgamento a partir das partes, sem ambiguidade de divisão.
pub fn chave(
    assinatura_da_rubrica: &str,
    modelo: &str,
    fonte: &str,
    escopo_e_desfecho: &str,
) -> String {
    let mut h = sha2::Sha256::new();
    for parte in [assinatura_da_rubrica, modelo, fonte, escopo_e_desfecho] {
        h.update((parte.len() as u64).to_le_bytes());
        h.update(parte.as_bytes());
    }
    hex::encode(h.finalize())
}

/// Guarda julgamentos em arquivos JSON, um por chave, numa pasta.
#[derive(Debug, Clone)]
pub struct Guarda {
    pasta: PathBuf,
}

impl Guarda {
    /// Abre um guarda sobre a pasta, sem tocar no disco.
    pub fn abrir(pasta: impl Into<PathBuf>) -> Self {
        Self {
            pasta: pasta.into(),
        }
    }

    /// Lê o julgamento guardado sob a chave, ou `None` se não houver um válido.
    pub fn ler(&self, chave: &str) -> Option<Guardado> {
        if !chave_valida(chave) {
            return None;
        }
        let texto = fs::read_to_string(self.pasta.join(format!("{chave}.json"))).ok()?;
        let g: Guardado = serde_json::from_str(&texto).ok()?;
        if g.chave != chave {
            return None;
        }
        Some(g)
    }

    /// Grava um julgamento, devolvendo `false` sem gravar quando a conclusão é insuficiente.
    pub fn gravar(&self, g: &Guardado) -> std::io::Result<bool> {
        if g.conclusao == Conclusao::Insuficiente {
            return Ok(false);
        }
        fs::create_dir_all(&self.pasta)?;
        let texto = serde_json::to_string_pretty(g)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = self.pasta.join(format!(
            ".tmp-{}-{}",
            std::process::id(),
            CONTADOR_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        let mut arq = fs::File::create(&tmp)?;
        arq.write_all(texto.as_bytes())?;
        arq.sync_all()?;
        drop(arq);
        fs::rename(&tmp, self.pasta.join(format!("{}.json", g.chave)))?;
        Ok(true)
    }

    /// Devolve os tokens dos julgamentos guardados da mesma rubrica e modelo.
    pub fn tokens_anteriores(&self, rubrica: &str, modelo: &str) -> Vec<u64> {
        let mut tokens = Vec::new();
        let Ok(entradas) = fs::read_dir(&self.pasta) else {
            return tokens;
        };
        for entrada in entradas.flatten() {
            let Ok(texto) = fs::read_to_string(entrada.path()) else {
                continue;
            };
            let Ok(g) = serde_json::from_str::<Guardado>(&texto) else {
                continue;
            };
            if g.rubrica == rubrica && g.modelo == modelo {
                tokens.push(g.tokens);
            }
        }
        tokens
    }
}

static CONTADOR_TEMP: AtomicU64 = AtomicU64::new(0);

/// Diz se a chave é um sha256 hex de 64 caracteres.
fn chave_valida(chave: &str) -> bool {
    chave.len() == 64 && chave.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Estimativa de custo de uma leva de julgamentos.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Estimativa {
    /// Quantos julgamentos ainda serão feitos.
    pub a_julgar: usize,
    /// Quantos já estão guardados.
    pub guardados: usize,
    /// Tokens estimados por julgamento.
    pub tokens_por_julgamento: u64,
    /// Tokens estimados no total.
    pub tokens: u64,
    /// Quantos julgamentos anteriores sustentam a estimativa.
    pub base: usize,
}

/// Estima o custo de uma leva, usando a mediana dos anteriores ou o palpite.
pub fn estimar(anteriores: &[u64], a_julgar: usize, guardados: usize, palpite: u64) -> Estimativa {
    if anteriores.len() < 3 {
        return Estimativa {
            a_julgar,
            guardados,
            tokens_por_julgamento: palpite,
            tokens: palpite.saturating_mul(a_julgar as u64),
            base: 0,
        };
    }
    let mut ordenados = anteriores.to_vec();
    ordenados.sort_unstable();
    let meio = ordenados.len() / 2;
    let tokens_por_julgamento = if ordenados.len() % 2 == 1 {
        ordenados[meio]
    } else {
        (ordenados[meio - 1].saturating_add(ordenados[meio])) / 2
    };
    Estimativa {
        a_julgar,
        guardados,
        tokens_por_julgamento,
        tokens: tokens_por_julgamento.saturating_mul(a_julgar as u64),
        base: ordenados.len(),
    }
}

/// Escolhe uma amostra estável de ids, ordenando por hash da semente e do id.
pub fn amostra<'a>(ids: &'a [String], n: usize, semente: &str) -> Vec<&'a str> {
    let mut vistos = HashSet::new();
    let mut ordenados: Vec<&str> = Vec::new();
    for id in ids {
        if vistos.insert(id.as_str()) {
            ordenados.push(id.as_str());
        }
    }
    ordenados.sort_by_key(|id| {
        let mut h = sha2::Sha256::new();
        h.update(semente.as_bytes());
        h.update(b"\0");
        h.update(id.as_bytes());
        h.finalize()
    });
    ordenados.truncate(n);
    ordenados
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::julgamento::StatusCriterio;

    fn guardado(chave: String, conclusao: Conclusao) -> Guardado {
        Guardado {
            chave,
            rubrica: "rubrica-1".into(),
            modelo: "modelo-1".into(),
            conclusao,
            criterios: vec![RespostaCriterio {
                criterio: "c1".into(),
                status: StatusCriterio::Apoiado,
                motivo: "ok".into(),
                citacoes: vec![],
            }],
            tokens: 42,
            julgado_em: chrono::Utc::now(),
        }
    }

    #[test]
    fn grava_e_lei() {
        let dir = tempfile::tempdir().unwrap();
        let guarda = Guarda::abrir(dir.path());
        let g = guardado(chave("r", "m", "f", "e"), Conclusao::Observado);
        assert!(guarda.gravar(&g).unwrap());
        assert_eq!(guarda.ler(&g.chave), Some(g));
    }

    #[test]
    fn insuficiente_nao_grava() {
        let dir = tempfile::tempdir().unwrap();
        let guarda = Guarda::abrir(dir.path());
        let g = guardado(chave("r", "m", "f", "e"), Conclusao::Insuficiente);
        assert!(!guarda.gravar(&g).unwrap());
        assert_eq!(guarda.ler(&g.chave), None);
    }

    #[test]
    fn arquivo_estragado_e_none() {
        let dir = tempfile::tempdir().unwrap();
        let guarda = Guarda::abrir(dir.path());
        let k = chave("r", "m", "f", "e");
        fs::write(dir.path().join(format!("{k}.json")), "não é json").unwrap();
        assert_eq!(guarda.ler(&k), None);
    }

    #[test]
    fn chave_sem_ambiguidade_de_divisao() {
        assert_ne!(chave("ab", "c", "f", "e"), chave("a", "bc", "f", "e"));
    }

    #[test]
    fn mediana_e_palpite() {
        let e = estimar(&[10, 20, 30], 2, 1, 999);
        assert_eq!(e.tokens_por_julgamento, 20);
        assert_eq!(e.tokens, 40);
        assert_eq!(e.base, 3);
        let e = estimar(&[10, 20], 2, 1, 999);
        assert_eq!(e.tokens_por_julgamento, 999);
        assert_eq!(e.base, 0);
    }

    #[test]
    fn amostra_prefixo_e_independe_da_ordem() {
        let ids: Vec<String> = ["a", "b", "c", "d", "e", "f", "g", "h"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut invertidos = ids.clone();
        invertidos.reverse();
        let de_3 = amostra(&ids, 3, "semente");
        let de_5 = amostra(&ids, 5, "semente");
        assert_eq!(de_3, de_5[..3]);
        assert_eq!(de_3, amostra(&invertidos, 3, "semente"));
    }
}
