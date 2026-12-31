//! Desquantização e quantização de blocos no formato ggml (little-endian).
//!
//! Implementa os blocos Q8_0, Q4_K e Q6_K usados para pesos, e o bloco
//! Q8_K usado para ativações. Sem `unsafe`, sem `unwrap`/`expect` fora de
//! testes.

use std::fmt;

/// Tipo de quantização de um bloco ggml.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoQuant {
    /// Bloco Q8_0: 34 bytes por 32 pesos.
    Q8_0,
    /// Bloco Q4_K: 144 bytes por 256 pesos.
    Q4K,
    /// Bloco Q6_K: 210 bytes por 256 pesos.
    Q6K,
}

impl TipoQuant {
    // peça solta: os testes do quantizador convertem o código do formato
    /// Converte o código numérico do ggml para o tipo correspondente.
    ///
    /// Códigos aceitos: 8 (Q8_0), 12 (Q4_K) e 14 (Q6_K). Qualquer outro
    /// valor retorna `None`.
    pub fn de_ggml(tipo: u32) -> Option<Self> {
        match tipo {
            8 => Some(Self::Q8_0),
            12 => Some(Self::Q4K),
            14 => Some(Self::Q6K),
            _ => None,
        }
    }

    /// Quantidade de pesos contidos em um bloco deste tipo.
    pub fn pesos_por_bloco(self) -> usize {
        match self {
            Self::Q8_0 => 32,
            Self::Q4K => 256,
            Self::Q6K => 256,
        }
    }

    /// Quantidade de bytes ocupados por um bloco deste tipo.
    pub fn bytes_por_bloco(self) -> usize {
        match self {
            Self::Q8_0 => 34,
            Self::Q4K => 144,
            Self::Q6K => 210,
        }
    }
}

/// Erros de desquantização e quantização.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroQuant {
    /// O tamanho da entrada ou da saída não corresponde ao esperado.
    Tamanho {
        /// Tamanho esperado, em bytes ou em elementos.
        esperado: usize,
        /// Tamanho recebido, em bytes ou em elementos.
        recebido: usize,
    },
    /// O tamanho da entrada não é múltiplo do tamanho do bloco.
    NaoMultiplo {
        /// Tamanho recebido.
        tamanho: usize,
        /// Tamanho do bloco exigido.
        bloco: usize,
    },
}

impl fmt::Display for ErroQuant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tamanho { esperado, recebido } => {
                write!(f, "tamanho esperado {esperado}, recebido {recebido}")
            }
            Self::NaoMultiplo { tamanho, bloco } => {
                write!(f, "tamanho {tamanho} não é múltiplo do bloco {bloco}")
            }
        }
    }
}

impl std::error::Error for ErroQuant {}

/// Converte um `f16` (bits) para `f32`, tratando subnormais, infinito e NaN.
pub fn f16_para_f32(h: u16) -> f32 {
    let sinal = ((h >> 15) & 1) as u32;
    let expoente = ((h >> 10) & 0x1F) as u32;
    let fracao = (h & 0x3FF) as u32;

    if expoente == 0x1F {
        // Infinito ou NaN: preserva o sinal e a fração.
        let bits = (sinal << 31) | (0xFF << 23) | (fracao << 13);
        f32::from_bits(bits)
    } else if expoente == 0 {
        if fracao == 0 {
            // Zero (com sinal).
            f32::from_bits(sinal << 31)
        } else {
            // Subnormal: valor = fração × 2^-24 (exato em f32).
            let valor = fracao as f32 * f32::from_bits(0x3380_0000); // 2^-24
            if sinal == 1 {
                -valor
            } else {
                valor
            }
        }
    } else {
        // Normal: expoente deslocado de 127 para 15, mantissa deslocada.
        let bits = (sinal << 31) | ((expoente + 127 - 15) << 23) | (fracao << 13);
        f32::from_bits(bits)
    }
}

/// Converte um `f32` para `f16` (bits), arredondando para o par mais próximo.
pub fn f32_para_f16(x: f32) -> u16 {
    let bits = x.to_bits();
    let sinal = ((bits >> 16) & 0x8000) as u16;
    if x.is_nan() {
        return sinal | 0x7E00;
    }
    let abs = x.abs();
    if abs >= 65520.0 {
        // 65520 já arredonda para infinito em f16.
        return sinal | 0x7C00;
    }
    if abs < f32::from_bits(0x3880_0000) {
        // Abaixo de 2^-14: subnormal (ou zero). abs × 2^24 é exato e < 1024;
        // 1024 vira o menor normal (0x0400), que é o resultado certo.
        let q = (abs * f32::from_bits(0x4B80_0000)).round_ties_even(); // 2^24
        return sinal | q as u16;
    }
    let expoente = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    let mantissa = bits & 0x7F_FFFF;
    let mut m = mantissa >> 13;
    let resto = mantissa & 0x1FFF;
    if resto > 0x1000 || (resto == 0x1000 && (m & 1) == 1) {
        m += 1;
    }
    let mut e = expoente as u32;
    if m == 0x400 {
        m = 0;
        e += 1;
    }
    if e >= 31 {
        return sinal | 0x7C00;
    }
    sinal | ((e as u16) << 10) | m as u16
}

/// Lê um `f16` little-endian de uma fatia de 2 bytes.
fn ler_f16(bytes: &[u8]) -> f32 {
    let bits = u16::from_le_bytes([bytes[0], bytes[1]]);
    f16_para_f32(bits)
}

/// Desquantiza `bytes` de acordo com `tipo`, escrevendo os pesos em `saida`.
///
/// `bytes.len()` deve ser múltiplo de `bytes_por_bloco` e `saida.len()`
/// deve ser igual a `blocos * pesos_por_bloco`.
pub fn desquantizar(tipo: TipoQuant, bytes: &[u8], saida: &mut [f32]) -> Result<(), ErroQuant> {
    let bytes_por_bloco = tipo.bytes_por_bloco();
    let pesos_por_bloco = tipo.pesos_por_bloco();
    if !bytes.len().is_multiple_of(bytes_por_bloco) {
        return Err(ErroQuant::NaoMultiplo {
            tamanho: bytes.len(),
            bloco: bytes_por_bloco,
        });
    }
    let blocos = bytes.len() / bytes_por_bloco;
    let esperado = blocos * pesos_por_bloco;
    if saida.len() != esperado {
        return Err(ErroQuant::Tamanho {
            esperado,
            recebido: saida.len(),
        });
    }

    match tipo {
        TipoQuant::Q8_0 => desquantizar_q8_0(bytes, saida),
        TipoQuant::Q4K => desquantizar_q4k(bytes, saida),
        TipoQuant::Q6K => desquantizar_q6k(bytes, saida),
    }
    Ok(())
}

/// Desquantiza blocos Q8_0: `d: f16` seguido de 32 `i8`.
fn desquantizar_q8_0(bytes: &[u8], saida: &mut [f32]) {
    for (bloco, destino) in bytes
        .as_chunks::<34>()
        .0
        .iter()
        .zip(saida.as_chunks_mut::<32>().0.iter_mut())
    {
        let d = ler_f16(&bloco[0..2]);
        for (i, &q) in bloco[2..34].iter().enumerate() {
            destino[i] = d * i8::from_le_bytes([q]) as f32;
        }
    }
}

/// Extrai o par `(escala, mínimo)` do bloco Q4_K a partir de `q`.
pub(crate) fn escala_min_k4(j: usize, q: &[u8; 12]) -> (u8, u8) {
    if j < 4 {
        (q[j] & 63, q[j + 4] & 63)
    } else {
        (
            (q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4),
            (q[j + 4] >> 4) | ((q[j] >> 6) << 4),
        )
    }
}

/// Desquantiza blocos Q4_K: `d: f16`, `dmin: f16`, `scales: [u8; 12]`,
/// `qs: [u8; 128]`.
fn desquantizar_q4k(bytes: &[u8], saida: &mut [f32]) {
    for (bloco, destino) in bytes
        .as_chunks::<144>()
        .0
        .iter()
        .zip(saida.as_chunks_mut::<256>().0.iter_mut())
    {
        let d = ler_f16(&bloco[0..2]);
        let dmin = ler_f16(&bloco[2..4]);
        let mut scales = [0u8; 12];
        scales.copy_from_slice(&bloco[4..16]);
        let qs = &bloco[16..144];

        for j in 0..4 {
            let (sc1, m1) = escala_min_k4(2 * j, &scales);
            let (sc2, m2) = escala_min_k4(2 * j + 1, &scales);
            let base = j * 32;
            for l in 0..32 {
                let q = qs[base + l];
                destino[j * 64 + l] = d * sc1 as f32 * (q & 0xF) as f32 - dmin * m1 as f32;
                destino[j * 64 + 32 + l] = d * sc2 as f32 * (q >> 4) as f32 - dmin * m2 as f32;
            }
        }
    }
}

/// Desquantiza blocos Q6_K: `ql: [u8; 128]`, `qh: [u8; 64]`,
/// `scales: [i8; 16]`, `d: f16`.
fn desquantizar_q6k(bytes: &[u8], saida: &mut [f32]) {
    for (bloco, destino) in bytes
        .as_chunks::<210>()
        .0
        .iter()
        .zip(saida.as_chunks_mut::<256>().0.iter_mut())
    {
        let ql = &bloco[0..128];
        let qh = &bloco[128..192];
        let mut scales = [0i8; 16];
        for (i, &b) in bloco[192..208].iter().enumerate() {
            scales[i] = i8::from_le_bytes([b]);
        }
        let d = ler_f16(&bloco[208..210]);

        for metade in 0..2 {
            let base_ql = metade * 64;
            let base_qh = metade * 32;
            let base_sc = metade * 8;
            let base_saida = metade * 128;
            for l in 0..32 {
                let is = l / 16;
                let q1 = ((ql[base_ql + l] & 0xF) | ((qh[base_qh + l] & 3) << 4)) as i32 - 32;
                let q2 = ((ql[base_ql + l + 32] & 0xF) | (((qh[base_qh + l] >> 2) & 3) << 4))
                    as i32
                    - 32;
                let q3 = ((ql[base_ql + l] >> 4) | (((qh[base_qh + l] >> 4) & 3) << 4)) as i32 - 32;
                let q4 =
                    ((ql[base_ql + l + 32] >> 4) | (((qh[base_qh + l] >> 6) & 3) << 4)) as i32 - 32;
                destino[base_saida + l] = d * scales[base_sc + is] as f32 * q1 as f32;
                destino[base_saida + l + 32] = d * scales[base_sc + is + 2] as f32 * q2 as f32;
                destino[base_saida + l + 64] = d * scales[base_sc + is + 4] as f32 * q3 as f32;
                destino[base_saida + l + 96] = d * scales[base_sc + is + 6] as f32 * q4 as f32;
            }
        }
    }
}

/// Bloco Q8_K de 256 pesos, usado para ativações.
#[derive(Debug, Clone, PartialEq)]
pub struct BlocoQ8K {
    /// Fator de escala do bloco.
    pub d: f32,
    /// Pesos quantizados.
    pub qs: [i8; 256],
    /// Soma dos `qs` de cada grupo de 16 pesos.
    pub bsums: [i16; 16],
}

/// Quantiza `x` em blocos Q8_K de 256 elementos.
///
/// `x.len()` deve ser múltiplo de 256.
pub fn quantizar_q8k(x: &[f32]) -> Result<Vec<BlocoQ8K>, ErroQuant> {
    if !x.len().is_multiple_of(256) {
        return Err(ErroQuant::NaoMultiplo {
            tamanho: x.len(),
            bloco: 256,
        });
    }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        #[allow(unsafe_code, reason = "chamada à versão AVX2 depois da detecção")]
        // SAFETY: a CPU tem AVX2, conferido acima.
        return Ok(unsafe { quantizar_q8k_avx2(x) });
    }
    Ok(quantizar_q8k_blocos(x))
}

/// A mesma conta de [`quantizar_q8k_blocos`], compilada para AVX2.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn quantizar_q8k_avx2(x: &[f32]) -> Vec<BlocoQ8K> {
    quantizar_q8k_blocos(x)
}

#[inline(always)]
fn quantizar_q8k_blocos(x: &[f32]) -> Vec<BlocoQ8K> {
    let mut blocos = Vec::with_capacity(x.len() / 256);
    for chunk in x.as_chunks::<256>().0 {
        // Maior valor absoluto, com sinal.
        let mut max = 0.0f32;
        for &v in chunk {
            if v.abs() > max.abs() {
                max = v;
            }
        }
        let mut bloco = BlocoQ8K {
            d: 0.0,
            qs: [0; 256],
            bsums: [0; 16],
        };
        if max != 0.0 {
            let iscale = -127.0 / max;
            bloco.d = 1.0 / iscale;
            for (i, &v) in chunk.iter().enumerate() {
                let q = (iscale * v).round().clamp(-127.0, 127.0) as i8;
                bloco.qs[i] = q;
            }
        }
        for (g, grupo) in bloco.qs.as_chunks::<16>().0.iter().enumerate() {
            bloco.bsums[g] = grupo.iter().map(|&q| q as i16).sum();
        }
        blocos.push(bloco);
    }
    blocos
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used, clippy::expect_used, reason = "teste")]

    use super::*;

    // Converte um `f32` para os bits de um `f16` little-endian.
    fn f16_bytes(x: f32) -> [u8; 2] {
        f32_para_f16(x).to_le_bytes()
    }

    #[test]
    fn f16_para_f32_valores_conhecidos() {
        // 1.0 = 0x3C00
        assert_eq!(f16_para_f32(0x3C00), 1.0);
        // -2.0 = 0xC000
        assert_eq!(f16_para_f32(0xC000), -2.0);
        // 65504 = 0x7BFF (maior valor normal)
        assert_eq!(f16_para_f32(0x7BFF), 65504.0);
        // Infinito positivo = 0x7C00
        assert!(f16_para_f32(0x7C00).is_infinite());
        assert!(f16_para_f32(0x7C00) > 0.0);
        // Infinito negativo = 0xFC00
        assert!(f16_para_f32(0xFC00).is_infinite());
        assert!(f16_para_f32(0xFC00) < 0.0);
        // NaN = 0x7E00
        assert!(f16_para_f32(0x7E00).is_nan());
        // Zero positivo e negativo
        assert_eq!(f16_para_f32(0x0000), 0.0);
        assert_eq!(f16_para_f32(0x8000).to_bits(), 0x8000_0000);
    }

    #[test]
    fn f16_para_f32_subnormal() {
        // 0x0001 ≈ 2^-14 = 5.9604645e-8
        let v = f16_para_f32(0x0001);
        assert!((v - 5.9604645e-8).abs() < 1e-15, "v = {v}");
        // 0x0002 ≈ 2 * 2^-14
        let v2 = f16_para_f32(0x0002);
        assert!((v2 - 2.0 * 5.9604645e-8).abs() < 1e-15, "v2 = {v2}");
        // Subnormal negativo
        let vn = f16_para_f32(0x8001);
        assert!(vn < 0.0);
        assert!((vn.abs() - 5.9604645e-8).abs() < 1e-15, "vn = {vn}");
    }

    #[test]
    fn f32_para_f16_valores_conhecidos() {
        assert_eq!(f32_para_f16(1.0), 0x3C00);
        assert_eq!(f32_para_f16(-2.0), 0xC000);
        assert_eq!(f32_para_f16(65504.0), 0x7BFF);
        assert_eq!(f32_para_f16(f32::INFINITY), 0x7C00);
        assert_eq!(f32_para_f16(f32::NEG_INFINITY), 0xFC00);
        assert_eq!(f32_para_f16(f32::NAN), 0x7E00);
        assert_eq!(f32_para_f16(0.0), 0x0000);
        assert_eq!(f32_para_f16(-0.0), 0x8000);
    }

    #[test]
    fn f16_ida_e_volta_0_1() {
        // 0.1 em f16 é 0x2E66 (arredondado para o par mais próximo).
        let bits = f32_para_f16(0.1);
        assert_eq!(bits, 0x2E66);
        let de_volta = f16_para_f32(bits);
        // O valor de volta é o f16 mais próximo de 0.1, não 0.1 exato.
        assert!((de_volta - 0.1).abs() < 1e-4, "de_volta = {de_volta}");
        // Ida e volta a partir do f16: deve ser estável.
        assert_eq!(f32_para_f16(de_volta), bits);
    }

    #[test]
    fn f16_ida_e_volta_varios() {
        for &x in &[0.5f32, -1.5, 3.25, 100.0, -0.001, 65504.0, 1.0] {
            let bits = f32_para_f16(x);
            assert_eq!(f32_para_f16(f16_para_f32(bits)), bits, "x = {x}");
        }
    }

    #[test]
    fn q8_0_bloco_montado_a_mao() {
        // d = 0.5 (0x3800), qs = 0..31 com sinais: 1, -1, 2, -2, ...
        let mut bytes = Vec::with_capacity(34);
        bytes.extend_from_slice(&f16_bytes(0.5));
        for i in 0..32i8 {
            // Sinal alternado: par positivo, ímpar negativo.
            let q = if i % 2 == 0 { i } else { -i };
            bytes.push(q as u8);
        }
        let mut saida = [0.0f32; 32];
        desquantizar(TipoQuant::Q8_0, &bytes, &mut saida).unwrap();
        for (i, &v) in saida.iter().enumerate() {
            let esperado = 0.5 * (if i % 2 == 0 { i as f32 } else { -(i as f32) });
            assert_eq!(v, esperado, "posição {i}");
        }
    }

    #[test]
    fn q8_0_dois_blocos() {
        // Dois blocos: primeiro d=1.0, segundo d=2.0.
        let mut bytes = Vec::with_capacity(68);
        bytes.extend_from_slice(&f16_bytes(1.0));
        bytes.extend_from_slice(&[1u8; 32]);
        bytes.extend_from_slice(&f16_bytes(2.0));
        bytes.extend_from_slice(&[2u8; 32]);
        let mut saida = [0.0f32; 64];
        desquantizar(TipoQuant::Q8_0, &bytes, &mut saida).unwrap();
        assert!(saida[..32].iter().all(|&v| v == 1.0));
        assert!(saida[32..].iter().all(|&v| v == 4.0));
    }

    #[test]
    fn q4k_scales_j_maior_ou_igual_4() {
        // Sub-bloco s = 4 (j = 2, nibbles baixos → y[128..160]):
        // sc = (q[8] & 0xF) | ((q[0] >> 6) << 4). Com q[0] = 0xC0 e q[8] = 0x21: 1 | 48 = 49.
        // Sub-bloco s = 5 (nibbles altos → y[160..192]): sc = (q[9] & 0xF) | ((q[1] >> 6) << 4) = 0.
        let mut bytes = Vec::with_capacity(144);
        bytes.extend_from_slice(&f16_bytes(1.0)); // d
        bytes.extend_from_slice(&f16_bytes(0.0)); // dmin
        let mut scales = [0u8; 12];
        scales[0] = 0xC0;
        scales[8] = 0x21;
        bytes.extend_from_slice(&scales);
        bytes.extend_from_slice(&[0x11u8; 128]); // qs: nibbles 1 e 1
        let mut saida = [0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        assert_eq!(saida[0], 0.0); // sc0 = q[0] & 63 = 0
        assert_eq!(saida[128], 49.0);
        assert_eq!(saida[160], 0.0);
    }

    #[test]
    fn q4k_com_dmin() {
        // d = 1.0, dmin = 0.5, scales[0] = 2, scales[4] = 3 (m1).
        // qs = 0x11: nibble baixo = 1, nibble alto = 1.
        // y[0] = 1 * 2 * 1 - 0.5 * 3 = 2 - 1.5 = 0.5
        let mut bytes = Vec::with_capacity(144);
        bytes.extend_from_slice(&f16_bytes(1.0)); // d
        bytes.extend_from_slice(&f16_bytes(0.5)); // dmin
        let mut scales = [0u8; 12];
        scales[0] = 2;
        scales[4] = 3;
        bytes.extend_from_slice(&scales);
        bytes.extend_from_slice(&[0x11u8; 128]);
        let mut saida = [0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        assert_eq!(saida[0], 0.5);
    }

    #[test]
    fn quantizar_igual_com_e_sem_avx2() {
        // Metades exatas (o maior valor vira ±127) e valores vizinhos delas.
        let x: Vec<f32> = (0..512u32)
            .map(|i| match i {
                0 => 127.0,
                _ => {
                    let metade = (i % 253) as f32 / 2.0 * if i % 2 == 0 { 1.0 } else { -1.0 };
                    f32::from_bits(metade.to_bits() + i % 3)
                }
            })
            .collect();
        assert_eq!(quantizar_q8k(&x).unwrap(), quantizar_q8k_blocos(&x));
        assert_eq!(
            crate::produto_k2::quantizar_q8_0(&x).unwrap(),
            crate::produto_k2::quantizar_q8_0_blocos(&x)
        );
    }

    #[test]
    fn quantizar_q8k_zeros() {
        let x = vec![0.0f32; 256];
        let blocos = quantizar_q8k(&x).unwrap();
        assert_eq!(blocos.len(), 1);
        assert_eq!(blocos[0].d, 0.0);
        assert!(blocos[0].qs.iter().all(|&q| q == 0));
        assert!(blocos[0].bsums.iter().all(|&s| s == 0));
    }

    #[test]
    fn quantizar_q8k_erro_tamanho() {
        let x = vec![0.0f32; 100];
        assert_eq!(
            quantizar_q8k(&x),
            Err(ErroQuant::NaoMultiplo {
                tamanho: 100,
                bloco: 256,
            })
        );
    }

    #[test]
    fn desquantizar_erro_nao_multiplo() {
        let mut saida = [0.0f32; 32];
        assert_eq!(
            desquantizar(TipoQuant::Q8_0, &[0u8; 33], &mut saida),
            Err(ErroQuant::NaoMultiplo {
                tamanho: 33,
                bloco: 34,
            })
        );
    }

    #[test]
    fn desquantizar_erro_tamanho_saida() {
        let mut saida = [0.0f32; 31];
        assert_eq!(
            desquantizar(TipoQuant::Q8_0, &[0u8; 34], &mut saida),
            Err(ErroQuant::Tamanho {
                esperado: 32,
                recebido: 31,
            })
        );
    }

    #[test]
    fn desquantizar_erro_tamanho_q4k() {
        let mut saida = [0.0f32; 255];
        assert_eq!(
            desquantizar(TipoQuant::Q4K, &[0u8; 144], &mut saida),
            Err(ErroQuant::Tamanho {
                esperado: 256,
                recebido: 255,
            })
        );
    }

    #[test]
    fn tipo_quant_de_ggml() {
        assert_eq!(TipoQuant::de_ggml(8), Some(TipoQuant::Q8_0));
        assert_eq!(TipoQuant::de_ggml(12), Some(TipoQuant::Q4K));
        assert_eq!(TipoQuant::de_ggml(14), Some(TipoQuant::Q6K));
        assert_eq!(TipoQuant::de_ggml(0), None);
        assert_eq!(TipoQuant::de_ggml(99), None);
    }

    #[test]
    fn tipo_quant_tamanhos() {
        assert_eq!(TipoQuant::Q8_0.pesos_por_bloco(), 32);
        assert_eq!(TipoQuant::Q8_0.bytes_por_bloco(), 34);
        assert_eq!(TipoQuant::Q4K.pesos_por_bloco(), 256);
        assert_eq!(TipoQuant::Q4K.bytes_por_bloco(), 144);
        assert_eq!(TipoQuant::Q6K.pesos_por_bloco(), 256);
        assert_eq!(TipoQuant::Q6K.bytes_por_bloco(), 210);
    }
    #[test]
    fn q4k_escalas_dos_quatro_primeiros_sub_blocos() {
        // Sub-blocos 0..4 usam q[s] & 63: y[0..32] → 1, y[32..64] → 2, y[64..96] → 3, y[96..128] → 4.
        let mut bytes = Vec::with_capacity(144);
        bytes.extend_from_slice(&f16_bytes(1.0));
        bytes.extend_from_slice(&f16_bytes(0.0));
        let mut scales = [0u8; 12];
        scales[..4].copy_from_slice(&[1, 2, 3, 4]);
        bytes.extend_from_slice(&scales);
        bytes.extend_from_slice(&[0x11u8; 128]);
        let mut saida = [0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        assert_eq!(
            [saida[0], saida[32], saida[64], saida[96]],
            [1.0, 2.0, 3.0, 4.0]
        );
    }

    /// Monta um bloco Q6_K: ql e qh repetidos, escalas dadas, d dado.
    fn bloco_q6k(ql: u8, qh: u8, escalas: [i8; 16], d: f32) -> Vec<u8> {
        let mut b = vec![ql; 128];
        b.extend_from_slice(&[qh; 64]);
        b.extend(escalas.iter().map(|&e| e.to_le_bytes()[0]));
        b.extend_from_slice(&f16_bytes(d));
        b
    }

    #[test]
    fn q6k_valores_constantes() {
        let mut saida = [0.0f32; 256];
        // ql = 0x55 e qh = 0: todo q = 5 − 32 = −27.
        desquantizar(
            TipoQuant::Q6K,
            &bloco_q6k(0x55, 0, [1; 16], 1.0),
            &mut saida,
        )
        .unwrap();
        assert!(saida.iter().all(|&v| v == -27.0));
        // qh = 0xFF: os 2 bits altos valem 3, q = 5 | 48 = 53 − 32 = 21; com d = 2 → 42.
        desquantizar(
            TipoQuant::Q6K,
            &bloco_q6k(0x55, 0xFF, [1; 16], 2.0),
            &mut saida,
        )
        .unwrap();
        assert!(saida.iter().all(|&v| v == 42.0));
    }

    #[test]
    fn q6k_escala_de_cada_grupo_de_16() {
        let mut escalas = [0i8; 16];
        for (i, e) in escalas.iter_mut().enumerate() {
            *e = i as i8 + 1;
        }
        let mut saida = [0.0f32; 256];
        desquantizar(
            TipoQuant::Q6K,
            &bloco_q6k(0x55, 0, escalas, 1.0),
            &mut saida,
        )
        .unwrap();
        // Cada grupo de 16 pesos usa a escala seguinte, em ordem.
        for g in 0..16 {
            assert_eq!(saida[16 * g], -27.0 * (g as f32 + 1.0), "grupo {g}");
            assert_eq!(saida[16 * g + 15], -27.0 * (g as f32 + 1.0), "grupo {g}");
        }
    }

    #[test]
    fn quantizar_q8k_segue_o_ggml() {
        // Como no ggml: iscale = −127 / max (max com sinal), d = 1 / iscale.
        let x: Vec<f32> = (0..256).map(|i| (i as f32 - 100.0) / 10.0).collect();
        let b = &quantizar_q8k(&x).unwrap()[0];
        let max = 15.5f32; // maior |x| é o último (155/10), positivo
        assert!((b.d - (-max / 127.0)).abs() < 1e-6);
        for (i, &v) in x.iter().enumerate() {
            let volta = b.d * f32::from(b.qs[i]);
            assert!(
                (volta - v).abs() <= max / 127.0,
                "posição {i}: {volta} vs {v}"
            );
        }
        assert_eq!(b.qs[255], -127);
    }
}
/// Quantiza `x` em blocos Q4_K (referência escalar, sem busca de escala; inverso de
/// [`desquantizar`] com `TipoQuant::Q4K`). `x.len()` deve ser múltiplo de 256.
pub fn quantizar_q4k(x: &[f32]) -> Result<Vec<u8>, ErroQuant> {
    if !x.len().is_multiple_of(256) {
        return Err(ErroQuant::NaoMultiplo {
            tamanho: x.len(),
            bloco: 256,
        });
    }
    let mut saida = Vec::with_capacity(x.len() / 256 * 144);
    for bloco in x.as_chunks::<256>().0 {
        let mut esc = [0.0f32; 8];
        let mut mn = [0.0f32; 8];
        for j in 0..8 {
            let sub = &bloco[j * 32..(j + 1) * 32];
            let mut menor = f32::INFINITY;
            let mut maior = f32::NEG_INFINITY;
            for &v in sub {
                let v = if v.is_finite() { v } else { 0.0 };
                if v < menor {
                    menor = v;
                }
                if v > maior {
                    maior = v;
                }
            }
            // Como no llama.cpp (make_qkx2_quants): mínimo nunca acima de 0, para que
            // `m` caiba em 6 bits sem sinal.
            let m = if menor < 0.0 { menor } else { 0.0 };
            mn[j] = m;
            esc[j] = if maior > m { (maior - m) / 15.0 } else { 0.0 };
        }
        let mut maior_esc = 0.0f32;
        let mut maior_neg_mn = 0.0f32;
        for j in 0..8 {
            if esc[j] > maior_esc {
                maior_esc = esc[j];
            }
            if -mn[j] > maior_neg_mn {
                maior_neg_mn = -mn[j];
            }
        }
        // d e dmin voltam de f16 antes de calcular os inteiros, como o leitor os verá.
        let d = f16_para_f32(f32_para_f16(maior_esc / 63.0));
        let dmin = f16_para_f32(f32_para_f16(maior_neg_mn / 63.0));
        let mut sc = [0u8; 8];
        let mut m = [0u8; 8];
        for j in 0..8 {
            if d != 0.0 {
                sc[j] = (esc[j] / d).round().clamp(0.0, 63.0) as u8;
            }
            if dmin != 0.0 {
                m[j] = (-mn[j] / dmin).round().clamp(0.0, 63.0) as u8;
            }
        }
        let mut scales = [0u8; 12];
        for j in 0..8 {
            if j < 4 {
                scales[j] = (scales[j] & 0xC0) | (sc[j] & 63);
                scales[j + 4] = (scales[j + 4] & 0xC0) | (m[j] & 63);
            } else {
                scales[j + 4] = (scales[j + 4] & 0xF0) | (sc[j] & 0xF);
                scales[j + 4] = (scales[j + 4] & 0x0F) | ((m[j] & 0xF) << 4);
                scales[j - 4] = (scales[j - 4] & 0x3F) | ((sc[j] >> 4) << 6);
                scales[j] = (scales[j] & 0x3F) | ((m[j] >> 4) << 6);
            }
        }
        let mut qs = [0u8; 128];
        for j in 0..8 {
            let passo = d * sc[j] as f32;
            let desloc = dmin * m[j] as f32;
            for l in 0..32 {
                let v = if passo != 0.0 {
                    let x = bloco[j * 32 + l];
                    let x = if x.is_finite() { x } else { 0.0 };
                    ((x + desloc) / passo).round().clamp(0.0, 15.0) as u8
                } else {
                    0
                };
                // Os sub-blocos 2k e 2k+1 dividem os bytes qs[k*32..k*32+32]:
                // nibble baixo para o par, alto para o ímpar.
                let byte = (j / 2) * 32 + l;
                if j % 2 == 0 {
                    qs[byte] |= v;
                } else {
                    qs[byte] |= v << 4;
                }
            }
        }
        saida.extend_from_slice(&f32_para_f16(d).to_le_bytes());
        saida.extend_from_slice(&f32_para_f16(dmin).to_le_bytes());
        saida.extend_from_slice(&scales);
        saida.extend_from_slice(&qs);
    }
    Ok(saida)
}

#[cfg(test)]
mod testes_q4k {
    use super::*;

    fn lcg(semente: &mut u32) -> f32 {
        *semente = semente.wrapping_mul(1664525).wrapping_add(1013904223);
        ((*semente >> 8) as f32 / 16777216.0) * 2.0 - 1.0
    }

    #[test]
    fn ida_e_volta_uniforme() {
        let mut semente = 12345u32;
        let x: Vec<f32> = (0..256).map(|_| lcg(&mut semente)).collect();
        let bytes = quantizar_q4k(&x).unwrap();
        let mut saida = vec![0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        let mut menor = f32::INFINITY;
        let mut maior = f32::NEG_INFINITY;
        for &v in &x {
            if v < menor {
                menor = v;
            }
            if v > maior {
                maior = v;
            }
        }
        let tolerancia = (maior - menor) / 15.0 * 1.1 + 1e-3;
        for (a, b) in x.iter().zip(saida.iter()) {
            assert!((a - b).abs() <= tolerancia, "a={a} b={b}");
        }
    }

    #[test]
    fn bloco_zero() {
        let x = vec![0.0f32; 256];
        let bytes = quantizar_q4k(&x).unwrap();
        let mut saida = vec![0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        assert!(saida.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn bloco_constante_positivo() {
        let x = vec![2.5f32; 256];
        let bytes = quantizar_q4k(&x).unwrap();
        let mut saida = vec![0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        assert!(saida.iter().all(|&v| (v - 2.5).abs() < 1e-3));
    }

    #[test]
    fn tamanho_nao_multiplo() {
        let x = vec![0.0f32; 100];
        assert!(matches!(
            quantizar_q4k(&x),
            Err(ErroQuant::NaoMultiplo {
                tamanho: 100,
                bloco: 256
            })
        ));
    }

    #[test]
    fn empacotamento_bits_altos() {
        let mut x = vec![0.0f32; 256];
        for i in 0..32 {
            x[4 * 32 + i] = if i % 2 == 0 { -1.0 } else { 1.0 };
        }
        let bytes = quantizar_q4k(&x).unwrap();
        let mut saida = vec![0.0f32; 256];
        desquantizar(TipoQuant::Q4K, &bytes, &mut saida).unwrap();
        for i in 0..32 {
            assert!(
                (saida[4 * 32 + i] - x[4 * 32 + i]).abs() < 0.1,
                "i={i} obtido={} esperado={}",
                saida[4 * 32 + i],
                x[4 * 32 + i]
            );
        }
    }
}
