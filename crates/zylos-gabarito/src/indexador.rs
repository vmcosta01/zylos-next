//! Lightning Indexer da atenção QSA do Qwen4 (loopy `run_qsa` e `QsaLayerCache::push`).
//! Até `top_k + kpool` posições a atenção é densa; depois, cada bloco de `kpool`
//! chaves recebe uma nota e só os `top_k / kpool` melhores blocos, mais o bloco
//! incompleto do fim, entram na atenção.
#![allow(clippy::needless_range_loop, reason = "índices espelham a referência")]
use crate::atencao::rope_parcial;
use crate::operacoes::{matvec, rms_norm};

/// Pesos do indexador de uma camada QSA.
pub struct PesosIndexador {
    pub dim: usize,
    pub cabecas: usize,
    pub dim_cabeca: usize,
    pub q_proj: Vec<f32>,
    pub k_proj: Vec<f32>,
    pub q_norm: Vec<f32>,
    pub k_norm: Vec<f32>,
    pub eps: f32,
    pub top_k: usize,
    pub kpool: usize,
    pub theta: f32,
    /// Fração de `dim_cabeca` que recebe RoPE. O Qwen4 gira 64 dimensões: na
    /// atenção (256) isso é 0,25; no indexador (128) é 0,5.
    pub fracao_rope: f32,
}

/// Chaves do indexador guardadas entre tokens.
pub struct CacheIndexador {
    /// Chave crua (k_proj · x, sem norma nem RoPE) de cada posição.
    chaves: Vec<Vec<f32>>,
    /// Posição de cada chave guardada.
    posicoes: Vec<usize>,
    /// Um vetor por bloco completo: média das chaves cruas, RMSNorm(k_norm) e RoPE
    /// na posição do primeiro token do bloco.
    blocos: Vec<Vec<f32>>,
}

impl CacheIndexador {
    pub fn novo() -> Self {
        Self {
            chaves: Vec::new(),
            posicoes: Vec::new(),
            blocos: Vec::new(),
        }
    }
}

/// Guarda a chave crua da posição e fecha os blocos completos (referência `push`).
pub fn guardar_chave(p: &PesosIndexador, cache: &mut CacheIndexador, x: &[f32], posicao: usize) {
    assert!(p.kpool > 0, "kpool precisa ser maior que zero");
    let kr = matvec(&p.k_proj, p.dim_cabeca, p.dim, x);
    cache.chaves.push(kr);
    cache.posicoes.push(posicao);
    while cache.chaves.len() >= (cache.blocos.len() + 1) * p.kpool {
        let inicio = cache.blocos.len() * p.kpool;
        let mut media = vec![0.0f32; p.dim_cabeca];
        for m in 0..p.kpool {
            for i in 0..p.dim_cabeca {
                media[i] += cache.chaves[inicio + m][i];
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
        cache.blocos.push(bloco);
    }
}

/// Devolve as posições do cache (índices, em ordem crescente) que a atenção usa.
pub fn escolher(
    p: &PesosIndexador,
    cache: &CacheIndexador,
    x: &[f32],
    posicao: usize,
) -> Vec<usize> {
    let l_causal = cache.chaves.len();
    let n_complete = l_causal / p.kpool;
    let n_top_pool = p.top_k / p.kpool;
    if l_causal < p.top_k + p.kpool || n_complete <= n_top_pool {
        return (0..l_causal).collect();
    }
    let mut q_idx = matvec(&p.q_proj, p.cabecas * p.dim_cabeca, p.dim, x);
    for ih in 0..p.cabecas {
        let qh = &mut q_idx[ih * p.dim_cabeca..(ih + 1) * p.dim_cabeca];
        let norm = rms_norm(qh, &p.q_norm, p.eps);
        qh.copy_from_slice(&norm);
        rope_parcial(qh, p.dim_cabeca, p.fracao_rope, p.theta, posicao);
    }
    let escala = 1.0f32 / (p.dim_cabeca as f32).sqrt();
    let mut notas: Vec<(usize, f32)> = Vec::with_capacity(n_complete);
    for (b, kp) in cache.blocos.iter().enumerate().take(n_complete) {
        let mut sum_relu = 0.0f32;
        for ih in 0..p.cabecas {
            let qh = &q_idx[ih * p.dim_cabeca..(ih + 1) * p.dim_cabeca];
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
    indices
}
