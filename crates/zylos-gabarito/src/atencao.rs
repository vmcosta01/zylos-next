// Atenção completa densa, um token por vez, com cache de K/V.
// Referência: loopy (MIT/Apache), run_qsa.

use crate::operacoes::{matvec, rms_norm, sigmoid, softmax};

/// Pesos da atenção de uma camada.
/// `dim` é o tamanho oculto (d), `dim_saida` é a dimensão de valor por cabeça
/// (vd na referência; iguala `dim_cabeca` no Qwen4-35B-A3B real).
/// `w_q` tem `cabecas_q * 2 * dim_cabeca` linhas (q e porta intercalados por cabeça),
/// `w_k` tem `cabecas_kv * dim_cabeca` linhas, `w_v` tem `cabecas_kv * dim_saida` linhas
/// e `w_o` tem `dim` linhas por `cabecas_q * dim_saida` colunas.
pub struct PesosAtencao {
    pub dim: usize,
    pub cabecas_q: usize,
    pub cabecas_kv: usize,
    pub dim_cabeca: usize,
    pub dim_saida: usize,
    pub fracao_rope: f32,
    pub theta: f32,
    pub eps: f32,
    pub w_q: Vec<f32>,
    pub w_k: Vec<f32>,
    pub w_v: Vec<f32>,
    pub w_o: Vec<f32>,
    /// Peso efetivo do RMSNorm de q por cabeça (tamanho dim_cabeca). No GGUF já vem
    /// como (1 + w); de safetensors, some 1 antes de montar.
    pub w_q_norm: Vec<f32>,
    pub w_k_norm: Vec<f32>,
}

/// Cache de K/V densa: `k` e `v` são concatenados por posição, na ordem em que
/// os tokens foram processados. `posicoes` é o número de tokens já guardados.
pub struct CacheKv {
    pub k: Vec<f32>,
    pub v: Vec<f32>,
    pub posicoes: usize,
}

impl CacheKv {
    #[allow(
        clippy::new_without_default,
        reason = "cache vazio explícito, como no resto do gabarito"
    )]
    pub fn novo() -> Self {
        Self {
            k: Vec::new(),
            v: Vec::new(),
            posicoes: 0,
        }
    }
}

/// Aplica RoPE parcial (NeoX) in-place sobre um vetor de cabeça.
/// Só as primeiras `dim_cabeca * fracao` dimensões são rotacionadas; o resto fica intacto.
/// Para texto, as três seções de mrope usam a mesma posição.
pub fn rope_parcial(v: &mut [f32], dim_cabeca: usize, fracao: f32, theta: f32, posicao: usize) {
    let dim_rope = ((dim_cabeca as f32 * fracao).round() as usize).min(dim_cabeca);
    if dim_rope < 2 || !dim_rope.is_multiple_of(2) {
        return;
    }
    let metade = dim_rope / 2;
    for i in 0..metade {
        let freq = 1.0f32 / theta.powf((2.0 * i as f32) / dim_rope as f32);
        let ang = posicao as f32 * freq;
        let (c, s) = (ang.cos(), ang.sin());
        let a = v[i];
        let b = v[i + metade];
        v[i] = a * c - b * s;
        v[i + metade] = a * s + b * c;
    }
}

/// Um passo de atenção densa: projeta q (com porta), k e v, normaliza q e k por cabeça,
/// aplica RoPE parcial, guarda k/v no cache, faz atenção causal com GQA, aplica a porta
/// sigmoid elemento a elemento e projeta a saída.
pub fn passo(p: &PesosAtencao, cache: &mut CacheKv, x: &[f32], posicao: usize) -> Vec<f32> {
    let d = p.dim;
    let n_heads = p.cabecas_q;
    let n_kv = p.cabecas_kv;
    let hd = p.dim_cabeca;
    let vd = p.dim_saida;
    let eps = p.eps;

    // 1. Projeção de q junto com a porta (intercalada por cabeça), k e v.
    let q_gate = matvec(&p.w_q, n_heads * 2 * hd, d, x);
    let mut q = vec![0.0f32; n_heads * hd];
    let mut gate = vec![0.0f32; n_heads * hd];
    for h in 0..n_heads {
        let src = h * 2 * hd;
        q[h * hd..(h + 1) * hd].copy_from_slice(&q_gate[src..src + hd]);
        gate[h * hd..(h + 1) * hd].copy_from_slice(&q_gate[src + hd..src + 2 * hd]);
    }

    let mut k = matvec(&p.w_k, n_kv * hd, d, x);
    let v = matvec(&p.w_v, n_kv * vd, d, x);

    // 2. Normas RMS por cabeça de q e k, seguidas de RoPE parcial.
    for h in 0..n_heads {
        let qh = rms_norm(&q[h * hd..(h + 1) * hd], &p.w_q_norm, eps);
        q[h * hd..(h + 1) * hd].copy_from_slice(&qh);
        rope_parcial(
            &mut q[h * hd..(h + 1) * hd],
            hd,
            p.fracao_rope,
            p.theta,
            posicao,
        );
    }
    for kv in 0..n_kv {
        let kh = rms_norm(&k[kv * hd..(kv + 1) * hd], &p.w_k_norm, eps);
        k[kv * hd..(kv + 1) * hd].copy_from_slice(&kh);
        rope_parcial(
            &mut k[kv * hd..(kv + 1) * hd],
            hd,
            p.fracao_rope,
            p.theta,
            posicao,
        );
    }

    // 3. Guarda k e v no cache (k já com RoPE, como na referência).
    cache.k.extend_from_slice(&k);
    cache.v.extend_from_slice(&v);
    cache.posicoes += 1;

    // 4. Atenção causal densa com GQA: todas as posições até a atual.
    assert!(
        n_kv > 0 && n_heads.is_multiple_of(n_kv),
        "cabecas_q precisa ser múltiplo de cabecas_kv"
    );
    let group_size = n_heads / n_kv;
    let escala = 1.0f32 / (hd as f32).sqrt();
    let mut attn_gated = vec![0.0f32; n_heads * vd];
    let mut scores = vec![0.0f32; cache.posicoes];

    for h in 0..n_heads {
        let kv_h = h / group_size;
        let qh = &q[h * hd..(h + 1) * hd];
        for (si, c_idx) in (0..cache.posicoes).enumerate() {
            let kh = &cache.k[c_idx * n_kv * hd + kv_h * hd..c_idx * n_kv * hd + (kv_h + 1) * hd];
            let mut dot = 0.0f32;
            for j in 0..hd {
                dot += qh[j] * kh[j];
            }
            scores[si] = dot * escala;
        }
        let pesos = softmax(&scores);

        let out_h = &mut attn_gated[h * vd..(h + 1) * vd];
        for (si, c_idx) in (0..cache.posicoes).enumerate() {
            let w = pesos[si];
            let vh = &cache.v[c_idx * n_kv * vd + kv_h * vd..c_idx * n_kv * vd + (kv_h + 1) * vd];
            for j in 0..vd {
                out_h[j] += w * vh[j];
            }
        }
        // Porta de saída: sigmoid elemento a elemento sobre a atenção.
        // Na referência a porta é fatiada por vd; no Qwen4 real vd = hd.
        let gate_h = &gate[h * vd..(h + 1) * vd];
        for j in 0..vd {
            out_h[j] *= sigmoid(gate_h[j]);
        }
    }

    // 5. Projeção de saída.
    matvec(&p.w_o, d, n_heads * vd, &attn_gated)
}
