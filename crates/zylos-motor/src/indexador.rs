//! Lightning Indexador da atenção QSA do motor.
//!
//! Até `top_k + kpool` posições a atenção é densa; depois, cada bloco de
//! `kpool` chaves recebe uma nota e só os `top_k / kpool` melhores blocos,
//! mais o bloco incompleto do fim, entram na atenção.
#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos: a conta segue a fórmula do gabarito"
)]

use crate::atencao::rope_parcial;
use crate::linear::Linear;
use crate::paginas::Paginas;
use crate::passada::ErroPassada;

/// Pesos do indexador de uma camada QSA.
#[derive(Clone, Debug)]
pub struct PesosIndexadorMotor {
    /// Dimensão do vetor de entrada.
    pub dim: usize,
    /// Número de cabeças do indexador.
    pub cabecas: usize,
    /// Dimensão de cada cabeça do indexador.
    pub dim_cabeca: usize,
    /// Projeção de consulta: `[cabecas * dim_cabeca × dim]`.
    pub q_proj: Linear,
    /// Projeção de chave: `[dim_cabeca × dim]`.
    pub k_proj: Linear,
    /// Pesos da RMSNorm das consultas.
    pub q_norm: Vec<f32>,
    /// Pesos da RMSNorm das chaves.
    pub k_norm: Vec<f32>,
    /// Épsilon da RMSNorm.
    pub eps: f32,
    /// Quantas posições a atenção usa quando já há blocos completos.
    pub top_k: usize,
    /// Quantas chaves formam um bloco.
    pub kpool: usize,
    /// Base da RoPE.
    pub theta: f32,
    /// Fração de `dim_cabeca` que recebe RoPE.
    pub fracao_rope: f32,
}

/// Chaves do indexador guardadas entre tokens.
#[derive(Clone, Debug, Default)]
pub struct CacheIndexadorMotor {
    /// Chave crua (k_proj   x, sem norma nem RoPE) de cada posição, uma linha
    /// de `dim_cabeca` por posição, em páginas divididas entre cópias.
    chaves: Paginas,
    /// Posição de cada chave guardada.
    posicoes: Vec<usize>,
    /// Um vetor por bloco completo, contíguo, `dim_cabeca` por bloco: média
    /// das chaves cruas, RMSNorm(k_norm) e RoPE na posição do primeiro token
    /// do bloco.
    blocos: Vec<f32>,
}

impl CacheIndexadorMotor {
    /// Cria um cache vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Quantas chaves estão guardadas.
    pub fn len(&self) -> usize {
        self.posicoes.len()
    }

    /// Se não há nenhuma chave guardada.
    pub fn is_empty(&self) -> bool {
        self.posicoes.is_empty()
    }

    /// Esvazia o cache.
    pub fn limpar(&mut self) {
        self.chaves.limpar();
        self.posicoes.clear();
        self.blocos.clear();
    }

    /// Volta às `n` primeiras chaves e apaga os blocos que usavam chave
    /// cortada: ficam `n / kpool` blocos.
    pub fn cortar(&mut self, n: usize, kpool: usize) {
        if kpool == 0 {
            return;
        }
        let n = n.min(self.posicoes.len());
        self.blocos.truncate(n / kpool * self.chaves.largura());
        self.chaves.cortar(n);
        self.posicoes.truncate(n);
    }

    /// Chaves cruas guardadas, numa cópia contígua, `dim_cabeca` por posição.
    pub fn chaves(&self) -> Vec<f32> {
        self.chaves.para_vec()
    }

    /// Chaves cruas nas páginas em que estão guardadas, sem copiar.
    pub fn paginas(&self) -> &Paginas {
        &self.chaves
    }

    /// Posição de cada chave guardada.
    pub fn posicoes(&self) -> &[usize] {
        &self.posicoes
    }

    /// Blocos completos, contíguos, `dim_cabeca` por bloco.
    pub fn blocos(&self) -> &[f32] {
        &self.blocos
    }

    /// Monta um cache a partir de partes já prontas, conferindo tamanhos.
    pub fn de_partes(
        chaves: Vec<f32>,
        posicoes: Vec<usize>,
        blocos: Vec<f32>,
        dim_cabeca: usize,
        kpool: usize,
    ) -> Result<Self, ErroPassada> {
        if kpool == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        let esperado_chaves = posicoes.len() * dim_cabeca;
        if chaves.len() != esperado_chaves {
            return Err(ErroPassada::Tamanho {
                esperado: esperado_chaves,
                recebido: chaves.len(),
            });
        }
        let chaves = Paginas::de_vetor(&chaves, posicoes.len())?;
        Self::de_paginas(chaves, posicoes, blocos, kpool)
    }

    /// Monta um cache com as chaves já em páginas (volta do SSD), conferindo tamanhos.
    pub fn de_paginas(
        chaves: Paginas,
        posicoes: Vec<usize>,
        blocos: Vec<f32>,
        kpool: usize,
    ) -> Result<Self, ErroPassada> {
        if kpool == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        if chaves.len() != posicoes.len() {
            return Err(ErroPassada::Tamanho {
                esperado: posicoes.len(),
                recebido: chaves.len(),
            });
        }
        let esperado_blocos = (posicoes.len() / kpool) * chaves.largura();
        if blocos.len() != esperado_blocos {
            return Err(ErroPassada::Tamanho {
                esperado: esperado_blocos,
                recebido: blocos.len(),
            });
        }
        Ok(Self {
            chaves,
            posicoes,
            blocos,
        })
    }
}

/// RMSNorm local: `x * 1/sqrt(media(x²) + eps) * w`.
fn rms_norm(x: &[f32], w: &[f32], eps: f32) -> Vec<f32> {
    let mut soma = 0.0f32;
    for &v in x {
        soma += v * v;
    }
    let inv = 1.0f32 / (soma / x.len() as f32 + eps).sqrt();
    x.iter()
        .zip(w.iter())
        .map(|(&v, &peso)| v * inv * peso)
        .collect()
}

/// Guarda a chave crua da posição e fecha os blocos completos.
pub fn guardar_chave(
    p: &PesosIndexadorMotor,
    cache: &mut CacheIndexadorMotor,
    x: &[f32],
    posicao: usize,
) -> Result<(), ErroPassada> {
    if p.kpool == 0 {
        return Err(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        });
    }
    if x.len() != p.dim {
        return Err(ErroPassada::Tamanho {
            esperado: p.dim,
            recebido: x.len(),
        });
    }
    let kr = p.k_proj.matvec(x)?;
    // Chave do tamanho certo antes de gravar: o cache nunca fica pela metade.
    if p.dim_cabeca == 0 || kr.len() != p.dim_cabeca {
        return Err(ErroPassada::Tamanho {
            esperado: p.dim_cabeca,
            recebido: kr.len(),
        });
    }
    cache.chaves.empurrar(&kr)?;
    cache.posicoes.push(posicao);
    while cache.posicoes.len() >= (cache.blocos.len() / p.dim_cabeca + 1) * p.kpool {
        let inicio = (cache.blocos.len() / p.dim_cabeca) * p.kpool;
        let mut media = vec![0.0f32; p.dim_cabeca];
        for m in 0..p.kpool {
            let chave = cache.chaves.linha(inicio + m);
            for i in 0..p.dim_cabeca {
                media[i] += chave[i];
            }
        }
        let inv = 1.0f32 / p.kpool as f32;
        for v in &mut media {
            *v *= inv;
        }
        let mut bloco = rms_norm(&media, &p.k_norm, p.eps);
        rope_parcial(
            &mut bloco,
            p.dim_cabeca,
            p.fracao_rope,
            p.theta,
            cache.posicoes[inicio],
        );
        cache.blocos.extend_from_slice(&bloco);
    }
    Ok(())
}

/// Devolve as posições do cache (índices, em ordem crescente) que a atenção usa.
pub fn escolher(
    p: &PesosIndexadorMotor,
    cache: &CacheIndexadorMotor,
    x: &[f32],
    posicao: usize,
) -> Result<Vec<usize>, ErroPassada> {
    if x.len() != p.dim {
        return Err(ErroPassada::Tamanho {
            esperado: p.dim,
            recebido: x.len(),
        });
    }
    if p.kpool == 0 {
        return Err(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        });
    }
    let l_causal = cache.len();
    let n_complete = l_causal / p.kpool;
    let n_top_pool = p.top_k / p.kpool;
    if l_causal < p.top_k + p.kpool || n_complete <= n_top_pool {
        return Ok((0..l_causal).collect());
    }
    let mut q_idx = p.q_proj.matvec(x)?;
    for ih in 0..p.cabecas {
        let inicio = ih * p.dim_cabeca;
        let fim = (ih + 1) * p.dim_cabeca;
        let norm = rms_norm(&q_idx[inicio..fim], &p.q_norm, p.eps);
        q_idx[inicio..fim].copy_from_slice(&norm);
        rope_parcial(
            &mut q_idx[inicio..fim],
            p.dim_cabeca,
            p.fracao_rope,
            p.theta,
            posicao,
        );
    }
    let escala = 1.0f32 / (p.dim_cabeca as f32).sqrt();
    let mut notas: Vec<(usize, f32)> = Vec::with_capacity(n_complete);
    for b in 0..n_complete {
        let base = b * p.dim_cabeca;
        let kp = &cache.blocos[base..base + p.dim_cabeca];
        let mut sum_relu = 0.0f32;
        for ih in 0..p.cabecas {
            let inicio = ih * p.dim_cabeca;
            let qh = &q_idx[inicio..inicio + p.dim_cabeca];
            let mut dot = 0.0f32;
            for i in 0..p.dim_cabeca {
                dot += qh[i] * kp[i];
            }
            if dot > 0.0 {
                sum_relu += dot;
            }
        }
        notas.push((b, sum_relu * escala));
    }
    notas.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut top_blocos: Vec<usize> = notas[..n_top_pool].iter().map(|&(b, _)| b).collect();
    top_blocos.sort_unstable();
    let tail_start = n_complete * p.kpool;
    let mut indices = Vec::with_capacity(n_top_pool * p.kpool + (l_causal - tail_start));
    for b in top_blocos {
        let base = b * p.kpool;
        for m in 0..p.kpool {
            indices.push(base + m);
        }
    }
    for tail_idx in tail_start..l_causal {
        indices.push(tail_idx);
    }
    Ok(indices)
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_gabarito::indexador as g;

    /// LCG determinístico.
    fn lcg(estado: &mut u64) -> f32 {
        *estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let v = (*estado >> 33) as u32;
        (v as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn vetor(estado: &mut u64, n: usize) -> Vec<f32> {
        (0..n).map(|_| lcg(estado)).collect()
    }

    fn pesos(
        dim: usize,
        cabecas: usize,
        dim_cabeca: usize,
        top_k: usize,
        kpool: usize,
    ) -> PesosIndexadorMotor {
        let mut estado = 0x9e3779b97f4a7c15u64;
        let q_proj = Linear::f32(
            &vetor(&mut estado, cabecas * dim_cabeca * dim),
            cabecas * dim_cabeca,
            dim,
        )
        .unwrap();
        let k_proj = Linear::f32(&vetor(&mut estado, dim_cabeca * dim), dim_cabeca, dim).unwrap();
        let q_norm = vetor(&mut estado, dim_cabeca);
        let k_norm = vetor(&mut estado, dim_cabeca);
        PesosIndexadorMotor {
            dim,
            cabecas,
            dim_cabeca,
            q_proj,
            k_proj,
            q_norm,
            k_norm,
            eps: 1e-6,
            top_k,
            kpool,
            theta: 10000.0,
            fracao_rope: 0.5,
        }
    }

    fn pesos_gabarito(p: &PesosIndexadorMotor) -> g::PesosIndexador {
        let mut estado = 0x9e3779b97f4a7c15u64;
        let q_proj = vetor(&mut estado, p.cabecas * p.dim_cabeca * p.dim);
        let k_proj = vetor(&mut estado, p.dim_cabeca * p.dim);
        let q_norm = vetor(&mut estado, p.dim_cabeca);
        let k_norm = vetor(&mut estado, p.dim_cabeca);
        g::PesosIndexador {
            dim: p.dim,
            cabecas: p.cabecas,
            dim_cabeca: p.dim_cabeca,
            q_proj,
            k_proj,
            q_norm,
            k_norm,
            eps: p.eps,
            top_k: p.top_k,
            kpool: p.kpool,
            theta: p.theta,
            fracao_rope: p.fracao_rope,
        }
    }

    #[test]
    fn denso_enquanto_menor_que_top_k_mais_kpool() {
        let p = pesos(16, 2, 8, 8, 4);
        let mut cache = CacheIndexadorMotor::novo();
        let mut estado = 42u64;
        for pos in 0..10usize {
            let x = vetor(&mut estado, p.dim);
            guardar_chave(&p, &mut cache, &x, pos).unwrap();
            let idx = escolher(&p, &cache, &x, pos).unwrap();
            assert_eq!(idx, (0..=pos).collect::<Vec<_>>());
        }
    }

    #[test]
    fn quarenta_posicoes_mesma_lista_que_gabarito() {
        let p = pesos(16, 2, 8, 8, 4);
        let pg = pesos_gabarito(&p);
        let mut cache = CacheIndexadorMotor::novo();
        let mut cache_g = g::CacheIndexador::novo();
        let mut estado = 7u64;
        for pos in 0..40usize {
            let x = vetor(&mut estado, p.dim);
            guardar_chave(&p, &mut cache, &x, pos).unwrap();
            g::guardar_chave(&pg, &mut cache_g, &x, pos);
            let idx = escolher(&p, &cache, &x, pos).unwrap();
            let idx_g = g::escolher(&pg, &cache_g, &x, pos);
            assert_eq!(idx, idx_g, "posição {pos}");
        }
    }

    #[test]
    fn blocos_tamanho_e_efeito_iguais() {
        let p = pesos(16, 2, 8, 8, 4);
        let pg = pesos_gabarito(&p);
        let mut cache = CacheIndexadorMotor::novo();
        let mut cache_g = g::CacheIndexador::novo();
        let mut estado = 99u64;
        for pos in 0..20usize {
            let x = vetor(&mut estado, p.dim);
            guardar_chave(&p, &mut cache, &x, pos).unwrap();
            g::guardar_chave(&pg, &mut cache_g, &x, pos);
            assert!(cache.blocos().len().is_multiple_of(p.dim_cabeca));
            let idx = escolher(&p, &cache, &x, pos).unwrap();
            let idx_g = g::escolher(&pg, &cache_g, &x, pos);
            assert_eq!(idx, idx_g, "posição {pos}");
        }
    }

    #[test]
    fn cortar_e_seguir_dá_mesmos_indices_que_cache_fresco() {
        let p = pesos(16, 2, 8, 8, 4);
        let mut estado = 1234u64;
        let mut cache = CacheIndexadorMotor::novo();
        let mut fresco = CacheIndexadorMotor::novo();
        let mut xs: Vec<Vec<f32>> = Vec::new();
        for pos in 0..20usize {
            let x = vetor(&mut estado, p.dim);
            xs.push(x.clone());
            guardar_chave(&p, &mut cache, &x, pos).unwrap();
        }
        cache.cortar(6, p.kpool);
        for pos in 0..6usize {
            guardar_chave(&p, &mut fresco, &xs[pos], pos).unwrap();
        }
        assert_eq!(cache.len(), fresco.len());
        assert_eq!(cache.blocos().len(), fresco.blocos().len());
        for pos in 20..30usize {
            let x = vetor(&mut estado, p.dim);
            guardar_chave(&p, &mut cache, &x, pos).unwrap();
            guardar_chave(&p, &mut fresco, &x, pos).unwrap();
            let a = escolher(&p, &cache, &x, pos).unwrap();
            let b = escolher(&p, &fresco, &x, pos).unwrap();
            assert_eq!(a, b, "posição {pos}");
        }
    }

    #[test]
    fn de_partes_recusa_tamanhos_errados() {
        // 2 posições com kpool 4: nenhum bloco fechado.
        let ok = CacheIndexadorMotor::de_partes(vec![0.0; 16], vec![0, 1], vec![], 8, 4);
        assert!(ok.is_ok());
        assert!(CacheIndexadorMotor::de_partes(vec![0.0; 16], vec![0, 1], vec![], 8, 0).is_err());
        let ruim_chaves =
            CacheIndexadorMotor::de_partes(vec![0.0; 15], vec![0, 1], vec![0.0; 8], 8, 4);
        assert!(ruim_chaves.is_err());
        let ruim_blocos =
            CacheIndexadorMotor::de_partes(vec![0.0; 16], vec![0, 1], vec![0.0; 8], 8, 4);
        assert!(ruim_blocos.is_err());
    }

    #[test]
    fn entrada_com_tamanho_errado_dá_err() {
        let p = pesos(16, 2, 8, 8, 4);
        let mut cache = CacheIndexadorMotor::novo();
        let x = vec![0.0; 15];
        assert!(guardar_chave(&p, &mut cache, &x, 0).is_err());
        assert!(escolher(&p, &cache, &x, 0).is_err());
    }

    #[test]
    fn limpar_esvazia() {
        let p = pesos(16, 2, 8, 8, 4);
        let mut cache = CacheIndexadorMotor::novo();
        let x = vec![0.1; p.dim];
        guardar_chave(&p, &mut cache, &x, 0).unwrap();
        assert!(!cache.is_empty());
        cache.limpar();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
    }
}
