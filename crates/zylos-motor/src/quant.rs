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
            // Subnormal: normaliza a mantissa até o primeiro bit 1.
            let mut m = fracao;
            let mut desloc = 0u32;
            while m & 1 == 0 {
                m >>= 1;
                desloc += 1;
            }
            // O valor é m * 2^(-24 - desloc) * 2^1 (expoente implícito 1).
            // Representa como 1.m * 2^(-14 - desloc) com m normalizado.
            let bits = (sinal << 31) | ((0x3C - 14 - desloc) << 23) | ((m << 13) & 0x7F_FF_FF);
            f32::from_bits(bits)
        }
    } else {
        // Normal: expoente deslocado de 127 para 15, mantissa deslocada.
        let bits = (sinal << 31) | ((expoente + 127 - 15) << 23) | (fracao << 13);
        f32::from_bits(bits)
    }
}

/// Converte um `f32` para `f16` (bits), arredondando para o par mais próximo.
pub fn f32_para_f16(x: f32) -> u16 {
    if x.is_nan() {
        return 0x7E00;
    }
    let bits = x.to_bits();
    let sinal = ((bits >> 16) & 0x8000) as u16;
    let expoente = ((bits >> 23) & 0xFF) as i32;
    let fracao = bits & 0x7F_FF_FF;

    if expoente == 0xFF {
        // Infinito.
        return sinal | 0x7C00;
    }

    let expoente_f16 = expoente - 127 + 15;
    if expoente_f16 >= 31 {
        // Estouro: vira infinito.
        return sinal | 0x7C00;
    }
    if expoente_f16 <= 0 {
        // Subnormal ou zero.
        if expoente_f16 < -10 {
            return sinal;
        }
        // Desloca a mantissa (com bit implícito) para a posição subnormal.
        let mut m = fracao | 0x80_00_00;
        let desloc = (1 - expoente_f16) as u32;
        m >>= desloc;
        // Arredonda para o par mais próximo, desempatando para o par.
        let resto = (fracao << (24 - desloc)) & ((1u32 << (desloc - 1)) - 1);
        let meio = 1u32 << (desloc - 1);
        if resto > meio || (resto == meio && (m & 1) == 1) {
            m += 1;
        }
        if m >= 0x400 {
            // Transbordou para o menor normal.
            return sinal | 0x0400;
        }
        return sinal | (m as u16);
    }

    // Normal: mantém expoente e arredonda a mantissa para 10 bits.
    let mut m = fracao >> 13;
    let resto = fracao & 0x1FFF;
    if resto > 0x1000 || (resto == 0x1000 && (m & 1) == 1) {
        m += 1;
    }
    if m >= 0x400 {
        // Transbordou para o próximo expoente (mantissa volta a zero).
        let novo_expoente = expoente_f16 + 1;
        if novo_expoente >= 31 {
            return sinal | 0x7C00;
        }
        return sinal | ((novo_expoente as u16) << 10);
    }
    sinal | ((expoente_f16 as u16) << 10) | (m as u16)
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
    Ok(blocos)
}
