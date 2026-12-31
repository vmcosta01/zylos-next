pub use crate::produto::ErroProduto;
pub use crate::quant::{f16_para_f32, quantizar_q8k, BlocoQ8K, ErroQuant};

/// Bloco Q8_0: 32 ativações quantizadas em i8 com escala f32.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlocoQ8_0 {
    pub d: f32,
    pub qs: [i8; 32],
}

/// Quantiza `x` em blocos Q8_0 de 32 elementos (estilo ggml).
///
/// `d = amax / 127` e `q = round(v / d)`; se `amax == 0`, `d = 0` e tudo é 0.
pub fn quantizar_q8_0(x: &[f32]) -> Result<Vec<BlocoQ8_0>, ErroQuant> {
    if !x.len().is_multiple_of(32) {
        return Err(ErroQuant::NaoMultiplo {
            tamanho: x.len(),
            bloco: 32,
        });
    }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        #[allow(unsafe_code, reason = "chamada à versão AVX2 depois da detecção")]
        // SAFETY: a CPU tem AVX2, conferido acima.
        return Ok(unsafe { quantizar_q8_0_avx2(x) });
    }
    Ok(quantizar_q8_0_blocos(x))
}

/// A mesma conta de [`quantizar_q8_0_blocos`], compilada para AVX2.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn quantizar_q8_0_avx2(x: &[f32]) -> Vec<BlocoQ8_0> {
    quantizar_q8_0_blocos(x)
}

#[inline(always)]
pub(crate) fn quantizar_q8_0_blocos(x: &[f32]) -> Vec<BlocoQ8_0> {
    let mut saida = Vec::with_capacity(x.len() / 32);
    for bloco in x.as_chunks::<32>().0 {
        let amax = bloco.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
        let mut qs = [0i8; 32];
        let d = if amax == 0.0 {
            0.0
        } else {
            let d = amax / 127.0;
            for (q, &v) in qs.iter_mut().zip(bloco.iter()) {
                *q = (v / d).round().clamp(-127.0, 127.0) as i8;
            }
            d
        };
        saida.push(BlocoQ8_0 { d, qs });
    }
    saida
}

/// Produto escalar de referência entre uma linha de pesos Q6_K e ativações Q8_K.
///
/// Cada bloco de 210 bytes de `pesos` corresponde a um `BlocoQ8K` de
/// `ativ`. Retorna `ErroProduto::Tamanho` se `pesos.len()` não for
/// `210 * ativ.len()`.
pub fn produto_q6k_q8k_escalar(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 210 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }
    let mut resultado: f32 = 0.0;
    for (bloco, a) in ativ.iter().enumerate() {
        let base = bloco * 210;
        let d = f16_para_f32(u16::from_le_bytes([pesos[base + 208], pesos[base + 209]]));
        let mut soma: i32 = 0;
        for metade in 0..2 {
            let (bql, bqh, bsc, bs) = (metade * 64, metade * 32, metade * 8, metade * 128);
            for l in 0..32 {
                let is = l / 16;
                let q1 = ((pesos[base + bql + l] & 0xF) | ((pesos[base + 128 + bqh + l] & 3) << 4))
                    as i32
                    - 32;
                let q2 = ((pesos[base + bql + l + 32] & 0xF)
                    | (((pesos[base + 128 + bqh + l] >> 2) & 3) << 4))
                    as i32
                    - 32;
                let q3 = ((pesos[base + bql + l] >> 4)
                    | (((pesos[base + 128 + bqh + l] >> 4) & 3) << 4))
                    as i32
                    - 32;
                let q4 = ((pesos[base + bql + l + 32] >> 4)
                    | (((pesos[base + 128 + bqh + l] >> 6) & 3) << 4))
                    as i32
                    - 32;
                let sc = |k: usize| i32::from(pesos[base + 192 + bsc + is + 2 * k] as i8);
                soma += sc(0) * q1 * i32::from(a.qs[bs + l])
                    + sc(1) * q2 * i32::from(a.qs[bs + l + 32])
                    + sc(2) * q3 * i32::from(a.qs[bs + l + 64])
                    + sc(3) * q4 * i32::from(a.qs[bs + l + 96]);
            }
        }
        resultado += a.d * d * soma as f32;
    }
    Ok(resultado)
}

/// Produto escalar de referência entre uma linha de pesos Q8_0 e ativações Q8_0.
///
/// Cada bloco de 34 bytes de `pesos` corresponde a um `BlocoQ8_0` de
/// `ativ`. Retorna `ErroProduto::Tamanho` se `pesos.len()` não for
/// `34 * ativ.len()`.
pub fn produto_q8_0_q8_0_escalar(pesos: &[u8], ativ: &[BlocoQ8_0]) -> Result<f32, ErroProduto> {
    if pesos.len() != 34 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }
    let mut resultado: f32 = 0.0;
    for (bloco, a) in ativ.iter().enumerate() {
        let base = bloco * 34;
        let d = f16_para_f32(u16::from_le_bytes([pesos[base], pesos[base + 1]]));
        let mut soma: i32 = 0;
        for l in 0..32 {
            soma += i32::from(pesos[base + 2 + l] as i8) * i32::from(a.qs[l]);
        }
        resultado += (d * a.d) * soma as f32;
    }
    Ok(resultado)
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code, reason = "intrínsecos AVX2; cada bloco tem SAFETY")]
pub(crate) mod avx2 {
    use core::arch::x86_64::*;

    use crate::produto_k2::{BlocoQ8K, BlocoQ8_0};
    use crate::quant::f16_para_f32;

    /// Soma as 8 lanes f32 de um vetor.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2.
    #[target_feature(enable = "avx2")]
    pub(crate) unsafe fn soma_ps(v: __m256) -> f32 {
        let s = _mm_add_ps(_mm256_castps256_ps128(v), _mm256_extractf128_ps::<1>(v));
        let s = _mm_add_ps(s, _mm_movehl_ps(s, s));
        let s = _mm_add_ss(s, _mm_shuffle_ps::<0b01>(s, s));
        _mm_cvtss_f32(s)
    }

    /// Produto Q6_K × Q8_K com AVX2. Tamanhos já conferidos pelo chamador.
    ///
    /// Usa q+32 (0..63, sem sinal) no `maddubs` e tira 32 × bsums de cada
    /// grupo de 16, como o ggml; a soma inteira é a mesma da escalar.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 210 * ativ.len()`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto_q6k_q8k(pesos: &[u8], ativ: &[BlocoQ8K]) -> f32 {
        let mascara = _mm256_set1_epi8(0x0F);
        let tres = _mm256_set1_epi8(3);
        let mut acc = _mm256_setzero_ps();
        let mut menos = 0.0f32;
        for (bloco, a) in pesos.as_chunks::<210>().0.iter().zip(ativ) {
            crate::prebusca::pedir(bloco);
            let d = f16_para_f32(u16::from_le_bytes([bloco[208], bloco[209]]));
            let mut somas = _mm256_setzero_si256();
            for metade in 0..2 {
                let (bql, bqh, bsc, bs) = (metade * 64, metade * 32, metade * 8, metade * 128);
                // SAFETY: cada leitura pega 32 bytes dentro do bloco de 210 ou dos 256 qs.
                let (ql0, ql1, qh) = unsafe {
                    (
                        _mm256_loadu_si256(bloco[bql..bql + 32].as_ptr().cast::<__m256i>()),
                        _mm256_loadu_si256(bloco[bql + 32..bql + 64].as_ptr().cast::<__m256i>()),
                        _mm256_loadu_si256(
                            bloco[128 + bqh..128 + bqh + 32].as_ptr().cast::<__m256i>(),
                        ),
                    )
                };
                let altos = |desloc: i32| -> __m256i {
                    let v = match desloc {
                        0 => qh,
                        2 => _mm256_srli_epi16::<2>(qh),
                        4 => _mm256_srli_epi16::<4>(qh),
                        _ => _mm256_srli_epi16::<6>(qh),
                    };
                    _mm256_slli_epi16::<4>(_mm256_and_si256(v, tres))
                };
                let q = [
                    _mm256_or_si256(_mm256_and_si256(ql0, mascara), altos(0)),
                    _mm256_or_si256(_mm256_and_si256(ql1, mascara), altos(2)),
                    _mm256_or_si256(
                        _mm256_and_si256(_mm256_srli_epi16::<4>(ql0), mascara),
                        altos(4),
                    ),
                    _mm256_or_si256(
                        _mm256_and_si256(_mm256_srli_epi16::<4>(ql1), mascara),
                        altos(6),
                    ),
                ];
                for (k, qk) in q.iter().enumerate() {
                    let ini = bs + 32 * k;
                    // SAFETY: 32 bytes dentro dos 256 qs da ativação.
                    let a8 = unsafe {
                        _mm256_loadu_si256(a.qs[ini..ini + 32].as_ptr().cast::<__m256i>())
                    };
                    // (q+32) ≤ 63 e |a| ≤ 127: o par cabe em i16 sem saturar. Cada
                    // metade de 128 bits é um grupo de 16 com a sua escala.
                    let p = _mm256_maddubs_epi16(*qk, a8);
                    let escalas = _mm256_set_m128i(
                        _mm_set1_epi16(i16::from(bloco[192 + bsc + 2 * k + 1] as i8)),
                        _mm_set1_epi16(i16::from(bloco[192 + bsc + 2 * k] as i8)),
                    );
                    somas = _mm256_add_epi32(somas, _mm256_madd_epi16(p, escalas));
                }
            }
            // Tira os 32 somados a cada q: 32 × Σ escala × bsums do grupo.
            let correcao: i32 = (0..16)
                .map(|g| i32::from(bloco[192 + g] as i8) * i32::from(a.bsums[g]))
                .sum();
            let dd = a.d * d;
            acc = _mm256_add_ps(
                acc,
                _mm256_mul_ps(_mm256_set1_ps(dd), _mm256_cvtepi32_ps(somas)),
            );
            menos += dd * (32 * correcao) as f32;
        }
        // SAFETY: mesma exigência de AVX2 desta função.
        unsafe { soma_ps(acc) - menos }
    }

    /// [`produto_q6k_q8k`] de uma linha por `N` ativações: abre os 6 bits e as
    /// escalas de cada bloco uma vez só. Cada saída faz as mesmas contas, na mesma
    /// ordem, que a versão de uma ativação: bit a bit igual.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 210 * ativs[i].len()` para cada `i`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto_q6k_varios<const N: usize>(
        pesos: &[u8],
        ativs: [&[BlocoQ8K]; N],
    ) -> [f32; N] {
        let mascara = _mm256_set1_epi8(0x0F);
        let tres = _mm256_set1_epi8(3);
        let mut acc = [_mm256_setzero_ps(); N];
        let mut menos = [0.0f32; N];
        for (b, bloco) in pesos.as_chunks::<210>().0.iter().enumerate() {
            crate::prebusca::pedir(bloco);
            let d = f16_para_f32(u16::from_le_bytes([bloco[208], bloco[209]]));
            let mut somas = [_mm256_setzero_si256(); N];
            for metade in 0..2 {
                let (bql, bqh, bsc, bs) = (metade * 64, metade * 32, metade * 8, metade * 128);
                // SAFETY: cada leitura pega 32 bytes dentro do bloco de 210.
                let (ql0, ql1, qh) = unsafe {
                    (
                        _mm256_loadu_si256(bloco[bql..bql + 32].as_ptr().cast::<__m256i>()),
                        _mm256_loadu_si256(bloco[bql + 32..bql + 64].as_ptr().cast::<__m256i>()),
                        _mm256_loadu_si256(
                            bloco[128 + bqh..128 + bqh + 32].as_ptr().cast::<__m256i>(),
                        ),
                    )
                };
                let altos = |desloc: i32| -> __m256i {
                    let v = match desloc {
                        0 => qh,
                        2 => _mm256_srli_epi16::<2>(qh),
                        4 => _mm256_srli_epi16::<4>(qh),
                        _ => _mm256_srli_epi16::<6>(qh),
                    };
                    _mm256_slli_epi16::<4>(_mm256_and_si256(v, tres))
                };
                let q = [
                    _mm256_or_si256(_mm256_and_si256(ql0, mascara), altos(0)),
                    _mm256_or_si256(_mm256_and_si256(ql1, mascara), altos(2)),
                    _mm256_or_si256(
                        _mm256_and_si256(_mm256_srli_epi16::<4>(ql0), mascara),
                        altos(4),
                    ),
                    _mm256_or_si256(
                        _mm256_and_si256(_mm256_srli_epi16::<4>(ql1), mascara),
                        altos(6),
                    ),
                ];
                for (k, qk) in q.iter().enumerate() {
                    let ini = bs + 32 * k;
                    let escalas = _mm256_set_m128i(
                        _mm_set1_epi16(i16::from(bloco[192 + bsc + 2 * k + 1] as i8)),
                        _mm_set1_epi16(i16::from(bloco[192 + bsc + 2 * k] as i8)),
                    );
                    for v in 0..N {
                        // SAFETY: 32 bytes dentro dos 256 qs da ativação.
                        let a8 = unsafe {
                            _mm256_loadu_si256(
                                ativs[v][b].qs[ini..ini + 32].as_ptr().cast::<__m256i>(),
                            )
                        };
                        let p = _mm256_maddubs_epi16(*qk, a8);
                        somas[v] = _mm256_add_epi32(somas[v], _mm256_madd_epi16(p, escalas));
                    }
                }
            }
            for v in 0..N {
                let a = &ativs[v][b];
                let correcao: i32 = (0..16)
                    .map(|g| i32::from(bloco[192 + g] as i8) * i32::from(a.bsums[g]))
                    .sum();
                let dd = a.d * d;
                acc[v] = _mm256_add_ps(
                    acc[v],
                    _mm256_mul_ps(_mm256_set1_ps(dd), _mm256_cvtepi32_ps(somas[v])),
                );
                menos[v] += dd * (32 * correcao) as f32;
            }
        }
        // SAFETY: mesma exigência de AVX2 desta função.
        core::array::from_fn(|v| unsafe { soma_ps(acc[v]) - menos[v] })
    }

    /// Produto Q8_0 × Q8_0 com AVX2. Tamanhos já conferidos pelo chamador.
    ///
    /// As somas de cada bloco ficam em 8 lanes f32 (com a escala do bloco) e
    /// só viram um número no fim da linha, em dois acumuladores alternados.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 34 * ativ.len()`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto_q8_0_q8_0(pesos: &[u8], ativ: &[BlocoQ8_0]) -> f32 {
        let um = _mm256_set1_epi16(1);
        let mut acc = [_mm256_setzero_ps(); 2];
        for (i, (bloco, a)) in pesos.as_chunks::<34>().0.iter().zip(ativ).enumerate() {
            crate::prebusca::pedir(bloco);
            let d = f16_para_f32(u16::from_le_bytes([bloco[0], bloco[1]]));
            // SAFETY: 32 bytes depois do d do bloco e os 32 qs da ativação.
            let (w, x) = unsafe {
                (
                    _mm256_loadu_si256(bloco[2..34].as_ptr().cast::<__m256i>()),
                    _mm256_loadu_si256(a.qs.as_ptr().cast::<__m256i>()),
                )
            };
            // |w| × (x com o sinal de w): 128 × 127 × 2 cabe em i16.
            let p = _mm256_maddubs_epi16(_mm256_abs_epi8(w), _mm256_sign_epi8(x, w));
            let somas = _mm256_cvtepi32_ps(_mm256_madd_epi16(p, um));
            let k = i & 1;
            acc[k] = _mm256_add_ps(acc[k], _mm256_mul_ps(_mm256_set1_ps(d * a.d), somas));
        }
        // SAFETY: mesma exigência de AVX2 desta função.
        unsafe { soma_ps(_mm256_add_ps(acc[0], acc[1])) }
    }
}

/// Produto escalar Q6_K × Q8_K: usa AVX2 quando a CPU tem, senão a versão escalar.
pub fn produto_q6k_q8k(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 210 * ativ.len() {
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
            return Ok(unsafe { avx2::produto_q6k_q8k(pesos, ativ) });
        }
    }
    produto_q6k_q8k_escalar(pesos, ativ)
}

/// Produto de uma linha Q6_K por até 4 ativações de uma vez (abre os pesos uma
/// vez só). `false` sem AVX2 ou com tamanho errado: o chamador usa
/// [`produto_q6k_q8k`] para cada uma. Bit a bit igual a ela.
pub(crate) fn produto_q6k_q8k_varios(
    pesos: &[u8],
    ativs: &[&[BlocoQ8K]],
    saida: &mut [f32],
) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        static TEM_AVX2: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*TEM_AVX2.get_or_init(|| is_x86_feature_detected!("avx2"))
            || ativs.iter().any(|a| pesos.len() != 210 * a.len())
            || saida.len() != ativs.len()
        {
            return false;
        }
        #[allow(unsafe_code, reason = "chamada à versão AVX2 depois da detecção")]
        // SAFETY: a CPU tem AVX2 (detectado acima) e os tamanhos foram conferidos.
        unsafe {
            crate::produto_k::varios_avx2!(avx2::produto_q6k_varios, pesos, ativs, saida);
        }
        true
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (pesos, ativs, saida);
        false
    }
}

/// Produto escalar Q8_0 × Q8_0: usa AVX2 quando a CPU tem, senão a versão escalar.
pub fn produto_q8_0_q8_0(pesos: &[u8], ativ: &[BlocoQ8_0]) -> Result<f32, ErroProduto> {
    if pesos.len() != 34 * ativ.len() {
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
            return Ok(unsafe { avx2::produto_q8_0_q8_0(pesos, ativ) });
        }
    }
    produto_q8_0_q8_0_escalar(pesos, ativ)
}

#[cfg(test)]
#[allow(
    unsafe_code,
    reason = "teste compara com a versão AVX2 depois da detecção"
)]
mod testes {
    use super::*;
    use crate::blocos::{desquantizar_bloco, TipoBloco};

    struct Lcg(u64);
    impl Lcg {
        fn proximo(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 32
        }
        fn f32(&mut self) -> f32 {
            (self.proximo() % 2001) as f32 / 1000.0 - 1.0
        }
    }

    fn pesos_aleatorios(rng: &mut Lcg, n: usize) -> Vec<u8> {
        (0..n).map(|_| (rng.proximo() & 0xFF) as u8).collect()
    }

    fn ativ_q8k(rng: &mut Lcg, n: usize) -> Vec<BlocoQ8K> {
        let mut x = Vec::with_capacity(n * 256);
        for _ in 0..n * 256 {
            x.push(rng.f32());
        }
        quantizar_q8k(&x).unwrap()
    }

    fn ativ_q8_0(rng: &mut Lcg, n: usize) -> Vec<BlocoQ8_0> {
        let mut x = Vec::with_capacity(n * 32);
        for _ in 0..n * 32 {
            x.push(rng.f32());
        }
        quantizar_q8_0(&x).unwrap()
    }

    #[test]
    fn q6k_escalar_igual_avx2() {
        let mut rng = Lcg(0x1234_5678_9ABC_DEF0);
        for n in [1usize, 2, 7] {
            let pesos = pesos_aleatorios(&mut rng, 210 * n);
            let ativ = ativ_q8k(&mut rng, n);
            let esperado = produto_q6k_q8k_escalar(&pesos, &ativ).unwrap();
            #[cfg(target_arch = "x86_64")]
            if is_x86_feature_detected!("avx2") {
                // SAFETY: AVX2 detectado e tamanho conferido.
                let obtido = unsafe { crate::produto_k2::avx2::produto_q6k_q8k(&pesos, &ativ) };
                // Mesma conta inteira; a AVX2 soma em f32 em outra ordem.
                let teto = 1e-5 * (1.0 + esperado.abs()) * n as f32;
                assert!(
                    (esperado - obtido).abs() <= teto,
                    "n={n}: {esperado} vs {obtido}"
                );
            }
        }
    }

    #[test]
    fn varios_vetores_de_uma_vez_dao_o_mesmo_que_um_por_vez() {
        let mut rng = Lcg(0x5151_7272_9393_B4B4);
        for n in [1usize, 3] {
            for (tam, pos_d) in [(144usize, 0usize), (210, 208), (136, 0), (176, 0)] {
                let mut pesos = pesos_aleatorios(&mut rng, tam * n);
                // d (e dmin no Q4_K) com f16 comum, para não cair em NaN ou infinito.
                for b in 0..n {
                    pesos[b * tam + pos_d..b * tam + pos_d + 2].copy_from_slice(&[0x00, 0x2c]);
                    if tam == 144 || tam == 176 {
                        pesos[b * tam + 2..b * tam + 4].copy_from_slice(&[0x00, 0x28]);
                    }
                }
                let ativs: Vec<Vec<BlocoQ8K>> = (0..4).map(|_| ativ_q8k(&mut rng, n)).collect();
                for k in 2..=4 {
                    let refs: Vec<&[BlocoQ8K]> = ativs[..k].iter().map(Vec::as_slice).collect();
                    let mut juntos = vec![0.0f32; k];
                    let tipo = match tam {
                        136 => TipoBloco::Iq4Xs,
                        _ => TipoBloco::Q5K,
                    };
                    let (feito, um) = if tam == 136 || tam == 176 {
                        (
                            crate::produto_k::produto_varios_k(tipo, &pesos, &refs, &mut juntos),
                            refs.iter()
                                .map(|a| match tam {
                                    136 => crate::produto_k::produto_iq4xs_q8k(&pesos, a).unwrap(),
                                    _ => crate::produto_k::produto_q5k_q8k(&pesos, a).unwrap(),
                                })
                                .collect::<Vec<_>>(),
                        )
                    } else if tam == 144 {
                        (
                            crate::produto::produto_q4k_q8k_varios(&pesos, &refs, &mut juntos),
                            refs.iter()
                                .map(|a| crate::produto::produto_q4k_q8k(&pesos, a).unwrap())
                                .collect::<Vec<_>>(),
                        )
                    } else {
                        (
                            produto_q6k_q8k_varios(&pesos, &refs, &mut juntos),
                            refs.iter()
                                .map(|a| produto_q6k_q8k(&pesos, a).unwrap())
                                .collect::<Vec<_>>(),
                        )
                    };
                    #[cfg(target_arch = "x86_64")]
                    assert_eq!(feito, is_x86_feature_detected!("avx2"));
                    if feito {
                        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&juntos), bits(&um), "tam {tam}, n {n}, k {k}");
                    }
                }
                // Tamanho errado: devolve false e não mexe na saída.
                let curta = ativ_q8k(&mut rng, n + 1);
                let refs = [ativs[0].as_slice(), curta.as_slice()];
                let mut juntos = [7.0f32; 2];
                let feito = if tam == 136 {
                    crate::produto_k::produto_varios_k(TipoBloco::Iq4Xs, &pesos, &refs, &mut juntos)
                } else if tam == 176 {
                    crate::produto_k::produto_varios_k(TipoBloco::Q5K, &pesos, &refs, &mut juntos)
                } else if tam == 144 {
                    crate::produto::produto_q4k_q8k_varios(&pesos, &refs, &mut juntos)
                } else {
                    produto_q6k_q8k_varios(&pesos, &refs, &mut juntos)
                };
                assert!(!feito);
                assert_eq!(juntos, [7.0; 2]);
            }
        }
    }

    #[test]
    fn q8_0_escalar_igual_avx2() {
        let mut rng = Lcg(0xDEAD_BEEF_CAFE_F00D);
        for n in [1usize, 2, 7] {
            let pesos = pesos_aleatorios(&mut rng, 34 * n);
            let ativ = ativ_q8_0(&mut rng, n);
            let esperado = produto_q8_0_q8_0_escalar(&pesos, &ativ).unwrap();
            #[cfg(target_arch = "x86_64")]
            if is_x86_feature_detected!("avx2") {
                // SAFETY: AVX2 detectado e tamanho conferido.
                let obtido = unsafe { crate::produto_k2::avx2::produto_q8_0_q8_0(&pesos, &ativ) };
                // A AVX2 soma em outra ordem: mesma conta inteira, arredondamento diferente.
                let teto = 1e-5 * (1.0 + esperado.abs()) * n as f32;
                assert!(
                    (esperado - obtido).abs() <= teto,
                    "n={n}: {esperado} vs {obtido}"
                );
            }
        }
    }

    #[test]
    fn q6k_aproxima_desquantizado() {
        let mut rng = Lcg(0xABCD_EF01_2345_6789);
        let pesos = pesos_aleatorios(&mut rng, 210 * 3);
        let ativ = ativ_q8k(&mut rng, 3);
        let obtido = produto_q6k_q8k_escalar(&pesos, &ativ).unwrap();
        let mut esperado = 0.0f32;
        for (bloco, a) in ativ.iter().enumerate() {
            let mut w = [0.0f32; 256];
            desquantizar_bloco(
                TipoBloco::Q6K,
                &pesos[bloco * 210..(bloco + 1) * 210],
                &mut w,
            )
            .unwrap();
            for (i, &wi) in w.iter().enumerate() {
                esperado += wi * (a.d * a.qs[i] as f32);
            }
        }
        let diff = (obtido - esperado).abs();
        assert!(
            diff < 1e-3 || diff / esperado.abs().max(1e-6) < 1e-4,
            "obtido={obtido} esperado={esperado}"
        );
    }

    #[test]
    fn q8_0_aproxima_desquantizado() {
        let mut rng = Lcg(0x1111_2222_3333_4444);
        let pesos = pesos_aleatorios(&mut rng, 34 * 3);
        let ativ = ativ_q8_0(&mut rng, 3);
        let obtido = produto_q8_0_q8_0_escalar(&pesos, &ativ).unwrap();
        let mut esperado = 0.0f32;
        for (bloco, a) in ativ.iter().enumerate() {
            let mut w = [0.0f32; 32];
            desquantizar_bloco(
                TipoBloco::Q8_0,
                &pesos[bloco * 34..(bloco + 1) * 34],
                &mut w,
            )
            .unwrap();
            for (i, &wi) in w.iter().enumerate() {
                esperado += wi * (a.d * a.qs[i] as f32);
            }
        }
        let diff = (obtido - esperado).abs();
        assert!(
            diff < 1e-3 || diff / esperado.abs().max(1e-6) < 1e-4,
            "obtido={obtido} esperado={esperado}"
        );
    }

    #[test]
    fn erro_de_tamanho() {
        let ativ = vec![BlocoQ8K {
            d: 1.0,
            qs: [0; 256],
            bsums: [0; 16],
        }];
        assert!(matches!(
            produto_q6k_q8k_escalar(&[0u8; 209], &ativ),
            Err(ErroProduto::Tamanho {
                pesos: 209,
                blocos: 1
            })
        ));
        let ativ8 = vec![BlocoQ8_0 {
            d: 1.0,
            qs: [0; 32],
        }];
        assert!(matches!(
            produto_q8_0_q8_0_escalar(&[0u8; 33], &ativ8),
            Err(ErroProduto::Tamanho {
                pesos: 33,
                blocos: 1
            })
        ));
        assert!(matches!(
            quantizar_q8_0(&[0.0f32; 31]),
            Err(ErroQuant::NaoMultiplo {
                tamanho: 31,
                bloco: 32
            })
        ));
    }
}
