// `hc_pre_mix` / `hc_post_combine` do Qwen4 (referência loopy, MIT/Apache).
// Estado residual: `hc` fluxos de `dim` floats, em ordem de fluxo.
// `hc` = 4 no modelo real; `dim` = 2048; `posto` = 256 (hc_low_rank).
#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos de propósito: o gabarito precisa ser lido como a fórmula"
)]

use crate::operacoes::{matvec, rms_norm, sigmoid, silu};

/// Pesos de um `hc_pre_mix`: norma agrupada por fluxo, projeção de
/// posto baixo (down), projeção de volta (up) e pesos de porta por fluxo.
pub struct PesosHc {
    /// Peso efetivo da norma agrupada (tamanho `hc * dim`, um trecho por fluxo). Como em
    /// `atencao`, no GGUF já vem pronto; de safetensors com (1 + w), some 1 antes.
    pub norm: Vec<f32>,
    /// Projeção de entrada: `posto + hc` linhas × `hc * dim` colunas.
    /// As primeiras `posto` linhas são o down; as últimas `hc` são o inject.
    pub down: Vec<f32>,
    /// Projeção de saída: `hc * dim` linhas × `posto` colunas.
    pub up: Vec<f32>,
    /// Número de fluxos (4 no Qwen4).
    pub hc: usize,
    /// Dimensão do vetor oculto (2048 no Qwen4).
    pub dim: usize,
    /// Posto baixo da mistura (256 no Qwen4).
    pub posto: usize,
    /// Epsilon da norma RMS.
    pub eps: f32,
}

/// `hc_pre_mix`: mistura os `hc` fluxos em um único vetor de entrada
/// para o bloco e devolve os `inject` por fluxo.
///
/// 1. Norma RMS agrupada: cada fluxo é normalizado separadamente com o seu trecho do peso.
/// 2. Projeção de posto baixo: `down` produz `posto` valores (passam por
///    `silu(1/hc * v)`) e `hc` valores de inject (`1/hc * v`).
/// 3. Projeção de volta: `up` produz uma porta por (fluxo, posição).
/// 4. Saída: média sobre os fluxos de `xn[s][j] * sigmoid(porta[s][j])`,
///    multiplicada por `1/hc`.
pub fn misturar_entrada(p: &PesosHc, fluxos: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let hc = p.hc;
    let dim = p.dim;
    assert_eq!(fluxos.len(), hc * dim, "fluxos deve ter hc * dim valores");
    let posto = p.posto;
    let inv_hc = 1.0f32 / hc as f32;

    // 1. Norma agrupada: um `rms_norm_um_mais` por fluxo, sobre o
    // segmento `s * dim.. (s + 1) * dim` de `fluxos` e de `xn`.
    let mut xn = vec![0.0f32; hc * dim];
    for s in 0..hc {
        let n = rms_norm(
            &fluxos[s * dim..(s + 1) * dim],
            &p.norm[s * dim..(s + 1) * dim],
            p.eps,
        );
        xn[s * dim..(s + 1) * dim].copy_from_slice(&n);
    }

    // 2. Projeção de posto baixo (down + inject juntos, como no
    // `HcDownProj::Merged` da referência).
    let lo_inj = matvec(&p.down, posto + hc, hc * dim, &xn);
    let mut lo = vec![0.0f32; posto];
    for i in 0..posto {
        lo[i] = silu(inv_hc * lo_inj[i]);
    }
    let mut inject = vec![0.0f32; hc];
    for s in 0..hc {
        inject[s] = inv_hc * lo_inj[posto + s];
    }

    // 3. Projeção de volta: uma porta por (fluxo, posição).
    let gate = matvec(&p.up, hc * dim, posto, &lo);

    // 4. Média sobre os fluxos, ponderada por `sigmoid(porta)`.
    let mut entrada = vec![0.0f32; dim];
    for j in 0..dim {
        let mut soma = 0.0f32;
        for s in 0..hc {
            let idx = s * dim + j;
            soma += xn[idx] * sigmoid(gate[idx]);
        }
        entrada[j] = inv_hc * soma;
    }
    (entrada, inject)
}

/// `hc_post_combine`: cada fluxo `s` recebe
/// `res_s += 2 * sigmoid(inject_s) * saida_bloco`.
pub fn combinar_saida(
    fluxos: &mut [f32],
    saida_bloco: &[f32],
    inject: &[f32],
    hc: usize,
    dim: usize,
) {
    for (s, &inj) in inject.iter().enumerate().take(hc) {
        let w = 2.0f32 * sigmoid(inj);
        let base = s * dim;
        for j in 0..dim {
            fluxos[base + j] += w * saida_bloco[j];
        }
    }
}
