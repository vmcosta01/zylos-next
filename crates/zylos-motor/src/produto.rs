use crate::quant::f16_para_f32;
use crate::quant::BlocoQ8K;
use std::fmt;

/// Erro de validação dos tamanhos de entrada do produto escalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroProduto {
    /// O comprimento de `pesos` não é múltiplo de 144 vezes o número de blocos de ativação.
    Tamanho {
        /// Comprimento de `pesos` em bytes.
        pesos: usize,
        /// Número de blocos de ativação fornecidos.
        blocos: usize,
    },
}

impl fmt::Display for ErroProduto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroProduto::Tamanho { pesos, blocos } => {
                write!(
                    f,
                    "tamanho de pesos inválido: {pesos} bytes para {blocos} blocos de ativação"
                )
            }
        }
    }
}

impl std::error::Error for ErroProduto {}

/// Extrai o par (escala, mínimo) do sub-bloco `j` (0..8) a partir das
/// escalas empacotadas de um bloco Q4_K.
fn escala_min_k4(j: usize, q: &[u8; 12]) -> (u8, u8) {
    if j < 4 {
        (q[j] & 63, q[j + 4] & 63)
    } else {
        (
            (q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4),
            (q[j + 4] >> 4) | ((q[j] >> 6) << 4),
        )
    }
}

/// Produto escalar de referência entre uma linha de pesos Q4_K e ativações Q8_K.
///
/// Cada bloco de 144 bytes de `pesos` corresponde a um `BlocoQ8K` de
/// `ativ`. Retorna `ErroProduto::Tamanho` se `pesos.len()` não for
/// `144 * ativ.len()`.
pub fn produto_q4k_q8k_escalar(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 144 * ativ.len() {
        return Err(ErroProduto::Tamanho {
            pesos: pesos.len(),
            blocos: ativ.len(),
        });
    }

    let mut resultado: f32 = 0.0;
    for (bloco, a) in ativ.iter().enumerate() {
        let base = bloco * 144;
        let d = f16_para_f32(u16::from_le_bytes([pesos[base], pesos[base + 1]]));
        let dmin = f16_para_f32(u16::from_le_bytes([pesos[base + 2], pesos[base + 3]]));
        let mut scales = [0u8; 12];
        scales.copy_from_slice(&pesos[base + 4..base + 16]);

        let mut soma_i: i32 = 0;
        let mut soma_m: i32 = 0;
        for s in 0..8 {
            let (sc, m) = escala_min_k4(s, &scales);
            let mut soma_sub: i32 = 0;
            for l in 0..32 {
                let byte = pesos[base + 16 + 32 * (s / 2) + l];
                let q4 = if s % 2 == 0 { byte & 0xF } else { byte >> 4 };
                soma_sub += i32::from(q4) * i32::from(a.qs[32 * s + l]);
            }
            soma_i += i32::from(sc) * soma_sub;
            soma_m += i32::from(m) * i32::from(a.bsums[2 * s] + a.bsums[2 * s + 1]);
        }

        resultado += a.d * d * soma_i as f32 - a.d * dmin * soma_m as f32;
    }
    Ok(resultado)
}
#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code, reason = "intrínsecos AVX2; cada bloco tem SAFETY")]
mod avx2 {
    use core::arch::x86_64::*;

    use crate::produto::escala_min_k4;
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

    /// Para um par de sub-blocos (32 bytes de `qs`): devolve
    /// (Σ nibbles baixos × q8_baixo, Σ nibbles altos × q8_alto).
    ///
    /// # Safety
    /// A CPU precisa ter AVX2.
    #[target_feature(enable = "avx2")]
    unsafe fn par_de_subblocos(
        qs: &[u8; 32],
        q8_baixo: &[i8; 32],
        q8_alto: &[i8; 32],
    ) -> (i32, i32) {
        // SAFETY: as três referências apontam para 32 bytes válidos; loadu aceita
        // endereço sem alinhamento.
        let (bytes, a, b) = unsafe {
            (
                _mm256_loadu_si256(qs.as_ptr().cast::<__m256i>()),
                _mm256_loadu_si256(q8_baixo.as_ptr().cast::<__m256i>()),
                _mm256_loadu_si256(q8_alto.as_ptr().cast::<__m256i>()),
            )
        };
        let mascara = _mm256_set1_epi8(0x0F);
        let baixos = _mm256_and_si256(bytes, mascara);
        let altos = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mascara);
        let um = _mm256_set1_epi16(1);
        // nibbles (0..15) × q8 (−128..127): cada par cabe em i16 sem saturar.
        let sb = _mm256_madd_epi16(_mm256_maddubs_epi16(baixos, a), um);
        let sa = _mm256_madd_epi16(_mm256_maddubs_epi16(altos, b), um);
        // SAFETY: mesma exigência de AVX2 desta função.
        unsafe { (soma_horizontal(sb), soma_horizontal(sa)) }
    }

    /// Produto Q4_K × Q8_K com AVX2. Tamanhos já conferidos pelo chamador.
    ///
    /// # Safety
    /// A CPU precisa ter AVX2 e `pesos.len() == 144 * ativ.len()`.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn produto(pesos: &[u8], ativ: &[BlocoQ8K]) -> f32 {
        let mut resultado = 0.0f32;
        for (bloco, a) in pesos.as_chunks::<144>().0.iter().zip(ativ) {
            crate::prebusca::pedir(bloco);
            let d = f16_para_f32(u16::from_le_bytes([bloco[0], bloco[1]]));
            let dmin = f16_para_f32(u16::from_le_bytes([bloco[2], bloco[3]]));
            let mut escalas = [0u8; 12];
            escalas.copy_from_slice(&bloco[4..16]);
            let mut soma_i = 0i32;
            let mut soma_m = 0i32;
            for j in 0..4 {
                let mut qs = [0u8; 32];
                qs.copy_from_slice(&bloco[16 + 32 * j..16 + 32 * j + 32]);
                let mut q8_baixo = [0i8; 32];
                q8_baixo.copy_from_slice(&a.qs[64 * j..64 * j + 32]);
                let mut q8_alto = [0i8; 32];
                q8_alto.copy_from_slice(&a.qs[64 * j + 32..64 * j + 64]);
                // SAFETY: mesma exigência de AVX2 desta função.
                let (sb, sa) = unsafe { par_de_subblocos(&qs, &q8_baixo, &q8_alto) };
                for (s, soma) in [(2 * j, sb), (2 * j + 1, sa)] {
                    let (sc, m) = escala_min_k4(s, &escalas);
                    soma_i += i32::from(sc) * soma;
                    soma_m +=
                        i32::from(m) * (i32::from(a.bsums[2 * s]) + i32::from(a.bsums[2 * s + 1]));
                }
            }
            resultado += a.d * d * soma_i as f32 - a.d * dmin * soma_m as f32;
        }
        resultado
    }
}

/// Produto escalar Q4_K × Q8_K: usa AVX2 quando a CPU tem, senão a versão escalar.
pub fn produto_q4k_q8k(pesos: &[u8], ativ: &[BlocoQ8K]) -> Result<f32, ErroProduto> {
    if pesos.len() != 144 * ativ.len() {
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
            return Ok(unsafe { avx2::produto(pesos, ativ) });
        }
    }
    produto_q4k_q8k_escalar(pesos, ativ)
}
