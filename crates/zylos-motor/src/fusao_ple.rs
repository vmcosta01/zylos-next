//! Fusão PLE (per-layer embedding) no motor: projeções key/value, normas
//! agrupadas, porta sigmoid e convolução causal depthwise dilatada.
#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos: a conta segue a fórmula do gabarito"
)]

use crate::linear::Linear;
use crate::passada::ErroPassada;

/// Pesos da fusão PLE (só na camada indicada, antes da mistura de entrada).
/// Layouts em ordem de linhas: `matvec(m, linhas, colunas, x)`.
#[derive(Clone, Debug)]
pub struct PesosPleMotor {
    /// Projeção key: [hc dim, ple_dim] (saída 8192 = 4 2048).
    pub ple_key: Linear,
    /// Projeção value: [dim, ple_dim] (saída 2048).
    pub ple_value: Linear,
    /// Peso da norma agrupada da key (`hc dim` entradas, um por elemento).
    pub norm_key: Vec<f32>,
    /// Peso da norma agrupada da query (`hc dim` entradas, um por elemento).
    pub norm_query: Vec<f32>,
    /// Peso da norma agrupada pré-convolução (`hc dim` entradas, um por elemento).
    pub norm_conv: Vec<f32>,
    /// Pesos da convolução depthwise: [hc dim, kern], tap `k` do canal `c` em `c kern + k`.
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
/// `hist` slots de `hc dim` amostras, índice 0 = mais antigo (`t-9`), 8 = `t-1`.
#[derive(Clone, Debug)]
pub struct EstadoPleMotor {
    /// Histórico: `hist hc dim` amostras, zero-inicializado.
    pub historico: Vec<f32>,
    /// Tamanho do kernel (4).
    pub kern: usize,
    /// Dilatação (3).
    pub dil: usize,
}

impl EstadoPleMotor {
    /// Cria o estado zerado com `hist = (kern - 1) * dil` slots de `hc dim`.
    pub fn novo(dim: usize, hc: usize, kern: usize, dil: usize) -> Self {
        let hist = (kern - 1) * dil;
        Self {
            historico: vec![0.0; hist * hc * dim],
            kern,
            dil,
        }
    }

    /// Zera o histórico, mantendo `kern` e `dil`.
    pub fn zerar(&mut self) {
        self.historico.fill(0.0);
    }
}

/// Sigmóide: 1 / (1 + e^(-x)).
fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// SiLU: x   sigmoid(x).
fn silu(x: f32) -> f32 {
    x * sigmoid(x)
}

/// RMSNorm: y_i = x_i / sqrt(média(x²) + eps)   w_i.
fn rms_norm(x: &[f32], w: &[f32], eps: f32) -> Result<Vec<f32>, ErroPassada> {
    if x.len() != w.len() {
        return Err(ErroPassada::Tamanho {
            esperado: w.len(),
            recebido: x.len(),
        });
    }
    let n = x.len();
    let mut soma_quadrados = 0.0f32;
    for &v in x {
        soma_quadrados += v * v;
    }
    let media = if n == 0 {
        0.0
    } else {
        soma_quadrados / n as f32
    };
    let escala = 1.0 / (media + eps).sqrt();
    let mut saida = Vec::with_capacity(n);
    for i in 0..n {
        saida.push(x[i] * escala * w[i]);
    }
    Ok(saida)
}

/// Norma RMS agrupada: cada fluxo `s` é normalizado separadamente sobre `dim`,
/// com o peso do próprio trecho `w[s dim..(s+1) dim]`.
fn norma_agrupada(
    x: &[f32],
    w: &[f32],
    dim: usize,
    hc: usize,
    eps: f32,
) -> Result<Vec<f32>, ErroPassada> {
    if x.len() != hc * dim {
        return Err(ErroPassada::Tamanho {
            esperado: hc * dim,
            recebido: x.len(),
        });
    }
    if w.len() != hc * dim {
        return Err(ErroPassada::Tamanho {
            esperado: hc * dim,
            recebido: w.len(),
        });
    }
    let mut saida = Vec::with_capacity(hc * dim);
    for s in 0..hc {
        let lo = s * dim;
        saida.extend(rms_norm(&x[lo..lo + dim], &w[lo..lo + dim], eps)?);
    }
    Ok(saida)
}

/// Funde `ple_emb` em `fluxos` (hc dim, alterado no lugar).
/// `ple_emb` tem `dim_chave` amostras; `fluxos` é `res_hc` [hc, dim].
pub fn fundir(
    p: &PesosPleMotor,
    estado: &mut EstadoPleMotor,
    ple_emb: &[f32],
    fluxos: &mut [f32],
) -> Result<(), ErroPassada> {
    let projetadas = projetar(p, &[ple_emb], 1)?;
    for projetada in &projetadas {
        fundir_projetada(p, estado, projetada, fluxos)?;
    }
    Ok(())
}

/// Projeções de um token na fusão PLE: tudo o que lê os pesos grandes.
#[derive(Clone, Debug)]
pub struct EntradaPle {
    key: Vec<f32>,
    value: Vec<f32>,
}

/// Calcula as projeções de vários tokens, com até `tarefas` linhas de execução.
pub fn projetar(
    p: &PesosPleMotor,
    ple_embs: &[&[f32]],
    tarefas: usize,
) -> Result<Vec<EntradaPle>, ErroPassada> {
    let keys = p.ple_key.matmat_com(ple_embs, tarefas)?;
    let values = p.ple_value.matmat_com(ple_embs, tarefas)?;
    Ok(keys
        .into_iter()
        .zip(values)
        .map(|(key, value)| EntradaPle { key, value })
        .collect())
}

/// [`fundir`] com um token já projetado. Não lê pesos grandes.
pub fn fundir_projetada(
    p: &PesosPleMotor,
    estado: &mut EstadoPleMotor,
    projetada: &EntradaPle,
    fluxos: &mut [f32],
) -> Result<(), ErroPassada> {
    let (key_raw, value) = (&projetada.key, &projetada.value);
    let d = p.dim;
    let hc = p.hc;
    let hc_dim = hc * d;
    let hist = (estado.kern - 1) * estado.dil;
    if fluxos.len() != hc_dim {
        return Err(ErroPassada::Tamanho {
            esperado: hc_dim,
            recebido: fluxos.len(),
        });
    }
    if p.conv1d.len() != hc_dim * estado.kern {
        return Err(ErroPassada::Tamanho {
            esperado: hc_dim * estado.kern,
            recebido: p.conv1d.len(),
        });
    }
    if estado.historico.len() != hist * hc_dim {
        return Err(ErroPassada::Tamanho {
            esperado: hist * hc_dim,
            recebido: estado.historico.len(),
        });
    }
    if value.len() != d {
        return Err(ErroPassada::Tamanho {
            esperado: d,
            recebido: value.len(),
        });
    }

    // 1. As projeções já vêm prontas: key -> [hc dim], value -> [dim].
    // 2. Normas agrupadas de key e query (res_hc), peso por fluxo.
    let key = norma_agrupada(key_raw, &p.norm_key, d, hc, p.eps)?;
    let query = norma_agrupada(fluxos, &p.norm_query, d, hc, p.eps)?;

    // 3. Porta sigmoid do sinal raiz, por fluxo.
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
        // gate = sigmoid(sgn   sqrt(max(|dot|, 1e-6))).
        let gate_s = sigmoid(sgn * dot.abs().max(1e-6).sqrt());
        // 4. Broadcast do value sobre os fluxos e aplicação da porta.
        for i in 0..d {
            gated[lo + i] = value[i] * gate_s;
        }
    }

    // 5. Norma agrupada pré-convolução sobre `gated`.
    let normed = norma_agrupada(&gated, &p.norm_conv, d, hc, p.eps)?;

    // 6. Convolução causal depthwise dilatada: tap k lê t - (kern-1-k) dil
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
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_gabarito::fusao_ple::{fundir as gab_fundir, EstadoPle, PesosPle};

    /// Gerador linear congruente determinístico.
    struct Lcg(u64);

    impl Lcg {
        /// Avança o gerador e devolve um valor em [-1, 1).
        fn proximo(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bits = (self.0 >> 33) as u32;
            (bits as f32 / u32::MAX as f32) * 2.0 - 1.0
        }

        /// Preenche `v` com valores de LCG.
        fn preencher(&mut self, v: &mut [f32]) {
            for x in v.iter_mut() {
                *x = self.proximo();
            }
        }
    }

    /// Erro relativo L2 entre `a` e `b`.
    fn erro_relativo_l2(a: &[f32], b: &[f32]) -> f32 {
        let mut num = 0.0f32;
        let mut den = 0.0f32;
        for i in 0..a.len() {
            let d = a[i] - b[i];
            num += d * d;
            den += b[i] * b[i];
        }
        if den == 0.0 {
            return num.sqrt();
        }
        (num / den).sqrt()
    }

    /// Monta os pesos do motor e do gabarito com os mesmos valores.
    fn montar(dim: usize, hc: usize, dim_chave: usize, kern: usize) -> (PesosPleMotor, PesosPle) {
        let mut lcg = Lcg(0x1357_9bdf_2468_ace0);
        let mut ple_key = vec![0.0f32; hc * dim * dim_chave];
        lcg.preencher(&mut ple_key);
        let mut ple_value = vec![0.0f32; dim * dim_chave];
        lcg.preencher(&mut ple_value);
        let mut norm_key = vec![0.0f32; hc * dim];
        lcg.preencher(&mut norm_key);
        let mut norm_query = vec![0.0f32; hc * dim];
        lcg.preencher(&mut norm_query);
        let mut norm_conv = vec![0.0f32; hc * dim];
        lcg.preencher(&mut norm_conv);
        let mut conv1d = vec![0.0f32; hc * dim * kern];
        lcg.preencher(&mut conv1d);
        let motor = PesosPleMotor {
            ple_key: Linear::f32(&ple_key, hc * dim, dim_chave).unwrap(),
            ple_value: Linear::f32(&ple_value, dim, dim_chave).unwrap(),
            norm_key: norm_key.clone(),
            norm_query: norm_query.clone(),
            norm_conv: norm_conv.clone(),
            conv1d: conv1d.clone(),
            dim,
            hc,
            dim_chave,
            eps: 1e-6,
        };
        let gabarito = PesosPle {
            ple_key,
            ple_value,
            norm_key,
            norm_query,
            norm_conv,
            conv1d,
            dim,
            hc,
            dim_chave,
            eps: 1e-6,
        };
        (motor, gabarito)
    }

    /// `fundir` igual ao gabarito por 5 tokens seguidos, com o histórico carregando.
    #[test]
    fn fundir_igual_ao_gabarito_com_historico() {
        let dim = 64;
        let hc = 4;
        let dim_chave = 16;
        let kern = 4;
        let dil = 3;
        let (motor, gabarito) = montar(dim, hc, dim_chave, kern);
        let mut estado = EstadoPleMotor::novo(dim, hc, kern, dil);
        let mut estado_g = EstadoPle::novo(dim, hc, kern, dil);
        let mut lcg = Lcg(0xfeed_face_1357_9bdf);
        let mut fluxos = vec![0.0f32; hc * dim];
        lcg.preencher(&mut fluxos);
        let mut fluxos_g = fluxos.clone();
        for _ in 0..5 {
            let mut ple_emb = vec![0.0f32; dim_chave];
            lcg.preencher(&mut ple_emb);
            fundir(&motor, &mut estado, &ple_emb, &mut fluxos).unwrap();
            gab_fundir(&gabarito, &mut estado_g, &ple_emb, &mut fluxos_g);
            assert!(erro_relativo_l2(&fluxos, &fluxos_g) <= 1e-5);
        }
        assert!(erro_relativo_l2(&estado.historico, &estado_g.historico) <= 1e-5);
    }

    /// Tamanhos errados dão erro sem pânico.
    #[test]
    fn tamanhos_errados_dao_erro() {
        let dim = 64;
        let hc = 4;
        let dim_chave = 16;
        let kern = 4;
        let dil = 3;
        let (motor, _) = montar(dim, hc, dim_chave, kern);
        let mut estado = EstadoPleMotor::novo(dim, hc, kern, dil);
        let mut fluxos = vec![0.0f32; hc * dim];
        let ple_emb = vec![0.0f32; dim_chave];
        assert!(fundir(&motor, &mut estado, &ple_emb[..dim_chave - 1], &mut fluxos).is_err());
        assert!(fundir(&motor, &mut estado, &ple_emb, &mut fluxos[..hc * dim - 1]).is_err());
    }
}
