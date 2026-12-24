//! Confere o produto Q4_K × Q8_K contra a desquantização: a soma de
//! peso desquantizado × ativação desquantizada tem de bater com o produto,
//! e a versão AVX2 tem de bater com a escalar.
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "teste")]

use zylos_motor::produto::{produto_q4k_q8k, produto_q4k_q8k_escalar};
use zylos_motor::quant::{desquantizar, f32_para_f16, quantizar_q8k, TipoQuant};

/// Gerador pseudoaleatório simples (xorshift) para dados reproduzíveis.
struct Sorteio(u64);
impl Sorteio {
    fn byte(&mut self) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 24) as u8
    }
    fn f32(&mut self) -> f32 {
        f32::from(self.byte()) / 128.0 - 1.0
    }
}

fn bloco_q4k(s: &mut Sorteio) -> Vec<u8> {
    let mut b = Vec::with_capacity(144);
    b.extend_from_slice(&f32_para_f16(0.01 + f32::from(s.byte()) / 5000.0).to_le_bytes());
    b.extend_from_slice(&f32_para_f16(f32::from(s.byte()) / 9000.0).to_le_bytes());
    for _ in 0..140 {
        b.push(s.byte());
    }
    b
}

#[test]
fn produto_bate_com_desquantizacao_e_avx2_com_escalar() {
    let mut s = Sorteio(0x9E37_79B9_7F4A_7C15);
    for blocos in [1usize, 2, 7] {
        let pesos: Vec<u8> = (0..blocos).flat_map(|_| bloco_q4k(&mut s)).collect();
        let x: Vec<f32> = (0..256 * blocos).map(|_| s.f32()).collect();
        let ativ = quantizar_q8k(&x).unwrap();

        let mut w = vec![0f32; 256 * blocos];
        desquantizar(TipoQuant::Q4K, &pesos, &mut w).unwrap();
        let x_q: Vec<f32> = ativ
            .iter()
            .flat_map(|b| b.qs.iter().map(move |&q| b.d * f32::from(q)))
            .collect();
        let referencia: f64 = w
            .iter()
            .zip(&x_q)
            .map(|(a, b)| f64::from(*a) * f64::from(*b))
            .sum();

        let escalar = produto_q4k_q8k_escalar(&pesos, &ativ).unwrap();
        let rapido = produto_q4k_q8k(&pesos, &ativ).unwrap();
        let tolerancia = 1e-3 * referencia.abs().max(1.0);
        assert!(
            (f64::from(escalar) - referencia).abs() < tolerancia,
            "escalar {escalar} vs {referencia}"
        );
        assert!(
            (rapido - escalar).abs() <= 1e-4 * escalar.abs().max(1.0),
            "avx2 {rapido} vs {escalar}"
        );
    }
}

#[test]
fn bsums_somam_grupos_de_16() {
    let x: Vec<f32> = (0..256).map(|i| (i as f32 - 128.0) / 50.0).collect();
    let b = &quantizar_q8k(&x).unwrap()[0];
    for g in 0..16 {
        let soma: i32 = b.qs[16 * g..16 * g + 16]
            .iter()
            .map(|&q| i32::from(q))
            .sum();
        assert_eq!(i32::from(b.bsums[g]), soma);
    }
}
