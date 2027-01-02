//! Memória que cresce (F98.8): o mesmo trabalho em lotes, com a memória olhada depois de cada um.
//! Cache que enche sobe e para; vazamento sobe em todo lote.

use serde::{Deserialize, Serialize};

use crate::estatistica::mediana;

/// Lotes que o comando roda quando ninguém pede outro número.
pub const LOTES: usize = 10;
/// Os primeiros lotes não contam: é quando os caches enchem.
pub const AQUECIMENTO: usize = 3;
/// Lotes contados que bastam para decidir.
const MINIMO_CONTADO: usize = 7;
/// Parte dos pares de lotes que têm de subir. Com 7 lotes, memória que só oscila passa disto em
/// 0,5% das vezes (Mann-Kendall, S >= 17 de 21).
const PARES_SUBINDO: f64 = 17.0 / 21.0;

/// O que a série diz.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Laudo {
    /// A memória não para de crescer.
    pub cresce: bool,
    /// Crescimento típico por lote, em KB.
    pub kb_por_lote: f64,
}

/// Julga a memória, em KB, depois de cada lote. Crescimento abaixo de `minimo_kb` por lote não
/// conta.
pub fn julgar(lotes: &[u64], minimo_kb: f64) -> Result<Laudo, String> {
    if lotes.len() < AQUECIMENTO + MINIMO_CONTADO {
        return Err(format!(
            "são precisos pelo menos {} lotes",
            AQUECIMENTO + MINIMO_CONTADO
        ));
    }
    let v = &lotes[AQUECIMENTO..];
    let mut saldo = 0i64;
    let mut subidas = Vec::new();
    for i in 0..v.len() {
        for j in i + 1..v.len() {
            let d = v[j] as f64 - v[i] as f64;
            saldo += i64::from(d > 0.0) - i64::from(d < 0.0);
            subidas.push(d / (j - i) as f64);
        }
    }
    let kb_por_lote = mediana(&subidas).unwrap_or(0.0);
    let cresce =
        saldo as f64 >= PARES_SUBINDO * subidas.len() as f64 - 1e-9 && kb_por_lote >= minimo_kb;
    Ok(Laudo {
        cresce,
        kb_por_lote,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vazamento_constante_e_achado() {
        let v: Vec<u64> = (0..10).map(|i| 50_000 + i * 1000).collect();
        let l = julgar(&v, 256.0).unwrap();
        assert!(l.cresce);
        assert_eq!(l.kb_por_lote, 1000.0);
    }

    #[test]
    fn cache_que_enche_e_para_passa() {
        let v = [
            10_000, 40_000, 60_000, 64_000, 64_100, 64_050, 64_100, 64_080, 64_100, 64_090,
        ];
        assert!(!julgar(&v, 256.0).unwrap().cresce);
    }

    #[test]
    fn oscilacao_e_crescimento_pequeno_passam() {
        let oscila = [
            9_000, 9_500, 9_100, 9_900, 9_000, 9_800, 9_100, 9_700, 9_000, 9_900,
        ];
        assert!(!julgar(&oscila, 256.0).unwrap().cresce);
        let pouco: Vec<u64> = (0..10).map(|i| 50_000 + i * 20).collect();
        assert!(!julgar(&pouco, 256.0).unwrap().cresce);
    }

    #[test]
    fn poucos_lotes_sao_recusados() {
        assert!(julgar(&[1; 9], 1.0).is_err());
    }
}
