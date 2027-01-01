//! Produto de uma linha de pesos BF16 por um vetor `f32`, sem desquantizar a
//! linha antes (conta rápida). BF16 é a metade de cima de um `f32`: virar
//! `f32` é só deslocar 16 bits.

use crate::produto::ErroProduto;

/// Peso BF16 (2 bytes little-endian) como `f32`.
fn bf16(baixo: u8, alto: u8) -> f32 {
    f32::from_bits(u32::from(u16::from_le_bytes([baixo, alto])) << 16)
}

/// Produto de referência, na ordem natural.
///
/// Retorna `ErroProduto::Tamanho` se `pesos.len()` não for `2 * x.len()`.
pub fn produto_bf16_f32_escalar(pesos: &[u8], x: &[f32]) -> Result<f32, ErroProduto> {
    conferir(pesos, x)?;
    Ok(pesos
        .as_chunks::<2>()
        .0
        .iter()
        .zip(x)
        .map(|(p, &v)| bf16(p[0], p[1]) * v)
        .sum())
}

fn conferir(pesos: &[u8], x: &[f32]) -> Result<(), ErroProduto> {
    if pesos.len() == 2 * x.len() {
        Ok(())
    } else {
        Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: x.len(),
        })
    }
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code, reason = "intrínsecos AVX2; cada bloco tem SAFETY")]
mod avx2 {
    use core::arch::x86_64::*;

    /// 8 pesos BF16 a partir de `p` como 8 `f32`.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `p` aponta para 16 bytes válidos.
    #[target_feature(enable = "avx2")]
    unsafe fn oito(p: *const u8) -> __m256 {
        // SAFETY: 16 bytes válidos, pelo contrato; loadu aceita sem alinhamento.
        let meio = unsafe { _mm_loadu_si128(p.cast::<__m128i>()) };
        _mm256_castsi256_ps(_mm256_slli_epi32::<16>(_mm256_cvtepu16_epi32(meio)))
    }

    /// Produto BF16 × f32 com AVX2, 32 pesos por volta em 4 acumuladores.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 2 * x.len()`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto(pesos: &[u8], x: &[f32]) -> f32 {
        let mut acc = [_mm256_setzero_ps(); 4];
        let voltas = x.len() / 32;
        for v in 0..voltas {
            crate::prebusca::pedir(&pesos[64 * v..64 * (v + 1)]);
            for (k, a) in acc.iter_mut().enumerate() {
                let i = 32 * v + 8 * k;
                // SAFETY: i + 8 ≤ 32 × voltas ≤ x.len(), e os pesos têm 2 × x.len() bytes.
                let (w, xv) = unsafe {
                    (
                        oito(pesos.as_ptr().add(2 * i)),
                        _mm256_loadu_ps(x.as_ptr().add(i)),
                    )
                };
                *a = _mm256_add_ps(*a, _mm256_mul_ps(w, xv));
            }
        }
        let soma = _mm256_add_ps(_mm256_add_ps(acc[0], acc[1]), _mm256_add_ps(acc[2], acc[3]));
        // SAFETY: mesma exigência de AVX2 desta função.
        let mut total = unsafe { crate::produto_k2::avx2::soma_ps(soma) };
        for i in 32 * voltas..x.len() {
            total += super::bf16(pesos[2 * i], pesos[2 * i + 1]) * x[i];
        }
        total
    }
}

/// Produto BF16 × f32: usa AVX2 quando a CPU tem, senão a versão escalar.
pub fn produto_bf16_f32(pesos: &[u8], x: &[f32]) -> Result<f32, ErroProduto> {
    conferir(pesos, x)?;
    #[cfg(target_arch = "x86_64")]
    {
        static TEM_AVX2: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *TEM_AVX2.get_or_init(|| is_x86_feature_detected!("avx2")) {
            #[allow(unsafe_code, reason = "chamada à versão AVX2 depois da detecção")]
            // SAFETY: a CPU tem AVX2 (detectado acima) e o tamanho foi conferido.
            return Ok(unsafe { avx2::produto(pesos, x) });
        }
    }
    produto_bf16_f32_escalar(pesos, x)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "teste")]
mod testes {
    use super::*;

    #[test]
    fn avx2_bate_com_escalar_e_com_f64() {
        let mut s: u64 = 0x2545_F491_4F6C_DD1D;
        let mut proximo = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        for n in [1usize, 31, 32, 64, 100, 2048] {
            let pesos: Vec<u8> = (0..n)
                .flat_map(|_| {
                    let v = (proximo() as f32 / u64::MAX as f32) * 2.0 - 1.0;
                    let b = (v.to_bits() >> 16) as u16;
                    b.to_le_bytes()
                })
                .collect();
            let x: Vec<f32> = (0..n)
                .map(|_| (proximo() >> 40) as f32 / 8_388_608.0 - 1.0)
                .collect();
            let referencia: f64 = pesos
                .as_chunks::<2>()
                .0
                .iter()
                .zip(&x)
                .map(|(p, &v)| f64::from(bf16(p[0], p[1])) * f64::from(v))
                .sum();
            let escalar = produto_bf16_f32_escalar(&pesos, &x).unwrap();
            let rapida = produto_bf16_f32(&pesos, &x).unwrap();
            let teto = 1e-5 * n as f64;
            assert!((f64::from(escalar) - referencia).abs() <= teto, "n={n}");
            assert!((f64::from(rapida) - referencia).abs() <= teto, "n={n}");
        }
    }

    #[test]
    fn erro_de_tamanho() {
        assert!(produto_bf16_f32(&[0; 6], &[0.0; 2]).is_err());
    }
}
