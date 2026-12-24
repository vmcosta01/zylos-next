//! Gated DeltaNet (atenção linear) do Qwen4, um token por vez (F81.1, tarefa 3).
//! Conferido contra a referência em CPU do loopy (MIT/Apache): mapa de cabeças V→K,
//! L2 com eps dentro da raiz e porta da saída com sigmoid (não SiLU).

#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos de propósito: o gabarito precisa ser lido como a fórmula"
)]

use crate::operacoes::{l2_norm, matvec, rms_norm, sigmoid, silu, softplus};

/// Ordem das cabeças V no arquivo de pesos: muda qual cabeça K cada V usa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    Gguf,
    Safetensors,
}

pub struct PesosGdn {
    pub dim: usize,
    pub hk: usize,
    pub hv: usize,
    pub dk: usize,
    pub dv: usize,
    pub layout: Layout,
    pub w_qkv: Vec<f32>,
    pub w_z: Vec<f32>,
    pub w_a: Vec<f32>,
    pub w_b: Vec<f32>,
    pub conv: Vec<f32>,
    pub a_log: Vec<f32>,
    pub dt_bias: Vec<f32>,
    /// Peso do RMSNorm da saída, tamanho dv, o mesmo para todas as cabeças.
    pub w_norm: Vec<f32>,
    pub w_out: Vec<f32>,
    pub eps: f32,
}

pub struct EstadoGdn {
    pub conv: Vec<f32>,
    pub s: Vec<f32>,
}

impl EstadoGdn {
    pub fn novo(canais: usize, hv: usize, dk: usize, dv: usize) -> Self {
        Self {
            conv: vec![0.0; canais * 3],
            s: vec![0.0; hv * dk * dv],
        }
    }
}

pub fn passo(p: &PesosGdn, estado: &mut EstadoGdn, x: &[f32]) -> Vec<f32> {
    let hk = p.hk;
    let hv = p.hv;
    let dk = p.dk;
    let dv = p.dv;
    assert!(
        hk > 0 && hv.is_multiple_of(hk),
        "hv precisa ser múltiplo de hk"
    );
    let canais = 2 * hk * dk + hv * dv;
    assert_eq!(
        estado.conv.len(),
        3 * canais,
        "estado da convolução com tamanho errado"
    );
    assert_eq!(estado.s.len(), hv * dk * dv, "estado S com tamanho errado");
    let qkv = matvec(&p.w_qkv, canais, p.dim, x);
    let z = matvec(&p.w_z, hv * dv, p.dim, x);
    let a = matvec(&p.w_a, hv, p.dim, x);
    let b = matvec(&p.w_b, hv, p.dim, x);

    let mut conv_out = vec![0.0f32; canais];
    for c in 0..canais {
        let mut acc = 0.0f32;
        for k in 0..3 {
            acc += p.conv[c * 4 + k] * estado.conv[k * canais + c];
        }
        acc += p.conv[c * 4 + 3] * qkv[c];
        conv_out[c] = silu(acc);
    }
    estado.conv.copy_within(canais..3 * canais, 0);
    estado.conv[2 * canais..3 * canais].copy_from_slice(&qkv);

    let mut q = vec![0.0f32; hk * dk];
    let mut k = vec![0.0f32; hk * dk];
    let mut v = vec![0.0f32; hv * dv];
    for h in 0..hk {
        q[h * dk..(h + 1) * dk].copy_from_slice(&conv_out[h * dk..(h + 1) * dk]);
    }
    for h in 0..hk {
        k[h * dk..(h + 1) * dk].copy_from_slice(&conv_out[(hk + h) * dk..(hk + h + 1) * dk]);
    }
    for h in 0..hv {
        v[h * dv..(h + 1) * dv]
            .copy_from_slice(&conv_out[2 * hk * dk + h * dv..2 * hk * dk + (h + 1) * dv]);
    }
    for h in 0..hk {
        let qh = l2_norm(&q[h * dk..(h + 1) * dk], p.eps);
        q[h * dk..(h + 1) * dk].copy_from_slice(&qh);
        let kh = l2_norm(&k[h * dk..(h + 1) * dk], p.eps);
        k[h * dk..(h + 1) * dk].copy_from_slice(&kh);
    }
    let escala_q = 1.0f32 / (dk as f32).sqrt();
    for val in q.iter_mut() {
        *val *= escala_q;
    }

    let mut saida = vec![0.0f32; hv * dv];
    for h in 0..hv {
        let kh = match p.layout {
            Layout::Gguf => h % hk,
            Layout::Safetensors => h / (hv / hk),
        };
        let g = -p.a_log[h].exp() * softplus(a[h] + p.dt_bias[h]);
        let beta = sigmoid(b[h]);
        let decaimento = g.exp();
        let qh = &q[kh * dk..(kh + 1) * dk];
        let kh_vec = &k[kh * dk..(kh + 1) * dk];
        let vh = &v[h * dv..(h + 1) * dv];
        // S_h é [dv x dk]: índice j*dk + i, linha j (saída) e coluna i (chave).
        let base = h * dk * dv;
        for j in 0..dv {
            let mut kv = 0.0f32;
            for i in 0..dk {
                let idx = base + j * dk + i;
                estado.s[idx] *= decaimento;
                kv += estado.s[idx] * kh_vec[i];
            }
            let delta = (vh[j] - kv) * beta;
            let mut acc = 0.0f32;
            for i in 0..dk {
                let idx = base + j * dk + i;
                estado.s[idx] += kh_vec[i] * delta;
                acc += estado.s[idx] * qh[i];
            }
            saida[h * dv + j] = acc;
        }
    }

    let mut norm = vec![0.0f32; hv * dv];
    for h in 0..hv {
        let o = rms_norm(&saida[h * dv..(h + 1) * dv], &p.w_norm, p.eps);
        for j in 0..dv {
            norm[h * dv + j] = o[j] * sigmoid(z[h * dv + j]);
        }
    }
    matvec(&p.w_out, p.dim, hv * dv, &norm)
}

#[cfg(test)]
mod testes {
    use super::*;

    // Pesos de identidade para o teste manual: cada linha de w_qkv é um e_i.
    fn pesos_identidade(dim: usize, hk: usize, hv: usize, dk: usize, dv: usize) -> PesosGdn {
        let canais = 2 * hk * dk + hv * dv;
        let mut w_qkv = vec![0.0f32; canais * dim];
        for r in 0..canais {
            w_qkv[r * dim + r % dim] = 1.0;
        }
        let mut w_z = vec![0.0f32; hv * dv * dim];
        for r in 0..hv * dv {
            w_z[r * dim + r % dim] = 1.0;
        }
        let mut w_a = vec![0.0f32; hv * dim];
        for r in 0..hv {
            w_a[r * dim + r % dim] = 1.0;
        }
        let mut w_b = vec![0.0f32; hv * dim];
        for r in 0..hv {
            w_b[r * dim + r % dim] = 1.0;
        }
        let mut w_out = vec![0.0f32; dim * hv * dv];
        for r in 0..dim {
            w_out[r * hv * dv + r] = 1.0;
        }
        PesosGdn {
            dim,
            hk,
            hv,
            dk,
            dv,
            layout: Layout::Gguf,
            w_qkv,
            w_z,
            w_a,
            w_b,
            conv: vec![0.0; canais * 4],
            a_log: vec![0.0; hv],
            dt_bias: vec![0.0; hv],
            w_norm: vec![1.0; dv],
            w_out,
            eps: 1e-6,
        }
    }

    #[test]
    fn segundo_token_depende_do_primeiro() {
        let mut p = pesos_identidade(2, 1, 2, 2, 2);
        for c in 0..(2 * 2 + 2 * 2) {
            p.conv[c * 4 + 3] = 1.0;
        }
        let x1 = [0.5f32, -0.25];
        let x2 = [0.3f32, 0.1];
        let mut e1 = EstadoGdn::novo(8, 2, 2, 2);
        let _ = passo(&p, &mut e1, &x1);
        let saida_com_hist = passo(&p, &mut e1, &x2);
        let mut e2 = EstadoGdn::novo(8, 2, 2, 2);
        let saida_sem_hist = passo(&p, &mut e2, &x2);
        assert_ne!(saida_com_hist, saida_sem_hist);
    }

    #[test]
    fn g_negativo_e_estado_finito_1000_passos() {
        let mut p = pesos_identidade(2, 1, 2, 2, 2);
        for c in 0..(2 * 2 + 2 * 2) {
            p.conv[c * 4 + 3] = 1.0;
        }
        let mut estado = EstadoGdn::novo(8, 2, 2, 2);
        let mut rng: u64 = 0x9E3779B97F4A7C15;
        let mut next = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        for _ in 0..1000 {
            let x = [
                (next() % 2000) as f32 / 1000.0 - 1.0,
                (next() % 2000) as f32 / 1000.0 - 1.0,
            ];
            let _ = passo(&p, &mut estado, &x);
            for &v in &estado.s {
                assert!(v.is_finite(), "estado não finito: {v}");
            }
        }
        // g = -exp(a_log)·softplus(...) ≤ 0: softplus > 0 e exp > 0.
        for h in 0..p.hv {
            let g = -p.a_log[h].exp() * softplus(0.0 + p.dt_bias[h]);
            assert!(g <= 0.0, "g positivo: {g}");
        }
    }
    // Gerador LCG determinístico: estado u64, valores em [-1, 1).
    fn lcg_valor(estado: &mut u64) -> f32 {
        *estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bits = (*estado >> 11) as u32;
        (bits % 2000) as f32 / 1000.0 - 1.0
    }

    // Preenche uma matriz linha a linha com valores distintos do LCG.
    fn matriz_lcg(linhas: usize, colunas: usize, estado: &mut u64) -> Vec<f32> {
        (0..linhas * colunas).map(|_| lcg_valor(estado)).collect()
    }

    #[test]
    fn token_unico_contra_conta_manual() {
        let (dim, hk, hv, dk, dv) = (2, 1, 2, 2, 2);
        let canais = 2 * hk * dk + hv * dv; // 8
                                            // Pesos à mão, todos distintos: cada linha/canal tem seu próprio valor.
        let w_qkv = vec![
            // q: 2 linhas
            0.31, -0.17, 0.43, 0.29, // k: 2 linhas
            -0.11, 0.53, 0.37, -0.41, // v cabeça 0: 2 linhas
            0.19, 0.23, -0.47, 0.13, // v cabeça 1: 2 linhas
            0.61, -0.31, -0.07, 0.49,
        ];
        let w_z = vec![0.13, -0.19, 0.27, 0.11, -0.23, 0.37, 0.41, -0.17];
        let w_a = vec![0.53, -0.29, -0.11, 0.47];
        let w_b = vec![-0.31, 0.19, 0.43, -0.23];
        let w_out = vec![0.17, -0.13, 0.29, -0.41, -0.23, 0.37, 0.11, -0.19];
        let mut conv = vec![0.0f32; canais * 4];
        for c in 0..canais {
            conv[c * 4 + 3] = 1.0; // só o último tap: conv_out = silu(qkv)
        }
        let p = PesosGdn {
            dim,
            hk,
            hv,
            dk,
            dv,
            layout: Layout::Gguf,
            w_qkv,
            w_z,
            w_a,
            w_b,
            conv,
            a_log: vec![0.21, -0.13],
            dt_bias: vec![0.11, -0.07],
            w_norm: vec![0.9, 1.1],
            w_out,
            eps: 1e-6,
        };
        let x = [0.5f32, -0.25];
        let mut estado = EstadoGdn::novo(canais, hv, dk, dv);
        let obtido = passo(&p, &mut estado, &x);

        // Conta manual, passo a passo, repetindo as fórmulas do código.
        let silu = |v: f32| v / (1.0 + (-v).exp());
        let sigmoid = |v: f32| 1.0 / (1.0 + (-v).exp());
        let softplus = |v: f32| if v > 20.0 { v } else { (v.exp() + 1.0).ln() };
        let matvec = |m: &[f32], linhas: usize, colunas: usize, x: &[f32]| -> Vec<f32> {
            (0..linhas)
                .map(|r| (0..colunas).map(|c| m[r * colunas + c] * x[c]).sum())
                .collect()
        };
        let qkv = matvec(&p.w_qkv, canais, dim, &x);
        let z = matvec(&p.w_z, hv * dv, dim, &x);
        let a = matvec(&p.w_a, hv, dim, &x);
        let b = matvec(&p.w_b, hv, dim, &x);
        // Estado zero: conv_out = silu(qkv).
        let conv_out: Vec<f32> = qkv.iter().map(|&v| silu(v)).collect();
        let mut q = conv_out[0..hk * dk].to_vec();
        let mut k = conv_out[hk * dk..2 * hk * dk].to_vec();
        let v = conv_out[2 * hk * dk..].to_vec();
        // L2 com eps dentro da raiz, depois escala 1/sqrt(dk) só no q.
        for h in 0..hk {
            let norma =
                (q[h * dk..(h + 1) * dk].iter().map(|&t| t * t).sum::<f32>() + p.eps).sqrt();
            for t in &mut q[h * dk..(h + 1) * dk] {
                *t /= norma;
            }
            let norma =
                (k[h * dk..(h + 1) * dk].iter().map(|&t| t * t).sum::<f32>() + p.eps).sqrt();
            for t in &mut k[h * dk..(h + 1) * dk] {
                *t /= norma;
            }
        }
        for t in &mut q {
            *t *= 1.0f32 / (dk as f32).sqrt();
        }
        // Estado s zero: decaimento não muda nada; delta = v * beta.
        let mut saida = vec![0.0f32; hv * dv];
        for h in 0..hv {
            let kh = h % hk; // Layout::Gguf
            let g = -p.a_log[h].exp() * softplus(a[h] + p.dt_bias[h]);
            let beta = sigmoid(b[h]);
            let decaimento = g.exp();
            let mut s = vec![0.0f32; dk * dv];
            for j in 0..dv {
                let mut kv = 0.0f32;
                for i in 0..dk {
                    s[j * dk + i] *= decaimento;
                    kv += s[j * dk + i] * k[kh * dk + i];
                }
                let delta = (v[h * dv + j] - kv) * beta;
                let mut acc = 0.0f32;
                for i in 0..dk {
                    s[j * dk + i] += k[kh * dk + i] * delta;
                    acc += s[j * dk + i] * q[kh * dk + i];
                }
                saida[h * dv + j] = acc;
            }
        }
        // RMSNorm por cabeça com w_norm, depois porta sigmoid(z).
        let mut norm = vec![0.0f32; hv * dv];
        for h in 0..hv {
            let media = saida[h * dv..(h + 1) * dv]
                .iter()
                .map(|&t| t * t)
                .sum::<f32>()
                / dv as f32;
            let norma = (media + p.eps).sqrt();
            for j in 0..dv {
                norm[h * dv + j] = saida[h * dv + j] / norma * p.w_norm[j] * sigmoid(z[h * dv + j]);
            }
        }
        let esperado = matvec(&p.w_out, dim, hv * dv, &norm);
        assert_eq!(obtido.len(), esperado.len());
        for (i, (&o, &e)) in obtido.iter().zip(esperado.iter()).enumerate() {
            assert!((o - e).abs() < 1e-5, "índice {i}: obtido={o} esperado={e}");
        }
    }

    #[test]
    fn layout_muda_saida() {
        let (dim, hk, hv, dk, dv) = (2, 2, 4, 2, 2);
        let canais = 2 * hk * dk + hv * dv; // 16
        let mut rng: u64 = 0x9E3779B97F4A7C15;
        let mut p = PesosGdn {
            dim,
            hk,
            hv,
            dk,
            dv,
            layout: Layout::Gguf,
            w_qkv: matriz_lcg(canais, dim, &mut rng),
            w_z: matriz_lcg(hv * dv, dim, &mut rng),
            w_a: matriz_lcg(hv, dim, &mut rng),
            w_b: matriz_lcg(hv, dim, &mut rng),
            conv: vec![0.0; canais * 4],
            a_log: (0..hv).map(|_| lcg_valor(&mut rng)).collect(),
            dt_bias: (0..hv).map(|_| lcg_valor(&mut rng)).collect(),
            w_norm: vec![1.0; dv],
            w_out: matriz_lcg(dim, hv * dv, &mut rng),
            eps: 1e-6,
        };
        for c in 0..canais {
            p.conv[c * 4 + 3] = 1.0; // só o último tap
        }
        let x = [0.5f32, -0.25];
        let mut e1 = EstadoGdn::novo(canais, hv, dk, dv);
        p.layout = Layout::Gguf;
        let s1 = passo(&p, &mut e1, &x);
        let mut e2 = EstadoGdn::novo(canais, hv, dk, dv);
        p.layout = Layout::Safetensors;
        let s2 = passo(&p, &mut e2, &x);
        assert_ne!(s1, s2, "layout não mudou a saída: {s1:?} vs {s2:?}");
    }
}
