//! Protótipo do Dory 2.0 no nosso motor: um modelo em voltas (entrada, bloco repetido de 1 a
//! 4 vezes, saída), feito com as peças que o motor já tem ([`Leitor`], [`Linear`] com a conta
//! rápida, [`crate::paralelo`] e [`crate::feixe`]).
//!
//! O que é só dele: o Gated DeltaProduct (três reflexões por token, contra uma do Gated
//! DeltaNet), a condição de volta, os adaptadores, a mistura do estado entre as voltas e a
//! rede densa com ReLU ao quadrado. A atenção não usa RoPE nem normaliza q e k.
//!
//! A conta segue `src/models/dory2.cpp` do ramo do llama.cpp indicado na página do modelo,
//! que serve de gabarito. Não entra no servidor: é só para medir.

#![allow(
    clippy::cast_precision_loss,
    reason = "índices pequenos viram f32 na condição de volta, como no gabarito"
)]

use std::io::{Read, Seek};

use crate::carregador::{ErroCarregar, Leitor};
use crate::feixe;
use crate::gguf::{Gguf, Valor};
use crate::linear::Linear;
use crate::paralelo;
use crate::passada::ErroPassada;

/// Epsilon da normalização de q e k no DeltaProduct, fixo no gabarito.
const EPS_L2: f32 = 1e-6;
/// Posições da convolução causal; o estado guarda as três anteriores.
const CONV: usize = 4;

/// Forma do modelo, lida dos metadados `dory2.*`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigDory {
    /// Dimensão do modelo.
    pub dim: usize,
    /// Camadas de entrada, do bloco repetido e de saída.
    pub camadas: [usize; 3],
    /// Tipo de cada camada: `M` (DeltaProduct), `*` (atenção) ou `-` (rede densa).
    pub padrao: Vec<u8>,
    /// Cabeças de consulta e de chave/valor da atenção, e o tamanho de cada uma.
    pub atencao: [usize; 3],
    /// Largura da rede densa.
    pub ff: usize,
    /// Epsilon das RMSNorm.
    pub eps: f32,
    /// Cabeças de valor e de chave do DeltaProduct.
    pub cabecas: [usize; 2],
    /// Tamanho da chave e do valor por cabeça do DeltaProduct.
    pub tamanhos: [usize; 2],
    /// Reflexões por token do DeltaProduct.
    pub reflexoes: usize,
    /// Tamanho do vetor de condição da volta.
    pub cond: usize,
    /// Maior número de voltas do treino.
    pub max_voltas: usize,
    /// Posto dos adaptadores de volta.
    pub posto: usize,
}

impl ConfigDory {
    /// Lê a configuração do cabeçalho do GGUF.
    pub fn do_gguf(g: &Gguf) -> Result<Self, ErroCarregar> {
        let valor = |c: &str| {
            let nome = format!("dory2.{c}");
            g.metadado(&nome).ok_or(ErroCarregar::Falta(nome))
        };
        let ruim = |c: &str| ErroCarregar::Metadado(format!("dory2.{c}"));
        let n = |c: &str| {
            valor(c)?
                .como_u64()
                .and_then(|v| usize::try_from(v).ok())
                .filter(|&v| v > 0)
                .ok_or_else(|| ruim(c))
        };
        let padrao = valor("layer_pattern")?
            .como_texto()
            .ok_or_else(|| ruim("layer_pattern"))?;
        #[allow(clippy::cast_possible_truncation, reason = "epsilon guardado em f32")]
        let eps = valor("attention.layer_norm_rms_epsilon")?
            .como_f64()
            .ok_or_else(|| ruim("attention.layer_norm_rms_epsilon"))? as f32;
        let (hv, hk) = (n("ssm.time_step_rank")?, n("ssm.group_count")?);
        let c = Self {
            dim: n("embedding_length")?,
            camadas: [
                n("input_layer_count")?,
                n("recurrent_layer_count")?,
                n("output_layer_count")?,
            ],
            padrao: padrao.as_bytes().to_vec(),
            atencao: [
                n("attention.head_count")?,
                n("attention.head_count_kv")?,
                n("attention.key_length")?,
            ],
            ff: n("feed_forward_length")?,
            eps,
            cabecas: [hv, hk],
            tamanhos: [n("ssm.state_size")?, n("ssm.inner_size")? / hv],
            reflexoes: n("ssm.householder_count")?,
            cond: n("loop_conditioning.hidden_size")?,
            max_voltas: n("loop_conditioning.max_loops")?,
            posto: n("loop_adapter_rank")?,
        };
        if !matches!(valor("loop_input_mixing")?, Valor::Bool(true)) {
            return Err(ruim("loop_input_mixing"));
        }
        if c.padrao.len() != c.camadas.iter().sum::<usize>() {
            return Err(ruim("layer_pattern"));
        }
        if !hv.is_multiple_of(hk) || !c.atencao[0].is_multiple_of(c.atencao[1]) {
            return Err(ruim("ssm.group_count"));
        }
        if n("ssm.conv_kernel")? != CONV {
            return Err(ruim("ssm.conv_kernel"));
        }
        Ok(c)
    }
}

/// Projeção com viés.
struct Afim(Linear, Vec<f32>);

impl Afim {
    fn aplicar(&self, x: &[f32], tarefas: usize) -> Result<Vec<f32>, ErroPassada> {
        let mut y = self.0.matvec_com(x, tarefas)?;
        y.iter_mut().zip(&self.1).for_each(|(y, b)| *y += b);
        Ok(y)
    }
}

/// Pesos do DeltaProduct de uma camada.
struct Gdp {
    q: Linear,
    k: Linear,
    v: Linear,
    z: Linear,
    alfa: Linear,
    beta: Linear,
    a: Vec<f32>,
    dt: Vec<f32>,
    conv: Vec<f32>,
    norma: Vec<f32>,
    saida: Linear,
}

/// Conta principal da camada.
enum Tipo {
    Gdp(Box<Gdp>),
    Atencao([Linear; 4]),
    Densa(Linear, Linear),
}

/// Condição de volta de uma camada, já calculada para uma volta: escala, desvio, porta da
/// saída e porta do adaptador.
struct Condicao {
    escala: Vec<f32>,
    desvio: Vec<f32>,
    porta: Vec<f32>,
    adaptador: Vec<f32>,
}

struct Camada {
    norma: Vec<f32>,
    tipo: Tipo,
    /// Descida e subida do adaptador; as camadas de entrada não têm.
    adaptador: Option<[Linear; 2]>,
    /// Uma condição por volta no bloco repetido, uma só na saída, nenhuma na entrada.
    condicoes: Vec<Condicao>,
}

/// Escala, desvio e mistura da entrada numa volta, e a porta de saída dela.
struct Volta {
    entrada: Option<[Vec<f32>; 3]>,
    porta: Vec<f32>,
}

/// Modelo pronto para a passada, com o número de voltas já escolhido.
pub struct ModeloDory {
    /// Forma do modelo.
    pub config: ConfigDory,
    embed: Linear,
    camadas: Vec<Camada>,
    voltas: Vec<Volta>,
    norma_volta: Vec<f32>,
    atualiza: Afim,
    alfa: Vec<f32>,
    norma_final: Vec<f32>,
    cabeca: Linear,
}

/// Memória de uma camada numa volta.
enum Memoria {
    Gdp { conv: Vec<f32>, s: Vec<f32> },
    Atencao { k: Vec<f32>, v: Vec<f32> },
    Nada,
}

/// Memória da conversa: uma por camada e por volta, como o `per_loop` do gabarito.
pub struct EstadoDory {
    memorias: Vec<Memoria>,
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

fn silu(x: f32) -> f32 {
    x * sigmoid(x)
}

fn softplus(x: f32) -> f32 {
    if x > 20.0 {
        x
    } else {
        x.exp().ln_1p()
    }
}

fn rms(x: &mut [f32], pesos: &[f32], eps: f32) {
    let media = x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32;
    let escala = 1.0 / (media + eps).sqrt();
    x.iter_mut().zip(pesos).for_each(|(v, w)| *v *= escala * w);
}

fn l2(x: &mut [f32]) {
    let escala = 1.0 / (x.iter().map(|v| v * v).sum::<f32>() + EPS_L2).sqrt();
    x.iter_mut().for_each(|v| *v *= escala);
}

/// Vetor de condição da volta `k` (a partir de 0) de `voltas`.
fn condicao(
    c: &ConfigDory,
    k: usize,
    voltas: usize,
    sobe: &Afim,
    desce: &Afim,
) -> Result<Vec<f32>, ErroPassada> {
    let meio = c.cond / 2;
    let mut x = Vec::with_capacity(2 * c.cond);
    let progresso = (k + 1) as f32 / voltas as f32;
    let folego = voltas.min(c.max_voltas) as f32 / c.max_voltas as f32;
    for valor in [progresso, folego] {
        let angulo = |i: usize| (-(100.0f32.ln()) / meio as f32 * i as f32).exp() * 100.0 * valor;
        x.extend((0..meio).map(|i| angulo(i).cos()));
        x.extend((0..meio).map(|i| angulo(i).sin()));
    }
    let mut y = sobe.aplicar(&x, 1)?;
    y.iter_mut().for_each(|v| *v = silu(*v));
    desce.aplicar(&y, 1)
}

impl ModeloDory {
    /// Lê os pesos e calcula as condições de cada volta, que não dependem do texto.
    pub fn montar<R: Read + Seek>(l: &mut Leitor<R>, voltas: usize) -> Result<Self, ErroCarregar> {
        let c = ConfigDory::do_gguf(l.gguf())?;
        if voltas == 0 || voltas > c.max_voltas {
            return Err(ErroCarregar::Metadado(format!("{voltas} voltas")));
        }
        let d = c.dim;
        let afim = |l: &mut Leitor<R>, nome: &str, linhas: usize, colunas: usize| {
            Ok::<_, ErroCarregar>(Afim(
                l.linear(&format!("{nome}.weight"), linhas, colunas)?,
                l.vetor(&format!("{nome}.bias"), linhas)?,
            ))
        };
        let sobe = afim(l, "loop_cond_up", c.cond, 2 * c.cond)?;
        let desce = afim(l, "loop_cond_down", c.cond, c.cond)?;
        let conds: Vec<Vec<f32>> = (0..voltas)
            .map(|k| condicao(&c, k, voltas, &sobe, &desce))
            .collect::<Result<_, _>>()?;

        let gama = afim(l, "loop_entry_gamma", d, c.cond)?;
        let desvio = afim(l, "loop_entry_beta", d, c.cond)?;
        let mistura = afim(l, "loop_input_mix", d, c.cond)?;
        let porta = afim(l, "loop_exit_gate", d, c.cond)?;
        let mais_um = |mut v: Vec<f32>| {
            v.iter_mut().for_each(|x| *x += 1.0);
            v
        };
        let mut lista = Vec::with_capacity(voltas);
        for (k, cond) in conds.iter().enumerate() {
            let p = porta.aplicar(cond, 1)?;
            // A primeira volta entra sem modulação e sai com a porta somada a 1.
            lista.push(if k == 0 {
                Volta {
                    entrada: None,
                    porta: mais_um(p),
                }
            } else {
                Volta {
                    entrada: Some([
                        mais_um(gama.aplicar(cond, 1)?),
                        desvio.aplicar(cond, 1)?,
                        mistura.aplicar(cond, 1)?,
                    ]),
                    porta: p,
                }
            });
        }

        let mut camadas = Vec::with_capacity(c.padrao.len());
        for i in 0..c.padrao.len() {
            let b = |nome: &str| format!("blk.{i}.{nome}");
            let na_volta = i >= c.camadas[0] && i < c.camadas[0] + c.camadas[1];
            let (adaptador, condicoes) = if i < c.camadas[0] {
                (None, Vec::new())
            } else {
                let g = afim(l, &b("loop_gamma"), d, c.cond)?;
                let s = afim(l, &b("loop_beta"), d, c.cond)?;
                let p = afim(l, &b("loop_gate"), d, c.cond)?;
                let a = afim(l, &b("loop_adapter_gate"), c.posto, c.cond)?;
                let usadas = if na_volta {
                    &conds[..]
                } else {
                    &conds[voltas - 1..]
                };
                let condicoes = usadas
                    .iter()
                    .map(|x| {
                        Ok(Condicao {
                            escala: mais_um(g.aplicar(x, 1)?),
                            desvio: s.aplicar(x, 1)?,
                            porta: mais_um(p.aplicar(x, 1)?),
                            adaptador: a.aplicar(x, 1)?,
                        })
                    })
                    .collect::<Result<_, ErroPassada>>()?;
                let matrizes = [
                    l.linear(&b("loop_adapter_down.weight"), c.posto, d)?,
                    l.linear(&b("loop_adapter_up.weight"), d, c.posto)?,
                ];
                (Some(matrizes), condicoes)
            };
            camadas.push(Camada {
                norma: l.vetor(&b("attn_norm.weight"), d)?,
                tipo: ler_tipo(l, &c, i)?,
                adaptador,
                condicoes,
            });
        }
        let vocab = l.dims("token_embd.weight")?.get(1).copied().unwrap_or(0);
        let mut alfa = l.vetor("state_alpha.weight", d)?;
        alfa.iter_mut().for_each(|x| *x = softplus(*x));
        Ok(Self {
            embed: l.linear("token_embd.weight", vocab, d)?,
            camadas,
            voltas: lista,
            norma_volta: l.vetor("loop_entry_norm.weight", d)?,
            atualiza: afim(l, "state_update", d, d)?,
            alfa,
            norma_final: l.vetor("output_norm.weight", d)?,
            cabeca: l.linear("output.weight", vocab, d)?,
            config: c,
        })
    }

    /// Conversa vazia.
    pub fn estado(&self) -> EstadoDory {
        let c = &self.config;
        let [hv, hk] = c.cabecas;
        let [sk, sv] = c.tamanhos;
        let canais = c.reflexoes * hv * sv + (c.reflexoes + 1) * hk * sk;
        let memorias = self
            .ordem()
            .map(|(i, _)| match self.camadas[i].tipo {
                Tipo::Gdp(_) => Memoria::Gdp {
                    conv: vec![0.0; canais * (CONV - 1)],
                    s: vec![0.0; hv * sv * sk],
                },
                Tipo::Atencao(_) => Memoria::Atencao {
                    k: Vec::new(),
                    v: Vec::new(),
                },
                Tipo::Densa(..) => Memoria::Nada,
            })
            .collect();
        EstadoDory { memorias }
    }

    /// Camadas na ordem em que rodam, com a volta de cada uma (0 fora do bloco repetido).
    fn ordem(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let [e, r, s] = self.config.camadas;
        let meio = (0..self.voltas.len()).flat_map(move |k| (e..e + r).map(move |i| (i, k)));
        (0..e)
            .map(|i| (i, 0))
            .chain(meio)
            .chain((e + r..e + r + s).map(|i| (i, 0)))
    }

    /// Passa `tokens` seguidos e devolve os logits do último (ou de todos, com `todos`).
    pub fn passo(
        &self,
        e: &mut EstadoDory,
        tokens: &[usize],
        tarefas: usize,
        todos: bool,
    ) -> Result<Vec<Vec<f32>>, ErroPassada> {
        let mut xs: Vec<Vec<f32>> = tokens
            .iter()
            .map(|&t| self.embed.linha(t))
            .collect::<Result<_, _>>()?;
        let mut memorias = e.memorias.iter_mut();
        let mut rodar = |xs: &mut Vec<Vec<f32>>, i: usize, k: usize| match memorias.next() {
            Some(m) => self.camada(&self.camadas[i], k, m, xs, tarefas),
            None => Err(ErroPassada::Tamanho {
                esperado: self.camadas.len(),
                recebido: i,
            }),
        };
        let [entrada, repete, saida] = self.config.camadas;
        for i in 0..entrada {
            rodar(&mut xs, i, 0)?;
        }
        let base = xs;
        let mut estado = base.clone();
        for (k, volta) in self.voltas.iter().enumerate() {
            let entradas: Vec<Vec<f32>> = estado
                .iter()
                .zip(&base)
                .map(|(s, b)| s.iter().zip(b).map(|(s, b)| s + b).collect())
                .collect();
            let mut xs = entradas.clone();
            if let Some([escala, desvio, mistura]) = &volta.entrada {
                for (x, b) in xs.iter_mut().zip(&base) {
                    rms(x, &self.norma_volta, self.config.eps);
                    for (j, x) in x.iter_mut().enumerate() {
                        *x = *x * escala[j] + desvio[j] + b[j] * mistura[j];
                    }
                }
            }
            for i in entrada..entrada + repete {
                rodar(&mut xs, i, k)?;
            }
            let refs: Vec<&[f32]> = entradas.iter().map(Vec::as_slice).collect();
            let forca = self.atualiza.0.matmat_com(&refs, tarefas)?;
            for ((s, x), f) in estado.iter_mut().zip(&xs).zip(&forca) {
                for (j, s) in s.iter_mut().enumerate() {
                    let beta = sigmoid(f[j] + self.atualiza.1[j]) * self.alfa[j];
                    *s += beta * (x[j] - *s) * volta.porta[j];
                }
            }
        }
        let mut xs = estado;
        for i in entrada + repete..entrada + repete + saida {
            rodar(&mut xs, i, 0)?;
        }
        if !todos {
            xs.drain(..xs.len().saturating_sub(1));
        }
        for x in &mut xs {
            rms(x, &self.norma_final, self.config.eps);
        }
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        self.cabeca.matmat_com(&refs, tarefas)
    }

    fn camada(
        &self,
        l: &Camada,
        volta: usize,
        memoria: &mut Memoria,
        xs: &mut [Vec<f32>],
        tarefas: usize,
    ) -> Result<(), ErroPassada> {
        let c = &self.config;
        let cond = l.condicoes.get(volta);
        let mut ys = xs.to_vec();
        for y in &mut ys {
            rms(y, &l.norma, c.eps);
            if let Some(q) = cond {
                for ((y, a), b) in y.iter_mut().zip(&q.escala).zip(&q.desvio) {
                    *y = *y * a + b;
                }
            }
        }
        if let (Some(q), Some([desce, sobe])) = (cond, &l.adaptador) {
            let mut meio = matmat(desce, &ys, tarefas)?;
            for m in &mut meio {
                m.iter_mut().zip(&q.adaptador).for_each(|(m, p)| *m *= p);
            }
            for (y, a) in ys.iter_mut().zip(matmat(sobe, &meio, tarefas)?) {
                y.iter_mut().zip(a).for_each(|(y, a)| *y += a);
            }
        }
        let saidas = match (&l.tipo, memoria) {
            (Tipo::Densa(sobe, desce), _) => {
                let mut h = matmat(sobe, &ys, tarefas)?;
                h.iter_mut().flatten().for_each(|v| *v = v.max(0.0).powi(2));
                matmat(desce, &h, tarefas)?
            }
            (Tipo::Gdp(g), Memoria::Gdp { conv, s }) => gdp(c, g, conv, s, &ys, tarefas)?,
            (Tipo::Atencao(p), Memoria::Atencao { k, v }) => atencao(c, p, k, v, &ys, tarefas)?,
            _ => {
                return Err(ErroPassada::Tamanho {
                    esperado: 1,
                    recebido: 0,
                })
            }
        };
        for (x, y) in xs.iter_mut().zip(&saidas) {
            match cond {
                Some(q) => x
                    .iter_mut()
                    .zip(y)
                    .zip(&q.porta)
                    .for_each(|((x, y), p)| *x += y * p),
                None => x.iter_mut().zip(y).for_each(|(x, y)| *x += y),
            }
        }
        Ok(())
    }
}

fn ler_tipo<R: Read + Seek>(
    l: &mut Leitor<R>,
    c: &ConfigDory,
    i: usize,
) -> Result<Tipo, ErroCarregar> {
    let d = c.dim;
    let b = |nome: &str| format!("blk.{i}.{nome}");
    Ok(match c.padrao[i] {
        b'-' => Tipo::Densa(
            l.linear(&b("ffn_up.weight"), c.ff, d)?,
            l.linear(&b("ffn_down.weight"), d, c.ff)?,
        ),
        b'*' => {
            let [nq, nkv, h] = c.atencao;
            Tipo::Atencao([
                l.linear(&b("attn_q.weight"), nq * h, d)?,
                l.linear(&b("attn_k.weight"), nkv * h, d)?,
                l.linear(&b("attn_v.weight"), nkv * h, d)?,
                l.linear(&b("attn_output.weight"), d, nq * h)?,
            ])
        }
        b'M' => {
            let [hv, hk] = c.cabecas;
            let [sk, sv] = c.tamanhos;
            let (m, kd, vd) = (c.reflexoes, hk * sk, hv * sv);
            Tipo::Gdp(Box::new(Gdp {
                q: l.linear(&b("attn_q.weight"), kd, d)?,
                k: l.linear(&b("attn_k.weight"), m * kd, d)?,
                v: l.linear(&b("attn_v.weight"), m * vd, d)?,
                z: l.linear(&b("attn_gate.weight"), vd, d)?,
                alfa: l.linear(&b("ssm_alpha.weight"), hv, d)?,
                beta: l.linear(&b("ssm_beta.weight"), m * hv, d)?,
                a: l.vetor(&b("ssm_a"), hv)?,
                dt: l.vetor(&b("ssm_dt.bias"), hv)?,
                conv: l.vetor(&b("ssm_conv1d.weight"), CONV * (m * vd + (m + 1) * kd))?,
                norma: l.vetor(&b("ssm_norm.weight"), vd)?,
                saida: l.linear(&b("ssm_out.weight"), d, vd)?,
            }))
        }
        outro => return Err(ErroCarregar::Metadado(format!("camada do tipo {outro}"))),
    })
}

fn matmat(m: &Linear, xs: &[Vec<f32>], tarefas: usize) -> Result<Vec<Vec<f32>>, ErroPassada> {
    let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
    m.matmat_com(&refs, tarefas)
}

/// Convolução causal por canal e SiLU; `antes` guarda as três entradas anteriores.
fn convoluir(pesos: &[f32], antes: &mut [f32], x: &[f32]) -> Vec<f32> {
    let n = x.len();
    let saida = (0..n)
        .map(|c| {
            let p = &pesos[c * CONV..(c + 1) * CONV];
            silu(p[0] * antes[c] + p[1] * antes[n + c] + p[2] * antes[2 * n + c] + p[3] * x[c])
        })
        .collect();
    antes.copy_within(n.., 0);
    antes[2 * n..].copy_from_slice(x);
    saida
}

/// Gated DeltaProduct: `reflexoes` passos do DeltaNet por token. O decaimento só vale no
/// primeiro passo e a leitura só acontece depois do último.
fn gdp(
    c: &ConfigDory,
    g: &Gdp,
    conv: &mut [f32],
    s: &mut [f32],
    xs: &[Vec<f32>],
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    let [hv, hk] = c.cabecas;
    let [sk, sv] = c.tamanhos;
    let (m, kd, vd) = (c.reflexoes, hk * sk, hv * sv);
    let (qs, ks) = (matmat(&g.q, xs, tarefas)?, matmat(&g.k, xs, tarefas)?);
    let (vs, zs) = (matmat(&g.v, xs, tarefas)?, matmat(&g.z, xs, tarefas)?);
    let (alfas, betas) = (matmat(&g.alfa, xs, tarefas)?, matmat(&g.beta, xs, tarefas)?);
    // Ordem dos canais no arquivo: v e k de cada reflexão, depois q.
    let vkqs: Vec<Vec<f32>> = (0..xs.len())
        .map(|t| {
            let junto = [vs[t].as_slice(), &ks[t], &qs[t]].concat();
            let mut y = convoluir(&g.conv, conv, &junto);
            y[m * vd..].chunks_exact_mut(sk).for_each(l2);
            y
        })
        .collect();
    let escala = 1.0 / (sk as f32).sqrt();
    let por_cabeca = paralelo::em_fatias(s, sv * sk, tarefas, |h, s| {
        let hk = h / (hv / hk);
        let mut saida = vec![0.0f32; xs.len() * sv];
        let mut lido = vec![0.0f32; sv];
        for ((t, vkq), saida) in vkqs.iter().enumerate().zip(saida.chunks_exact_mut(sv)) {
            let decai = (softplus(alfas[t][h] + g.dt[h]) * g.a[h]).exp();
            s.iter_mut().for_each(|x| *x *= decai);
            for r in 0..m {
                let v = &vkq[r * vd + h * sv..][..sv];
                let k = &vkq[m * vd + r * kd + hk * sk..][..sk];
                let beta = sigmoid(betas[t][r * hv + h]);
                feixe::produtos(k, |j| &s[j * sk..(j + 1) * sk], &mut lido);
                for ((linha, v), l) in s.chunks_exact_mut(sk).zip(v).zip(&lido) {
                    let delta = (v - l) * beta;
                    linha.iter_mut().zip(k).for_each(|(x, k)| *x += k * delta);
                }
            }
            let q = &vkq[m * (vd + kd) + hk * sk..][..sk];
            feixe::produtos(q, |j| &s[j * sk..(j + 1) * sk], saida);
            saida.iter_mut().for_each(|x| *x *= escala);
        }
        saida
    });
    // De cabeça → token para token → cabeça; a norma é por grupo de cabeças de chave.
    let normais: Vec<Vec<f32>> = zs
        .iter()
        .enumerate()
        .map(|(t, z)| {
            let mut y: Vec<f32> = por_cabeca
                .iter()
                .flat_map(|h| &h[t * sv..(t + 1) * sv])
                .copied()
                .collect();
            y.iter_mut().zip(z).for_each(|(y, z)| *y *= silu(*z));
            let grupo = vd / hk;
            for (y, w) in y.chunks_exact_mut(grupo).zip(g.norma.chunks_exact(grupo)) {
                rms(y, w, c.eps);
            }
            y
        })
        .collect();
    matmat(&g.saida, &normais, tarefas)
}

/// Atenção causal com grupos de cabeças (GQA), sem posição.
fn atencao(
    c: &ConfigDory,
    [pq, pk, pv, po]: &[Linear; 4],
    ks: &mut Vec<f32>,
    vs: &mut Vec<f32>,
    xs: &[Vec<f32>],
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    let [nq, nkv, h] = c.atencao;
    let largura = nkv * h;
    let antes = ks.len() / largura;
    let qs = matmat(pq, xs, tarefas)?;
    ks.extend(matmat(pk, xs, tarefas)?.into_iter().flatten());
    vs.extend(matmat(pv, xs, tarefas)?.into_iter().flatten());
    let (ks, vs) = (&*ks, &*vs);
    let escala = 1.0 / (h as f32).sqrt();
    let cabecas = paralelo::por_indice(qs.len() * nq, tarefas, |i| {
        let (t, cab) = (i / nq, i % nq);
        let desvio = cab / (nq / nkv) * h;
        let q = &qs[t][cab * h..(cab + 1) * h];
        let mut notas = vec![0.0f32; antes + t + 1];
        feixe::produtos(q, |p| &ks[p * largura + desvio..][..h], &mut notas);
        let maior = notas
            .iter()
            .fold(f32::NEG_INFINITY, |a, &b| a.max(b * escala));
        notas
            .iter_mut()
            .for_each(|n| *n = (*n * escala - maior).exp());
        let soma: f32 = notas.iter().sum();
        let mut saida = vec![0.0f32; h];
        for (p, n) in notas.iter().enumerate() {
            let peso = n / soma;
            let v = &vs[p * largura + desvio..][..h];
            saida.iter_mut().zip(v).for_each(|(s, v)| *s += peso * v);
        }
        Ok(saida)
    })?;
    let juntas: Vec<Vec<f32>> = cabecas.chunks_exact(nq).map(<[_]>::concat).collect();
    matmat(po, &juntas, tarefas)
}
