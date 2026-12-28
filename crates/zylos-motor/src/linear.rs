//! Projeções lineares do motor: pesos em `f32` ou quantizados em Q4K.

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
        }
    }

    /// Número de colunas (dimensão de entrada).
    pub fn colunas(&self) -> usize {
        match self {
            Self::F32 { colunas, .. } => *colunas,
            Self::Q4k(m) => m.colunas(),
        }
    }

    /// `true` quando os pesos estão quantizados em Q4K.
    pub fn eh_q4k(&self) -> bool {
        matches!(self, Self::Q4k(_))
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
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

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
