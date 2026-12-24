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
    /// Peso da norma agrupada da key (`hc·dim` entradas, um por elemento).
    pub norm_key: Vec<f32>,
    /// Peso da norma agrupada da query (`hc·dim` entradas, um por elemento).
    pub norm_query: Vec<f32>,
    /// Peso da norma agrupada pré-convolução (`hc·dim` entradas, um por elemento).
    pub norm_conv: Vec<f32>,
    /// Pesos da convolução depthwise: [hc·dim, kern], tap `k` do canal `c` em `c·kern + k`.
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
/// com o peso do próprio trecho `w[s·dim..(s+1)·dim]` (referência: `grouped_rms_norm`;
/// no GGUF o peso tem 8192 = 4·2048 valores).
fn norma_agrupada(x: &[f32], w: &[f32], dim: usize, hc: usize, eps: f32) -> Vec<f32> {
    assert_eq!(
        x.len(),
        hc * dim,
        "entrada da norma agrupada com tamanho errado"
    );
    assert_eq!(
        w.len(),
        hc * dim,
        "peso da norma agrupada com tamanho errado"
    );
    let mut saida = Vec::with_capacity(hc * dim);
    for s in 0..hc {
        let lo = s * dim;
        saida.extend(rms_norm(&x[lo..lo + dim], &w[lo..lo + dim], eps));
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
    assert_eq!(fluxos.len(), hc_dim, "fluxos devem ter hc·dim valores");
    assert_eq!(
        ple_emb.len(),
        p.dim_chave,
        "ple_emb deve ter dim_chave valores"
    );
    assert_eq!(
        p.conv1d.len(),
        hc_dim * estado.kern,
        "conv1d deve ter hc·dim·kern valores"
    );
    assert_eq!(
        estado.historico.len(),
        hist * hc_dim,
        "histórico com tamanho errado"
    );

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

#[cfg(test)]
mod testes {
    use super::*;

    // LCG próprio: atribui o novo estado.
    fn lcg(s: &mut u64) -> f32 {
        *s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let v = (*s >> 33) as u32;
        (v as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn pesos(d: usize, hc: usize, kern: usize, _dil: usize, semente: u64) -> PesosPle {
        let mut s = semente;
        let hc_dim = hc * d;
        let dim_chave = 3;
        let mut ple_key = vec![0.0f32; hc_dim * dim_chave];
        for v in &mut ple_key {
            *v = lcg(&mut s) * 0.1;
        }
        let mut ple_value = vec![0.0f32; d * dim_chave];
        for v in &mut ple_value {
            *v = lcg(&mut s) * 0.1;
        }
        let mut norm_key = vec![0.0f32; hc * d];
        for v in &mut norm_key {
            *v = lcg(&mut s) * 0.1 + 1.0;
        }
        let mut norm_query = vec![0.0f32; hc * d];
        for v in &mut norm_query {
            *v = lcg(&mut s) * 0.1 + 1.0;
        }
        let mut norm_conv = vec![0.0f32; hc * d];
        for v in &mut norm_conv {
            *v = lcg(&mut s) * 0.1 + 1.0;
        }
        let mut conv1d = vec![0.0f32; kern * hc_dim];
        for v in &mut conv1d {
            *v = lcg(&mut s) * 0.1;
        }
        PesosPle {
            ple_key,
            ple_value,
            norm_key,
            norm_query,
            norm_conv,
            conv1d,
            dim: d,
            hc,
            dim_chave,
            eps: 1e-6,
        }
    }

    fn estado(d: usize, hc: usize, kern: usize, dil: usize) -> EstadoPle {
        EstadoPle::novo(d, hc, kern, dil)
    }

    fn aprox(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-5
    }

    // (1) Conta à mão de um token com tamanhos minúsculos.
    #[test]
    fn conta_a_mao_um_token() {
        let d = 2;
        let hc = 2;
        let hc_dim = hc * d;
        let kern = 2;
        let dil = 1;
        let p = pesos(d, hc, kern, dil, 42);
        let mut st = estado(d, hc, kern, dil);
        let ple_emb = [0.3f32, -0.7, 1.1];
        let mut fluxos = [0.5f32, -0.2, 0.9, 0.4];
        let esperado_fluxos = fluxos;

        // Projeções refazidas à mão.
        let mut key_raw = vec![0.0f32; hc_dim];
        for r in 0..hc_dim {
            for c in 0..p.dim_chave {
                key_raw[r] += p.ple_key[r * p.dim_chave + c] * ple_emb[c];
            }
        }
        let mut value = vec![0.0f32; d];
        for r in 0..d {
            for c in 0..p.dim_chave {
                value[r] += p.ple_value[r * p.dim_chave + c] * ple_emb[c];
            }
        }

        // Normas agrupadas refazidas à mão.
        let mut key = vec![0.0f32; hc_dim];
        for s in 0..hc {
            let lo = s * d;
            let mut soma = 0.0f32;
            for i in 0..d {
                soma += key_raw[lo + i] * key_raw[lo + i];
            }
            let inv = 1.0f32 / (soma / d as f32 + p.eps).sqrt();
            for i in 0..d {
                key[lo + i] = key_raw[lo + i] * inv * p.norm_key[lo + i];
            }
        }
        let mut query = vec![0.0f32; hc_dim];
        for s in 0..hc {
            let lo = s * d;
            let mut soma = 0.0f32;
            for i in 0..d {
                soma += esperado_fluxos[lo + i] * esperado_fluxos[lo + i];
            }
            let inv = 1.0f32 / (soma / d as f32 + p.eps).sqrt();
            for i in 0..d {
                query[lo + i] = esperado_fluxos[lo + i] * inv * p.norm_query[lo + i];
            }
        }

        // Porta sigmoid(sinal·sqrt(max(|dot|,1e-6))) e broadcast.
        let mut gated = vec![0.0f32; hc_dim];
        let inv_sqrt_d = 1.0f32 / (d as f32).sqrt();
        for s in 0..hc {
            let lo = s * d;
            let mut dot = 0.0f32;
            for i in 0..d {
                dot += key[lo + i] * query[lo + i];
            }
            dot *= inv_sqrt_d;
            let sgn = if dot > 0.0 {
                1.0f32
            } else if dot < 0.0 {
                -1.0f32
            } else {
                0.0f32
            };
            let gate = sigmoid(sgn * dot.abs().max(1e-6).sqrt());
            for i in 0..d {
                gated[lo + i] = value[i] * gate;
            }
        }

        // Norma agrupada pré-convolução.
        let mut normed = vec![0.0f32; hc_dim];
        for s in 0..hc {
            let lo = s * d;
            let mut soma = 0.0f32;
            for i in 0..d {
                soma += gated[lo + i] * gated[lo + i];
            }
            let inv = 1.0f32 / (soma / d as f32 + p.eps).sqrt();
            for i in 0..d {
                normed[lo + i] = gated[lo + i] * inv * p.norm_conv[lo + i];
            }
        }

        // Convolução com histórico zerado: só o tap atual (k = kern-1) contribui.
        let mut conv_out = vec![0.0f32; hc_dim];
        for c in 0..hc_dim {
            let mut acc = 0.0f32;
            for k in 0..kern {
                let tap = k * dil;
                let x_val = if tap < (kern - 1) * dil {
                    0.0f32
                } else {
                    normed[c]
                };
                acc += p.conv1d[c * kern + k] * x_val;
            }
            conv_out[c] = silu(acc);
        }

        // Residual: fluxos += gated + conv_out.
        let mut esperado = esperado_fluxos.to_vec();
        for c in 0..hc_dim {
            esperado[c] += gated[c] + conv_out[c];
        }

        fundir(&p, &mut st, &ple_emb, &mut fluxos);
        for c in 0..hc_dim {
            assert!(
                aprox(fluxos[c], esperado[c]),
                "fluxos[{c}] = {}, esperado {}",
                fluxos[c],
                esperado[c]
            );
        }
    }

    // (2) dot exatamente 0 -> porta sigmoid(0) = 0,5.
    #[test]
    fn dot_zero_porta_metade() {
        let d = 2;
        let hc = 2;
        let hc_dim = hc * d;
        let kern = 2;
        let dil = 1;
        let mut p = pesos(d, hc, kern, dil, 7);
        // Zera as projeções: key_raw = 0 -> key = 0, logo dot = 0 em todo fluxo.
        p.ple_key.fill(0.0);
        // Com ple_emb = [1, 0, 0], value = coluna 0 de ple_value = [1, 1].
        p.ple_value.fill(0.0);
        p.ple_value[0] = 1.0;
        p.ple_value[3] = 1.0;
        // conv1d = 0 -> conv_out = silu(0) = 0.
        p.conv1d.fill(0.0);
        let mut st = estado(d, hc, kern, dil);
        let ple_emb = [1.0f32, 0.0, 0.0];
        let mut fluxos = [0.5f32, -0.2, 0.9, 0.4];
        let antes = fluxos;
        fundir(&p, &mut st, &ple_emb, &mut fluxos);
        for c in 0..hc_dim {
            assert!(
                aprox(fluxos[c], antes[c] + 0.5),
                "fluxos[{c}] = {}, esperado {}",
                fluxos[c],
                antes[c] + 0.5
            );
        }
    }

    // (3) O histórico faz o segundo token depender do primeiro.
    #[test]
    fn historico_faz_segundo_token_dependente() {
        let (d, hc, kern, dil) = (2, 2, 4, 1);
        let p = pesos(d, hc, kern, dil, 99);
        let fluxos = [0.5f32, -0.2, 0.9, 0.4];
        let primeiro = [0.3f32, -0.7, 1.1];
        let segundo = [-0.4f32, 0.8, 0.2];
        // Caminho A: primeiro token e depois o segundo, no mesmo estado.
        let mut st_a = estado(d, hc, kern, dil);
        let mut f = fluxos;
        fundir(&p, &mut st_a, &primeiro, &mut f);
        let mut a = fluxos;
        fundir(&p, &mut st_a, &segundo, &mut a);
        // Caminho B: só o segundo token, com o histórico zerado.
        let mut st_b = estado(d, hc, kern, dil);
        let mut b = fluxos;
        fundir(&p, &mut st_b, &segundo, &mut b);
        let maior = a
            .iter()
            .zip(&b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max);
        assert!(
            maior > 1e-4,
            "o histórico da convolução não mudou nada: {maior}"
        );
        // O histórico guarda o último token no fim e o anterior logo antes.
        let n = hc * d;
        let hist = (kern - 1) * dil;
        assert!(st_a.historico[(hist - 2) * n..(hist - 1) * n]
            .iter()
            .any(|v| *v != 0.0));
        assert!(st_a.historico[..(hist - 2) * n].iter().all(|v| *v == 0.0));
    }

    // (4) Fluxos de tamanho errado entram em pânico.
    #[test]
    #[should_panic]
    fn fluxos_curto_panica() {
        let d = 2;
        let hc = 2;
        let kern = 2;
        let dil = 1;
        let p = pesos(d, hc, kern, dil, 1);
        let mut st = estado(d, hc, kern, dil);
        let ple_emb = [0.3f32, -0.7, 1.1];
        let mut fluxos = [0.5f32, -0.2, 0.9];
        fundir(&p, &mut st, &ple_emb, &mut fluxos);
    }

    #[test]
    #[should_panic]
    fn fluxos_longo_panica() {
        let d = 2;
        let hc = 2;
        let kern = 2;
        let dil = 1;
        let p = pesos(d, hc, kern, dil, 1);
        let mut st = estado(d, hc, kern, dil);
        let ple_emb = [0.3f32, -0.7, 1.1];
        let mut fluxos = [0.5f32, -0.2, 0.9, 0.4, 0.0];
        fundir(&p, &mut st, &ple_emb, &mut fluxos);
    }

    #[test]
    #[should_panic]
    fn ple_emb_curto_panica() {
        let d = 2;
        let hc = 2;
        let kern = 2;
        let dil = 1;
        let p = pesos(d, hc, kern, dil, 1);
        let mut st = estado(d, hc, kern, dil);
        let ple_emb = [0.3f32, -0.7];
        let mut fluxos = [0.5f32, -0.2, 0.9, 0.4];
        fundir(&p, &mut st, &ple_emb, &mut fluxos);
    }

    #[test]
    #[should_panic]
    fn ple_emb_longo_panica() {
        let d = 2;
        let hc = 2;
        let kern = 2;
        let dil = 1;
        let p = pesos(d, hc, kern, dil, 1);
        let mut st = estado(d, hc, kern, dil);
        let ple_emb = [0.3f32, -0.7, 1.1, 0.0];
        let mut fluxos = [0.5f32, -0.2, 0.9, 0.4];
        fundir(&p, &mut st, &ple_emb, &mut fluxos);
    }
}
