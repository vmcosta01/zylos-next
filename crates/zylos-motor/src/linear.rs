//! Projeções lineares do motor: pesos em `f32`, em Q4K ou no bloco do GGUF.

use std::ops::Range;

use crate::blocos::MatrizBlocos;
use crate::paralelo;
use crate::passada::{ErroPassada, MatrizQ4k};

/// Menor pedaço de matriz que compensa mandar para outra linha de execução, em pesos.
const PESOS_POR_PARTE: usize = 32 * 1024;

/// Pedaços por linha de execução numa matriz dividida: um núcleo lento, ou ocupado com outro
/// programa, fica com menos pedaços em vez de atrasar todos.
const PEDACOS_POR_TAREFA: usize = 4;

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
    /// Pesos em trellis do LookAtMyQuant, com a rotação de entrada embutida.
    Trellis(crate::lamq::LinearTrellis),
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

    // peça solta: os testes montam matrizes pequenas em 4 bits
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
            Self::Trellis(m) => m.linhas(),
        }
    }

    /// Número de colunas (dimensão de entrada).
    pub fn colunas(&self) -> usize {
        match self {
            Self::F32 { colunas, .. } => *colunas,
            Self::Q4k(m) => m.colunas(),
            Self::Blocos(m) => m.colunas(),
            Self::Trellis(m) => m.colunas(),
        }
    }

    // peça solta: os testes conferem o formato escolhido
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
            Self::Trellis(m) => Ok(m.linha(i)),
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
            Self::Trellis(m) => Ok(m.matmat_linhas(&[x], 0..m.linhas()).swap_remove(0)),
        }
    }

    /// Multiplica a matriz por vários vetores, lendo cada linha de pesos uma vez só.
    ///
    /// Cada resultado é idêntico, bit a bit, ao de `matvec` com o mesmo vetor.
    pub fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada> {
        self.matmat_linhas(xs, 0..self.linhas())
    }

    /// `matmat` com até `tarefas` linhas de execução, com o mesmo resultado, bit a bit.
    ///
    /// Com muitos vetores, cada linha de execução fica com alguns. Com menos vetores que
    /// linhas de execução (na escrita é 1), uma matriz grande é dividida pelas linhas dela.
    pub fn matmat_com(&self, xs: &[&[f32]], tarefas: usize) -> Result<Vec<Vec<f32>>, ErroPassada> {
        let na_placa = matches!(self, Self::Blocos(m) if crate::acelerador::na_placa(m));
        // A placa faz a matriz inteira de uma vez.
        if na_placa {
            return self.matmat(xs);
        }
        if xs.len() >= tarefas || self.linhas() * self.colunas() < 2 * PESOS_POR_PARTE {
            return paralelo::em_partes(xs, tarefas, |xs| self.matmat(xs));
        }
        Ok(varias(&[(self, xs)], tarefas)?.swap_remove(0))
    }

    /// `matvec` com até `tarefas` linhas de execução, com o mesmo resultado, bit a bit.
    pub fn matvec_com(&self, x: &[f32], tarefas: usize) -> Result<Vec<f32>, ErroPassada> {
        Ok(self.matmat_com(&[x], tarefas)?.swap_remove(0))
    }

    fn matmat_linhas(
        &self,
        xs: &[&[f32]],
        linhas: Range<usize>,
    ) -> Result<Vec<Vec<f32>>, ErroPassada> {
        for x in xs {
            if x.len() != self.colunas() {
                return Err(ErroPassada::Tamanho {
                    esperado: self.colunas(),
                    recebido: x.len(),
                });
            }
        }
        match self {
            Self::F32 { colunas, pesos, .. } => {
                let mut saidas: Vec<Vec<f32>> = (0..xs.len())
                    .map(|_| Vec::with_capacity(linhas.len()))
                    .collect();
                for linha in linhas {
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
            Self::Q4k(m) => m.matmat_linhas(xs, linhas),
            Self::Blocos(m) => Ok(m.matmat_linhas(xs, linhas)?),
            Self::Trellis(m) => Ok(m.matmat_linhas(xs, linhas)),
        }
    }
}

/// Várias contas `matmat` independentes ao mesmo tempo, com até `tarefas` linhas de
/// execução. A saída `i` é idêntica, bit a bit, à de `matmat` com o par `i`.
///
/// Cada matriz é cortada pelas linhas dela em pedaços de tamanho parecido, e as linhas de
/// execução pegam o próximo pedaço livre, de qualquer matriz.
pub fn varias(
    contas: &[(&Linear, &[&[f32]])],
    tarefas: usize,
) -> Result<Vec<Vec<Vec<f32>>>, ErroPassada> {
    // Todas na placa: uma ida e volta só para todas.
    if contas.len() > 1 {
        let blocos: Option<Vec<_>> = contas
            .iter()
            .map(|(m, xs)| match m {
                Linear::Blocos(b) => Some((b, *xs as &[&[f32]])),
                _ => None,
            })
            .collect();
        if let Some(juntas) = blocos.and_then(|b| crate::acelerador::tentar_juntas(&b)) {
            return Ok(juntas);
        }
    }
    let peso = |(m, xs): &(&Linear, &[&[f32]])| m.linhas() * m.colunas() * xs.len();
    let total: usize = contas.iter().map(peso).sum();
    let alvo = (total / (tarefas.max(1) * PEDACOS_POR_TAREFA)).max(PESOS_POR_PARTE);
    let mut pedacos: Vec<(usize, Range<usize>)> = Vec::new();
    for (i, conta) in contas.iter().enumerate() {
        let linhas = conta.0.linhas();
        // A placa faz a matriz inteira de uma vez.
        let inteira = matches!(conta.0, Linear::Blocos(m) if crate::acelerador::na_placa(m));
        let partes = if inteira {
            1
        } else {
            peso(conta).div_ceil(alvo).max(1)
        };
        let passo = linhas.div_ceil(partes).max(1);
        for inicio in (0..linhas).step_by(passo) {
            pedacos.push((i, inicio..(inicio + passo).min(linhas)));
        }
    }
    let feitos = paralelo::por_indice(pedacos.len(), tarefas, |j| {
        let (i, linhas) = &pedacos[j];
        let (matriz, xs) = contas[*i];
        matriz.matmat_linhas(xs, linhas.clone())
    })?;
    let mut saidas: Vec<Vec<Vec<f32>>> = contas
        .iter()
        .map(|(m, xs)| vec![Vec::with_capacity(m.linhas()); xs.len()])
        .collect();
    for ((i, _), feito) in pedacos.iter().zip(&feitos) {
        for (saida, parte) in saidas[*i].iter_mut().zip(feito) {
            saida.extend_from_slice(parte);
        }
    }
    Ok(saidas)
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

    /// 1.500 linhas × 256 colunas dão para 2 partes; os vetores são menos que as tarefas.
    #[test]
    fn matriz_dividida_pelas_linhas_da_o_mesmo_que_inteira() {
        let mut semente = 11u64;
        let (linhas, colunas) = (1500, 256);
        let pesos: Vec<f32> = (0..linhas * colunas).map(|_| lcg(&mut semente)).collect();
        let bytes: Vec<u8> = pesos.iter().flat_map(|p| p.to_le_bytes()).collect();
        let blocos = MatrizBlocos::nova(TipoBloco::F32, linhas, colunas, bytes).unwrap();
        let xs: Vec<Vec<f32>> = (0..2)
            .map(|_| (0..colunas).map(|_| lcg(&mut semente)).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        let bits = |saidas: Vec<Vec<f32>>| -> Vec<Vec<u32>> {
            let em_bits = |v: &Vec<f32>| v.iter().map(|x| x.to_bits()).collect();
            saidas.iter().map(em_bits).collect()
        };
        for l in [
            Linear::f32(&pesos, linhas, colunas).unwrap(),
            Linear::quantizando(&pesos, linhas, colunas).unwrap(),
            Linear::Blocos(blocos),
        ] {
            for quantos in [0, 1, 2] {
                let esperado = bits(l.matmat(&refs[..quantos]).unwrap());
                for tarefas in [0, 1, 2, 3, 8] {
                    let dividida = l.matmat_com(&refs[..quantos], tarefas).unwrap();
                    assert_eq!(
                        bits(dividida),
                        esperado,
                        "{quantos} vetores, {tarefas} tarefas"
                    );
                }
            }
            assert!(l.matmat_com(&[&xs[0][1..]], 8).is_err());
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
