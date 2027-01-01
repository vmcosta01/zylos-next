//! Sementes para testes reprodutíveis (F62.1).
//!
//! ```text
//! ZYLOS_SEED=1234 ITERATIONS=1 cargo test -p <crate> <teste>
//! ```

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::time::{SystemTime, UNIX_EPOCH};

/// Gerador splitmix64: rápido, sem dependência e igual em todo sistema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gerador(u64);

impl Gerador {
    pub fn new(semente: u64) -> Self {
        Self(semente)
    }

    pub fn proximo_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Número em `0..n`. `n` precisa ser maior que zero.
    pub fn ate(&mut self, n: u64) -> u64 {
        assert!(n > 0, "Gerador::ate precisa de n > 0");
        self.proximo_u64() % n
    }

    /// Verdadeiro com probabilidade `p` (de 0,0 a 1,0).
    // peça solta: sorteio dos testes com sementes
    pub fn chance(&mut self, p: f64) -> bool {
        // 53 bits viram um f64 em [0, 1) sem perder precisão.
        ((self.proximo_u64() >> 11) as f64 / (1u64 << 53) as f64) < p
    }
}

/// `ZYLOS_SEED` (decimal) ou, sem ela, uma semente nova a cada rodada.
pub fn semente_inicial() -> u64 {
    std::env::var("ZYLOS_SEED")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0)
        })
}

/// `ITERATIONS` ou o padrão do teste.
pub fn iteracoes(padrao: u32) -> u32 {
    std::env::var("ITERATIONS")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(padrao)
}

// peça solta: laço dos testes com sementes, usado por zylos-prs
/// Roda `teste` com as sementes `inicial, inicial+1, ...` (`iteracoes(padrao)` vezes).
/// Se uma rodada falhar, diz em stderr como repetir só ela e propaga a falha.
pub fn para_cada(padrao: u32, mut teste: impl FnMut(u64, &mut Gerador)) {
    let inicial = semente_inicial();
    for i in 0..u64::from(iteracoes(padrao)) {
        let semente = inicial.wrapping_add(i);
        let rodada = catch_unwind(AssertUnwindSafe(|| {
            teste(semente, &mut Gerador::new(semente))
        }));
        if let Err(falha) = rodada {
            eprintln!(
                "falhou com ZYLOS_SEED={semente} (repita com ZYLOS_SEED={semente} ITERATIONS=1)"
            );
            resume_unwind(falha);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mesma_semente_mesma_sequencia() {
        let (mut a, mut b) = (Gerador::new(42), Gerador::new(42));
        for _ in 0..100 {
            assert_eq!(a.proximo_u64(), b.proximo_u64());
        }
        assert_ne!(Gerador::new(1).proximo_u64(), Gerador::new(2).proximo_u64());
    }

    #[test]
    fn ate_e_chance_ficam_nos_limites() {
        let mut g = Gerador::new(7);
        for _ in 0..1000 {
            assert!(g.ate(5) < 5);
        }
        assert!(!(0..1000).any(|_| g.chance(0.0)));
        assert!((0..1000).all(|_| g.chance(1.0)));
    }

    #[test]
    fn para_cada_usa_sementes_seguidas() {
        let mut vistas = Vec::new();
        para_cada(4, |s, _| vistas.push(s));
        let esperado = iteracoes(4) as usize;
        assert_eq!(vistas.len(), esperado);
        assert!(vistas.windows(2).all(|w| w[1] == w[0].wrapping_add(1)));
    }

    #[test]
    fn para_cada_propaga_a_falha() {
        let r = catch_unwind(|| para_cada(3, |_, _| panic!("de propósito")));
        assert!(r.is_err());
    }
}
