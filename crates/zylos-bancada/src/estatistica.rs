//! Estatística para comparar duas medições (ideia do openset-llm, MIT).

use serde::{Deserialize, Serialize};

/// Limite padrão de regressão do projeto (2%).
pub const LIMITE_REGRESSAO: f64 = 0.02;

/// Ordena os valores e descarta NaN e infinitos.
fn limpos(v: &[f64]) -> Vec<f64> {
    let mut x: Vec<f64> = v.iter().copied().filter(|n| n.is_finite()).collect();
    x.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    x
}

/// Mediana de `v`; `None` se não houver valores finitos.
pub fn mediana(v: &[f64]) -> Option<f64> {
    percentil(v, 50.0)
}

/// Percentil com interpolação linear entre os ordenados.
pub fn percentil(v: &[f64], p: f64) -> Option<f64> {
    if !(0.0..=100.0).contains(&p) {
        return None;
    }
    let x = limpos(v);
    let primeiro = match x.first() {
        Some(&p) => p,
        None => return None,
    };
    let pos = (p / 100.0) * (x.len() - 1) as f64;
    let i = pos.floor() as usize;
    let f = pos - i as f64;
    let alto = *x.get(i + 1).unwrap_or(&primeiro);
    Some(x[i] + f * (alto - x[i]))
}

/// Intervalo de confiança de 95% para a mediana.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Intervalo {
    pub baixo: f64,
    pub mediana: f64,
    pub alto: f64,
}

/// Gerador determinístico SplitMix64, sem crate externo.
pub(crate) struct Sorteio(u64);

impl Sorteio {
    pub(crate) fn novo(semente: u64) -> Self {
        Self(if semente == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            semente
        })
    }
    fn proximo(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub(crate) fn indice(&mut self, n: usize) -> usize {
        // multiplicação de 128 bits (Lemire): sem o viés do resto da divisão
        ((self.proximo() as u128 * n as u128) >> 64) as usize
    }
}

/// IC 95% da mediana por bootstrap (percentis 2,5 e 97,5).
pub fn bootstrap_mediana(v: &[f64], reamostras: usize, semente: u64) -> Option<Intervalo> {
    let x = limpos(v);
    if x.is_empty() || reamostras == 0 {
        return None;
    }
    let n = x.len();
    let mut sorteio = Sorteio::novo(semente);
    let mut amostras: Vec<f64> = Vec::with_capacity(reamostras);
    let mut amostra = Vec::with_capacity(n);
    for _ in 0..reamostras {
        amostra.clear();
        for _ in 0..n {
            amostra.push(x[sorteio.indice(n)]);
        }
        if let Some(m) = mediana(&amostra) {
            amostras.push(m);
        }
    }
    let centro = mediana(&x).unwrap_or(x[0]);
    Some(Intervalo {
        baixo: percentil(&amostras, 2.5).unwrap_or(x[0]).min(centro),
        mediana: centro,
        alto: percentil(&amostras, 97.5).unwrap_or(x[n - 1]).max(centro),
    })
}

/// Valor-p bilateral exato (binomial p=0,5) sobre os pares discordantes.
pub fn mcnemar_exato(b: u64, c: u64) -> f64 {
    let Some(total) = b.checked_add(c) else {
        return 1.0;
    };
    if total == 0 {
        return 1.0;
    }
    let n = total as usize;
    let k = b.min(c) as usize;
    let mut log_p_k = -(n as f64) * 2.0_f64.ln();
    for i in 1..=k {
        log_p_k += (((n - i + 1) as f64) / (i as f64)).ln();
    }
    let mut soma = 1.0_f64;
    let mut log_i = log_p_k;
    let mut i = k;
    while i > 0 {
        // P(i-1) / P(i) = i / (n-i+1)
        log_i += ((i as f64) / ((n - i + 1) as f64)).ln();
        soma += (log_i - log_p_k).exp();
        i -= 1;
    }
    (log_p_k + soma.ln() + 2.0_f64.ln()).exp().min(1.0)
}

/// Direção da mudança de velocidade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tendencia {
    Melhorou,
    Igual,
    Piorou,
}

/// Compara medianas de tokens/s; maior é melhor.
pub fn comparar_velocidade(base: &[f64], novo: &[f64], limite: f64) -> Tendencia {
    let limite = limite.clamp(0.0, 0.99);
    match (mediana(base), mediana(novo)) {
        (Some(a), Some(b)) if a > 0.0 => {
            if b < a * (1.0 - limite) {
                Tendencia::Piorou
            } else if b > a * (1.0 + limite) {
                Tendencia::Melhorou
            } else {
                Tendencia::Igual
            }
        }
        _ => Tendencia::Igual,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn medianas_simples() {
        assert_eq!(mediana(&[]), None);
        assert_eq!(mediana(&[5.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(mediana(&[9.0, 4.0, 7.0]), Some(7.0));
        assert_eq!(mediana(&[f64::NAN, 2.0]), Some(2.0));
    }

    #[test]
    fn percentis_extremos() {
        let v = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(percentil(&v, 0.0), Some(1.0));
        assert_eq!(percentil(&v, 50.0), Some(2.5));
        assert_eq!(percentil(&v, 100.0), Some(4.0));
        assert_eq!(percentil(&v, 120.0), None);
    }

    #[test]
    fn bootstrap_repetivel() {
        let v = [1.0, 2.0, 3.0, 4.0, 9.0];
        let a = bootstrap_mediana(&v, 200, 7).expect("com dados dá");
        let b = bootstrap_mediana(&v, 200, 7).expect("com dados dá");
        assert_eq!(a, b);
        assert!(a.baixo <= a.mediana && a.mediana <= a.alto);
        assert_eq!(bootstrap_mediana(&[], 10, 1), None);
    }

    #[test]
    fn mcnemar_casos() {
        assert_eq!(mcnemar_exato(0, 0), 1.0);
        assert!(mcnemar_exato(10, 0) < 0.01);
        assert_eq!(mcnemar_exato(5, 5), 1.0);
    }

    #[test]
    fn comparar_velocidade_tres_casos() {
        let base = [10.0, 10.0, 10.0];
        let l = LIMITE_REGRESSAO;
        assert_eq!(comparar_velocidade(&base, &[12.0], l), Tendencia::Melhorou);
        assert_eq!(comparar_velocidade(&base, &[8.0], l), Tendencia::Piorou);
        assert_eq!(comparar_velocidade(&base, &[10.1], l), Tendencia::Igual);
        assert_eq!(comparar_velocidade(&base, &[], l), Tendencia::Igual);
    }

    #[test]
    fn infinitos_ficam_fora_da_mediana() {
        assert_eq!(mediana(&[1.0, 2.0, f64::INFINITY]), Some(1.5));
        assert_eq!(mediana(&[f64::INFINITY, f64::NEG_INFINITY]), None);
    }

    #[test]
    fn mcnemar_bate_com_valores_conhecidos() {
        // binomial bilateral exata: 2 * P(X <= k), n = b + c, p = 0,5
        assert!((mcnemar_exato(3, 1) - 0.625).abs() < 1e-9);
        assert!((mcnemar_exato(8, 2) - 0.109_375).abs() < 1e-9);
        assert!((mcnemar_exato(1, 9) - 0.021_484_375).abs() < 1e-9);
        assert!((mcnemar_exato(10, 0) - 0.001_953_125).abs() < 1e-12);
    }
}
