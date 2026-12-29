//! Projeções lineares do motor: pesos em `f32`, em Q4K ou no bloco do GGUF.

use crate::blocos::MatrizBlocos;
use crate::passada::{ErroPassada, MatrizQ4k};

/// Uma projeção linear: pesos em `f32` ou quantizados em Q4K.
#[derive(Clone, Debug)]
pub enum Linear {
    /// Pesos em `f32`, em ordem linha por linha.
    F32 {
        /// Número de linhas (dimensão de saída).
        linhas: usize,
        /// Número de colunas (dimensão de entrada).
        colunas: usize,
        /// Pesos em ordem linha por linha.
        pesos: Vec<f32>,
    },
    /// Pesos quantizados em Q4K.
    Q4k(MatrizQ4k),
    /// Pesos no formato de bloco em que vieram do GGUF (IQ4_XS, Q6_K, Q8_0...).
    Blocos(MatrizBlocos),
}

impl Linear {
    /// Cria uma projeção em `f32`, conferindo o tamanho dos pesos.
    pub fn f32(pesos: &[f32], linhas: usize, colunas: usize) -> Result<Self, ErroPassada> {
        let esperado = linhas * colunas;
        if pesos.len() != esperado {
            return Err(ErroPassada::Tamanho {
                esperado,
                recebido: pesos.len(),
            });
        }
        Ok(Self::F32 {
            linhas,
            colunas,
            pesos: pesos.to_vec(),
        })
    }

    /// Cria uma projeção quantizada em Q4K quando as colunas são múltiplas de 256;
    /// caso contrário, guarda os pesos em `f32`.
    pub fn quantizando(pesos: &[f32], linhas: usize, colunas: usize) -> Result<Self, ErroPassada> {
        if colunas.is_multiple_of(256) {
            Ok(Self::Q4k(MatrizQ4k::de_f32(pesos, linhas, colunas)?))
        } else {
            Self::f32(pesos, linhas, colunas)
        }
    }

    /// Número de linhas (dimensão de saída).
    pub fn linhas(&self) -> usize {
        match self {
            Self::F32 { linhas, .. } => *linhas,
            Self::Q4k(m) => m.linhas(),
            Self::Blocos(m) => m.linhas(),
        }
    }

    /// Número de colunas (dimensão de entrada).
    pub fn colunas(&self) -> usize {
        match self {
            Self::F32 { colunas, .. } => *colunas,
            Self::Q4k(m) => m.colunas(),
            Self::Blocos(m) => m.colunas(),
        }
    }

    /// `true` quando os pesos estão quantizados em Q4K.
    pub fn eh_q4k(&self) -> bool {
        matches!(self, Self::Q4k(_))
    }

    /// Linha `i` dos pesos em `f32` (para tabelas de embedding).
    pub fn linha(&self, i: usize) -> Result<Vec<f32>, ErroPassada> {
        if i >= self.linhas() {
            return Err(ErroPassada::Tamanho {
                esperado: self.linhas(),
                recebido: i,
            });
        }
        match self {
            Self::F32 { colunas, pesos, .. } => Ok(pesos[i * colunas..(i + 1) * colunas].to_vec()),
            Self::Q4k(m) => m.linha(i),
            Self::Blocos(m) => {
                let mut saida = vec![0.0f32; m.colunas()];
                m.linha(i, &mut saida)?;
                Ok(saida)
            }
        }
    }

    /// Multiplica a matriz pelos pesos de entrada `x`.
    pub fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPassada> {
        if x.len() != self.colunas() {
            return Err(ErroPassada::Tamanho {
                esperado: self.colunas(),
                recebido: x.len(),
            });
        }
        match self {
            Self::F32 {
                linhas,
                colunas,
                pesos,
            } => {
                let mut saida = Vec::with_capacity(*linhas);
                for linha in 0..*linhas {
                    let base = linha * colunas;
                    let mut acc = 0.0f32;
                    for (j, &xj) in x.iter().enumerate() {
                        acc += pesos[base + j] * xj;
                    }
                    saida.push(acc);
                }
                Ok(saida)
            }
            Self::Q4k(m) => m.matvec(x),
            Self::Blocos(m) => Ok(m.matvec(x)?),
        }
    }

    /// Multiplica a matriz por vários vetores, lendo cada linha de pesos uma vez só.
    ///
    /// Cada resultado é idêntico, bit a bit, ao de `matvec` com o mesmo vetor.
    pub fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada> {
        for x in xs {
            if x.len() != self.colunas() {
                return Err(ErroPassada::Tamanho {
                    esperado: self.colunas(),
                    recebido: x.len(),
                });
            }
        }
        match self {
            Self::F32 {
                linhas,
                colunas,
                pesos,
            } => {
                let mut saidas: Vec<Vec<f32>> =
                    (0..xs.len()).map(|_| Vec::with_capacity(*linhas)).collect();
                for linha in 0..*linhas {
                    let fila = &pesos[linha * colunas..(linha + 1) * colunas];
                    for (saida, x) in saidas.iter_mut().zip(xs) {
                        let mut acc = 0.0f32;
                        for (&w, &xj) in fila.iter().zip(x.iter()) {
                            acc += w * xj;
                        }
                        saida.push(acc);
                    }
                }
                Ok(saidas)
            }
            Self::Q4k(m) => m.matmat(xs),
            Self::Blocos(m) => Ok(m.matmat(xs)?),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::blocos::TipoBloco;

    #[test]
    fn matmat_igual_a_matvec_bit_a_bit_em_f32_e_q4k() {
        let mut semente = 7u64;
        let (linhas, colunas) = (5, 512);
        let pesos: Vec<f32> = (0..linhas * colunas).map(|_| lcg(&mut semente)).collect();
        let xs: Vec<Vec<f32>> = (0..4)
            .map(|_| (0..colunas).map(|_| lcg(&mut semente)).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(|x| x.as_slice()).collect();
        for l in [
            Linear::f32(&pesos, linhas, colunas).unwrap(),
            Linear::quantizando(&pesos, linhas, colunas).unwrap(),
        ] {
            let lote = l.matmat(&refs).unwrap();
            assert_eq!(lote.len(), 4);
            for (x, y) in xs.iter().zip(&lote) {
                let um = l.matvec(x).unwrap();
                let bits_um: Vec<u32> = um.iter().map(|v| v.to_bits()).collect();
                let bits_lote: Vec<u32> = y.iter().map(|v| v.to_bits()).collect();
                assert_eq!(bits_um, bits_lote);
            }
            assert!(l.matmat(&[]).unwrap().is_empty());
            let curto = vec![0.0f32; colunas - 1];
            assert!(l.matmat(&[&xs[0], &curto]).is_err());
        }
    }

    #[test]
    fn blocos_do_gguf_passam_pela_linear_igual_a_matriz() {
        // 2 linhas × 32 colunas em Q8_0: d = 0.5 (f16 0x3800) e q = i - 16.
        let mut dados = Vec::new();
        for linha in 0..2u8 {
            dados.extend_from_slice(&0x3800u16.to_le_bytes());
            dados.extend((0..32u8).map(|i| (i as i8 - 16 + linha as i8) as u8));
        }
        let m = MatrizBlocos::nova(TipoBloco::Q8_0, 2, 32, dados).unwrap();
        let l = Linear::Blocos(m.clone());
        assert_eq!((l.linhas(), l.colunas()), (2, 32));
        let x: Vec<f32> = (0..32).map(|i| i as f32 * 0.125).collect();
        assert_eq!(l.matvec(&x).unwrap(), m.matvec(&x).unwrap());
        assert_eq!(l.matmat(&[&x]).unwrap(), m.matmat(&[&x]).unwrap());
        assert!(matches!(
            l.matvec(&x[..31]),
            Err(ErroPassada::Tamanho { .. })
        ));
        let tudo = m.desquantizada().unwrap();
        assert_eq!(l.linha(1).unwrap(), tudo[32..64].to_vec());
        assert!(l.linha(2).is_err());
        // Q4K e F32: a linha é a mesma da matriz inteira.
        let pesos: Vec<f32> = (0..512).map(|i| (i as f32 * 0.37).sin()).collect();
        let q = Linear::quantizando(&pesos, 2, 256).unwrap();
        let Linear::Q4k(mq) = &q else { unreachable!() };
        assert_eq!(
            q.linha(1).unwrap(),
            mq.desquantizada().unwrap()[256..].to_vec()
        );
        let f = Linear::f32(&pesos, 2, 256).unwrap();
        assert_eq!(f.linha(0).unwrap(), pesos[..256].to_vec());
    }

    /// LCG determinístico para os testes.
    fn lcg(estado: &mut u64) -> f32 {
        *estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bits = (*estado >> 33) as u32;
        (bits as f32 / 4294967296.0) * 2.0 - 1.0
    }

    #[test]
    fn f32_igual_ao_matvec_do_gabarito() {
        let mut estado = 0x1234_5678_9abc_def0u64;
        let (linhas, colunas) = (8usize, 16usize);
        let pesos: Vec<f32> = (0..linhas * colunas).map(|_| lcg(&mut estado)).collect();
        let x: Vec<f32> = (0..colunas).map(|_| lcg(&mut estado)).collect();
        let linear = Linear::f32(&pesos, linhas, colunas).unwrap();
        let esperado = zylos_gabarito::operacoes::matvec(&pesos, linhas, colunas, &x);
        let obtido = linear.matvec(&x).unwrap();
        assert_eq!(obtido.len(), esperado.len());
        for (a, b) in obtido.iter().zip(esperado.iter()) {
            assert!((a - b).abs() < 1e-6, "{a} != {b}");
        }
    }

    #[test]
    fn quantizando_escolhe_o_tipo_certo() {
        let mut estado = 0xdead_beef_cafe_f00du64;
        let pesos256: Vec<f32> = (0..256).map(|_| lcg(&mut estado)).collect();
        let q = Linear::quantizando(&pesos256, 1, 256).unwrap();
        assert!(q.eh_q4k());
        assert_eq!(q.linhas(), 1);
        assert_eq!(q.colunas(), 256);

        let pesos100: Vec<f32> = (0..100).map(|_| lcg(&mut estado)).collect();
        let f = Linear::quantizando(&pesos100, 1, 100).unwrap();
        assert!(!f.eh_q4k());
        assert_eq!(f.linhas(), 1);
        assert_eq!(f.colunas(), 100);
    }

    #[test]
    fn tamanhos_errados_dao_erro() {
        assert!(Linear::f32(&[1.0, 2.0], 2, 2).is_err());
        assert!(Linear::quantizando(&[1.0, 2.0], 2, 2).is_err());
        let linear = Linear::f32(&[1.0, 2.0, 3.0, 4.0], 2, 2).unwrap();
        assert!(linear.matvec(&[1.0]).is_err());
        assert!(linear.matvec(&[1.0, 2.0, 3.0]).is_err());
    }
}
