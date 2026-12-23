#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos de propósito: o gabarito precisa ser lido como a fórmula"
)]

use crate::operacoes::{matvec, rms_norm, sigmoid, silu};

/// Pesos da fusão PLE (só na camada indicada, antes da mistura de entrada).
/// Layouts em ordem de linhas: `matvec(m, linhas, colunas, x)`.
pub struct PesosPle {
    /// Projeção key: [hc·dim, ple_dim] (saída 8192 = 4·2048).
    pub ple_key: Vec<f32>,
    /// Projeção value: [dim, ple_dim] (saída 2048).
    pub ple_value: Vec<f32>,
    /// Peso da norma agrupada da key (um por fluxo, `hc` entradas).
    pub norm_key: Vec<f32>,
    /// Peso da norma agrupada da query (um por fluxo, `hc` entradas).
    pub norm_query: Vec<f32>,
    /// Peso da norma agrupada pré-convolução (um por fluxo, `hc` entradas).
    pub norm_conv: Vec<f32>,
    /// Pesos da convolução depthwise: [kern, hc·dim], tap `k` em `k·hc_dim + c`.
    pub conv1d: Vec<f32>,
    /// Dimensão oculta `d` (2048).
    pub dim: usize,
    /// Número de fluxos de hiper-conexão `hc` (4).
    pub hc: usize,
    /// Dimensão de entrada `ple_dim` (2048).
    pub dim_chave: usize,
    /// Épsilon das normas agrupadas (1e-6).
    pub eps: f32,
}

/// Estado da convolução causal dilatada entre tokens.
/// `hist` slots de `hc·dim` amostras, índice 0 = mais antigo (`t-9`), 8 = `t-1`.
pub struct EstadoPle {
    /// Histórico: `hist·hc·dim` amostras, zero-inicializado.
    pub historico: Vec<f32>,
    /// Tamanho do kernel (4).
    pub kern: usize,
    /// Dilatação (3).
    pub dil: usize,
}

impl EstadoPle {
    /// Cria o estado zerado com `hist = (kern - 1) * dil` slots de `hc·dim`.
    pub fn novo(dim: usize, hc: usize, kern: usize, dil: usize) -> Self {
        let hist = (kern - 1) * dil;
        Self {
            historico: vec![0.0; hist * hc * dim],
            kern,
            dil,
        }
    }
}

/// Norma RMS agrupada: cada fluxo `s` é normalizado separadamente sobre `dim`,
/// com peso por fluxo `w[s]` (referência: `grouped_rms_norm`).
fn norma_agrupada(x: &[f32], w: &[f32], dim: usize, hc: usize, eps: f32) -> Vec<f32> {
    let mut saida = vec![0.0f32; hc * dim];
    for s in 0..hc {
        let lo = s * dim;
        // rms_norm normaliza o fluxo inteiro; o peso por fluxo é aplicado depois.
        let norm = rms_norm(&x[lo..lo + dim], &[1.0], eps);
        for i in 0..dim {
            saida[lo + i] = norm[i] * w[s];
        }
    }
    saida
}

/// Funde `ple_emb` em `fluxos` (hc·dim, alterado no lugar).
/// `ple_emb` tem `dim_chave` amostras; `fluxos` é `res_hc` [hc, dim].
pub fn fundir(p: &PesosPle, estado: &mut EstadoPle, ple_emb: &[f32], fluxos: &mut [f32]) {
    let d = p.dim;
    let hc = p.hc;
    let hc_dim = hc * d;
    let hist = (estado.kern - 1) * estado.dil;

    // 1. Projeções: key -> [hc·dim], value -> [dim].
    let key_raw = matvec(&p.ple_key, hc_dim, p.dim_chave, ple_emb);
    let value = matvec(&p.ple_value, d, p.dim_chave, ple_emb);

    // 2. Normas agrupadas de key e query (res_hc), peso por fluxo.
    let key = norma_agrupada(&key_raw, &p.norm_key, d, hc, p.eps);
    let query = norma_agrupada(fluxos, &p.norm_query, d, hc, p.eps);

    // 3. Porta sigmoid do sinal·raiz, por fluxo.
    let mut gated = vec![0.0f32; hc_dim];
    let inv_sqrt_d = 1.0f32 / (d as f32).sqrt();
    for s in 0..hc {
        let lo = s * d;
        let mut dot = 0.0f32;
        for i in 0..d {
            dot += key[lo + i] * query[lo + i];
        }
        dot *= inv_sqrt_d;
        // sgn(dot): +1 se > 0, -1 se < 0, 0 se == 0 (referência).
        let sgn = if dot > 0.0 {
            1.0f32
        } else if dot < 0.0 {
            -1.0f32
        } else {
            0.0f32
        };
        // gate = sigmoid(sgn · sqrt(max(|dot|, 1e-6))).
        let gate_s = sigmoid(sgn * dot.abs().max(1e-6).sqrt());
        // 4. Broadcast do value sobre os fluxos e aplicação da porta.
        for i in 0..d {
            gated[lo + i] = value[i] * gate_s;
        }
    }

    // 5. Norma agrupada pré-convolução sobre `gated`.
    let normed = norma_agrupada(&gated, &p.norm_conv, d, hc, p.eps);

    // 6. Convolução causal depthwise dilatada: tap k lê t - (kern-1-k)·dil
    // (k=0 lê t-9, k=3 lê t). O histórico guarda os 9 valores anteriores.
    let mut conv_out = vec![0.0f32; hc_dim];
    for c in 0..hc_dim {
        let mut acc = 0.0f32;
        for k in 0..estado.kern {
            let tap = k * estado.dil;
            // tap < hist: amostra do histórico; senão: amostra atual.
            let x_val = if tap < hist {
                estado.historico[tap * hc_dim + c]
            } else {
                normed[c]
            };
            acc += p.conv1d[c * estado.kern + k] * x_val;
        }
        conv_out[c] = silu(acc);
    }

    // Desloca o histórico: os 9 últimos valores de `padded` viram o novo estado.
    if hist > 0 {
        estado.historico.copy_within(hc_dim..hist * hc_dim, 0);
        estado.historico[(hist - 1) * hc_dim..hist * hc_dim].copy_from_slice(&normed);
    }

    // 7. Soma no residual: res_hc += gated + conv_out.
    for c in 0..hc_dim {
        fluxos[c] += gated[c] + conv_out[c];
    }
}
