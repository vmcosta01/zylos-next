//! Miniatura: modelo pequeno com pesos aleatórios montado com as peças do gabarito,
//! na ordem do Qwen4 (loopy `forward_token_with_ple`), e comparador de camadas.
use crate::atencao::{self, CacheKv, PesosAtencao};
use crate::especialistas::{CamadaMoe, Especialista};
use crate::fusao_ple::{self, EstadoPle, PesosPle};
use crate::gdn::{self, EstadoGdn, Layout, PesosGdn};
use crate::hiperconexoes::{self, PesosHc};
use crate::indexador::{CacheIndexador, PesosIndexador};
use crate::operacoes::matvec;

/// Bloco de mistura de tokens de uma camada.
pub enum Mistura {
    Gdn(PesosGdn),
    /// Atenção cheia; com indexador, vira QSA (esparsa depois de top_k + kpool).
    Atencao(PesosAtencao, Option<PesosIndexador>),
}

/// Uma camada do tronco.
pub struct Camada {
    /// Fusão PLE no começo da camada (só a camada 1 no Qwen4).
    pub ple: Option<PesosPle>,
    pub hc_atencao: PesosHc,
    pub mistura: Mistura,
    pub hc_ffn: PesosHc,
    pub moe: CamadaMoe,
}

/// Tamanhos da miniatura.
#[derive(Clone, Debug)]
pub struct ConfigMini {
    pub dim: usize,
    pub hc: usize,
    pub posto_hc: usize,
    pub vocab: usize,
    /// Camadas; `i % 4 == 3` é atenção, as outras são GDN (como no Qwen4).
    pub camadas: usize,
    /// Índice da camada com PLE (1 no Qwen4), ou None.
    pub camada_ple: Option<usize>,
    pub dim_ple: usize,
    pub especialistas: usize,
    pub top_k: usize,
    pub interno: usize,
}

pub struct Modelo {
    pub config: ConfigMini,
    /// [vocab × dim], linha `t` = embedding do token `t`.
    pub embed: Vec<f32>,
    pub camadas: Vec<Camada>,
    pub hc_saida: PesosHc,
    /// [vocab × dim].
    pub lm_head: Vec<f32>,
}

/// Estado entre tokens, um item por camada (None quando a camada não usa).
pub struct Estado {
    pub gdn: Vec<Option<EstadoGdn>>,
    pub kv: Vec<Option<CacheKv>>,
    pub ple: Vec<Option<EstadoPle>>,
    pub indexador: Vec<Option<CacheIndexador>>,
}

/// Saída de um passo.
pub struct Saida {
    pub logits: Vec<f32>,
    /// Fotos dos fluxos (hc·dim) depois de cada combinação: 2 por camada
    /// (depois da mistura e depois do MoE), mais o `cur` final da cabeça (dim).
    pub marcas: Vec<Vec<f32>>,
}
pub fn passo(
    m: &Modelo,
    e: &mut Estado,
    token: usize,
    posicao: usize,
    ple_emb: Option<&[f32]>,
) -> Saida {
    let cfg = &m.config;
    let dim = cfg.dim;
    let hc = cfg.hc;
    // 4.1 Token embedding (sem sqrt(d)) -> replicado nos fluxos hc.
    let inicio = token.checked_mul(dim).expect("token fora do vocabulário");
    let fim = inicio.checked_add(dim).expect("embedding fora da tabela");
    let emb = &m.embed[inicio..fim];
    let mut res_hc = vec![0.0f32; hc * dim];
    for s in 0..hc {
        res_hc[s * dim..(s + 1) * dim].copy_from_slice(emb);
    }
    let mut marcas: Vec<Vec<f32>> = Vec::with_capacity(cfg.camadas * 2 + 1);
    for (idx, camada) in m.camadas.iter().enumerate() {
        // 4.3 Fusão PLE (só nas camadas com ple).
        if let Some(p) = &camada.ple {
            let pe = ple_emb.expect("camada com PLE sem embedding PLE");
            let estado = e.ple[idx]
                .as_mut()
                .expect("estado PLE ausente para a camada");
            fusao_ple::fundir(p, estado, pe, &mut res_hc);
        }
        // 4.4 Mistura de entrada da atenção.
        let (cur, inject) = hiperconexoes::misturar_entrada(&camada.hc_atencao, &res_hc);
        // 4.5 GDN ou 4.6 atenção.
        let saida = match &camada.mistura {
            Mistura::Gdn(p) => {
                let estado = e.gdn[idx]
                    .as_mut()
                    .expect("estado GDN ausente para a camada");
                gdn::passo(p, estado, &cur)
            }
            Mistura::Atencao(p, None) => {
                let cache = e.kv[idx].as_mut().expect("cache KV ausente para a camada");
                atencao::passo(p, cache, &cur, posicao)
            }
            Mistura::Atencao(p, Some(pi)) => {
                let cache = e.kv[idx].as_mut().expect("cache KV ausente para a camada");
                let ci = e.indexador[idx]
                    .as_mut()
                    .expect("cache do indexador ausente para a camada");
                atencao::passo_qsa(p, cache, pi, ci, &cur, posicao)
            }
        };
        hiperconexoes::combinar_saida(&mut res_hc, &saida, &inject, m.config.hc, m.config.dim);
        marcas.push(res_hc.clone());
        // Mistura de entrada do FFN -> MoE + especialista compartilhado -> combinação.
        let (cur, inject) = hiperconexoes::misturar_entrada(&camada.hc_ffn, &res_hc);
        let ffn = camada.moe.aplicar(&cur);
        hiperconexoes::combinar_saida(&mut res_hc, &ffn, &inject, m.config.hc, m.config.dim);
        marcas.push(res_hc.clone());
    }
    // 4.8 Cabeça final.
    let (cur, _inject) = hiperconexoes::misturar_entrada(&m.hc_saida, &res_hc);
    marcas.push(cur.clone());
    let logits = matvec(&m.lm_head, cfg.vocab, dim, &cur);
    Saida { logits, marcas }
}

pub fn primeira_divergencia(a: &[Vec<f32>], b: &[Vec<f32>], tol: f32) -> Option<(usize, f32)> {
    assert_eq!(a.len(), b.len(), "marcas com número de camadas diferente");
    for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
        assert_eq!(x.len(), y.len(), "marca {i} com tamanhos diferentes");
        let mut maior = 0.0f32;
        for (u, v) in x.iter().zip(y.iter()) {
            let d = (u - v).abs();
            if d.is_nan() || d > maior {
                maior = d;
            }
        }
        if maior > tol || maior.is_nan() {
            return Some((i, maior));
        }
    }
    None
}

pub fn camada_da_marca(i: usize, camadas: usize) -> String {
    let total = camadas * 2;
    if i >= total {
        return "cabeça final".to_string();
    }
    let camada = i / 2;
    if i.is_multiple_of(2) {
        format!("camada {camada}, depois da mistura")
    } else {
        format!("camada {camada}, depois do MoE")
    }
}
fn lcg(s: &mut u64) -> f32 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let u = (*s >> 40) as f32 / (1u64 << 24) as f32;
    u * 2.0 - 1.0
}

fn matriz(s: &mut u64, linhas: usize, colunas: usize) -> Vec<f32> {
    let escala = 1.0 / (colunas as f32).sqrt();
    (0..linhas * colunas).map(|_| lcg(s) * escala).collect()
}

fn vetor(s: &mut u64, n: usize) -> Vec<f32> {
    (0..n).map(|_| lcg(s)).collect()
}

fn pesos_norma(s: &mut u64, n: usize) -> Vec<f32> {
    (0..n).map(|_| 1.0 + 0.1 * lcg(s)).collect()
}

fn pesos_hc(c: &ConfigMini, s: &mut u64) -> PesosHc {
    let entrada = c.hc * c.dim;
    PesosHc {
        norm: pesos_norma(s, entrada),
        down: matriz(s, c.posto_hc + c.hc, entrada),
        up: matriz(s, entrada, c.posto_hc),
        hc: c.hc,
        dim: c.dim,
        posto: c.posto_hc,
        eps: 1e-6,
    }
}

fn especialista(c: &ConfigMini, s: &mut u64) -> Especialista {
    Especialista {
        porta: matriz(s, c.interno, c.dim),
        cima: matriz(s, c.interno, c.dim),
        baixo: matriz(s, c.dim, c.interno),
        interno: c.interno,
    }
}

fn camada_moe(c: &ConfigMini, s: &mut u64) -> CamadaMoe {
    CamadaMoe {
        dim: c.dim,
        roteador: matriz(s, c.especialistas, c.dim),
        especialistas: (0..c.especialistas).map(|_| especialista(c, s)).collect(),
        k: c.top_k,
        compartilhado: especialista(c, s),
        portao_compartilhado: vetor(s, c.dim),
    }
}

fn pesos_gdn(c: &ConfigMini, s: &mut u64) -> PesosGdn {
    let hk = 2usize;
    let hv = 4usize;
    let dk = 4usize;
    let dv = 4usize;
    let conv = 4usize;
    let canais = 2 * hk * dk + hv * dv;
    PesosGdn {
        dim: c.dim,
        hk,
        hv,
        dk,
        dv,
        layout: Layout::Gguf,
        w_qkv: matriz(s, canais, c.dim),
        w_z: matriz(s, hv * dv, c.dim),
        w_a: matriz(s, hv, c.dim),
        w_b: matriz(s, hv, c.dim),
        conv: matriz(s, canais, conv),
        a_log: (0..hv).map(|_| 0.1 * lcg(s)).collect(),
        dt_bias: (0..hv).map(|_| 0.1 * lcg(s)).collect(),
        w_norm: pesos_norma(s, dv),
        w_out: matriz(s, c.dim, hv * dv),
        eps: 1e-6,
    }
}

fn pesos_atencao(c: &ConfigMini, s: &mut u64) -> PesosAtencao {
    let cabecas_q = 2usize;
    let cabecas_kv = 1usize;
    let dim_cabeca = 8usize;
    // dim_saida é o tamanho de V por cabeça (igual a dim_cabeca no Qwen4).
    let dim_saida = dim_cabeca;
    PesosAtencao {
        dim: c.dim,
        cabecas_q,
        cabecas_kv,
        dim_cabeca,
        dim_saida,
        fracao_rope: 0.25,
        theta: 1e7,
        eps: 1e-6,
        // q e porta intercalados por cabeça: 2·dim_cabeca linhas por cabeça.
        w_q: matriz(s, cabecas_q * 2 * dim_cabeca, c.dim),
        w_k: matriz(s, cabecas_kv * dim_cabeca, c.dim),
        w_v: matriz(s, cabecas_kv * dim_saida, c.dim),
        w_o: matriz(s, c.dim, cabecas_q * dim_saida),
        w_q_norm: pesos_norma(s, dim_cabeca),
        w_k_norm: pesos_norma(s, dim_cabeca),
    }
}

fn pesos_ple(c: &ConfigMini, s: &mut u64) -> PesosPle {
    let entrada = c.hc * c.dim;
    PesosPle {
        ple_key: matriz(s, entrada, c.dim_ple),
        ple_value: matriz(s, c.dim, c.dim_ple),
        norm_key: pesos_norma(s, entrada),
        norm_query: pesos_norma(s, entrada),
        norm_conv: pesos_norma(s, entrada),
        conv1d: matriz(s, entrada, 4),
        dim: c.dim,
        hc: c.hc,
        dim_chave: c.dim_ple,
        eps: 1e-6,
    }
}

impl Modelo {
    pub fn aleatorio(c: &ConfigMini, semente: u64) -> Self {
        let mut s = semente;
        let mut camadas = Vec::with_capacity(c.camadas);
        for i in 0..c.camadas {
            let ple = if Some(i) == c.camada_ple {
                Some(pesos_ple(c, &mut s))
            } else {
                None
            };
            let hc_atencao = pesos_hc(c, &mut s);
            let mistura = if i % 4 == 3 {
                Mistura::Atencao(pesos_atencao(c, &mut s), None)
            } else {
                Mistura::Gdn(pesos_gdn(c, &mut s))
            };
            let hc_ffn = pesos_hc(c, &mut s);
            let moe = camada_moe(c, &mut s);
            camadas.push(Camada {
                ple,
                hc_atencao,
                mistura,
                hc_ffn,
                moe,
            });
        }
        Modelo {
            config: c.clone(),
            embed: matriz(&mut s, c.vocab, c.dim),
            camadas,
            hc_saida: pesos_hc(c, &mut s),
            lm_head: matriz(&mut s, c.vocab, c.dim),
        }
    }
}

impl Estado {
    pub fn novo(m: &Modelo) -> Self {
        let mut gdn = Vec::with_capacity(m.camadas.len());
        let mut kv = Vec::with_capacity(m.camadas.len());
        let mut ple = Vec::with_capacity(m.camadas.len());
        let mut indexador = Vec::with_capacity(m.camadas.len());
        for camada in &m.camadas {
            match &camada.mistura {
                Mistura::Gdn(p) => {
                    gdn.push(Some(EstadoGdn::novo(
                        2 * p.hk * p.dk + p.hv * p.dv,
                        p.hv,
                        p.dk,
                        p.dv,
                    )));
                    kv.push(None);
                    indexador.push(None);
                }
                Mistura::Atencao(_, pi) => {
                    gdn.push(None);
                    kv.push(Some(CacheKv::novo()));
                    indexador.push(pi.as_ref().map(|_| CacheIndexador::novo()));
                }
            }
            ple.push(
                camada
                    .ple
                    .as_ref()
                    .map(|_| EstadoPle::novo(m.config.dim, m.config.hc, 4, 3)),
            );
        }
        Estado {
            gdn,
            kv,
            ple,
            indexador,
        }
    }
}

impl ConfigMini {
    pub fn pequena() -> Self {
        ConfigMini {
            dim: 16,
            hc: 4,
            posto_hc: 8,
            vocab: 32,
            camadas: 4,
            camada_ple: Some(1),
            dim_ple: 8,
            especialistas: 8,
            top_k: 2,
            interno: 8,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fumaca_tres_tokens() {
        let c = ConfigMini::pequena();
        let m = Modelo::aleatorio(&c, 42);
        let mut e = Estado::novo(&m);
        let ple = vec![0.1f32; c.dim_ple];
        for (pos, tok) in [3usize, 7, 1].into_iter().enumerate() {
            let s = passo(&m, &mut e, tok, pos, Some(&ple));
            assert_eq!(s.logits.len(), c.vocab);
            assert_eq!(s.marcas.len(), 2 * c.camadas + 1);
            assert!(s.logits.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn mesma_semente_reproduz_e_semente_diferente_diverge() {
        let c = ConfigMini::pequena();
        let ple = vec![0.1f32; c.dim_ple];
        let rodar = |semente: u64| {
            let m = Modelo::aleatorio(&c, semente);
            let mut e = Estado::novo(&m);
            let mut saida = None;
            for (pos, tok) in [3usize, 7, 1].into_iter().enumerate() {
                saida = Some(passo(&m, &mut e, tok, pos, Some(&ple)));
            }
            saida.expect("sem saída")
        };
        let a = rodar(42);
        let b = rodar(42);
        let d = rodar(43);
        assert_eq!(a.logits, b.logits);
        assert_eq!(a.marcas, b.marcas);
        assert_ne!(a.logits, d.logits);
    }

    #[test]
    fn erro_plantado_no_moe_da_camada_2() {
        let c = ConfigMini::pequena();
        let m = Modelo::aleatorio(&c, 42);
        let mut e = Estado::novo(&m);
        let ple = vec![0.1f32; c.dim_ple];
        let mut e2 = Estado::novo(&m);
        let mut m2 = Modelo::aleatorio(&c, 42);
        m2.camadas[2].moe.compartilhado.porta[0] += 1.0;
        let a = passo(&m, &mut e, 3, 0, Some(&ple));
        let b = passo(&m2, &mut e2, 3, 0, Some(&ple));
        let (i, _) = primeira_divergencia(&a.marcas, &b.marcas, 1e-6).expect("sem divergência");
        assert_eq!(i, 5);
        let desc = camada_da_marca(i, c.camadas);
        assert!(desc.contains("camada 2"), "{desc}");
        assert!(desc.contains("MoE"), "{desc}");
    }

    #[test]
    fn erro_plantado_na_mistura_da_camada_0() {
        let c = ConfigMini::pequena();
        let m = Modelo::aleatorio(&c, 42);
        let mut e = Estado::novo(&m);
        let ple = vec![0.1f32; c.dim_ple];
        let mut e2 = Estado::novo(&m);
        let mut m2 = Modelo::aleatorio(&c, 42);
        if let Mistura::Gdn(p) = &mut m2.camadas[0].mistura {
            p.w_qkv[0] += 1.0;
        } else {
            panic!("camada 0 deveria ser GDN");
        }
        let a = passo(&m, &mut e, 3, 0, Some(&ple));
        let b = passo(&m2, &mut e2, 3, 0, Some(&ple));
        let (i, _) = primeira_divergencia(&a.marcas, &b.marcas, 1e-6).expect("sem divergência");
        assert_eq!(i, 0);
    }

    #[test]
    fn primeira_divergencia_iguais_e_nan() {
        let a = vec![vec![1.0, 2.0], vec![3.0]];
        assert_eq!(primeira_divergencia(&a, &a, 1e-6), None);
        let b = vec![vec![1.0, 2.0], vec![f32::NAN]];
        assert_eq!(primeira_divergencia(&a, &b, 1e-6).map(|(i, _)| i), Some(1));
    }

    #[test]
    #[should_panic]
    fn camada_com_ple_sem_emb_panica() {
        let c = ConfigMini::pequena();
        let m = Modelo::aleatorio(&c, 42);
        let mut e = Estado::novo(&m);
        let _ = passo(&m, &mut e, 3, 0, None);
    }
}
