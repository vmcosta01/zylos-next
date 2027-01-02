//! Gated DeltaNet (atenção linear) do motor, um token por vez.
//!
//! Mesmo comportamento do gabarito `zylos_gabarito::gdn`: mapa de cabeças
//! V→K, L2 com eps dentro da raiz e porta da saída com sigmoid (não SiLU).

#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos de propósito: a conta segue a fórmula do gabarito"
)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::acelerador::{EntradaMisturada, ErroPlaca, GdnNaPlaca, HcNaPlaca};
use crate::feixe;
use crate::linear::Linear;
use crate::paralelo;
use crate::passada::ErroPassada;

fn erro_placa(e: ErroPlaca) -> ErroPassada {
    ErroPassada::Placa(e.to_string())
}

/// Ordem das cabeças V no arquivo de pesos: muda qual cabeça K cada V usa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutGdn {
    /// Cabeça K = `h % hk`.
    Gguf,
    /// Cabeça K = `h / (hv / hk)`.
    Safetensors,
}

/// Pesos do Gated DeltaNet do motor.
#[derive(Clone, Debug)]
pub struct PesosGdnMotor {
    /// Dimensão do modelo (entrada e saída).
    pub dim: usize,
    /// Número de cabeças de chave/consulta.
    pub hk: usize,
    /// Número de cabeças de valor.
    pub hv: usize,
    /// Dimensão da chave.
    pub dk: usize,
    /// Dimensão do valor.
    pub dv: usize,
    /// Layout das cabeças V no arquivo de pesos.
    pub layout: LayoutGdn,
    /// Projeção QKV.
    pub w_qkv: Linear,
    /// Projeção da porta `z`.
    pub w_z: Linear,
    /// Projeção do decaimento `a`.
    pub w_a: Linear,
    /// Projeção do beta `b`.
    pub w_b: Linear,
    /// Pesos da convolução de profundidade 3, por canal.
    pub conv: Vec<f32>,
    /// Log dos decaimentos por cabeça.
    pub a_log: Vec<f32>,
    /// Viés do decaimento por cabeça.
    pub dt_bias: Vec<f32>,
    /// Peso do RMSNorm da saída, tamanho `dv`, o mesmo para todas as cabeças.
    pub w_norm: Vec<f32>,
    /// Projeção de saída.
    pub w_out: Linear,
    /// Epsilon das normalizações.
    pub eps: f32,
}

/// Estado carregado entre tokens: histórico da convolução e matrizes `S`.
///
/// Durante a escrita, o estado pode morar na placa de vídeo
/// ([`EstadoGdnMotor::passo_na_placa`]); aí a cópia da RAM fica velha até
/// [`EstadoGdnMotor::trazer_da_placa`]. As contas na CPU, `clone` e as fotos
/// trazem o estado de volta antes de ler.
pub struct EstadoGdnMotor {
    conv: Vec<f32>,
    s: Vec<f32>,
    /// Identidade deste estado, para a placa saber de quem é o que ela guarda.
    id: u64,
    /// Camada da placa onde o estado está agora, se estiver.
    placa: Option<Arc<dyn GdnNaPlaca>>,
}

static PROXIMO_ID: AtomicU64 = AtomicU64::new(1);

fn novo_id() -> u64 {
    PROXIMO_ID.fetch_add(1, Ordering::Relaxed)
}

impl std::fmt::Debug for EstadoGdnMotor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EstadoGdnMotor")
            .field("conv", &self.conv.len())
            .field("s", &self.s.len())
            .field("na_placa", &self.placa.is_some())
            .finish()
    }
}

impl Clone for EstadoGdnMotor {
    /// A cópia fica na RAM, com o que está na placa se o estado morar lá.
    fn clone(&self) -> Self {
        let (mut conv, mut s) = (self.conv.clone(), self.s.clone());
        if let Some(g) = &self.placa {
            if let Err(e) = g.copiar(self.id, &mut conv, &mut s) {
                // Sem o estado verdadeiro, a cópia daria respostas erradas.
                panic!("não deu para copiar o estado GDN da placa: {e}");
            }
        }
        Self {
            conv,
            s,
            id: novo_id(),
            placa: None,
        }
    }
}

impl Drop for EstadoGdnMotor {
    fn drop(&mut self) {
        if let Some(g) = self.placa.take() {
            g.soltar(self.id);
        }
    }
}

impl EstadoGdnMotor {
    /// Cria um estado zerado para `canais` de convolução e `hv` cabeças.
    pub fn novo(canais: usize, hv: usize, dk: usize, dv: usize) -> Self {
        Self {
            conv: vec![0.0; canais * 3],
            s: vec![0.0; hv * dk * dv],
            id: novo_id(),
            placa: None,
        }
    }

    /// `true` quando o estado está morando na placa.
    pub fn na_placa(&self) -> bool {
        self.placa.is_some()
    }

    /// Traz o estado da placa para a RAM (se estiver lá) e libera a camada.
    pub fn trazer_da_placa(&mut self) -> Result<(), ErroPassada> {
        if let Some(g) = self.placa.take() {
            g.descarregar(self.id, &mut self.conv, &mut self.s)
                .map_err(erro_placa)?;
        }
        Ok(())
    }

    /// Uma palavra na camada `g` da placa: sobe o estado se ainda não está
    /// lá. `Ok(None)`: a camada está com outra conversa, e quem chamou faz a
    /// conta na CPU.
    pub fn passo_na_placa(
        &mut self,
        g: &Arc<dyn GdnNaPlaca>,
        x: &[f32],
    ) -> Result<Option<Vec<f32>>, ErroPassada> {
        if !self.levar_para(g)? {
            return Ok(None);
        }
        crate::acelerador::contar(1, || g.passo(self.id, x))
            .map(Some)
            .map_err(erro_placa)
    }

    /// Meia camada na placa numa ida e volta (veja
    /// [`GdnNaPlaca::meia_camada`]). `Ok(None)`: a camada está com outra
    /// conversa ou a placa não junta as peças; `fluxos` fica como estava.
    pub fn meia_camada_na_placa(
        &mut self,
        g: &Arc<dyn GdnNaPlaca>,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [f32],
    ) -> Result<Option<EntradaMisturada>, ErroPassada> {
        if !self.levar_para(g)? {
            return Ok(None);
        }
        crate::acelerador::contar_se(
            |r| u64::from(!matches!(r, Ok(None))),
            || g.meia_camada(self.id, hc_a, hc_f, fluxos),
        )
        .map_err(erro_placa)
    }

    /// [`Self::meia_camada_na_placa`] de várias palavras seguidas, numa ida e volta.
    pub(crate) fn meia_camada_varias(
        &mut self,
        g: &Arc<dyn GdnNaPlaca>,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [Vec<f32>],
    ) -> Result<Option<Vec<EntradaMisturada>>, ErroPassada> {
        if !self.levar_para(g)? {
            return Ok(None);
        }
        crate::acelerador::contar_se(
            |r| u64::from(!matches!(r, Ok(None))),
            || g.meia_camada_varias(self.id, hc_a, hc_f, fluxos),
        )
        .map_err(erro_placa)
    }

    /// Leva o estado para a camada `g` e guarda lá uma cópia dele, sem descer à RAM.
    /// `false`: a camada está com outra conversa ou a placa não guarda cópias.
    pub(crate) fn marcar_na_placa(&mut self, g: &Arc<dyn GdnNaPlaca>) -> Result<bool, ErroPassada> {
        Ok(self.levar_para(g)? && g.marcar(self.id).map_err(erro_placa)?)
    }

    /// Volta à cópia de [`Self::marcar_na_placa`]. Erro se o estado saiu da placa.
    pub(crate) fn voltar_na_placa(&self) -> Result<(), ErroPassada> {
        let g = self.placa.as_ref().ok_or_else(|| {
            ErroPassada::Placa("o estado saiu da placa com um rascunho aberto".into())
        })?;
        g.voltar(self.id).map_err(erro_placa)
    }

    /// Deixa o estado na camada `g` da placa. `false`: ela está com outra
    /// conversa, e o estado fica na RAM.
    fn levar_para(&mut self, g: &Arc<dyn GdnNaPlaca>) -> Result<bool, ErroPassada> {
        match &self.placa {
            Some(atual) if Arc::ptr_eq(atual, g) => Ok(true),
            _ => {
                self.trazer_da_placa()?;
                if !g
                    .carregar(self.id, &self.conv, &self.s)
                    .map_err(erro_placa)?
                {
                    return Ok(false);
                }
                self.placa = Some(Arc::clone(g));
                Ok(true)
            }
        }
    }

    /// Zera o histórico da convolução e as matrizes `S`.
    pub fn zerar(&mut self) {
        if let Some(g) = self.placa.take() {
            g.soltar(self.id);
        }
        self.conv.fill(0.0);
        self.s.fill(0.0);
    }

    /// Histórico da convolução, para fotografar o estado da conversa. Com o
    /// estado na placa, chame [`Self::trazer_da_placa`] antes.
    pub fn conv(&self) -> &[f32] {
        &self.conv
    }

    /// Matriz de estado S de todas as cabeças, para fotografar o estado da
    /// conversa. Com o estado na placa, chame [`Self::trazer_da_placa`] antes.
    pub fn s(&self) -> &[f32] {
        &self.s
    }

    /// Remonta o estado a partir de uma foto; os tamanhos têm de bater com `novo`.
    pub fn de_partes(
        conv: Vec<f32>,
        s: Vec<f32>,
        canais: usize,
        hv: usize,
        dk: usize,
        dv: usize,
    ) -> Result<Self, ErroPassada> {
        if conv.len() != canais * 3 {
            return Err(ErroPassada::Tamanho {
                esperado: canais * 3,
                recebido: conv.len(),
            });
        }
        if s.len() != hv * dk * dv {
            return Err(ErroPassada::Tamanho {
                esperado: hv * dk * dv,
                recebido: s.len(),
            });
        }
        Ok(Self {
            conv,
            s,
            id: novo_id(),
            placa: None,
        })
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

/// Softplus estável: ln(1 + e^x), sem estourar para x grande.
fn softplus(x: f32) -> f32 {
    if x > 20.0 {
        x
    } else {
        x.exp().ln_1p()
    }
}

/// Normalização L2: x / sqrt(‖x‖₂² + eps), com eps dentro da raiz.
fn l2_norm(x: &[f32], eps: f32) -> Vec<f32> {
    let soma_quadrados: f32 = x.iter().map(|v| v * v).sum();
    let inverso = 1.0 / (soma_quadrados + eps).sqrt();
    x.iter().map(|&v| v * inverso).collect()
}

/// RMSNorm: y_i = x_i / sqrt(média(x²) + eps)   w_i.
fn rms_norm(x: &[f32], w: &[f32], eps: f32) -> Vec<f32> {
    let media = if x.is_empty() {
        0.0
    } else {
        x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32
    };
    let escala = 1.0 / (media + eps).sqrt();
    x.iter()
        .zip(w.iter())
        .map(|(&xi, &wi)| xi * escala * wi)
        .collect()
}

/// Projeções de um token no Gated DeltaNet: tudo o que lê os pesos grandes antes da recorrência.
///
/// Guardar estas entradas permite refazer a recorrência depois (no aceite de um rascunho
/// conferido em lote) sem ler os pesos de novo.
#[derive(Clone, Debug, PartialEq)]
pub struct EntradaGdn {
    /// Saída de `w_qkv`, antes da convolução.
    pub qkv: Vec<f32>,
    /// Saída de `w_z` (porta da saída).
    pub z: Vec<f32>,
    /// Saída de `w_a` (passo do decaimento).
    pub a: Vec<f32>,
    /// Saída de `w_b` (força da escrita).
    pub b: Vec<f32>,
}

/// Confere os tamanhos dos pesos e do estado; devolve o número de canais da convolução.
fn conferir_tamanhos(p: &PesosGdnMotor, estado: &EstadoGdnMotor) -> Result<usize, ErroPassada> {
    let (hk, hv, dk, dv) = (p.hk, p.hv, p.dk, p.dv);
    if hk == 0 || !hv.is_multiple_of(hk) {
        return Err(ErroPassada::Tamanho {
            esperado: hk,
            recebido: hv,
        });
    }
    let canais = 2 * hk * dk + hv * dv;
    if estado.conv.len() != 3 * canais {
        return Err(ErroPassada::Tamanho {
            esperado: 3 * canais,
            recebido: estado.conv.len(),
        });
    }
    if estado.s.len() != hv * dk * dv {
        return Err(ErroPassada::Tamanho {
            esperado: hv * dk * dv,
            recebido: estado.s.len(),
        });
    }
    if p.conv.len() != 4 * canais {
        return Err(ErroPassada::Tamanho {
            esperado: 4 * canais,
            recebido: p.conv.len(),
        });
    }
    if p.a_log.len() != hv {
        return Err(ErroPassada::Tamanho {
            esperado: hv,
            recebido: p.a_log.len(),
        });
    }
    if p.dt_bias.len() != hv {
        return Err(ErroPassada::Tamanho {
            esperado: hv,
            recebido: p.dt_bias.len(),
        });
    }
    if p.w_norm.len() != dv {
        return Err(ErroPassada::Tamanho {
            esperado: dv,
            recebido: p.w_norm.len(),
        });
    }
    Ok(canais)
}

/// Confere os tamanhos de uma entrada já projetada.
fn conferir_entrada(p: &PesosGdnMotor, canais: usize, ent: &EntradaGdn) -> Result<(), ErroPassada> {
    let (hv, dv) = (p.hv, p.dv);
    let (qkv, z, a, b) = (&ent.qkv, &ent.z, &ent.a, &ent.b);
    if qkv.len() != canais {
        return Err(ErroPassada::Tamanho {
            esperado: canais,
            recebido: qkv.len(),
        });
    }
    if z.len() != hv * dv {
        return Err(ErroPassada::Tamanho {
            esperado: hv * dv,
            recebido: z.len(),
        });
    }
    if a.len() != hv {
        return Err(ErroPassada::Tamanho {
            esperado: hv,
            recebido: a.len(),
        });
    }
    if b.len() != hv {
        return Err(ErroPassada::Tamanho {
            esperado: hv,
            recebido: b.len(),
        });
    }

    Ok(())
}

/// Calcula as projeções de um token (lê `w_qkv`, `w_z`, `w_a` e `w_b`).
pub fn projetar(p: &PesosGdnMotor, x: &[f32]) -> Result<EntradaGdn, ErroPassada> {
    Ok(EntradaGdn {
        qkv: p.w_qkv.matvec(x)?,
        z: p.w_z.matvec(x)?,
        a: p.w_a.matvec(x)?,
        b: p.w_b.matvec(x)?,
    })
}

/// Aplica a convolução e a recorrência de um token já projetado, carregando o estado.
///
/// Devolve o vetor normalizado e com a porta aplicada, antes de `w_out`. Não lê pesos grandes.
pub fn recorrer(
    p: &PesosGdnMotor,
    estado: &mut EstadoGdnMotor,
    ent: &EntradaGdn,
) -> Result<Vec<f32>, ErroPassada> {
    let mut saidas = recorrer_lote(p, estado, std::slice::from_ref(ent), 1)?;
    Ok(saidas.swap_remove(0))
}

/// [`recorrer`] em vários tokens seguidos, com até `tarefas` linhas de execução.
///
/// As cabeças não dependem umas das outras: cada linha de execução passa todos os tokens,
/// em ordem, pelas cabeças dela. O resultado é idêntico, bit a bit, ao de um token por
/// vez. Entrada de tamanho errado é recusada antes de o estado mudar.
pub fn recorrer_lote(
    p: &PesosGdnMotor,
    estado: &mut EstadoGdnMotor,
    entradas: &[EntradaGdn],
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    estado.trazer_da_placa()?;
    let canais = conferir_tamanhos(p, estado)?;
    for ent in entradas {
        conferir_entrada(p, canais, ent)?;
    }
    let qkvs: Vec<Vec<f32>> = entradas
        .iter()
        .map(|ent| convoluir(p, &mut estado.conv, &ent.qkv))
        .collect();
    let por_cabeca = paralelo::em_fatias(&mut estado.s, p.dk * p.dv, tarefas, |h, s| {
        let mut saidas = Vec::with_capacity(entradas.len() * p.dv);
        for (ent, qkv) in entradas.iter().zip(&qkvs) {
            saidas.extend(passo_da_cabeca(p, h, s, ent, qkv));
        }
        saidas
    });
    // De cabeça → token para token → cabeça.
    Ok((0..entradas.len())
        .map(|t| {
            por_cabeca
                .iter()
                .flat_map(|saidas| &saidas[t * p.dv..(t + 1) * p.dv])
                .copied()
                .collect()
        })
        .collect())
}

/// Convolução causal de 4 posições e SiLU; devolve q, k e v seguidos, com q e k já
/// normalizados por cabeça.
fn convoluir(p: &PesosGdnMotor, conv: &mut [f32], qkv: &[f32]) -> Vec<f32> {
    let canais = qkv.len();
    let mut saida = vec![0.0f32; canais];
    for c in 0..canais {
        let mut acc = 0.0f32;
        for k in 0..3 {
            acc += p.conv[c * 4 + k] * conv[k * canais + c];
        }
        acc += p.conv[c * 4 + 3] * qkv[c];
        saida[c] = silu(acc);
    }
    conv.copy_within(canais.., 0);
    conv[2 * canais..].copy_from_slice(qkv);

    let (q, resto) = saida.split_at_mut(p.hk * p.dk);
    let k = &mut resto[..p.hk * p.dk];
    let escala_q = 1.0f32 / (p.dk as f32).sqrt();
    for cabeca in q.chunks_exact_mut(p.dk) {
        cabeca.copy_from_slice(&l2_norm(cabeca, p.eps));
        for v in cabeca {
            *v *= escala_q;
        }
    }
    for cabeca in k.chunks_exact_mut(p.dk) {
        cabeca.copy_from_slice(&l2_norm(cabeca, p.eps));
    }
    saida
}

/// Recorrência de um token na cabeça `h`, cujo estado é `s`; devolve a saída dela com a
/// norma e a porta aplicadas.
fn passo_da_cabeca(
    p: &PesosGdnMotor,
    h: usize,
    s: &mut [f32],
    ent: &EntradaGdn,
    qkv: &[f32],
) -> Vec<f32> {
    let (hk, dk, dv) = (p.hk, p.dk, p.dv);
    let kh = match p.layout {
        LayoutGdn::Gguf => h % hk,
        LayoutGdn::Safetensors => h / (p.hv / hk),
    };
    let q = &qkv[kh * dk..(kh + 1) * dk];
    let k = &qkv[(hk + kh) * dk..(hk + kh + 1) * dk];
    let v = &qkv[2 * hk * dk + h * dv..2 * hk * dk + (h + 1) * dv];
    let g = -p.a_log[h].exp() * softplus(ent.a[h] + p.dt_bias[h]);
    let beta = sigmoid(ent.b[h]);
    let decaimento = g.exp();

    // S é [dv x dk]: linha j (saída) e coluna i (chave).
    for x in s.iter_mut() {
        *x *= decaimento;
    }
    let mut kv = vec![0.0f32; dv];
    feixe::produtos(k, |j| &s[j * dk..(j + 1) * dk], &mut kv);
    for ((linha, &vj), &kvj) in s.chunks_exact_mut(dk).zip(v).zip(&kv) {
        let delta = (vj - kvj) * beta;
        for (x, &ki) in linha.iter_mut().zip(k) {
            *x += ki * delta;
        }
    }
    let mut saida = vec![0.0f32; dv];
    feixe::produtos(q, |j| &s[j * dk..(j + 1) * dk], &mut saida);

    let mut norma = rms_norm(&saida, &p.w_norm, p.eps);
    for (o, &porta) in norma.iter_mut().zip(&ent.z[h * dv..(h + 1) * dv]) {
        *o *= sigmoid(porta);
    }
    norma
}

/// Executa um token do Gated DeltaNet, carregando o estado.
pub fn passo(
    p: &PesosGdnMotor,
    estado: &mut EstadoGdnMotor,
    x: &[f32],
) -> Result<Vec<f32>, ErroPassada> {
    conferir_tamanhos(p, estado)?;
    let ent = projetar(p, x)?;
    let norm = recorrer(p, estado, &ent)?;
    p.w_out.matvec(&norm)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::passada::ida_e_volta_q4k;
    use zylos_gabarito::gdn::{self, Layout, PesosGdn};

    /// LCG determinístico para os testes.
    fn lcg(estado: &mut u64) -> f32 {
        *estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bits = (*estado >> 33) as u32;
        (bits as f32 / 4294967296.0) * 2.0 - 1.0
    }

    /// Pesos aleatórios em [-1, 1] / 16.
    fn pesos_aleatorios(estado: &mut u64, n: usize) -> Vec<f32> {
        (0..n).map(|_| lcg(estado) / 16.0).collect()
    }

    /// Erro relativo L2 entre duas saídas.
    fn erro_relativo_l2(a: &[f32], b: &[f32]) -> f32 {
        let mut num = 0.0f32;
        let mut den = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            num += (x - y) * (x - y);
            den += y * y;
        }
        num.sqrt() / den.sqrt()
    }

    /// Monta o gabarito e o motor com os mesmos pesos, já quantizados.
    fn montar(layout: LayoutGdn) -> (PesosGdn, PesosGdnMotor) {
        let mut estado = 0x9e37_79b9_7f4a_7c15u64;
        let (dim, hk, hv, dk, dv) = (256usize, 2usize, 4usize, 64usize, 64usize);
        let canais = 2 * hk * dk + hv * dv;
        let mut w_qkv = pesos_aleatorios(&mut estado, canais * dim);
        let mut w_z = pesos_aleatorios(&mut estado, hv * dv * dim);
        let mut w_a = pesos_aleatorios(&mut estado, hv * dim);
        let mut w_b = pesos_aleatorios(&mut estado, hv * dim);
        let mut w_out = pesos_aleatorios(&mut estado, dim * hv * dv);
        ida_e_volta_q4k(&mut w_qkv, dim).unwrap();
        ida_e_volta_q4k(&mut w_z, dim).unwrap();
        ida_e_volta_q4k(&mut w_a, dim).unwrap();
        ida_e_volta_q4k(&mut w_b, dim).unwrap();
        ida_e_volta_q4k(&mut w_out, hv * dv).unwrap();
        let conv: Vec<f32> = (0..4 * canais).map(|_| lcg(&mut estado) * 0.1).collect();
        let a_log: Vec<f32> = (0..hv).map(|_| lcg(&mut estado) * 0.1).collect();
        let dt_bias: Vec<f32> = (0..hv).map(|_| lcg(&mut estado) * 0.1).collect();
        let w_norm: Vec<f32> = (0..dv).map(|_| 1.0 + lcg(&mut estado) * 0.1).collect();
        let gabarito = PesosGdn {
            dim,
            hk,
            hv,
            dk,
            dv,
            layout: match layout {
                LayoutGdn::Gguf => Layout::Gguf,
                LayoutGdn::Safetensors => Layout::Safetensors,
            },
            w_qkv: w_qkv.clone(),
            w_z: w_z.clone(),
            w_a: w_a.clone(),
            w_b: w_b.clone(),
            conv: conv.clone(),
            a_log: a_log.clone(),
            dt_bias: dt_bias.clone(),
            w_norm: w_norm.clone(),
            w_out: w_out.clone(),
            eps: 1e-6,
        };
        let motor = PesosGdnMotor {
            dim,
            hk,
            hv,
            dk,
            dv,
            layout,
            w_qkv: Linear::quantizando(&w_qkv, canais, dim).unwrap(),
            w_z: Linear::quantizando(&w_z, hv * dv, dim).unwrap(),
            w_a: Linear::quantizando(&w_a, hv, dim).unwrap(),
            w_b: Linear::quantizando(&w_b, hv, dim).unwrap(),
            conv,
            a_log,
            dt_bias,
            w_norm,
            w_out: Linear::quantizando(&w_out, dim, hv * dv).unwrap(),
            eps: 1e-6,
        };
        (gabarito, motor)
    }

    /// Camada GDN "na placa" de mentira: guarda o estado de um dono e faz o
    /// passo com a mesma conta da CPU.
    struct GdnFalsa {
        p: PesosGdnMotor,
        dono: std::sync::Mutex<Option<(u64, EstadoGdnMotor)>>,
    }
    impl GdnNaPlaca for GdnFalsa {
        fn bytes(&self) -> usize {
            0
        }
        fn carregar(&self, dono: u64, historico: &[f32], s: &[f32]) -> Result<bool, ErroPlaca> {
            let mut atual = self.dono.lock().unwrap();
            if atual.as_ref().is_some_and(|(d, _)| *d != dono) {
                return Ok(false);
            }
            let estado =
                EstadoGdnMotor::de_partes(historico.to_vec(), s.to_vec(), 512, 4, 64, 64).unwrap();
            *atual = Some((dono, estado));
            Ok(true)
        }
        fn descarregar(
            &self,
            dono: u64,
            historico: &mut [f32],
            s: &mut [f32],
        ) -> Result<(), ErroPlaca> {
            self.copiar(dono, historico, s)?;
            *self.dono.lock().unwrap() = None;
            Ok(())
        }
        fn passo(&self, dono: u64, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
            let mut atual = self.dono.lock().unwrap();
            let (d, estado) = atual.as_mut().unwrap();
            assert_eq!(*d, dono);
            Ok(passo(&self.p, estado, x).unwrap())
        }
        fn copiar(&self, dono: u64, historico: &mut [f32], s: &mut [f32]) -> Result<(), ErroPlaca> {
            let atual = self.dono.lock().unwrap();
            let (d, estado) = atual.as_ref().unwrap();
            assert_eq!(*d, dono);
            historico.copy_from_slice(estado.conv());
            s.copy_from_slice(estado.s());
            Ok(())
        }
        fn soltar(&self, _dono: u64) {
            *self.dono.lock().unwrap() = None;
        }
    }

    /// Placa pausada no meio da conversa (68.10): a conta seguinte, na CPU,
    /// traz o estado para a RAM antes de usá-lo, e as saídas ficam bit a bit
    /// iguais às de uma conversa toda na CPU.
    #[test]
    fn estado_volta_da_placa_quando_ela_pausa_no_meio() {
        let (_, motor) = montar(LayoutGdn::Gguf);
        let placa: Arc<dyn GdnNaPlaca> = Arc::new(GdnFalsa {
            p: motor.clone(),
            dono: std::sync::Mutex::new(None),
        });
        let mut so_cpu = EstadoGdnMotor::novo(512, 4, 64, 64);
        let mut com_placa = EstadoGdnMotor::novo(512, 4, 64, 64);
        let mut semente = 0x2468_ace0_1357_9bdfu64;
        for i in 0..6 {
            let x: Vec<f32> = (0..256).map(|_| lcg(&mut semente)).collect();
            let esperado = passo(&motor, &mut so_cpu, &x).unwrap();
            let obtido = if i < 3 {
                com_placa.passo_na_placa(&placa, &x).unwrap().unwrap()
            } else {
                // Pausada: quem chama não acha a camada na placa e vai à CPU.
                passo(&motor, &mut com_placa, &x).unwrap()
            };
            let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&obtido), bits(&esperado), "token {i}");
            assert_eq!(com_placa.na_placa(), i < 3);
        }
        assert_eq!(so_cpu.s(), com_placa.s());
        assert_eq!(so_cpu.conv(), com_placa.conv());
    }

    #[test]
    fn seis_tokens_iguais_ao_gabarito() {
        let (gabarito, motor) = montar(LayoutGdn::Gguf);
        let mut estado_g = gdn::EstadoGdn::novo(512, 4, 64, 64);
        let mut estado_m = EstadoGdnMotor::novo(512, 4, 64, 64);
        let mut estado = 0x1357_9bdf_2468_ace0u64;
        for _ in 0..6 {
            let x: Vec<f32> = (0..256).map(|_| lcg(&mut estado)).collect();
            let esperado = gdn::passo(&gabarito, &mut estado_g, &x);
            let obtido = passo(&motor, &mut estado_m, &x).unwrap();
            assert_eq!(obtido.len(), esperado.len());
            let erro = erro_relativo_l2(&obtido, &esperado);
            assert!(erro <= 0.02, "erro relativo L2 {erro} > 0.02");
        }
    }

    #[test]
    fn layout_safetensors_difere_do_gguf() {
        let (gabarito_g, motor_g) = montar(LayoutGdn::Gguf);
        let (gabarito_s, motor_s) = montar(LayoutGdn::Safetensors);
        let mut estado = 0x2468_ace0_1357_9bdfu64;
        let x: Vec<f32> = (0..256).map(|_| lcg(&mut estado)).collect();
        let mut eg = gdn::EstadoGdn::novo(512, 4, 64, 64);
        let mut es = gdn::EstadoGdn::novo(512, 4, 64, 64);
        let mut mg = EstadoGdnMotor::novo(512, 4, 64, 64);
        let mut ms = EstadoGdnMotor::novo(512, 4, 64, 64);
        let og = gdn::passo(&gabarito_g, &mut eg, &x);
        let os = gdn::passo(&gabarito_s, &mut es, &x);
        let mg_out = passo(&motor_g, &mut mg, &x).unwrap();
        let ms_out = passo(&motor_s, &mut ms, &x).unwrap();
        assert_ne!(og, os);
        assert_ne!(mg_out, ms_out);
        assert!(erro_relativo_l2(&mg_out, &og) <= 0.02);
        assert!(erro_relativo_l2(&ms_out, &os) <= 0.02);
    }

    #[test]
    fn zerar_volta_ao_primeiro_token() {
        let (_, motor) = montar(LayoutGdn::Gguf);
        let mut estado = 0xabcd_ef01_2345_6789_u64;
        let x: Vec<f32> = (0..256).map(|_| lcg(&mut estado)).collect();
        let mut e = EstadoGdnMotor::novo(512, 4, 64, 64);
        let primeiro = passo(&motor, &mut e, &x).unwrap();
        let _ = passo(&motor, &mut e, &x).unwrap();
        e.zerar();
        let depois = passo(&motor, &mut e, &x).unwrap();
        assert_eq!(primeiro, depois);
    }

    #[test]
    fn x_de_tamanho_errado_da_erro() {
        let (_, motor) = montar(LayoutGdn::Gguf);
        let mut e = EstadoGdnMotor::novo(512, 4, 64, 64);
        assert!(passo(&motor, &mut e, &[1.0, 2.0]).is_err());
        assert!(passo(&motor, &mut e, &vec![0.0; 257]).is_err());
    }
}
