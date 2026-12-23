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

#[cfg(test)]
mod testes {
    use super::*;

    fn pesos_teste(hc: usize, dim: usize, posto: usize, semente: u64) -> PesosHc {
        let mut s = semente;
        let mut gen = move || {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((s >> 33) as f32 / u32::MAX as f32) * 2.0 - 1.0
        };
        let norm = (0..hc * dim).map(|_| gen()).collect();
        let down = (0..(posto + hc) * hc * dim).map(|_| gen()).collect();
        let up = (0..hc * dim * posto).map(|_| gen()).collect();
        PesosHc {
            norm,
            down,
            up,
            hc,
            dim,
            posto,
            eps: 1e-6,
        }
    }

    fn quase_igual(a: &[f32], b: &[f32], tol: f32) {
        assert_eq!(a.len(), b.len());
        for (i, (&x, &y)) in a.iter().zip(b).enumerate() {
            assert!((x - y).abs() <= tol, "índice {i}: {x} != {y}");
        }
    }

    #[test]
    fn misturar_entrada_conta_a_mao() {
        let hc = 2usize;
        let dim = 2usize;
        let posto = 1usize;
        let mut p = pesos_teste(hc, dim, posto, 42);
        // Pesos fixos, pequenos, para a conta à mão ser legível.
        p.norm = vec![1.0, 1.0, 1.0, 1.0];
        p.down = vec![
            0.5, 0.0, 0.0, 0.0, // down (posto 1)
            0.0, 0.0, 1.0, 0.0, // inject fluxo 0
            0.0, 0.0, 0.0, 1.0, // inject fluxo 1
        ];
        p.up = vec![1.0, 0.0, 0.0, 1.0];
        let fluxos = vec![2.0, 0.0, 0.0, 2.0];
        // 1. rms_norm por fluxo: [2, 0] / sqrt((4 + 0)/2 + eps) = [√2, 0] (e [0, √2]).
        let r = 2.0f32 / (2.0f32 + 1e-6).sqrt();
        let xn = [r, 0.0, 0.0, r];
        // 2. down: lo_inj[0] = 0.5·r; inject = [1/hc · 0, 1/hc · r].
        let lo = silu(0.5 * r / 2.0);
        let inject_esperado = vec![0.0, r / 2.0];
        // 3. up: gate = [lo, 0, 0, lo] (linhas por fluxo, colunas por posição).
        let gate = [lo, 0.0, 0.0, lo];
        // 4. média ponderada por sigmoid(porta) vezes 1/hc.
        let mut entrada_esperada = vec![0.0f32; dim];
        for j in 0..dim {
            let mut soma = 0.0f32;
            for s in 0..hc {
                soma += xn[s * dim + j] * sigmoid(gate[s * dim + j]);
            }
            entrada_esperada[j] = soma / hc as f32;
        }
        let (entrada, inject) = misturar_entrada(&p, &fluxos);
        quase_igual(&entrada, &entrada_esperada, 1e-5);
        quase_igual(&inject, &inject_esperado, 1e-5);
    }

    #[test]
    fn combinar_saida_inject_zero() {
        let mut fluxos = vec![1.0, 2.0, 3.0, 4.0];
        combinar_saida(&mut fluxos, &[10.0, 20.0], &[0.0, 0.0], 2, 2);
        // 2 * sigmoid(0) = 1: cada fluxo ganha exatamente 1 * saida.
        assert_eq!(fluxos, vec![11.0, 22.0, 13.0, 24.0]);
    }

    #[test]
    fn combinar_saida_inject_negativo_quase_nao_muda() {
        let mut fluxos = vec![1.0, 2.0, 3.0, 4.0];
        combinar_saida(&mut fluxos, &[10.0, 20.0], &[-100.0, -100.0], 2, 2);
        // sigmoid(-100) ~ 0: o fluxo quase não muda.
        assert!((fluxos[0] - 1.0).abs() < 1e-4);
        assert!((fluxos[1] - 2.0).abs() < 1e-4);
        assert!((fluxos[2] - 3.0).abs() < 1e-4);
        assert!((fluxos[3] - 4.0).abs() < 1e-4);
    }

    #[test]
    fn misturar_entrada_independe_da_escala_do_fluxo() {
        let p = pesos_teste(2, 2, 1, 7);
        let fluxos = vec![1.0, -2.0, 3.0, 0.5];
        let mut escalados = fluxos.clone();
        for v in &mut escalados[..2] {
            *v *= 10.0;
        }
        let (a, _) = misturar_entrada(&p, &fluxos);
        let (b, _) = misturar_entrada(&p, &escalados);
        quase_igual(&a, &b, 1e-4);
    }

    #[test]
    #[should_panic]
    fn misturar_entrada_tamanho_errado_panica() {
        let p = pesos_teste(2, 2, 1, 9);
        let _ = misturar_entrada(&p, &[1.0, 2.0, 3.0]);
    }
}
