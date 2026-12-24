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

#[cfg(test)]
mod testes {
    use super::*;

    fn pesos() -> PesosIndexador {
        let mut s: u64 = 0x1234_5678_9abc_def0;
        let mut lcg = move || {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((s >> 32) as f32 / u32::MAX as f32) * 2.0 - 1.0
        };
        let dim = 4;
        let cabecas = 2;
        let dim_cabeca = 4;
        PesosIndexador {
            dim,
            cabecas,
            dim_cabeca,
            q_proj: (0..cabecas * dim_cabeca * dim).map(|_| lcg()).collect(),
            k_proj: (0..dim_cabeca * dim).map(|_| lcg()).collect(),
            q_norm: (0..dim_cabeca).map(|_| lcg()).collect(),
            k_norm: (0..dim_cabeca).map(|_| lcg()).collect(),
            eps: 1e-6,
            top_k: 4,
            kpool: 2,
            theta: 10000.0,
            fracao_rope: 0.5,
        }
    }

    fn x_aleatorio(s: &mut u64, dim: usize) -> Vec<f32> {
        (0..dim)
            .map(|_| {
                *s = s
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((*s >> 32) as f32 / u32::MAX as f32) * 2.0 - 1.0
            })
            .collect()
    }

    #[test]
    fn menos_de_top_k_mais_kpool_devolve_todas() {
        let p = pesos();
        let mut cache = CacheIndexador::novo();
        let mut s: u64 = 42;
        for pos in 0..5 {
            let x = x_aleatorio(&mut s, p.dim);
            guardar_chave(&p, &mut cache, &x, pos);
        }
        let x = x_aleatorio(&mut s, p.dim);
        assert_eq!(escolher(&p, &cache, &x, 5), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn onze_chaves_devolve_dois_blocos_e_a_sobra() {
        let p = pesos();
        let mut cache = CacheIndexador::novo();
        let mut s: u64 = 7;
        for pos in 0..11 {
            let x = x_aleatorio(&mut s, p.dim);
            guardar_chave(&p, &mut cache, &x, pos);
        }
        let x = x_aleatorio(&mut s, p.dim);
        let idx = escolher(&p, &cache, &x, 11);
        assert_eq!(idx.len(), 5);
        assert!(idx.contains(&10));
        assert!(idx.windows(2).all(|w| w[0] < w[1]));
        let mut vistos = idx.clone();
        vistos.sort_unstable();
        vistos.dedup();
        assert_eq!(vistos.len(), idx.len());
        assert!(idx.iter().all(|&i| i < 11));
    }

    #[test]
    fn bloco_guardado_e_a_conta_a_mao() {
        let p = pesos();
        let mut cache = CacheIndexador::novo();
        let mut s: u64 = 99;
        let x0 = x_aleatorio(&mut s, p.dim);
        let x1 = x_aleatorio(&mut s, p.dim);
        guardar_chave(&p, &mut cache, &x0, 0);
        guardar_chave(&p, &mut cache, &x1, 1);
        assert_eq!(cache.blocos.len(), 1);
        let k0 = matvec(&p.k_proj, p.dim_cabeca, p.dim, &x0);
        let k1 = matvec(&p.k_proj, p.dim_cabeca, p.dim, &x1);
        let mut media = vec![0.0f32; p.dim_cabeca];
        for i in 0..p.dim_cabeca {
            media[i] = (k0[i] + k1[i]) * 0.5;
        }
        let mut esperado = rms_norm(&media, &p.k_norm, p.eps);
        rope_parcial(&mut esperado, p.dim_cabeca, p.fracao_rope, p.theta, 0);
        for (a, b) in cache.blocos[0].iter().zip(esperado.iter()) {
            assert!((a - b).abs() < 1e-6, "{a}!= {b}");
        }
    }

    #[test]
    fn empate_escolhe_menores_indices() {
        let mut p = pesos();
        p.q_proj = vec![0.0; p.q_proj.len()];
        let mut cache = CacheIndexador::novo();
        let mut s: u64 = 123;
        for pos in 0..11 {
            let x = x_aleatorio(&mut s, p.dim);
            guardar_chave(&p, &mut cache, &x, pos);
        }
        let x = x_aleatorio(&mut s, p.dim);
        assert_eq!(escolher(&p, &cache, &x, 11), vec![0, 1, 2, 3, 10]);
    }

    #[test]
    #[should_panic]
    fn kpool_zero_entra_em_panico() {
        let mut p = pesos();
        p.kpool = 0;
        let mut cache = CacheIndexador::novo();
        let x = vec![0.0f32; p.dim];
        guardar_chave(&p, &mut cache, &x, 0);
    }
}
