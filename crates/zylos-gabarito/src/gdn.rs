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
    let canais = 2 * hk * dk + hv * dv;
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
