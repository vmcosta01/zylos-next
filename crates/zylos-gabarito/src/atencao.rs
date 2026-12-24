// Atenção completa densa, um token por vez, com cache de K/V.
// Referência: loopy (MIT/Apache), run_qsa.

use crate::indexador::{self, CacheIndexador, PesosIndexador};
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
    // A referência usa rope_dim absoluto do config (64 no real); aqui a fração precisa
    // dar um número par de dimensões, senão é erro de configuração, não silêncio.
    // Fração 0 desliga a rotação (útil em testes).
    assert!(
        dim_rope.is_multiple_of(2),
        "dim_cabeca * fracao precisa dar um número par (deu {dim_rope})"
    );
    if dim_rope == 0 {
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
    passo_com(p, cache, x, posicao, None)
}

/// Passo da atenção QSA: igual a [`passo`], mas o Lightning Indexer escolhe as
/// posições quando o contexto passa de `top_k + kpool` (antes disso fica denso).
pub fn passo_qsa(
    p: &PesosAtencao,
    cache: &mut CacheKv,
    indexador: &PesosIndexador,
    cache_indexador: &mut CacheIndexador,
    x: &[f32],
    posicao: usize,
) -> Vec<f32> {
    passo_com(p, cache, x, posicao, Some((indexador, cache_indexador)))
}

fn passo_com(
    p: &PesosAtencao,
    cache: &mut CacheKv,
    x: &[f32],
    posicao: usize,
    indexador: Option<(&PesosIndexador, &mut CacheIndexador)>,
) -> Vec<f32> {
    let d = p.dim;
    let n_heads = p.cabecas_q;
    let n_kv = p.cabecas_kv;
    let hd = p.dim_cabeca;
    let vd = p.dim_saida;
    let eps = p.eps;
    // A porta tem o tamanho de q (hd) e é aplicada sobre v (vd): só faz sentido com vd = hd,
    // que é o caso do Qwen4 real.
    assert_eq!(vd, hd, "dim_saida precisa ser igual a dim_cabeca");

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

    // 4. Escolha das posições (todas, ou as do indexador) e atenção causal com GQA.
    let escolhidas: Vec<usize> = match indexador {
        Some((pi, ci)) => {
            indexador::guardar_chave(pi, ci, x, posicao);
            indexador::escolher(pi, ci, x, posicao)
        }
        None => (0..cache.posicoes).collect(),
    };
    assert!(
        n_kv > 0 && n_heads.is_multiple_of(n_kv),
        "cabecas_q precisa ser múltiplo de cabecas_kv"
    );
    let group_size = n_heads / n_kv;
    let escala = 1.0f32 / (hd as f32).sqrt();
    let mut attn_gated = vec![0.0f32; n_heads * vd];
    let mut scores = vec![0.0f32; escolhidas.len()];

    for h in 0..n_heads {
        let kv_h = h / group_size;
        let qh = &q[h * hd..(h + 1) * hd];
        for (si, &c_idx) in escolhidas.iter().enumerate() {
            let kh = &cache.k[c_idx * n_kv * hd + kv_h * hd..c_idx * n_kv * hd + (kv_h + 1) * hd];
            let mut dot = 0.0f32;
            for j in 0..hd {
                dot += qh[j] * kh[j];
            }
            scores[si] = dot * escala;
        }
        let pesos = softmax(&scores);

        let out_h = &mut attn_gated[h * vd..(h + 1) * vd];
        for (si, &c_idx) in escolhidas.iter().enumerate() {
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

#[cfg(test)]
mod testes {
    use super::*;

    // Gerador LCG próprio: atribui o novo estado antes de devolver o valor.
    fn lcg(s: &mut u64) -> f32 {
        *s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((*s >> 32) as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn pesos_aleatorios(s: &mut u64, n: usize) -> Vec<f32> {
        (0..n).map(|_| lcg(s)).collect()
    }

    // Pesos pequenos para o RMSNorm não explodir a escala dos testes.
    fn pesos_norm(s: &mut u64, n: usize) -> Vec<f32> {
        (0..n).map(|_| 0.1f32 * lcg(s)).collect()
    }

    fn pesos(d: usize, nq: usize, nkv: usize, hd: usize, vd: usize, fracao: f32) -> PesosAtencao {
        let mut s = 0x9E3779B97F4A7C15u64;
        PesosAtencao {
            dim: d,
            cabecas_q: nq,
            cabecas_kv: nkv,
            dim_cabeca: hd,
            dim_saida: vd,
            fracao_rope: fracao,
            theta: 10000.0,
            eps: 1e-6,
            w_q: pesos_aleatorios(&mut s, nq * 2 * hd * d),
            w_k: pesos_aleatorios(&mut s, nkv * hd * d),
            w_v: pesos_aleatorios(&mut s, nkv * vd * d),
            w_o: pesos_aleatorios(&mut s, d * nq * vd),
            w_q_norm: pesos_norm(&mut s, hd),
            w_k_norm: pesos_norm(&mut s, hd),
        }
    }

    fn x_aleatorio(s: &mut u64, d: usize) -> Vec<f32> {
        pesos_aleatorios(s, d)
    }

    fn quase(a: f32, b: f32, tol: f32) {
        assert!((a - b).abs() <= tol, "esperado {b}, obtido {a}");
    }

    // (1) RoPE parcial: posição 0 é identidade; fora de 0 preserva a norma
    // das dimensões rotacionadas e deixa as demais intactas.
    #[test]
    fn rope_posicao_zero_e_preservacao() {
        let mut v = vec![1.0f32, -2.0, 3.0, -4.0, 5.0, -6.0, 7.0, -8.0];
        let original = v.clone();
        rope_parcial(&mut v, 8, 0.5, 10000.0, 0);
        assert_eq!(v, original);

        rope_parcial(&mut v, 8, 0.5, 10000.0, 3);
        // Dimensões 4..8 (fora da fração) intactas.
        assert_eq!(&v[4..], &original[4..]);
        // Norma das 4 primeiras preservada.
        let norma = |x: &[f32]| x.iter().map(|a| a * a).sum::<f32>().sqrt();
        quase(norma(&v[..4]), norma(&original[..4]), 1e-5);
    }

    // (1) Caso à mão: dim_cabeca 4, fração 1.0, theta 10000, posição 1.
    #[test]
    fn rope_caso_a_mao() {
        let mut v = vec![1.0f32, 2.0, 3.0, 4.0];
        rope_parcial(&mut v, 4, 1.0, 10000.0, 1);
        // dim_rope = 4, metade = 2: pares (0, 2) e (1, 3).
        // i = 0: freq = 1.0, ang = 1.0
        // i = 1: freq = 1.0 / 10000^(2/4) = 0.01, ang = 0.01
        let (c0, s0) = (1.0f32.cos(), 1.0f32.sin());
        let (c1, s1) = (0.01f32.cos(), 0.01f32.sin());
        quase(v[0], 1.0 * c0 - 3.0 * s0, 1e-6);
        quase(v[2], 1.0 * s0 + 3.0 * c0, 1e-6);
        quase(v[1], 2.0 * c1 - 4.0 * s1, 1e-6);
        quase(v[3], 2.0 * s1 + 4.0 * c1, 1e-6);
    }

    // (2) Um token no cache: softmax de um elemento = 1, então a saída é
    // w_o · (sigmoid(porta) ⊙ v da cabeça kv do grupo).
    #[test]
    fn um_token_saida_eh_w_o_sobre_v_portado() {
        let mut p = pesos(4, 2, 1, 2, 2, 0.0);
        // w_o identidade para ler a saída direto.
        p.w_o = vec![0.0; 16];
        for i in 0..4 {
            p.w_o[i * 4 + i] = 1.0;
        }
        let mut s = 42u64;
        let x = x_aleatorio(&mut s, 4);
        let mut cache = CacheKv::novo();
        let out = passo(&p, &mut cache, &x, 0);

        // Conta à mão: v = w_v · x (uma cabeça kv, vd = 2).
        let v = matvec(&p.w_v, 2, 4, &x);
        // Porta: segunda metade de cada cabeça q em w_q.
        let q_gate = matvec(&p.w_q, 8, 4, &x);
        let mut esperado = [0.0f32; 4];
        for h in 0..2 {
            for j in 0..2 {
                esperado[h * 2 + j] = v[j] * sigmoid(q_gate[h * 4 + 2 + j]);
            }
        }
        for (a, b) in out.iter().zip(esperado.iter()) {
            quase(*a, *b, 1e-5);
        }
    }

    // (3) GQA: mudar só w_v da cabeça kv 1 afeta apenas as cabeças q 2 e 3.
    #[test]
    fn gqa_muda_apenas_o_grupo_da_cabeca_kv() {
        let mut p = pesos(8, 4, 2, 2, 2, 0.0);
        // w_o identidade: attn antes de w_o é a saída.
        p.w_o = vec![0.0; 64];
        for i in 0..8 {
            p.w_o[i * 8 + i] = 1.0;
        }
        let mut s = 7u64;
        let x = x_aleatorio(&mut s, 8);
        let mut cache = CacheKv::novo();
        let antes = passo(&p, &mut cache, &x, 0);

        // Muda só a cabeça kv 1 de w_v (linhas 2..4).
        p.w_v[2 * 8..4 * 8].iter_mut().for_each(|a| *a += 0.5);
        let mut cache2 = CacheKv::novo();
        let depois = passo(&p, &mut cache2, &x, 0);

        // Cabeças q 0 e 1 (grupo kv 0) inalteradas.
        for j in 0..4 {
            quase(depois[j], antes[j], 1e-6);
        }
        // Cabeças q 2 e 3 (grupo kv 1) mudam.
        assert_ne!(depois[4..8], antes[4..8]);
        assert!(depois[4..8]
            .iter()
            .zip(antes[4..8].iter())
            .any(|(a, b)| (a - b).abs() > 1e-5));
    }

    // (4) Causalidade: o primeiro token não depende do segundo; o segundo depende do primeiro.
    #[test]
    fn causalidade() {
        let p = pesos(4, 2, 1, 2, 2, 0.0);
        let mut s = 99u64;
        let x1 = x_aleatorio(&mut s, 4);
        let x2 = x_aleatorio(&mut s, 4);
        let x2b = x_aleatorio(&mut s, 4);

        // Primeiro token sozinho.
        let mut c1 = CacheKv::novo();
        let primeiro = passo(&p, &mut c1, &x1, 0);

        // Primeiro token seguido de um segundo qualquer.
        let mut c2 = CacheKv::novo();
        let primeiro2 = passo(&p, &mut c2, &x1, 0);
        let _segundo = passo(&p, &mut c2, &x2, 1);

        // Primeiro token inalterado.
        for (a, b) in primeiro.iter().zip(primeiro2.iter()) {
            quase(*a, *b, 1e-6);
        }

        // Segundo token muda quando o primeiro muda.
        let mut c3 = CacheKv::novo();
        let _ = passo(&p, &mut c3, &x2b, 0);
        let segundo_b = passo(&p, &mut c3, &x2, 1);
        let mut c4 = CacheKv::novo();
        let _ = passo(&p, &mut c4, &x1, 0);
        let segundo_a = passo(&p, &mut c4, &x2, 1);
        assert!(segundo_a
            .iter()
            .zip(segundo_b.iter())
            .any(|(a, b)| (a - b).abs() > 1e-5));
    }
}
