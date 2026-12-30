//! Blocos de quantização do ggml: tipos, desquantização e matrizes.
//!
//! Cada linha de uma matriz é uma sequência de blocos do mesmo tipo, no
//! formato little-endian usado pelo ggml. Os formatos Q8_0, Q4_K e Q6_K são
//! delegados a `crate::quant::desquantizar`.

use crate::mapa::Dados;
use std::ops::Range;

use crate::quant::{self, ErroQuant, TipoQuant};

/// Tabela de valores do IQ4_NL / IQ4_XS: índice 0..16 vira o valor da tabela.
const VALORES_IQ4: [i8; 16] = [
    -127, -104, -83, -65, -49, -35, -22, -10, 1, 13, 25, 38, 53, 69, 89, 113,
];

/// Tipo de bloco de um tensor do ggml.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoBloco {
    /// F32: 4 bytes por valor.
    F32,
    /// F16: 2 bytes por valor.
    F16,
    /// Bf16: 2 bytes por valor.
    Bf16,
    /// Q4_0: 18 bytes por bloco de 32 pesos.
    Q4_0,
    /// Q5_0: 22 bytes por bloco de 32 pesos.
    Q5_0,
    /// Q8_0: 34 bytes por bloco de 32 pesos.
    Q8_0,
    /// IQ4_NL: 18 bytes por bloco de 32 pesos.
    Iq4Nl,
    /// IQ4_XS: 136 bytes por bloco de 256 pesos.
    Iq4Xs,
    /// Q4_K: 144 bytes por bloco de 256 pesos.
    Q4K,
    /// Q5_K: 176 bytes por bloco de 256 pesos.
    Q5K,
    /// Q6_K: 210 bytes por bloco de 256 pesos.
    Q6K,
}

impl TipoBloco {
    /// Converte o código numérico do ggml para o tipo de bloco.
    pub fn de_ggml(codigo: u32) -> Option<Self> {
        match codigo {
            0 => Some(Self::F32),
            1 => Some(Self::F16),
            2 => Some(Self::Q4_0),
            6 => Some(Self::Q5_0),
            8 => Some(Self::Q8_0),
            12 => Some(Self::Q4K),
            13 => Some(Self::Q5K),
            14 => Some(Self::Q6K),
            20 => Some(Self::Iq4Nl),
            23 => Some(Self::Iq4Xs),
            30 => Some(Self::Bf16),
            _ => None,
        }
    }

    /// Quantidade de pesos (valores f32) em um bloco deste tipo.
    pub fn pesos_por_bloco(self) -> usize {
        match self {
            Self::F32 | Self::F16 | Self::Bf16 => 1,
            Self::Q4_0 | Self::Q5_0 | Self::Q8_0 | Self::Iq4Nl => 32,
            Self::Iq4Xs | Self::Q4K | Self::Q5K | Self::Q6K => 256,
        }
    }

    /// Quantidade de bytes em um bloco deste tipo.
    pub fn bytes_por_bloco(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F16 | Self::Bf16 => 2,
            Self::Q4_0 | Self::Iq4Nl => 18,
            Self::Q5_0 => 22,
            Self::Q8_0 => 34,
            Self::Iq4Xs => 136,
            Self::Q4K => 144,
            Self::Q5K => 176,
            Self::Q6K => 210,
        }
    }

    /// Bytes de uma linha de `colunas` pesos, ou `None` se `colunas` não for
    /// múltiplo de `pesos_por_bloco`.
    pub fn bytes_da_linha(self, colunas: usize) -> Option<usize> {
        if colunas.is_multiple_of(self.pesos_por_bloco()) {
            Some(colunas / self.pesos_por_bloco() * self.bytes_por_bloco())
        } else {
            None
        }
    }
}

/// Desquantiza `bytes` (múltiplo de `bytes_por_bloco`) em `saida`.
///
/// `saida.len()` tem de ser igual a `blocos * pesos_por_bloco`, senão
/// retorna `ErroQuant::Tamanho`. Bytes insuficientes retornam
/// `ErroQuant::NaoMultiplo`.
pub fn desquantizar_bloco(
    tipo: TipoBloco,
    bytes: &[u8],
    saida: &mut [f32],
) -> Result<(), ErroQuant> {
    let bytes_por_bloco = tipo.bytes_por_bloco();
    if !bytes.len().is_multiple_of(bytes_por_bloco) {
        return Err(ErroQuant::NaoMultiplo {
            tamanho: bytes.len(),
            bloco: bytes_por_bloco,
        });
    }
    let blocos = bytes.len() / bytes_por_bloco;
    let esperado = blocos * tipo.pesos_por_bloco();
    if saida.len() != esperado {
        return Err(ErroQuant::Tamanho {
            esperado,
            recebido: saida.len(),
        });
    }
    match tipo {
        TipoBloco::F32 => {
            for (i, destino) in saida.iter_mut().enumerate() {
                *destino = f32::from_le_bytes([
                    bytes[4 * i],
                    bytes[4 * i + 1],
                    bytes[4 * i + 2],
                    bytes[4 * i + 3],
                ]);
            }
        }
        TipoBloco::F16 => {
            for (i, destino) in saida.iter_mut().enumerate() {
                let h = u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]);
                *destino = quant::f16_para_f32(h);
            }
        }
        TipoBloco::Bf16 => {
            for (i, destino) in saida.iter_mut().enumerate() {
                let h = u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]);
                *destino = f32::from_bits((h as u32) << 16);
            }
        }
        TipoBloco::Q4_0 => {
            for bloco in 0..blocos {
                let base = bloco * bytes_por_bloco;
                let d = quant::f16_para_f32(u16::from_le_bytes([bytes[base], bytes[base + 1]]));
                for j in 0..16 {
                    let q = bytes[base + 2 + j];
                    saida[bloco * 32 + j] = ((q & 0xF) as i32 - 8) as f32 * d;
                    saida[bloco * 32 + j + 16] = ((q >> 4) as i32 - 8) as f32 * d;
                }
            }
        }
        TipoBloco::Q5_0 => {
            for bloco in 0..blocos {
                let base = bloco * bytes_por_bloco;
                let d = quant::f16_para_f32(u16::from_le_bytes([bytes[base], bytes[base + 1]]));
                let qh = u32::from_le_bytes([
                    bytes[base + 2],
                    bytes[base + 3],
                    bytes[base + 4],
                    bytes[base + 5],
                ]);
                for j in 0..16 {
                    let xh0 = ((qh >> j) << 4) & 0x10;
                    let xh1 = (qh >> (j + 12)) & 0x10;
                    let q = bytes[base + 6 + j];
                    let x0 = (((q & 0xF) as u32) | xh0) as i32 - 16;
                    let x1 = (((q >> 4) as u32) | xh1) as i32 - 16;
                    saida[bloco * 32 + j] = x0 as f32 * d;
                    saida[bloco * 32 + j + 16] = x1 as f32 * d;
                }
            }
        }
        TipoBloco::Iq4Nl => {
            for bloco in 0..blocos {
                let base = bloco * bytes_por_bloco;
                let d = quant::f16_para_f32(u16::from_le_bytes([bytes[base], bytes[base + 1]]));
                for j in 0..16 {
                    let q = bytes[base + 2 + j];
                    saida[bloco * 32 + j] = d * VALORES_IQ4[(q & 0xF) as usize] as f32;
                    saida[bloco * 32 + j + 16] = d * VALORES_IQ4[(q >> 4) as usize] as f32;
                }
            }
        }
        TipoBloco::Iq4Xs => {
            for bloco in 0..blocos {
                let base = bloco * bytes_por_bloco;
                let d = quant::f16_para_f32(u16::from_le_bytes([bytes[base], bytes[base + 1]]));
                let scales_h = u16::from_le_bytes([bytes[base + 2], bytes[base + 3]]);
                let mut scales_l = [0u8; 4];
                scales_l.copy_from_slice(&bytes[base + 4..base + 8]);
                for ib in 0..8 {
                    let ls = ((scales_l[ib / 2] >> (4 * (ib % 2))) & 0xF) as i32
                        | ((((scales_h >> (2 * ib)) & 3) as i32) << 4);
                    let dl = d * (ls - 32) as f32;
                    for j in 0..16 {
                        let q = bytes[base + 8 + 16 * ib + j];
                        saida[bloco * 256 + 32 * ib + j] =
                            dl * VALORES_IQ4[(q & 0xF) as usize] as f32;
                        saida[bloco * 256 + 32 * ib + j + 16] =
                            dl * VALORES_IQ4[(q >> 4) as usize] as f32;
                    }
                }
            }
        }
        TipoBloco::Q8_0 => {
            quant::desquantizar(TipoQuant::Q8_0, bytes, saida)?;
        }
        TipoBloco::Q4K => {
            quant::desquantizar(TipoQuant::Q4K, bytes, saida)?;
        }
        TipoBloco::Q5K => {
            // d: f16, dmin: f16, scales: [u8; 12], qh: [u8; 32], qs: [u8; 128].
            for bloco in 0..blocos {
                let b = &bytes[bloco * bytes_por_bloco..(bloco + 1) * bytes_por_bloco];
                let d = quant::f16_para_f32(u16::from_le_bytes([b[0], b[1]]));
                let dmin = quant::f16_para_f32(u16::from_le_bytes([b[2], b[3]]));
                let mut scales = [0u8; 12];
                scales.copy_from_slice(&b[4..16]);
                let qh = &b[16..48];
                let qs = &b[48..176];
                let destino = &mut saida[bloco * 256..(bloco + 1) * 256];
                for g in 0..4 {
                    let (sc1, m1) = quant::escala_min_k4(2 * g, &scales);
                    let (sc2, m2) = quant::escala_min_k4(2 * g + 1, &scales);
                    let (d1, m1) = (d * sc1 as f32, dmin * m1 as f32);
                    let (d2, m2) = (d * sc2 as f32, dmin * m2 as f32);
                    let (u1, u2) = (1u8 << (2 * g), 2u8 << (2 * g));
                    let ql = &qs[32 * g..32 * g + 32];
                    for l in 0..32 {
                        let alto1 = if qh[l] & u1 != 0 { 16 } else { 0 };
                        let alto2 = if qh[l] & u2 != 0 { 16 } else { 0 };
                        destino[64 * g + l] = d1 * ((ql[l] & 0xF) + alto1) as f32 - m1;
                        destino[64 * g + 32 + l] = d2 * ((ql[l] >> 4) + alto2) as f32 - m2;
                    }
                }
            }
        }
        TipoBloco::Q6K => {
            quant::desquantizar(TipoQuant::Q6K, bytes, saida)?;
        }
    }
    Ok(())
}

/// Erros de `MatrizBlocos`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroBlocos {
    /// Falha da conta rápida (`conta_rapida`).
    Conta(String),
    /// `colunas` não é múltiplo do tamanho do bloco.
    Colunas {
        /// Quantidade de colunas pedida.
        colunas: usize,
        /// Tamanho do bloco em pesos.
        bloco: usize,
    },
    /// `dados.len()` difere do esperado para `linhas` x `colunas`.
    Dados {
        /// Quantidade de bytes esperada.
        esperado: usize,
        /// Quantidade de bytes recebida.
        recebido: usize,
    },
    /// Vetor de entrada de tamanho diferente de `colunas`.
    Entrada {
        /// Quantidade de valores esperada.
        esperado: usize,
        /// Quantidade de valores recebida.
        recebido: usize,
    },
    /// Índice de linha fora do intervalo `0..linhas`.
    Linha {
        /// Índice pedido.
        linha: usize,
        /// Quantidade de linhas da matriz.
        linhas: usize,
    },
    /// Erro vindo de `quant::desquantizar`.
    Quant(ErroQuant),
}

impl std::fmt::Display for ErroBlocos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Conta(e) => write!(f, "conta rápida: {e}"),
            Self::Colunas { colunas, bloco } => {
                write!(
                    f,
                    "colunas {colunas} não é múltiplo do bloco de {bloco} pesos"
                )
            }
            Self::Dados { esperado, recebido } => {
                write!(f, "dados com {recebido} bytes, esperado {esperado} bytes")
            }
            Self::Entrada { esperado, recebido } => write!(
                f,
                "entrada com {recebido} valores, esperado {esperado} valores"
            ),
            Self::Linha { linha, linhas } => {
                write!(f, "linha {linha} fora do intervalo de {linhas} linhas")
            }
            Self::Quant(e) => write!(f, "erro de quantização: {e}"),
        }
    }
}

impl std::error::Error for ErroBlocos {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Quant(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ErroQuant> for ErroBlocos {
    fn from(e: ErroQuant) -> Self {
        Self::Quant(e)
    }
}

/// Matriz de pesos quantizados em blocos do ggml, linha por linha.
#[derive(Clone, Debug)]
pub struct MatrizBlocos {
    tipo: TipoBloco,
    linhas: usize,
    colunas: usize,
    dados: Dados,
    /// Número único da matriz (uma cópia guarda o mesmo, pois tem os mesmos
    /// bytes). É por ele que a placa de vídeo acha a sua cópia.
    id: u64,
}

/// Próximo número de matriz.
static PROXIMA_MATRIZ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl MatrizBlocos {
    /// Cria uma matriz conferindo `colunas` e `dados.len()`.
    pub fn nova(
        tipo: TipoBloco,
        linhas: usize,
        colunas: usize,
        dados: impl Into<Dados>,
    ) -> Result<Self, ErroBlocos> {
        let dados = dados.into();
        let Some(bytes_da_linha) = tipo.bytes_da_linha(colunas) else {
            return Err(ErroBlocos::Colunas {
                colunas,
                bloco: tipo.pesos_por_bloco(),
            });
        };
        let esperado = linhas * bytes_da_linha;
        if dados.len() != esperado {
            return Err(ErroBlocos::Dados {
                esperado,
                recebido: dados.len(),
            });
        }
        Ok(Self {
            tipo,
            linhas,
            colunas,
            dados,
            id: PROXIMA_MATRIZ.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        })
    }

    /// Número único da matriz (o mesmo nas cópias).
    /// Se os bytes vêm do arquivo mapeado, deixa o sistema tirá-los da RAM
    /// (eles voltam do arquivo se forem lidos de novo). Com bytes próprios,
    /// não faz nada.
    pub(crate) fn soltar_da_ram(&self) {
        if let Dados::DoArquivo(fatia) = &self.dados {
            fatia.soltar();
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// Tipo de bloco da matriz.
    pub fn tipo(&self) -> TipoBloco {
        self.tipo
    }

    /// Quantidade de linhas da matriz.
    pub fn linhas(&self) -> usize {
        self.linhas
    }

    /// Quantidade de colunas (pesos por linha) da matriz.
    pub fn colunas(&self) -> usize {
        self.colunas
    }

    /// Quantidade de bytes de dados brutos.
    pub fn bytes(&self) -> usize {
        self.dados.len()
    }

    /// Nova matriz com as linhas `inicio..inicio + n` (cópia dos bytes).
    ///
    /// Serve para separar tensores fundidos do GGUF (por exemplo q|k|v|z,
    /// ou um especialista dentro da pilha de 256). `n == 0` ou trecho fora
    /// da matriz dão erro.
    pub fn linhas_de(&self, inicio: usize, n: usize) -> Result<Self, ErroBlocos> {
        let fim = inicio.checked_add(n).filter(|&f| n > 0 && f <= self.linhas);
        let Some(fim) = fim else {
            return Err(ErroBlocos::Linha {
                linha: inicio.saturating_add(n),
                linhas: self.linhas,
            });
        };
        let por_linha = self.dados.len() / self.linhas;
        Self::nova(
            self.tipo,
            n,
            self.colunas,
            self.dados[inicio * por_linha..fim * por_linha].to_vec(),
        )
    }

    /// Desquantiza a linha `i` em `saida`.
    pub fn linha(&self, i: usize, saida: &mut [f32]) -> Result<(), ErroBlocos> {
        if i >= self.linhas {
            return Err(ErroBlocos::Linha {
                linha: i,
                linhas: self.linhas,
            });
        }
        if saida.len() != self.colunas {
            return Err(ErroBlocos::Entrada {
                esperado: self.colunas,
                recebido: saida.len(),
            });
        }
        let bytes_da_linha = self
            .tipo
            .bytes_da_linha(self.colunas)
            .expect("colunas conferidas em nova");
        let inicio = i * bytes_da_linha;
        desquantizar_bloco(
            self.tipo,
            &self.dados[inicio..inicio + bytes_da_linha],
            saida,
        )
        .map_err(ErroBlocos::from)
    }

    /// Desquantiza a matriz inteira, linha por linha.
    pub fn desquantizada(&self) -> Result<Vec<f32>, ErroBlocos> {
        let mut saida = Vec::with_capacity(self.linhas * self.colunas);
        let mut buffer = vec![0.0f32; self.colunas];
        for i in 0..self.linhas {
            self.linha(i, &mut buffer)?;
            saida.extend_from_slice(&buffer);
        }
        Ok(saida)
    }

    /// Todos os bytes da matriz, como estão no GGUF.
    pub fn dados(&self) -> &[u8] {
        &self.dados
    }

    /// Bytes crus da linha `i` (sem desquantizar).
    pub(crate) fn bytes_da_linha_crua(&self, i: usize) -> Result<&[u8], ErroBlocos> {
        if i >= self.linhas {
            return Err(ErroBlocos::Linha {
                linha: i,
                linhas: self.linhas,
            });
        }
        let n = self
            .tipo
            .bytes_da_linha(self.colunas)
            .expect("colunas conferidas em nova");
        Ok(&self.dados[i * n..(i + 1) * n])
    }

    /// Produto matriz-vetor: `saida[l] = soma_c pesos[l][c] * x[c]`.
    ///
    /// Com a conta rápida ligada (`conta_rapida::ligar`) e um tipo que a tem,
    /// o produto é feito direto nos pesos quantizados.
    ///
    /// A soma é feita em `f32`, em ordem crescente de `c`.
    pub fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroBlocos> {
        if x.len() != self.colunas {
            return Err(ErroBlocos::Entrada {
                esperado: self.colunas,
                recebido: x.len(),
            });
        }
        if let Some(mut y) = crate::acelerador::tentar(self, &[x]) {
            return Ok(y.pop().unwrap_or_default());
        }
        if let Some(r) = crate::conta_rapida::tentar(self, &[x], 0..self.linhas) {
            return r.map(|mut v| v.pop().unwrap_or_default());
        }
        let mut buffer = vec![0.0f32; self.colunas];
        let mut saida = Vec::with_capacity(self.linhas);
        for i in 0..self.linhas {
            self.linha(i, &mut buffer)?;
            let mut soma = 0.0f32;
            for c in 0..self.colunas {
                soma += buffer[c] * x[c];
            }
            saida.push(soma);
        }
        Ok(saida)
    }

    /// Produto matriz-lote: `saida[k][l] = soma_c pesos[l][c] * xs[k][c]`.
    ///
    /// Cada linha é desquantizada uma única vez e o resultado é bit a bit
    /// igual a chamar `matvec` para cada `x` em `xs`.
    pub fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroBlocos> {
        self.matmat_linhas(xs, 0..self.linhas)
    }

    /// `matmat` só com as linhas de `linhas`, que têm de existir.
    pub(crate) fn matmat_linhas(
        &self,
        xs: &[&[f32]],
        linhas: Range<usize>,
    ) -> Result<Vec<Vec<f32>>, ErroBlocos> {
        for x in xs {
            if x.len() != self.colunas {
                return Err(ErroBlocos::Entrada {
                    esperado: self.colunas,
                    recebido: x.len(),
                });
            }
        }
        if linhas == (0..self.linhas) {
            if let Some(y) = crate::acelerador::tentar(self, xs) {
                return Ok(y);
            }
        }
        if let Some(r) = crate::conta_rapida::tentar(self, xs, linhas.clone()) {
            return r;
        }
        let mut saida: Vec<Vec<f32>> = xs
            .iter()
            .map(|_| Vec::with_capacity(linhas.len()))
            .collect();
        let mut buffer = vec![0.0f32; self.colunas];
        for i in linhas {
            self.linha(i, &mut buffer)?;
            for (k, x) in xs.iter().enumerate() {
                let mut soma = 0.0f32;
                for c in 0..self.colunas {
                    soma += buffer[c] * x[c];
                }
                saida[k].push(soma);
            }
        }
        Ok(saida)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// LCG determinístico, sem dependências.
    struct Lcg(u64);

    impl Lcg {
        fn proximo(&mut self) -> u8 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 56) as u8
        }
    }

    fn bytes_pseudo_aleatorios(n: usize, semente: u64) -> Vec<u8> {
        let mut lcg = Lcg(semente);
        (0..n).map(|_| lcg.proximo()).collect()
    }

    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    #[test]
    fn linhas_de_separa_um_trecho_igual_ao_da_matriz_inteira() {
        let mut dados = Vec::new();
        for l in 0..4u8 {
            dados.extend_from_slice(&0x3C00u16.to_le_bytes());
            dados.extend((0..32u8).map(|i| i.wrapping_add(l * 7)));
        }
        let m = MatrizBlocos::nova(TipoBloco::Q8_0, 4, 32, dados).unwrap();
        let tudo = m.desquantizada().unwrap();
        let meio = m.linhas_de(1, 2).unwrap();
        assert_eq!((meio.linhas(), meio.colunas()), (2, 32));
        assert_eq!(meio.desquantizada().unwrap(), tudo[32..96].to_vec());
        assert!(m.linhas_de(3, 2).is_err());
        assert!(m.linhas_de(0, 0).is_err());
        assert!(m.linhas_de(usize::MAX, 2).is_err());
    }

    #[test]
    fn de_ggml_conhecidos_e_desconhecido() {
        assert_eq!(TipoBloco::de_ggml(0), Some(TipoBloco::F32));
        assert_eq!(TipoBloco::de_ggml(1), Some(TipoBloco::F16));
        assert_eq!(TipoBloco::de_ggml(2), Some(TipoBloco::Q4_0));
        assert_eq!(TipoBloco::de_ggml(6), Some(TipoBloco::Q5_0));
        assert_eq!(TipoBloco::de_ggml(8), Some(TipoBloco::Q8_0));
        assert_eq!(TipoBloco::de_ggml(12), Some(TipoBloco::Q4K));
        assert_eq!(TipoBloco::de_ggml(14), Some(TipoBloco::Q6K));
        assert_eq!(TipoBloco::de_ggml(20), Some(TipoBloco::Iq4Nl));
        assert_eq!(TipoBloco::de_ggml(23), Some(TipoBloco::Iq4Xs));
        assert_eq!(TipoBloco::de_ggml(30), Some(TipoBloco::Bf16));
        assert_eq!(TipoBloco::de_ggml(11), None);
        assert_eq!(TipoBloco::de_ggml(999), None);
    }

    #[test]
    fn pesos_e_bytes_por_bloco() {
        assert_eq!(TipoBloco::F32.pesos_por_bloco(), 1);
        assert_eq!(TipoBloco::F16.pesos_por_bloco(), 1);
        assert_eq!(TipoBloco::Bf16.pesos_por_bloco(), 1);
        assert_eq!(TipoBloco::Q4_0.pesos_por_bloco(), 32);
        assert_eq!(TipoBloco::Q5_0.pesos_por_bloco(), 32);
        assert_eq!(TipoBloco::Q8_0.pesos_por_bloco(), 32);
        assert_eq!(TipoBloco::Iq4Nl.pesos_por_bloco(), 32);
        assert_eq!(TipoBloco::Iq4Xs.pesos_por_bloco(), 256);
        assert_eq!(TipoBloco::Q4K.pesos_por_bloco(), 256);
        assert_eq!(TipoBloco::Q6K.pesos_por_bloco(), 256);
        assert_eq!(TipoBloco::F32.bytes_por_bloco(), 4);
        assert_eq!(TipoBloco::F16.bytes_por_bloco(), 2);
        assert_eq!(TipoBloco::Bf16.bytes_por_bloco(), 2);
        assert_eq!(TipoBloco::Q4_0.bytes_por_bloco(), 18);
        assert_eq!(TipoBloco::Q5_0.bytes_por_bloco(), 22);
        assert_eq!(TipoBloco::Q8_0.bytes_por_bloco(), 34);
        assert_eq!(TipoBloco::Iq4Nl.bytes_por_bloco(), 18);
        assert_eq!(TipoBloco::Iq4Xs.bytes_por_bloco(), 136);
        assert_eq!(TipoBloco::Q4K.bytes_por_bloco(), 144);
        assert_eq!(TipoBloco::Q6K.bytes_por_bloco(), 210);
        assert_eq!(TipoBloco::Q4_0.bytes_da_linha(32), Some(18));
        assert_eq!(TipoBloco::Q4_0.bytes_da_linha(33), None);
        assert_eq!(TipoBloco::Q4K.bytes_da_linha(256), Some(144));
        assert_eq!(TipoBloco::Q4K.bytes_da_linha(255), None);
        assert_eq!(TipoBloco::F32.bytes_da_linha(3), Some(12));
    }

    #[test]
    fn f32_desquantiza_valores() {
        let bytes = [
            0x00, 0x00, 0x80, 0x3F, // 1.0
            0x00, 0x00, 0x00, 0xBF, // -0.5
            0x00, 0x00, 0xC0, 0x3F, // 1.5
        ];
        let mut saida = [0.0f32; 3];
        desquantizar_bloco(TipoBloco::F32, &bytes, &mut saida).unwrap();
        assert_eq!(saida, [1.0, -0.5, 1.5]);
    }

    #[test]
    fn f16_desquantiza_valores() {
        // 0x3C00 = 1.0, 0x4000 = 2.0, 0xBC00 = -1.0, 0x0000 = 0.0
        let bytes = [0x00, 0x3C, 0x00, 0x40, 0x00, 0xBC, 0x00, 0x00];
        let mut saida = [0.0f32; 4];
        desquantizar_bloco(TipoBloco::F16, &bytes, &mut saida).unwrap();
        assert_eq!(saida, [1.0, 2.0, -1.0, 0.0]);
    }

    #[test]
    fn bf16_desquantiza_valores() {
        // 0x3F80 = 1.0, 0xBF80 = -1.0, 0x4000 = 2.0, 0x0000 = 0.0
        let bytes = [0x80, 0x3F, 0x80, 0xBF, 0x00, 0x40, 0x00, 0x00];
        let mut saida = [0.0f32; 4];
        desquantizar_bloco(TipoBloco::Bf16, &bytes, &mut saida).unwrap();
        assert_eq!(saida, [1.0, -1.0, 2.0, 0.0]);
    }

    #[test]
    fn q4_0_desquantiza_valores() {
        // d = 0x4000 (f16) = 2.0
        let mut bytes = vec![0u8; 18];
        bytes[0..2].copy_from_slice(&0x4000u16.to_le_bytes());
        bytes[2] = 0x08; // baixo 8 -> 0, alto 0 -> -8
        bytes[3] = 0xF0; // baixo 0 -> -8, alto 15 -> 7
        bytes[4] = 0x77; // baixo 7 -> -1, alto 7 -> -1
        let mut saida = [0.0f32; 32];
        desquantizar_bloco(TipoBloco::Q4_0, &bytes, &mut saida).unwrap();
        assert_eq!(saida[0], 0.0);
        assert_eq!(saida[16], -16.0);
        assert_eq!(saida[1], -16.0);
        assert_eq!(saida[17], 14.0);
        assert_eq!(saida[2], -2.0);
        assert_eq!(saida[18], -2.0);
        // byte 5 zerado: 0 - 8 = -8 nas duas metades.
        assert_eq!(saida[3], -16.0);
        assert_eq!(saida[19], -16.0);
    }

    #[test]
    fn q5_0_desquantiza_com_bits_altos() {
        // d = 0x4000 (f16) = 2.0
        let mut bytes = vec![0u8; 22];
        bytes[0..2].copy_from_slice(&0x4000u16.to_le_bytes());
        // qh: bit 0 (j=0, baixo), bit 15 (j=15, baixo) e bit 31 (j=15, alto)
        bytes[2..6].copy_from_slice(&0x8000_8001u32.to_le_bytes());
        bytes[6] = 0x00; // j=0: baixo 0 | 0x10 = 16 -> 0; alto 0 -> -16
        bytes[7] = 0xF0; // j=1: baixo 0 -> -16; alto 15 -> -1
        bytes[6 + 15] = 0x0F; // j=15: baixo 15 | 0x10 = 31 -> 15; alto 0 | 0x10 = 16 -> 0
        let mut saida = [0.0f32; 32];
        desquantizar_bloco(TipoBloco::Q5_0, &bytes, &mut saida).unwrap();
        assert_eq!(saida[0], 0.0);
        assert_eq!(saida[16], -32.0);
        assert_eq!(saida[1], -32.0);
        assert_eq!(saida[17], -2.0);
        assert_eq!(saida[15], 30.0);
        assert_eq!(saida[31], 0.0);
    }

    #[test]
    fn iq4_nl_desquantiza_valores() {
        // d = 0x4000 (f16) = 2.0
        let mut bytes = vec![0u8; 18];
        bytes[0..2].copy_from_slice(&0x4000u16.to_le_bytes());
        bytes[2] = 0x01; // baixo 1 -> -104, alto 0 -> -127
        bytes[3] = 0xF8; // baixo 8 -> 1, alto 15 -> 113
        let mut saida = [0.0f32; 32];
        desquantizar_bloco(TipoBloco::Iq4Nl, &bytes, &mut saida).unwrap();
        assert_eq!(saida[0], -208.0);
        assert_eq!(saida[16], -254.0);
        assert_eq!(saida[1], 2.0);
        assert_eq!(saida[17], 226.0);
    }

    #[test]
    fn iq4_xs_desquantiza_com_escalas_diferentes() {
        // d = 0x4000 (f16) = 2.0
        let mut bytes = vec![0u8; 136];
        bytes[0..2].copy_from_slice(&0x4000u16.to_le_bytes());
        // scales_h: ib=0 -> 0 (ls=0), ib=1 -> 3 (ls=63), ib=2 -> 2 (ls=33)
        bytes[2..4].copy_from_slice(&0x002Cu16.to_le_bytes());
        // scales_l: ib=0 -> 0x0, ib=1 -> 0xF, ib=2 -> 0x1, ib=3 -> 0x2
        bytes[4] = 0xF0;
        bytes[5] = 0x21;
        // ib=0: ls=0 -> dl = 2.0 * (0 - 32) = -64.0
        bytes[8] = 0x00; // baixo 0 -> -127, alto 0 -> -127
                         // ib=1: ls=63 -> dl = 2.0 * (63 - 32) = 62.0
        bytes[8 + 16] = 0xFF; // baixo 15 -> 113, alto 15 -> 113
                              // ib=2: ls=33 -> dl = 2.0 * (33 - 32) = 2.0
        bytes[8 + 32] = 0x08; // baixo 8 -> 1, alto 0 -> -127
        let mut saida = [0.0f32; 256];
        desquantizar_bloco(TipoBloco::Iq4Xs, &bytes, &mut saida).unwrap();
        assert_eq!(saida[0], 8128.0); // -64.0 * -127
        assert_eq!(saida[16], 8128.0);
        assert_eq!(saida[32], 7006.0); // 62.0 * 113
        assert_eq!(saida[48], 7006.0);
        assert_eq!(saida[64], 2.0); // 2.0 * 1
        assert_eq!(saida[80], -254.0); // 2.0 * -127
    }

    #[test]
    fn q8_0_q4k_q6k_delegam_para_quant() {
        for (tipo, tipo_quant, blocos, semente) in [
            (TipoBloco::Q8_0, TipoQuant::Q8_0, 2usize, 11u64),
            (TipoBloco::Q4K, TipoQuant::Q4K, 2, 22),
            (TipoBloco::Q6K, TipoQuant::Q6K, 2, 33),
        ] {
            let mut bytes = bytes_pseudo_aleatorios(blocos * tipo.bytes_por_bloco(), semente);
            // d f16 finito pequeno: 0x2C00 (0.125)
            for b in 0..blocos {
                bytes[b * tipo.bytes_por_bloco()..b * tipo.bytes_por_bloco() + 2]
                    .copy_from_slice(&0x2C00u16.to_le_bytes());
            }
            let mut esperado = vec![0.0f32; blocos * tipo.pesos_por_bloco()];
            quant::desquantizar(tipo_quant, &bytes, &mut esperado).unwrap();
            let mut obtido = vec![0.0f32; blocos * tipo.pesos_por_bloco()];
            desquantizar_bloco(tipo, &bytes, &mut obtido).unwrap();
            assert_eq!(bits(&obtido), bits(&esperado));
        }
    }

    #[test]
    fn desquantizar_bloco_erros_de_tamanho() {
        let mut saida = [0.0f32; 32];
        assert!(desquantizar_bloco(TipoBloco::Q4_0, &[0u8; 17], &mut saida).is_err());
        assert!(desquantizar_bloco(TipoBloco::Q4_0, &[0u8; 18], &mut saida[..31]).is_err());
        assert!(desquantizar_bloco(TipoBloco::F32, &[0u8; 3], &mut saida).is_err());
    }

    #[test]
    fn matriz_nova_erros() {
        assert!(matches!(
            MatrizBlocos::nova(TipoBloco::Q4_0, 1, 33, vec![0u8; 18]),
            Err(ErroBlocos::Colunas { .. })
        ));
        assert!(matches!(
            MatrizBlocos::nova(TipoBloco::Q4_0, 2, 32, vec![0u8; 18]),
            Err(ErroBlocos::Dados { .. })
        ));
    }

    #[test]
    fn matriz_acessores() {
        let m = MatrizBlocos::nova(TipoBloco::Q4_0, 2, 32, vec![0u8; 36]).unwrap();
        assert_eq!(m.tipo(), TipoBloco::Q4_0);
        assert_eq!(m.linhas(), 2);
        assert_eq!(m.colunas(), 32);
        assert_eq!(m.bytes(), 36);
    }

    #[test]
    fn linha_fora_e_saida_errada() {
        let m = MatrizBlocos::nova(TipoBloco::Q4_0, 1, 32, vec![0u8; 18]).unwrap();
        let mut saida = [0.0f32; 32];
        assert!(matches!(
            m.linha(1, &mut saida),
            Err(ErroBlocos::Linha { .. })
        ));
        assert!(matches!(
            m.linha(0, &mut saida[..31]),
            Err(ErroBlocos::Entrada { .. })
        ));
    }

    #[test]
    fn matvec_igual_desquantizada_vezes_x_iq4_xs() {
        let mut dados = bytes_pseudo_aleatorios(3 * 136, 44);
        for b in 0..3 {
            dados[b * 136..b * 136 + 2].copy_from_slice(&0x2C00u16.to_le_bytes());
        }
        let m = MatrizBlocos::nova(TipoBloco::Iq4Xs, 3, 256, dados).unwrap();
        let x: Vec<f32> = (0..256).map(|i| (i as f32 * 0.25) - 32.0).collect();
        let esperado: Vec<f32> = m
            .desquantizada()
            .unwrap()
            .chunks(256)
            .map(|linha| {
                let mut soma = 0.0f32;
                for c in 0..256 {
                    soma += linha[c] * x[c];
                }
                soma
            })
            .collect();
        assert_eq!(bits(&m.matvec(&x).unwrap()), bits(&esperado));
    }

    #[test]
    fn matvec_igual_desquantizada_vezes_x_q5_0() {
        let mut dados = bytes_pseudo_aleatorios(3 * 22, 55);
        for b in 0..3 {
            dados[b * 22..b * 22 + 2].copy_from_slice(&0x2C00u16.to_le_bytes());
        }
        let m = MatrizBlocos::nova(TipoBloco::Q5_0, 3, 32, dados).unwrap();
        let x: Vec<f32> = (0..32).map(|i| (i as f32 * 0.5) - 8.0).collect();
        let esperado: Vec<f32> = m
            .desquantizada()
            .unwrap()
            .chunks(32)
            .map(|linha| {
                let mut soma = 0.0f32;
                for c in 0..32 {
                    soma += linha[c] * x[c];
                }
                soma
            })
            .collect();
        assert_eq!(bits(&m.matvec(&x).unwrap()), bits(&esperado));
    }

    #[test]
    fn matmat_igual_matvec_por_x() {
        let mut dados = bytes_pseudo_aleatorios(3 * 22, 66);
        for b in 0..3 {
            dados[b * 22..b * 22 + 2].copy_from_slice(&0x2C00u16.to_le_bytes());
        }
        let m = MatrizBlocos::nova(TipoBloco::Q5_0, 3, 32, dados).unwrap();
        let x1: Vec<f32> = (0..32).map(|i| i as f32 * 0.5).collect();
        let x2: Vec<f32> = (0..32).map(|i| (i as f32 * 0.25) - 4.0).collect();
        let x3: Vec<f32> = (0..32).map(|i| 1.0 - i as f32 * 0.125).collect();
        let lote = [&x1[..], &x2[..], &x3[..]];
        let obtido = m.matmat(&lote).unwrap();
        assert_eq!(obtido.len(), 3);
        for (k, x) in lote.iter().enumerate() {
            assert_eq!(bits(&obtido[k]), bits(&m.matvec(x).unwrap()));
        }
    }

    #[test]
    fn matmat_lote_vazio_e_x_errado() {
        let m = MatrizBlocos::nova(TipoBloco::Q4_0, 2, 32, vec![0u8; 36]).unwrap();
        assert_eq!(m.matmat(&[]).unwrap(), Vec::<Vec<f32>>::new());
        let x_curto: Vec<f32> = vec![1.0; 31];
        assert!(m.matmat(&[&x_curto[..]]).is_err());
        assert!(m.matvec(&x_curto).is_err());
    }
}
