//! Tarefa 7, primeira parte: matrizes em Q4_K e a passada da miniatura do gabarito com os
//! pesos que o motor realmente vê (quantizados e desquantizados), conferida contra o f32.

use std::ops::Range;

#[derive(Clone, Debug)]
pub struct MatrizQ4k {
    linhas: usize,
    colunas: usize,
    bytes: Vec<u8>,
}

impl MatrizQ4k {
    pub fn de_f32(m: &[f32], linhas: usize, colunas: usize) -> Result<Self, ErroPassada> {
        // Sem multiplicação que estoure: linhas × colunas tem de caber e bater com m.
        let esperado = linhas.saturating_mul(colunas);
        if m.len() != esperado {
            return Err(ErroPassada::Tamanho {
                esperado,
                recebido: m.len(),
            });
        }
        if !colunas.is_multiple_of(256) {
            return Err(ErroPassada::ColunasNaoMultiplo(colunas));
        }
        let mut bytes = Vec::with_capacity(linhas * (colunas / 256) * 144);
        for linha in 0..linhas {
            let fatia = &m[linha * colunas..(linha + 1) * colunas];
            bytes.extend_from_slice(&crate::quant::quantizar_q4k(fatia)?);
        }
        Ok(Self {
            linhas,
            colunas,
            bytes,
        })
    }

    pub fn linhas(&self) -> usize {
        self.linhas
    }

    pub fn colunas(&self) -> usize {
        self.colunas
    }

    /// Desquantiza só a linha `i` (por exemplo, o embedding de um token).
    pub fn linha(&self, i: usize) -> Result<Vec<f32>, ErroPassada> {
        if i >= self.linhas {
            return Err(ErroPassada::Tamanho {
                esperado: self.linhas,
                recebido: i,
            });
        }
        let por_linha = (self.colunas / 256) * 144;
        let mut saida = vec![0.0f32; self.colunas];
        crate::quant::desquantizar(
            crate::quant::TipoQuant::Q4K,
            &self.bytes[i * por_linha..(i + 1) * por_linha],
            &mut saida,
        )?;
        Ok(saida)
    }

    pub fn desquantizada(&self) -> Result<Vec<f32>, ErroPassada> {
        let mut saida = vec![0.0f32; self.linhas * self.colunas];
        for linha in 0..self.linhas {
            let inicio = linha * (self.colunas / 256) * 144;
            let fim = inicio + (self.colunas / 256) * 144;
            let destino = &mut saida[linha * self.colunas..(linha + 1) * self.colunas];
            crate::quant::desquantizar(
                crate::quant::TipoQuant::Q4K,
                &self.bytes[inicio..fim],
                destino,
            )?;
        }
        Ok(saida)
    }

    pub fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPassada> {
        if x.len() != self.colunas {
            return Err(ErroPassada::Tamanho {
                esperado: self.colunas,
                recebido: x.len(),
            });
        }
        let ativ = crate::quant::quantizar_q8k(x)?;
        let tamanho_linha = (self.colunas / 256) * 144;
        let mut saida = Vec::with_capacity(self.linhas);
        for linha in 0..self.linhas {
            let pesos = &self.bytes[linha * tamanho_linha..(linha + 1) * tamanho_linha];
            saida.push(crate::produto::produto_q4k_q8k(pesos, &ativ)?);
        }
        Ok(saida)
    }

    /// Multiplica a matriz por vários vetores, lendo cada linha de pesos uma vez só.
    ///
    /// O resultado de cada vetor é idêntico, bit a bit, ao de `matvec` com aquele vetor:
    /// muda só a ordem de leitura (linha por linha, todos os vetores juntos), o que poupa
    /// leitura de memória quando vários tokens passam pela mesma camada.
    pub fn matmat(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada> {
        self.matmat_linhas(xs, 0..self.linhas)
    }

    /// `matmat` só com as linhas de `linhas`, que têm de existir.
    pub(crate) fn matmat_linhas(
        &self,
        xs: &[&[f32]],
        linhas: Range<usize>,
    ) -> Result<Vec<Vec<f32>>, ErroPassada> {
        let mut ativs = Vec::with_capacity(xs.len());
        for x in xs {
            if x.len() != self.colunas {
                return Err(ErroPassada::Tamanho {
                    esperado: self.colunas,
                    recebido: x.len(),
                });
            }
            ativs.push(crate::quant::quantizar_q8k(x)?);
        }
        let tamanho_linha = (self.colunas / 256) * 144;
        let mut saidas: Vec<Vec<f32>> = (0..xs.len())
            .map(|_| Vec::with_capacity(linhas.len()))
            .collect();
        for linha in linhas {
            let pesos = &self.bytes[linha * tamanho_linha..(linha + 1) * tamanho_linha];
            for (saida, ativ) in saidas.iter_mut().zip(&ativs) {
                saida.push(crate::produto::produto_q4k_q8k(pesos, ativ)?);
            }
        }
        Ok(saidas)
    }
}

#[derive(Debug)]
pub enum ErroPassada {
    Tamanho {
        esperado: usize,
        recebido: usize,
    },
    ColunasNaoMultiplo(usize),
    Quant(crate::quant::ErroQuant),
    Produto(crate::produto::ErroProduto),
    Blocos(crate::blocos::ErroBlocos),
    /// A placa de vídeo falhou no meio de um estado que mora nela.
    Placa(String),
    /// Pesos de outro formato (LookAtMyQuant) que não puderam ser lidos.
    Formato(String),
}

impl std::fmt::Display for ErroPassada {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tamanho { esperado, recebido } => write!(
                f,
                "tamanho inesperado: esperado {esperado} elementos, recebido {recebido}"
            ),
            Self::ColunasNaoMultiplo(colunas) => {
                write!(f, "número de colunas {colunas} não é múltiplo de 256")
            }
            Self::Quant(e) => write!(f, "erro de quantização: {e}"),
            Self::Produto(e) => write!(f, "erro de produto: {e}"),
            Self::Blocos(e) => write!(f, "erro de bloco: {e}"),
            Self::Placa(e) => write!(f, "placa de vídeo: {e}"),
            Self::Formato(e) => write!(f, "formato de pesos: {e}"),
        }
    }
}

impl std::error::Error for ErroPassada {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Quant(e) => Some(e),
            Self::Produto(e) => Some(e),
            Self::Blocos(e) => Some(e),
            _ => None,
        }
    }
}

impl From<crate::quant::ErroQuant> for ErroPassada {
    fn from(e: crate::quant::ErroQuant) -> Self {
        Self::Quant(e)
    }
}

impl From<crate::blocos::ErroBlocos> for ErroPassada {
    fn from(e: crate::blocos::ErroBlocos) -> Self {
        Self::Blocos(e)
    }
}

impl From<crate::produto::ErroProduto> for ErroPassada {
    fn from(e: crate::produto::ErroProduto) -> Self {
        Self::Produto(e)
    }
}

// peça solta: os testes medem o ruído dos 4 bits
pub fn ida_e_volta_q4k(m: &mut [f32], colunas: usize) -> Result<bool, ErroPassada> {
    if colunas == 0 || !colunas.is_multiple_of(256) || !m.len().is_multiple_of(colunas) {
        return Ok(false);
    }
    let matriz = MatrizQ4k::de_f32(m, m.len() / colunas, colunas)?;
    let desquantizada = matriz.desquantizada()?;
    m.copy_from_slice(&desquantizada);
    Ok(true)
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_gabarito::miniatura::{passo, ConfigMini, Estado, Modelo};
    use zylos_gabarito::operacoes::matvec;

    fn config_256() -> ConfigMini {
        ConfigMini {
            dim: 256,
            hc: 2,
            posto_hc: 8,
            vocab: 64,
            camadas: 4,
            camada_ple: None,
            dim_ple: 8,
            especialistas: 4,
            top_k: 2,
            interno: 256,
        }
    }

    fn quantizar_modelo(m: &mut Modelo) -> usize {
        let mut trocadas = 0usize;
        let dim = m.config.dim;
        let interno = m.config.interno;
        if ida_e_volta_q4k(&mut m.embed, dim).unwrap_or(false) {
            trocadas += 1;
        }
        if ida_e_volta_q4k(&mut m.lm_head, dim).unwrap_or(false) {
            trocadas += 1;
        }
        for camada in &mut m.camadas {
            if ida_e_volta_q4k(&mut camada.moe.roteador, dim).unwrap_or(false) {
                trocadas += 1;
            }
            for esp in &mut camada.moe.especialistas {
                if ida_e_volta_q4k(&mut esp.porta, dim).unwrap_or(false) {
                    trocadas += 1;
                }
                if ida_e_volta_q4k(&mut esp.cima, dim).unwrap_or(false) {
                    trocadas += 1;
                }
                if ida_e_volta_q4k(&mut esp.baixo, interno).unwrap_or(false) {
                    trocadas += 1;
                }
            }
            if ida_e_volta_q4k(&mut camada.moe.compartilhado.porta, dim).unwrap_or(false) {
                trocadas += 1;
            }
            if ida_e_volta_q4k(&mut camada.moe.compartilhado.cima, dim).unwrap_or(false) {
                trocadas += 1;
            }
            if ida_e_volta_q4k(&mut camada.moe.compartilhado.baixo, interno).unwrap_or(false) {
                trocadas += 1;
            }
            match &mut camada.mistura {
                zylos_gabarito::miniatura::Mistura::Gdn(p) => {
                    if ida_e_volta_q4k(&mut p.w_qkv, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                    if ida_e_volta_q4k(&mut p.w_z, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                    if ida_e_volta_q4k(&mut p.w_a, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                    if ida_e_volta_q4k(&mut p.w_b, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                }
                zylos_gabarito::miniatura::Mistura::Atencao(p, _) => {
                    if ida_e_volta_q4k(&mut p.w_q, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                    if ida_e_volta_q4k(&mut p.w_k, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                    if ida_e_volta_q4k(&mut p.w_v, dim).unwrap_or(false) {
                        trocadas += 1;
                    }
                }
            }
        }
        trocadas
    }

    fn lcg(semente: &mut u64) -> f32 {
        *semente = semente
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let v = (*semente >> 33) as u32;
        (v % 2000) as f32 / 1000.0 - 1.0
    }

    #[test]
    fn matvec_q4k_perto_do_gabarito() {
        let mut semente = 0x1234_5678_9abc_def0u64;
        let mut m = Vec::with_capacity(8 * 512);
        for _ in 0..8 * 512 {
            m.push(lcg(&mut semente));
        }
        let mut x = Vec::with_capacity(512);
        for _ in 0..512 {
            x.push(lcg(&mut semente));
        }
        let matriz = MatrizQ4k::de_f32(&m, 8, 512).unwrap();
        let desquantizada = matriz.desquantizada().unwrap();
        let esperado = matvec(&desquantizada, 8, 512, &x);
        let obtido = matriz.matvec(&x).unwrap();
        let norma = esperado.iter().map(|v| v * v).sum::<f32>().sqrt();
        let erro = obtido
            .iter()
            .zip(esperado.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(
            erro <= 0.02 * norma,
            "erro máximo {erro} acima de 2% da norma {norma}"
        );
    }

    #[test]
    fn de_f32_recusa_colunas_e_tamanho() {
        let m = vec![0.0f32; 100];
        assert!(matches!(
            MatrizQ4k::de_f32(&m, 1, 100),
            Err(ErroPassada::ColunasNaoMultiplo(100))
        ));
        let m = vec![0.0f32; 512];
        assert!(matches!(
            MatrizQ4k::de_f32(&m, 2, 512),
            Err(ErroPassada::Tamanho { .. })
        ));
    }

    fn norma(v: &[f32]) -> f32 {
        v.iter().map(|x| x * x).sum::<f32>().sqrt()
    }

    #[test]
    fn ida_e_volta_erra_pouco_por_matriz() {
        let mut s = 7u64;
        let original: Vec<f32> = (0..256 * 64)
            .map(|_| {
                s = s
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((s >> 40) as f32 / 16777216.0) * 2.0 - 1.0
            })
            .collect();
        let mut m = original.clone();
        assert!(ida_e_volta_q4k(&mut m, 256).unwrap());
        let diferenca: Vec<f32> = m.iter().zip(&original).map(|(a, b)| a - b).collect();
        let relativo = norma(&diferenca) / norma(&original);
        // Uniforme em [-1, 1] com 16 níveis por sub-bloco: ~6%.
        assert!(relativo <= 0.08, "erro relativo {relativo}");
        let mut intacta = vec![1.0f32; 100];
        assert!(!ida_e_volta_q4k(&mut intacta, 100).unwrap());
        assert!(intacta.iter().all(|&v| v == 1.0));
    }

    /// Na miniatura com pesos aleatórios, o estado do GDN é caótico a partir do 2º token:
    /// o ruído de 4 bits cresce e a comparação com o f32 só faz sentido no 1º token. A
    /// conferência fina do motor (tarefa 7b) é contra esta mesma miniatura já em 4 bits.
    #[test]
    fn passada_4_bits_contra_gabarito() {
        let cfg = config_256();
        let modelo_f32 = Modelo::aleatorio(&cfg, 7);
        let mut modelo_q = Modelo::aleatorio(&cfg, 7);
        let trocadas = quantizar_modelo(&mut modelo_q);
        assert!(trocadas >= 30, "trocadas = {trocadas}");
        let mut estado_f32 = Estado::novo(&modelo_f32);
        let mut estado_q = Estado::novo(&modelo_q);
        for (posicao, token) in [3usize, 17, 5, 40].into_iter().enumerate() {
            let a = passo(&modelo_f32, &mut estado_f32, token, posicao, None);
            let b = passo(&modelo_q, &mut estado_q, token, posicao, None);
            assert!(b.logits.iter().all(|v| v.is_finite()));
            assert!(b.marcas.iter().flatten().all(|v| v.is_finite()));
            if posicao == 0 {
                let cosseno = a
                    .logits
                    .iter()
                    .zip(&b.logits)
                    .map(|(x, y)| x * y)
                    .sum::<f32>()
                    / (norma(&a.logits) * norma(&b.logits));
                assert!(cosseno >= 0.9, "cosseno dos logits {cosseno}");
                for (i, (x, y)) in a.marcas.iter().zip(&b.marcas).enumerate() {
                    let diferenca: Vec<f32> = x.iter().zip(y).map(|(p, q)| p - q).collect();
                    let relativo = norma(&diferenca) / (norma(x) + 1e-6);
                    assert!(relativo <= 0.4, "marca {i}: desvio relativo {relativo}");
                }
            }
        }
    }

    #[test]
    fn alarme_pega_erro_de_verdade() {
        let cfg = config_256();
        let mut certo = Modelo::aleatorio(&cfg, 7);
        quantizar_modelo(&mut certo);
        let mut errado = Modelo::aleatorio(&cfg, 7);
        quantizar_modelo(&mut errado);
        errado.camadas[2].moe.compartilhado.porta[0] += 5.0;
        let mut estado_certo = Estado::novo(&certo);
        let mut estado_errado = Estado::novo(&errado);
        let a = passo(&certo, &mut estado_certo, 3, 0, None);
        let b = passo(&errado, &mut estado_errado, 3, 0, None);
        let (indice, _) =
            zylos_gabarito::miniatura::primeira_divergencia(&a.marcas, &b.marcas, 1e-6)
                .expect("esperava divergência");
        // Marca 5 = depois do MoE da camada 2.
        assert_eq!(indice, 5);
    }
}
