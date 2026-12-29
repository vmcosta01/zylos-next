#![allow(
    clippy::too_many_lines,
    reason = "versões escalar e AVX2 de dois formatos no mesmo arquivo"
)]

use crate::produto::ErroProduto;
use crate::quant::{f16_para_f32, BlocoQ8K};

const VALORES_IQ4: [i8; 16] = [
    -127, -104, -83, -65, -49, -35, -22, -10, 1, 13, 25, 38, 53, 69, 89, 113,
];

/// Produto escalar de referência entre uma linha de pesos IQ4_XS e ativações Q8_K.
///
/// Cada bloco de 136 bytes de `pesos` corresponde a um `BlocoQ8K` de
/// `ativ`. Retorna `ErroProduto::Tamanho` se `pesos.len()` não for
/// `136 * ativ.len()`.
pub fn produto_iq4xs_q8k_escalar(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 136 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }

    let mut resultado: f32 = 0.0;
    for (bloco, a) in ativ.iter().enumerate() {
        let base = bloco * 136;
        let d = f16_para_f32(u16::from_le_bytes([pesos[base], pesos[base + 1]]));
        let scales_h = u16::from_le_bytes([pesos[base + 2], pesos[base + 3]]);
        let mut scales_l = [0u8; 4];
        scales_l.copy_from_slice(&pesos[base + 4..base + 8]);

        let mut soma_bloco: i32 = 0;
        for ib in 0..8 {
            let ls = ((scales_l[ib / 2] >> (4 * (ib % 2))) & 0xF) as i32
                | ((((scales_h >> (2 * ib)) & 3) as i32) << 4);
            let mut soma_ib: i32 = 0;
            for j in 0..16 {
                let q = pesos[base + 8 + 16 * ib + j];
                soma_ib +=
                    i32::from(VALORES_IQ4[(q & 0xF) as usize]) * i32::from(a.qs[32 * ib + j]);
                soma_ib +=
                    i32::from(VALORES_IQ4[(q >> 4) as usize]) * i32::from(a.qs[32 * ib + 16 + j]);
            }
            soma_bloco += (ls - 32) * soma_ib;
        }
        resultado += a.d * d * soma_bloco as f32;
    }
    Ok(resultado)
}

/// Produto escalar de referência entre uma linha de pesos Q5_K e ativações Q8_K.
///
/// Cada bloco de 176 bytes de `pesos` corresponde a um `BlocoQ8K` de
/// `ativ`. Retorna `ErroProduto::Tamanho` se `pesos.len()` não for
/// `176 * ativ.len()`.
pub fn produto_q5k_q8k_escalar(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 176 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }

    let mut resultado: f32 = 0.0;
    for (bloco, a) in ativ.iter().enumerate() {
        let base = bloco * 176;
        let d = f16_para_f32(u16::from_le_bytes([pesos[base], pesos[base + 1]]));
        let dmin = f16_para_f32(u16::from_le_bytes([pesos[base + 2], pesos[base + 3]]));
        let mut scales = [0u8; 12];
        scales.copy_from_slice(&pesos[base + 4..base + 16]);

        let mut soma_i: i32 = 0;
        let mut soma_m: i32 = 0;
        for g in 0..4 {
            let (sc1, m1) = crate::quant::escala_min_k4(2 * g, &scales);
            let (sc2, m2) = crate::quant::escala_min_k4(2 * g + 1, &scales);
            let (u1, u2) = (1u8 << (2 * g), 2u8 << (2 * g));
            let mut soma_sub1: i32 = 0;
            let mut soma_sub2: i32 = 0;
            for l in 0..32 {
                let byte = pesos[base + 48 + 32 * g + l];
                let alto1 = if pesos[base + 16 + l] & u1 != 0 {
                    16
                } else {
                    0
                };
                let alto2 = if pesos[base + 16 + l] & u2 != 0 {
                    16
                } else {
                    0
                };
                soma_sub1 += i32::from((byte & 0xF) + alto1) * i32::from(a.qs[64 * g + l]);
                soma_sub2 += i32::from((byte >> 4) + alto2) * i32::from(a.qs[64 * g + 32 + l]);
            }
            soma_i += i32::from(sc1) * soma_sub1;
            soma_m += i32::from(m1) * (i32::from(a.bsums[4 * g]) + i32::from(a.bsums[4 * g + 1]));
            soma_i += i32::from(sc2) * soma_sub2;
            soma_m +=
                i32::from(m2) * (i32::from(a.bsums[4 * g + 2]) + i32::from(a.bsums[4 * g + 3]));
        }
        resultado += a.d * d * soma_i as f32 - a.d * dmin * soma_m as f32;
    }
    Ok(resultado)
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code, reason = "intrínsecos AVX2; cada bloco tem SAFETY")]
mod avx2 {
    use core::arch::x86_64::*;

    use crate::quant::escala_min_k4;
    use crate::quant::{f16_para_f32, BlocoQ8K};

    /// Soma as 8 lanes i32 de um vetor.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn soma_horizontal(v: __m256i) -> i32 {
        let baixo = _mm256_castsi256_si128(v);
        let alto = _mm256_extracti128_si256::<1>(v);
        let s = _mm_add_epi32(baixo, alto);
        let s = _mm_add_epi32(s, _mm_shuffle_epi32::<0b01_00_11_10>(s));
        let s = _mm_add_epi32(s, _mm_shuffle_epi32::<0b00_00_00_01>(s));
        _mm_cvtsi128_si32(s)
    }

    /// Para um sub-bloco de 16 bytes de `qs` (32 nibbles): devolve
    /// (Σ VALORES_IQ4[nibble baixo] × q8_baixo, Σ VALORES_IQ4[nibble alto] × q8_alto).
    ///
    /// # Safety
    /// A CPU precisa ter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn par_de_subblocos_iq4xs(
        qs: &[u8; 16],
        q8_baixo: &[i8; 16],
        q8_alto: &[i8; 16],
    ) -> (i32, i32) {
        // SAFETY: as três referências apontam para 16 bytes válidos; loadu aceita
        // endereço sem alinhamento.
        let (bytes, a, b) = unsafe {
            (
                _mm_loadu_si128(qs.as_ptr().cast::<__m128i>()),
                _mm_loadu_si128(q8_baixo.as_ptr().cast::<__m128i>()),
                _mm_loadu_si128(q8_alto.as_ptr().cast::<__m128i>()),
            )
        };
        // Tabela de 16 valores i8, duplicada para os dois nibbles.
        let tabela = _mm_set_epi8(
            113, 89, 69, 53, 38, 25, 13, 1, -10, -22, -35, -49, -65, -83, -104, -127,
        );
        let mascara = _mm_set1_epi8(0x0F);
        let baixos = _mm_and_si128(bytes, mascara);
        let altos = _mm_and_si128(_mm_srli_epi16::<4>(bytes), mascara);
        // Busca na tabela: índice = nibble (0..15).
        let vb = _mm_shuffle_epi8(tabela, baixos);
        let va = _mm_shuffle_epi8(tabela, altos);
        // maddubs com sinal: |v| × (q8 com o sinal de v).
        let um = _mm_set1_epi16(1);
        let sb = _mm_madd_epi16(
            _mm_maddubs_epi16(_mm_abs_epi8(vb), _mm_sign_epi8(a, vb)),
            um,
        );
        let sa = _mm_madd_epi16(
            _mm_maddubs_epi16(_mm_abs_epi8(va), _mm_sign_epi8(b, va)),
            um,
        );
        // SAFETY: mesma exigência de AVX2 desta função.
        unsafe {
            (
                soma_horizontal(_mm256_zextsi128_si256(sb)),
                soma_horizontal(_mm256_zextsi128_si256(sa)),
            )
        }
    }

    /// Produto IQ4_XS × Q8_K com AVX2. Tamanhos já conferidos pelo chamador.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 136 * ativ.len()`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto_iq4xs(pesos: &[u8], ativ: &[BlocoQ8K]) -> f32 {
        let mut resultado = 0.0f32;
        for (bloco, a) in pesos.as_chunks::<136>().0.iter().zip(ativ) {
            let d = f16_para_f32(u16::from_le_bytes([bloco[0], bloco[1]]));
            let scales_h = u16::from_le_bytes([bloco[2], bloco[3]]);
            let mut scales_l = [0u8; 4];
            scales_l.copy_from_slice(&bloco[4..8]);
            let mut soma_bloco: i32 = 0;
            for ib in 0..8 {
                let ls = ((scales_l[ib / 2] >> (4 * (ib % 2))) & 0xF) as i32
                    | ((((scales_h >> (2 * ib)) & 3) as i32) << 4);
                let mut qs = [0u8; 16];
                qs.copy_from_slice(&bloco[8 + 16 * ib..8 + 16 * ib + 16]);
                let mut q8_baixo = [0i8; 16];
                q8_baixo.copy_from_slice(&a.qs[32 * ib..32 * ib + 16]);
                let mut q8_alto = [0i8; 16];
                q8_alto.copy_from_slice(&a.qs[32 * ib + 16..32 * ib + 32]);
                // SAFETY: mesma exigência de AVX2 desta função.
                let (sb, sa) = unsafe { par_de_subblocos_iq4xs(&qs, &q8_baixo, &q8_alto) };
                soma_bloco += (ls - 32) * (sb + sa);
            }
            resultado += a.d * d * soma_bloco as f32;
        }
        resultado
    }

    /// Para um par de sub-blocos (32 bytes de `qs`): devolve
    /// (Σ nibbles baixos × q8_baixo, Σ nibbles altos × q8_alto).
    ///
    /// # Safety
    /// A CPU precisa ter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn par_de_subblocos_q5k(
        g: u32,
        qs: &[u8; 32],
        qh: &[u8; 32],
        q8_baixo: &[i8; 32],
        q8_alto: &[i8; 32],
    ) -> (i32, i32) {
        // SAFETY: as quatro referências apontam para 32 bytes válidos; loadu aceita
        // endereço sem alinhamento.
        let (bytes, bits, a, b) = unsafe {
            (
                _mm256_loadu_si256(qs.as_ptr().cast::<__m256i>()),
                _mm256_loadu_si256(qh.as_ptr().cast::<__m256i>()),
                _mm256_loadu_si256(q8_baixo.as_ptr().cast::<__m256i>()),
                _mm256_loadu_si256(q8_alto.as_ptr().cast::<__m256i>()),
            )
        };
        let mascara = _mm256_set1_epi8(0x0F);
        // Bit alto: o bit 2g de qh vai para os nibbles baixos, o 2g+1 para os altos.
        let bit_baixo = _mm256_set1_epi8((1u8 << (2 * g)) as i8);
        let bit_alto = _mm256_set1_epi8((2u8 << (2 * g)) as i8);
        let dezesseis = _mm256_set1_epi8(16);
        let mais_baixo = _mm256_and_si256(
            _mm256_cmpeq_epi8(_mm256_and_si256(bits, bit_baixo), bit_baixo),
            dezesseis,
        );
        let mais_alto = _mm256_and_si256(
            _mm256_cmpeq_epi8(_mm256_and_si256(bits, bit_alto), bit_alto),
            dezesseis,
        );
        let baixos = _mm256_or_si256(_mm256_and_si256(bytes, mascara), mais_baixo);
        let altos = _mm256_or_si256(
            _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mascara),
            mais_alto,
        );
        let um = _mm256_set1_epi16(1);
        // q5 (0..31) × q8 (−128..127): cada par cabe em i16 sem saturar.
        let sb = _mm256_madd_epi16(_mm256_maddubs_epi16(baixos, a), um);
        let sa = _mm256_madd_epi16(_mm256_maddubs_epi16(altos, b), um);
        // SAFETY: mesma exigência de AVX2 desta função.
        unsafe { (soma_horizontal(sb), soma_horizontal(sa)) }
    }

    /// Produto Q5_K × Q8_K com AVX2. Tamanhos já conferidos pelo chamador.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 176 * ativ.len()`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto_q5k(pesos: &[u8], ativ: &[BlocoQ8K]) -> f32 {
        let mut resultado = 0.0f32;
        for (bloco, a) in pesos.as_chunks::<176>().0.iter().zip(ativ) {
            let d = f16_para_f32(u16::from_le_bytes([bloco[0], bloco[1]]));
            let dmin = f16_para_f32(u16::from_le_bytes([bloco[2], bloco[3]]));
            let mut scales = [0u8; 12];
            scales.copy_from_slice(&bloco[4..16]);
            let mut soma_i = 0i32;
            let mut soma_m = 0i32;
            for g in 0..4 {
                let (sc1, m1) = escala_min_k4(2 * g, &scales);
                let (sc2, m2) = escala_min_k4(2 * g + 1, &scales);
                let mut qs = [0u8; 32];
                qs.copy_from_slice(&bloco[48 + 32 * g..48 + 32 * g + 32]);
                let mut qh = [0u8; 32];
                qh.copy_from_slice(&bloco[16..48]);
                let mut q8_baixo = [0i8; 32];
                q8_baixo.copy_from_slice(&a.qs[64 * g..64 * g + 32]);
                let mut q8_alto = [0i8; 32];
                q8_alto.copy_from_slice(&a.qs[64 * g + 32..64 * g + 64]);
                // SAFETY: mesma exigência de AVX2 desta função.
                let (sb, sa) =
                    unsafe { par_de_subblocos_q5k(g as u32, &qs, &qh, &q8_baixo, &q8_alto) };
                // Mesma ordem da escalar: sub-bloco 2g, depois 2g+1.
                soma_i += i32::from(sc1) * sb;
                soma_m +=
                    i32::from(m1) * (i32::from(a.bsums[4 * g]) + i32::from(a.bsums[4 * g + 1]));
                soma_i += i32::from(sc2) * sa;
                soma_m +=
                    i32::from(m2) * (i32::from(a.bsums[4 * g + 2]) + i32::from(a.bsums[4 * g + 3]));
            }
            resultado += a.d * d * soma_i as f32 - a.d * dmin * soma_m as f32;
        }
        resultado
    }
}

/// Produto escalar IQ4_XS × Q8_K: usa AVX2 quando a CPU tem, senão a versão escalar.
pub fn produto_iq4xs_q8k(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 136 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }
    #[cfg(target_arch = "x86_64")]
    {
        static TEM_AVX2: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *TEM_AVX2.get_or_init(|| is_x86_feature_detected!("avx2")) {
            #[allow(unsafe_code, reason = "chamada à versão AVX2 depois da detecção")]
            // SAFETY: a CPU tem AVX2 (detectado acima) e o tamanho foi conferido.
            return Ok(unsafe { avx2::produto_iq4xs(pesos, ativ) });
        }
    }
    produto_iq4xs_q8k_escalar(pesos, ativ)
}

/// Produto escalar Q5_K × Q8_K: usa AVX2 quando a CPU tem, senão a versão escalar.
pub fn produto_q5k_q8k(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 176 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }
    #[cfg(target_arch = "x86_64")]
    {
        static TEM_AVX2: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *TEM_AVX2.get_or_init(|| is_x86_feature_detected!("avx2")) {
            #[allow(unsafe_code, reason = "chamada à versão AVX2 depois da detecção")]
            // SAFETY: a CPU tem AVX2 (detectado acima) e o tamanho foi conferido.
            return Ok(unsafe { avx2::produto_q5k(pesos, ativ) });
        }
    }
    produto_q5k_q8k_escalar(pesos, ativ)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::blocos::{desquantizar_bloco, TipoBloco};
    use crate::quant::quantizar_q8k;

    /// Gerador LCG determinístico (constante de Numerical Recipes).
    struct Lcg(u32);

    impl Lcg {
        fn novo(semente: u32) -> Self {
            Self(semente)
        }

        fn proximo(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0
        }

        fn byte(&mut self) -> u8 {
            (self.proximo() >> 24) as u8
        }

        fn f32_em(&mut self, lo: f32, hi: f32) -> f32 {
            let t = (self.proximo() >> 8) as f32 / 16_777_216.0;
            lo + (hi - lo) * t
        }
    }

    fn tem_avx2() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            is_x86_feature_detected!("avx2")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    }

    fn ativacoes_aleatorias(n_blocos: usize, rng: &mut Lcg) -> Vec<BlocoQ8K> {
        let mut valores = Vec::with_capacity(n_blocos * 256);
        for _ in 0..n_blocos * 256 {
            valores.push(rng.f32_em(-1.0, 1.0));
        }
        quantizar_q8k(&valores).expect("tamanho múltiplo de 256")
    }

    fn pesos_aleatorios(n_blocos: usize, bytes_por_bloco: usize, rng: &mut Lcg) -> Vec<u8> {
        (0..n_blocos * bytes_por_bloco)
            .map(|_| rng.byte())
            .collect()
    }

    #[test]
    fn escalar_igual_avx2_iq4xs() {
        if !tem_avx2() {
            return;
        }
        for n_blocos in [1usize, 2, 7] {
            let mut rng = Lcg::novo(0x1234_5678 + n_blocos as u32);
            let pesos = pesos_aleatorios(n_blocos, 136, &mut rng);
            let ativ = ativacoes_aleatorias(n_blocos, &mut rng);
            let escalar = produto_iq4xs_q8k_escalar(&pesos, &ativ).expect("tamanhos ok");
            let avx2 = produto_iq4xs_q8k(&pesos, &ativ).expect("tamanhos ok");
            assert_eq!(
                escalar.to_bits(),
                avx2.to_bits(),
                "IQ4_XS: escalar != AVX2 em {n_blocos} blocos"
            );
        }
    }

    #[test]
    fn escalar_igual_avx2_q5k() {
        if !tem_avx2() {
            return;
        }
        for n_blocos in [1usize, 2, 7] {
            let mut rng = Lcg::novo(0x9ABC_DEF0 + n_blocos as u32);
            let pesos = pesos_aleatorios(n_blocos, 176, &mut rng);
            let ativ = ativacoes_aleatorias(n_blocos, &mut rng);
            let escalar = produto_q5k_q8k_escalar(&pesos, &ativ).expect("tamanhos ok");
            let avx2 = produto_q5k_q8k(&pesos, &ativ).expect("tamanhos ok");
            assert_eq!(
                escalar.to_bits(),
                avx2.to_bits(),
                "Q5_K: escalar != AVX2 em {n_blocos} blocos"
            );
        }
    }

    #[test]
    fn iq4xs_aproxima_desquantizacao() {
        let mut rng = Lcg::novo(0xA5A5_5A5A);
        let pesos = pesos_aleatorios(3, 136, &mut rng);
        let ativ = ativacoes_aleatorias(3, &mut rng);
        let mut esperado = 0.0f32;
        for (bloco, a) in ativ.iter().enumerate() {
            let mut desq = vec![0.0f32; 256];
            desquantizar_bloco(
                TipoBloco::Iq4Xs,
                &pesos[136 * bloco..136 * (bloco + 1)],
                &mut desq,
            )
            .expect("bloco válido");
            for (i, &v) in desq.iter().enumerate() {
                esperado += v * (a.d * a.qs[i] as f32);
            }
        }
        let obtido = produto_iq4xs_q8k(&pesos, &ativ).expect("tamanhos ok");
        let diff = (obtido - esperado).abs();
        assert!(
            diff < 1e-3 || diff < 1e-4 * esperado.abs(),
            "IQ4_XS: obtido {obtido}, esperado {esperado}"
        );
    }

    #[test]
    fn q5k_aproxima_desquantizacao() {
        let mut rng = Lcg::novo(0x3C3C_C3C3);
        let pesos = pesos_aleatorios(3, 176, &mut rng);
        let ativ = ativacoes_aleatorias(3, &mut rng);
        let mut esperado = 0.0f32;
        for (bloco, a) in ativ.iter().enumerate() {
            let mut desq = vec![0.0f32; 256];
            desquantizar_bloco(
                TipoBloco::Q5K,
                &pesos[176 * bloco..176 * (bloco + 1)],
                &mut desq,
            )
            .expect("bloco válido");
            for (i, &v) in desq.iter().enumerate() {
                esperado += v * (a.d * a.qs[i] as f32);
            }
        }
        let obtido = produto_q5k_q8k(&pesos, &ativ).expect("tamanhos ok");
        let diff = (obtido - esperado).abs();
        assert!(
            diff < 1e-3 || diff < 1e-4 * esperado.abs(),
            "Q5_K: obtido {obtido}, esperado {esperado}"
        );
    }

    #[test]
    fn erro_de_tamanho() {
        let mut rng = Lcg::novo(42);
        let ativ = ativacoes_aleatorias(1, &mut rng);
        assert!(matches!(
            produto_iq4xs_q8k(&[0u8; 135], &ativ),
            Err(ErroProduto::Tamanho {
                pesos: 135,
                blocos: 1
            })
        ));
        assert!(matches!(
            produto_q5k_q8k(&[0u8; 175], &ativ),
            Err(ErroProduto::Tamanho {
                pesos: 175,
                blocos: 1
            })
        ));
        assert!(matches!(
            produto_iq4xs_q8k_escalar(&[0u8; 272], &ativ),
            Err(ErroProduto::Tamanho {
                pesos: 272,
                blocos: 1
            })
        ));
        assert!(matches!(
            produto_q5k_q8k_escalar(&[0u8; 352], &ativ),
            Err(ErroProduto::Tamanho {
                pesos: 352,
                blocos: 1
            })
        ));
    }
}
