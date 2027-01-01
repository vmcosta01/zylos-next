//! Mistura de entrada e combinação de saída das hiperconexões (hc_pre_mix / hc_post_combine).
#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos: a conta segue a fórmula do gabarito"
)]

use crate::linear::Linear;
use crate::paralelo;
use crate::passada::ErroPassada;

/// Pesos de um `hc_pre_mix`: norma agrupada por fluxo, projeção de
/// posto baixo (down), projeção de volta (up) e pesos de porta por fluxo.
#[derive(Clone, Debug)]
pub struct PesosHcMotor {
    /// Peso efetivo da norma agrupada (tamanho `hc * dim`, um trecho por fluxo).
    pub norm: Vec<f32>,
    /// Projeção de entrada: `posto + hc` linhas × `hc * dim` colunas.
    /// As primeiras `posto` linhas são o down; as últimas `hc` são o inject.
    pub down: Linear,
    /// Projeção de saída: `hc * dim` linhas × `posto` colunas.
    pub up: Linear,
    /// Número de fluxos (4 no Qwen4).
    pub hc: usize,
    /// Dimensão do vetor oculto (2048 no Qwen4).
    pub dim: usize,
    /// Posto baixo da mistura (256 no Qwen4).
    pub posto: usize,
    /// Epsilon da norma RMS.
    pub eps: f32,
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

/// `hc_pre_mix`: mistura os `hc` fluxos em um único vetor de entrada
/// para o bloco e devolve os `inject` por fluxo.
pub fn misturar_entrada(
    p: &PesosHcMotor,
    fluxos: &[f32],
) -> Result<(Vec<f32>, Vec<f32>), ErroPassada> {
    misturar_entrada_com(p, fluxos, 1)
}

/// [`misturar_entrada`] de vários fluxos numa ida e volta à placa, quando a
/// mistura está lá. `None`: faça um por um (na CPU ou na placa).
pub fn misturar_na_placa(
    p: &PesosHcMotor,
    fluxos: &[Vec<f32>],
) -> Option<Vec<(Vec<f32>, Vec<f32>)>> {
    if fluxos.len() < 2 {
        return None;
    }
    let h = crate::acelerador::hc_na_placa(p)?;
    let refs: Vec<&[f32]> = fluxos.iter().map(Vec::as_slice).collect();
    crate::acelerador::contar(1, || h.misturar_varios(&refs)).ok()
}

/// [`misturar_entrada`] com as duas projeções divididas entre até `tarefas` linhas de
/// execução, com o mesmo resultado, bit a bit.
pub fn misturar_entrada_com(
    p: &PesosHcMotor,
    fluxos: &[f32],
    tarefas: usize,
) -> Result<(Vec<f32>, Vec<f32>), ErroPassada> {
    let hc = p.hc;
    let dim = p.dim;
    if fluxos.len() != hc * dim {
        return Err(ErroPassada::Tamanho {
            esperado: hc * dim,
            recebido: fluxos.len(),
        });
    }
    if p.norm.len() != hc * dim {
        return Err(ErroPassada::Tamanho {
            esperado: hc * dim,
            recebido: p.norm.len(),
        });
    }
    if p.down.linhas() != p.posto + hc || p.down.colunas() != hc * dim {
        return Err(ErroPassada::Tamanho {
            esperado: (p.posto + hc) * hc * dim,
            recebido: p.down.linhas() * p.down.colunas(),
        });
    }
    if p.up.linhas() != hc * dim || p.up.colunas() != p.posto {
        return Err(ErroPassada::Tamanho {
            esperado: hc * dim * p.posto,
            recebido: p.up.linhas() * p.up.colunas(),
        });
    }
    // Na placa, a mistura inteira é uma ida e volta. Erro da placa: a CPU
    // refaz a conta (não há estado a perder).
    if let Some(h) = crate::acelerador::hc_na_placa(p) {
        if let Ok(r) = crate::acelerador::contar(1, || h.misturar(fluxos)) {
            return Ok(r);
        }
    }
    let posto = p.posto;
    let inv_hc = 1.0f32 / hc as f32;

    // 1. Norma agrupada: um `rms_norm` por fluxo, sobre o
    // segmento `s * dim.. (s + 1) * dim` de `fluxos` e de `xn`.
    let mut xn = vec![0.0f32; hc * dim];
    for s in 0..hc {
        let n = rms_norm(
            &fluxos[s * dim..(s + 1) * dim],
            &p.norm[s * dim..(s + 1) * dim],
            p.eps,
        )?;
        xn[s * dim..(s + 1) * dim].copy_from_slice(&n);
    }

    // 2. Projeção de posto baixo (down + inject juntos).
    let lo_inj = p.down.matvec_com(&xn, tarefas)?;
    let mut lo = vec![0.0f32; posto];
    for i in 0..posto {
        lo[i] = silu(inv_hc * lo_inj[i]);
    }
    let mut inject = vec![0.0f32; hc];
    for s in 0..hc {
        inject[s] = inv_hc * lo_inj[posto + s];
    }

    // 3. Projeção de volta: uma porta por (fluxo, posição).
    let gate = p.up.matvec_com(&lo, tarefas)?;

    // 4. Média sobre os fluxos, ponderada por `sigmoid(porta)`.
    let passo = dim.div_ceil(tarefas.max(1)).max(1);
    let partes = paralelo::por_indice(dim.div_ceil(passo), tarefas, |parte| {
        let posicoes = parte * passo..((parte + 1) * passo).min(dim);
        let media = |j: usize| {
            let mut soma = 0.0f32;
            for s in 0..hc {
                let idx = s * dim + j;
                soma += xn[idx] * sigmoid(gate[idx]);
            }
            inv_hc * soma
        };
        Ok(posicoes.map(media).collect::<Vec<f32>>())
    })?;
    Ok((partes.concat(), inject))
}

/// `hc_post_combine`: cada fluxo `s` recebe
/// `res_s += 2 * sigmoid(inject_s) * saida_bloco`.
pub fn combinar_saida(
    fluxos: &mut [f32],
    saida: &[f32],
    inject: &[f32],
    hc: usize,
    dim: usize,
) -> Result<(), ErroPassada> {
    if fluxos.len() != hc * dim {
        return Err(ErroPassada::Tamanho {
            esperado: hc * dim,
            recebido: fluxos.len(),
        });
    }
    if saida.len() != dim {
        return Err(ErroPassada::Tamanho {
            esperado: dim,
            recebido: saida.len(),
        });
    }
    if inject.len() != hc {
        return Err(ErroPassada::Tamanho {
            esperado: hc,
            recebido: inject.len(),
        });
    }
    for s in 0..hc {
        let w = 2.0f32 * sigmoid(inject[s]);
        let base = s * dim;
        for j in 0..dim {
            fluxos[base + j] += w * saida[j];
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_gabarito::hiperconexoes::{
        combinar_saida as gab_combinar, misturar_entrada as gab_misturar, PesosHc,
    };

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
    fn montar(hc: usize, dim: usize, posto: usize) -> (PesosHcMotor, PesosHc) {
        let mut lcg = Lcg(0x1234_5678_9abc_def0);
        let mut norm = vec![0.0f32; hc * dim];
        lcg.preencher(&mut norm);
        let mut down = vec![0.0f32; (posto + hc) * hc * dim];
        lcg.preencher(&mut down);
        let mut up = vec![0.0f32; hc * dim * posto];
        lcg.preencher(&mut up);
        let motor = PesosHcMotor {
            norm: norm.clone(),
            down: Linear::f32(&down, posto + hc, hc * dim).unwrap(),
            up: Linear::f32(&up, hc * dim, posto).unwrap(),
            hc,
            dim,
            posto,
            eps: 1e-6,
        };
        let gabarito = PesosHc {
            norm,
            down,
            up,
            hc,
            dim,
            posto,
            eps: 1e-6,
        };
        (motor, gabarito)
    }

    /// `misturar_entrada` igual ao gabarito.
    #[test]
    fn misturar_igual_ao_gabarito() {
        let hc = 4;
        let dim = 64;
        let posto = 8;
        let (motor, gabarito) = montar(hc, dim, posto);
        let mut lcg = Lcg(0xdead_beef_cafe_f00d);
        let mut fluxos = vec![0.0f32; hc * dim];
        lcg.preencher(&mut fluxos);
        let (entrada, inject) = misturar_entrada(&motor, &fluxos).unwrap();
        let (entrada_g, inject_g) = gab_misturar(&gabarito, &fluxos);
        assert!(erro_relativo_l2(&entrada, &entrada_g) <= 1e-5);
        assert!(erro_relativo_l2(&inject, &inject_g) <= 1e-5);
    }

    /// `combinar_saida` igual ao gabarito.
    #[test]
    fn combinar_igual_ao_gabarito() {
        let hc = 4;
        let dim = 64;
        let mut lcg = Lcg(0x0bad_f00d_1234_5678);
        let mut fluxos = vec![0.0f32; hc * dim];
        lcg.preencher(&mut fluxos);
        let mut saida = vec![0.0f32; dim];
        lcg.preencher(&mut saida);
        let mut inject = vec![0.0f32; hc];
        lcg.preencher(&mut inject);
        let mut esperado = fluxos.clone();
        gab_combinar(&mut esperado, &saida, &inject, hc, dim);
        combinar_saida(&mut fluxos, &saida, &inject, hc, dim).unwrap();
        assert!(erro_relativo_l2(&fluxos, &esperado) <= 1e-5);
    }

    /// Tamanhos errados dão erro sem pânico.
    #[test]
    fn tamanhos_errados_dao_erro() {
        let hc = 4;
        let dim = 64;
        let posto = 8;
        let (motor, _) = montar(hc, dim, posto);
        let fluxos_curto = vec![0.0f32; hc * dim - 1];
        assert!(misturar_entrada(&motor, &fluxos_curto).is_err());
        let mut fluxos = vec![0.0f32; hc * dim];
        let saida = vec![0.0f32; dim];
        let inject = vec![0.0f32; hc];
        assert!(combinar_saida(&mut fluxos, &saida[..dim - 1], &inject, hc, dim).is_err());
        assert!(combinar_saida(&mut fluxos, &saida, &inject[..hc - 1], hc, dim).is_err());
    }
}
