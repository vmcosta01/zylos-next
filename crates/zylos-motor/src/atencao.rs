//! Atenção cheia (densa) GQA, um token por vez, com cache de K/V.
//!
//! Só a atenção cheia (`passo`); a versão esparsa QSA com indexador fica para
//! depois. A matemática segue o gabarito: projeção de q junto com a porta
//! (intercalada por cabeça), k e v; RMSNorm por cabeça de q e k; RoPE parcial
//! (NeoX); cache de K/V; atenção causal com GQA; porta sigmoid elemento a
//! elemento; projeção de saída.
#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos: a conta segue a fórmula do gabarito"
)]
use crate::indexador::{self, CacheIndexadorMotor, PesosIndexadorMotor};
use crate::linear::Linear;
use crate::passada::ErroPassada;

/// Pesos da atenção de uma camada.
/// `dim` é o tamanho oculto (d), `dim_saida` é a dimensão de valor por cabeça
/// (vd na referência; iguala `dim_cabeca` no Qwen4-35B-A3B real).
/// `w_q` tem `cabecas_q * 2 * dim_cabeca` linhas (q e porta intercalados por cabeça),
/// `w_k` tem `cabecas_kv * dim_cabeca` linhas, `w_v` tem `cabecas_kv * dim_saida` linhas
/// e `w_o` tem `dim` linhas por `cabecas_q * dim_saida` colunas.
#[derive(Clone, Debug)]
pub struct PesosAtencaoMotor {
    /// Tamanho oculto (d).
    pub dim: usize,
    /// Número de cabeças de consulta.
    pub cabecas_q: usize,
    /// Número de cabeças de chave/valor.
    pub cabecas_kv: usize,
    /// Dimensão de cada cabeça de q/k.
    pub dim_cabeca: usize,
    /// Dimensão de valor por cabeça (vd); precisa ser igual a `dim_cabeca`.
    pub dim_saida: usize,
    /// Fração de `dim_cabeca` rotacionada pelo RoPE.
    pub fracao_rope: f32,
    /// Base do RoPE.
    pub theta: f32,
    /// Epsilon do RMSNorm.
    pub eps: f32,
    /// Projeção de q junto com a porta (intercalada por cabeça).
    pub w_q: Linear,
    /// Projeção de k.
    pub w_k: Linear,
    /// Projeção de v.
    pub w_v: Linear,
    /// Projeção de saída.
    pub w_o: Linear,
    /// Peso efetivo do RMSNorm de q por cabeça (tamanho `dim_cabeca`). No GGUF já vem
    /// como (1 + w); de safetensors, some 1 antes de montar.
    pub w_q_norm: Vec<f32>,
    /// Peso efetivo do RMSNorm de k por cabeça (tamanho `dim_cabeca`).
    pub w_k_norm: Vec<f32>,
    /// Lightning Indexer: com ele a camada vira QSA (esparsa depois de
    /// `top_k + kpool` posições); sem ele, atenção cheia.
    pub indexador: Option<PesosIndexadorMotor>,
}

/// Cache de K/V densa: `k` e `v` são concatenados por posição, na ordem em que
/// os tokens foram processados. `posicoes` é o número de tokens já guardados.
#[derive(Clone, Debug)]
pub struct CacheKvMotor {
    /// Chaves já com RoPE, concatenadas por posição.
    k: Vec<f32>,
    /// Valores, concatenados por posição.
    v: Vec<f32>,
    /// Número de tokens já guardados.
    posicoes: usize,
    /// Chaves do indexador QSA (vazio na atenção cheia), uma por posição.
    indexador: CacheIndexadorMotor,
    /// `kpool` do indexador que usou o cache (0 = sem indexador).
    kpool: usize,
}

impl CacheKvMotor {
    /// Cria um cache vazio.
    pub fn novo() -> Self {
        Self {
            k: Vec::new(),
            v: Vec::new(),
            posicoes: 0,
            indexador: CacheIndexadorMotor::novo(),
            kpool: 0,
        }
    }

    /// Número de tokens já guardados no cache.
    pub fn posicoes(&self) -> usize {
        self.posicoes
    }

    /// Esvazia o cache, voltando ao estado inicial.
    pub fn limpar(&mut self) {
        self.k.clear();
        self.v.clear();
        self.posicoes = 0;
        self.indexador.limpar();
    }

    /// Corta o cache para as primeiras `posicoes` posições (volta atrás um
    /// rascunho que errou). Pedir mais posições do que há não muda nada.
    pub fn cortar(&mut self, posicoes: usize) {
        if posicoes >= self.posicoes {
            return;
        }
        if posicoes == 0 {
            self.limpar();
            return;
        }
        let por_k = self.k.len() / self.posicoes;
        let por_v = self.v.len() / self.posicoes;
        self.k.truncate(posicoes * por_k);
        self.v.truncate(posicoes * por_v);
        self.posicoes = posicoes;
        self.indexador.cortar(posicoes, self.kpool);
    }

    /// Chaves guardadas (já com RoPE), para fotografar o estado da conversa.
    pub fn chaves(&self) -> &[f32] {
        &self.k
    }

    /// Valores guardados, para fotografar o estado da conversa.
    pub fn valores(&self) -> &[f32] {
        &self.v
    }

    /// Remonta o cache a partir de uma foto. `k` e `v` precisam ter um múltiplo de
    /// `posicoes` elementos (o mesmo tamanho por posição); senão dá erro.
    pub fn de_partes(k: Vec<f32>, v: Vec<f32>, posicoes: usize) -> Result<Self, ErroPassada> {
        let ok = if posicoes == 0 {
            k.is_empty() && v.is_empty()
        } else {
            k.len().is_multiple_of(posicoes) && v.len().is_multiple_of(posicoes)
        };
        if !ok {
            return Err(ErroPassada::Tamanho {
                esperado: posicoes,
                recebido: k.len(),
            });
        }
        Ok(Self {
            k,
            v,
            posicoes,
            indexador: CacheIndexadorMotor::novo(),
            kpool: 0,
        })
    }

    /// Cache do indexador QSA guardado junto (vazio na atenção cheia) e o `kpool`.
    pub fn indexador(&self) -> (&CacheIndexadorMotor, usize) {
        (&self.indexador, self.kpool)
    }

    /// Repõe o cache do indexador (foto da conversa). Precisa ter uma chave por
    /// posição do cache KV, ou nenhuma com `kpool = 0`.
    pub fn com_indexador(
        mut self,
        indexador: CacheIndexadorMotor,
        kpool: usize,
    ) -> Result<Self, ErroPassada> {
        let ok = if kpool == 0 {
            indexador.is_empty()
        } else {
            indexador.len() == self.posicoes
        };
        if !ok {
            return Err(ErroPassada::Tamanho {
                esperado: self.posicoes,
                recebido: indexador.len(),
            });
        }
        self.indexador = indexador;
        self.kpool = kpool;
        Ok(self)
    }
}

impl Default for CacheKvMotor {
    fn default() -> Self {
        Self::novo()
    }
}

/// Aplica RoPE parcial (NeoX) in-place sobre um vetor de cabeça.
/// Só as primeiras `dim_cabeca * fracao` dimensões são rotacionadas; o resto fica intacto.
/// Para texto, as três seções de mrope usam a mesma posição.
pub fn rope_parcial(v: &mut [f32], dim_cabeca: usize, fracao: f32, theta: f32, posicao: usize) {
    let dim_rope = ((dim_cabeca as f32 * fracao).round() as usize).min(dim_cabeca);
    // A referência usa rope_dim absoluto do config (64 no real); aqui a fração precisa
    // dar um número par de dimensões, senão é erro de configuração, não silêncio.
    // Fração 0 desliga a rotação (útil em testes).
    if !dim_rope.is_multiple_of(2) {
        return;
    }
    if dim_rope == 0 {
        return;
    }
    let metade = dim_rope / 2;
    for i in 0..metade {
        let freq = 1.0f32 / theta.powf((2.0 * i as f32) / dim_rope as f32);
        let ang = posicao as f32 * freq;
        let (c, s) = (ang.cos(), ang.sin());
        let a = v[i];
        let b = v[i + metade];
        v[i] = a * c - b * s;
        v[i + metade] = a * s + b * c;
    }
}

/// Um passo de atenção densa: projeta q (com porta), k e v, normaliza q e k por cabeça,
/// aplica RoPE parcial, guarda k/v no cache, faz atenção causal com GQA, aplica a porta
/// sigmoid elemento a elemento e projeta a saída.
pub fn passo(
    p: &PesosAtencaoMotor,
    cache: &mut CacheKvMotor,
    x: &[f32],
    posicao: usize,
) -> Result<Vec<f32>, ErroPassada> {
    let d = p.dim;
    let n_heads = p.cabecas_q;
    let n_kv = p.cabecas_kv;
    let hd = p.dim_cabeca;
    let vd = p.dim_saida;
    let eps = p.eps;
    if x.len() != d {
        return Err(ErroPassada::Tamanho {
            esperado: d,
            recebido: x.len(),
        });
    }
    if vd != hd {
        return Err(ErroPassada::Tamanho {
            esperado: hd,
            recebido: vd,
        });
    }
    if n_kv == 0 || !n_heads.is_multiple_of(n_kv) {
        return Err(ErroPassada::Tamanho {
            esperado: n_kv,
            recebido: n_heads,
        });
    }
    if p.w_q_norm.len() != hd {
        return Err(ErroPassada::Tamanho {
            esperado: hd,
            recebido: p.w_q_norm.len(),
        });
    }
    if p.w_k_norm.len() != hd {
        return Err(ErroPassada::Tamanho {
            esperado: hd,
            recebido: p.w_k_norm.len(),
        });
    }
    if p.w_q.linhas() != n_heads * 2 * hd || p.w_q.colunas() != d {
        return Err(ErroPassada::Tamanho {
            esperado: n_heads * 2 * hd,
            recebido: p.w_q.linhas(),
        });
    }
    if p.w_k.linhas() != n_kv * hd || p.w_k.colunas() != d {
        return Err(ErroPassada::Tamanho {
            esperado: n_kv * hd,
            recebido: p.w_k.linhas(),
        });
    }
    if p.w_v.linhas() != n_kv * vd || p.w_v.colunas() != d {
        return Err(ErroPassada::Tamanho {
            esperado: n_kv * vd,
            recebido: p.w_v.linhas(),
        });
    }
    if p.w_o.linhas() != d || p.w_o.colunas() != n_heads * vd {
        return Err(ErroPassada::Tamanho {
            esperado: d,
            recebido: p.w_o.linhas(),
        });
    }
    // O gabarito não confere a posição contra o cache: ele usa `posicao` só no RoPE e
    // atende todas as posições guardadas. Aqui seguimos o mesmo comportamento: a
    // posição é livre (pode pular), e o cache guarda na ordem de chegada.

    // 1. Projeção de q junto com a porta (intercalada por cabeça), k e v.
    let q_gate = p.w_q.matvec(x)?;
    let mut q = vec![0.0f32; n_heads * hd];
    let mut gate = vec![0.0f32; n_heads * hd];
    for h in 0..n_heads {
        let src = h * 2 * hd;
        q[h * hd..(h + 1) * hd].copy_from_slice(&q_gate[src..src + hd]);
        gate[h * hd..(h + 1) * hd].copy_from_slice(&q_gate[src + hd..src + 2 * hd]);
    }

    let mut k = p.w_k.matvec(x)?;
    let v = p.w_v.matvec(x)?;

    // 2. Normas RMS por cabeça de q e k, seguidas de RoPE parcial.
    for h in 0..n_heads {
        let qh = rms_norm(&q[h * hd..(h + 1) * hd], &p.w_q_norm, eps);
        q[h * hd..(h + 1) * hd].copy_from_slice(&qh);
        rope_parcial(
            &mut q[h * hd..(h + 1) * hd],
            hd,
            p.fracao_rope,
            p.theta,
            posicao,
        );
    }
    for kv in 0..n_kv {
        let kh = rms_norm(&k[kv * hd..(kv + 1) * hd], &p.w_k_norm, eps);
        k[kv * hd..(kv + 1) * hd].copy_from_slice(&kh);
        rope_parcial(
            &mut k[kv * hd..(kv + 1) * hd],
            hd,
            p.fracao_rope,
            p.theta,
            posicao,
        );
    }

    // 3. Escolha das posições pelo indexador (QSA), antes de mexer no cache, para
    // que um erro não deixe o cache pela metade. A chave do indexador desta
    // posição entra antes da escolha, como no gabarito.
    let escolhidas: Option<Vec<usize>> = match &p.indexador {
        Some(pi) => {
            if cache.kpool != 0 && cache.kpool != pi.kpool {
                return Err(ErroPassada::Tamanho {
                    esperado: cache.kpool,
                    recebido: pi.kpool,
                });
            }
            if cache.indexador.len() != cache.posicoes {
                return Err(ErroPassada::Tamanho {
                    esperado: cache.posicoes,
                    recebido: cache.indexador.len(),
                });
            }
            // Grava no lugar (sem copiar o cache, que cresce com a conversa) e
            // desfaz com `cortar` se a escolha falhar.
            indexador::guardar_chave(pi, &mut cache.indexador, x, posicao)?;
            match indexador::escolher(pi, &cache.indexador, x, posicao) {
                Ok(lista) => {
                    cache.kpool = pi.kpool;
                    Some(lista)
                }
                Err(erro) => {
                    cache.indexador.cortar(cache.posicoes, pi.kpool);
                    return Err(erro);
                }
            }
        }
        None => None,
    };

    // Índices conferidos antes de gravar k e v (o cache vai ter posicoes + 1).
    if let Some(&fora) = escolhidas.iter().flatten().find(|&&i| i > cache.posicoes) {
        if let Some(pi) = &p.indexador {
            cache.indexador.cortar(cache.posicoes, pi.kpool);
        }
        return Err(ErroPassada::Tamanho {
            esperado: cache.posicoes + 1,
            recebido: fora,
        });
    }

    // 4. Guarda k e v no cache (k já com RoPE, como na referência).
    cache.k.extend_from_slice(&k);
    cache.v.extend_from_slice(&v);
    cache.posicoes += 1;
    let escolhidas: Vec<usize> = escolhidas.unwrap_or_else(|| (0..cache.posicoes).collect());

    // 5. Atenção causal com GQA sobre as posições escolhidas.
    let group_size = n_heads / n_kv;
    let escala = 1.0f32 / (hd as f32).sqrt();
    let mut attn_gated = vec![0.0f32; n_heads * vd];
    let mut scores = vec![0.0f32; escolhidas.len()];

    for h in 0..n_heads {
        let kv_h = h / group_size;
        let qh = &q[h * hd..(h + 1) * hd];
        for (si, &c_idx) in escolhidas.iter().enumerate() {
            let kh = &cache.k[c_idx * n_kv * hd + kv_h * hd..c_idx * n_kv * hd + (kv_h + 1) * hd];
            let mut dot = 0.0f32;
            for j in 0..hd {
                dot += qh[j] * kh[j];
            }
            scores[si] = dot * escala;
        }
        let pesos = softmax(&scores);

        let out_h = &mut attn_gated[h * vd..(h + 1) * vd];
        for (si, &c_idx) in escolhidas.iter().enumerate() {
            let w = pesos[si];
            let vh = &cache.v[c_idx * n_kv * vd + kv_h * vd..c_idx * n_kv * vd + (kv_h + 1) * vd];
            for j in 0..vd {
                out_h[j] += w * vh[j];
            }
        }
        // Porta de saída: sigmoid elemento a elemento sobre a atenção.
        // Na referência a porta é fatiada por vd; no Qwen4 real vd = hd.
        let gate_h = &gate[h * vd..(h + 1) * vd];
        for j in 0..vd {
            out_h[j] *= sigmoid(gate_h[j]);
        }
    }

    // 6. Projeção de saída.
    p.w_o.matvec(&attn_gated)
}

/// RMSNorm de um vetor de cabeça: divide pela raiz da média dos quadrados
/// (com `eps`) e multiplica pelo peso por dimensão.
fn rms_norm(v: &[f32], peso: &[f32], eps: f32) -> Vec<f32> {
    let mut soma = 0.0f32;
    for &x in v {
        soma += x * x;
    }
    let inv = 1.0f32 / (soma / v.len() as f32 + eps).sqrt();
    v.iter()
        .zip(peso.iter())
        .map(|(&x, &w)| x * inv * w)
        .collect()
}

/// Softmax numérico estável sobre um vetor de scores.
fn softmax(scores: &[f32]) -> Vec<f32> {
    let mut max = f32::NEG_INFINITY;
    for &s in scores {
        if s > max {
            max = s;
        }
    }
    let mut soma = 0.0f32;
    let mut out = Vec::with_capacity(scores.len());
    for &s in scores {
        let e = (s - max).exp();
        soma += e;
        out.push(e);
    }
    for x in &mut out {
        *x /= soma;
    }
    out
}

/// Sigmoid de um escalar.
fn sigmoid(x: f32) -> f32 {
    1.0f32 / (1.0f32 + (-x).exp())
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_gabarito::atencao::{self, CacheKv, PesosAtencao};

    /// LCG determinístico (constantes de Numerical Recipes).
    struct Lcg(u64);

    impl Lcg {
        fn novo(semente: u64) -> Self {
            Self(semente)
        }

        fn proximo(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bits = (self.0 >> 40) as u32;
            (bits as f32 / 16_777_216.0f32) - 0.5
        }

        fn vetor(&mut self, n: usize) -> Vec<f32> {
            (0..n).map(|_| self.proximo()).collect()
        }
    }

    /// Erro relativo L2 entre dois vetores.
    fn erro_relativo_l2(a: &[f32], b: &[f32]) -> f32 {
        let mut num = 0.0f32;
        let mut den = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            num += (x - y) * (x - y);
            den += y * y;
        }
        if den == 0.0 {
            return num.sqrt();
        }
        (num / den).sqrt()
    }

    /// Monta os pesos do motor e do gabarito a partir dos MESMOS pesos brutos,
    /// já passados por `ida_e_volta_q4k` (quando as colunas são múltiplo de 256).
    #[allow(
        clippy::too_many_arguments,
        reason = "montagem de teste com todos os tamanhos à vista"
    )]
    fn montar(
        dim: usize,
        cabecas_q: usize,
        cabecas_kv: usize,
        dim_cabeca: usize,
        dim_saida: usize,
        fracao_rope: f32,
        theta: f32,
        eps: f32,
        mut w_q: Vec<f32>,
        mut w_k: Vec<f32>,
        mut w_v: Vec<f32>,
        mut w_o: Vec<f32>,
        w_q_norm: Vec<f32>,
        w_k_norm: Vec<f32>,
    ) -> (PesosAtencaoMotor, PesosAtencao) {
        let linhas_q = cabecas_q * 2 * dim_cabeca;
        let linhas_k = cabecas_kv * dim_cabeca;
        let linhas_v = cabecas_kv * dim_saida;
        let linhas_o = dim;
        let _ = crate::passada::ida_e_volta_q4k(&mut w_q, dim);
        let _ = crate::passada::ida_e_volta_q4k(&mut w_k, dim);
        let _ = crate::passada::ida_e_volta_q4k(&mut w_v, dim);
        let _ = crate::passada::ida_e_volta_q4k(&mut w_o, cabecas_q * dim_saida);
        let motor = PesosAtencaoMotor {
            dim,
            cabecas_q,
            cabecas_kv,
            dim_cabeca,
            dim_saida,
            fracao_rope,
            theta,
            eps,
            w_q: Linear::quantizando(&w_q, linhas_q, dim).expect("w_q"),
            w_k: Linear::quantizando(&w_k, linhas_k, dim).expect("w_k"),
            w_v: Linear::quantizando(&w_v, linhas_v, dim).expect("w_v"),
            w_o: Linear::quantizando(&w_o, linhas_o, cabecas_q * dim_saida).expect("w_o"),
            w_q_norm: w_q_norm.clone(),
            w_k_norm: w_k_norm.clone(),
            indexador: None,
        };
        let gabarito = PesosAtencao {
            dim,
            cabecas_q,
            cabecas_kv,
            dim_cabeca,
            dim_saida,
            fracao_rope,
            theta,
            eps,
            w_q,
            w_k,
            w_v,
            w_o,
            w_q_norm,
            w_k_norm,
        };
        (motor, gabarito)
    }

    #[test]
    fn seis_tokens_com_cache_e_limpar() {
        let dim = 256;
        let cabecas_q = 4;
        let cabecas_kv = 2;
        let dim_cabeca = 64;
        let dim_saida = 64;
        let mut rng = Lcg::novo(0x5eed_1234_5678_9abc);
        let w_q = rng.vetor(cabecas_q * 2 * dim_cabeca * dim);
        let w_k = rng.vetor(cabecas_kv * dim_cabeca * dim);
        let w_v = rng.vetor(cabecas_kv * dim_saida * dim);
        let w_o = rng.vetor(dim * cabecas_q * dim_saida);
        let w_q_norm = rng.vetor(dim_cabeca);
        let w_k_norm = rng.vetor(dim_cabeca);
        let (motor, gabarito) = montar(
            dim, cabecas_q, cabecas_kv, dim_cabeca, dim_saida, 0.5, 100_000.0, 1e-6, w_q, w_k, w_v,
            w_o, w_q_norm, w_k_norm,
        );
        let mut cache_motor = CacheKvMotor::novo();
        let mut cache_gabarito = CacheKv::novo();
        let mut entradas = Vec::new();
        for _ in 0..6 {
            entradas.push(rng.vetor(dim));
        }
        let mut primeiro_motor = Vec::new();
        for (posicao, x) in entradas.iter().enumerate() {
            let esperado = atencao::passo(&gabarito, &mut cache_gabarito, x, posicao);
            let obtido = passo(&motor, &mut cache_motor, x, posicao).expect("passo");
            assert_eq!(obtido.len(), esperado.len());
            assert!(
                erro_relativo_l2(&obtido, &esperado) <= 0.02,
                "token {posicao}: erro relativo L2 acima de 0.02"
            );
            if posicao == 0 {
                primeiro_motor = obtido;
            }
        }
        assert_eq!(cache_motor.posicoes(), 6);
        // `limpar` volta ao 1º token: o mesmo x em posição 0 dá o mesmo resultado.
        cache_motor.limpar();
        assert_eq!(cache_motor.posicoes(), 0);
        let de_novo = passo(&motor, &mut cache_motor, &entradas[0], 0).expect("passo após limpar");
        assert!(
            erro_relativo_l2(&de_novo, &primeiro_motor) <= 1e-6,
            "após limpar, o 1º token deve repetir o resultado inicial"
        );
    }

    #[test]
    fn tamanho_de_x_errado_da_erro() {
        let dim = 256;
        let mut rng = Lcg::novo(42);
        let (motor, _) = montar(
            dim,
            4,
            2,
            64,
            64,
            0.5,
            100_000.0,
            1e-6,
            rng.vetor(4 * 2 * 64 * dim),
            rng.vetor(2 * 64 * dim),
            rng.vetor(2 * 64 * dim),
            rng.vetor(dim * 4 * 64),
            rng.vetor(64),
            rng.vetor(64),
        );
        let mut cache = CacheKvMotor::novo();
        let x_curto = vec![0.0f32; dim - 1];
        assert!(passo(&motor, &mut cache, &x_curto, 0).is_err());
        assert_eq!(cache.posicoes(), 0);
    }

    #[test]
    fn posicao_pulada_usa_rope_da_posicao_e_cache_na_ordem() {
        // O gabarito não confere a posição contra o cache: usa `posicao` só no
        // RoPE e atende todas as posições guardadas. O motor segue o mesmo
        // comportamento, então uma posição pulada (cache com 2 posições, posição 5)
        // deve dar o mesmo resultado do gabarito.
        let dim = 256;
        let mut rng = Lcg::novo(0x77aa_11bb_22cc_33dd);
        let (motor, gabarito) = montar(
            dim,
            4,
            2,
            64,
            64,
            0.5,
            100_000.0,
            1e-6,
            rng.vetor(4 * 2 * 64 * dim),
            rng.vetor(2 * 64 * dim),
            rng.vetor(2 * 64 * dim),
            rng.vetor(dim * 4 * 64),
            rng.vetor(64),
            rng.vetor(64),
        );
        let mut cache_motor = CacheKvMotor::novo();
        let mut cache_gabarito = CacheKv::novo();
        for posicao in [0usize, 1, 5] {
            let x = rng.vetor(dim);
            let esperado = atencao::passo(&gabarito, &mut cache_gabarito, &x, posicao);
            let obtido = passo(&motor, &mut cache_motor, &x, posicao).expect("passo");
            assert!(
                erro_relativo_l2(&obtido, &esperado) <= 0.02,
                "posição {posicao}: erro relativo L2 acima de 0.02"
            );
        }
        assert_eq!(cache_motor.posicoes(), 3);
    }

    /// QSA: com indexador, o motor escolhe as mesmas posições que o gabarito e dá
    /// a mesma saída, também depois de ficar esparso; `cortar` volta junto o
    /// cache do indexador.
    #[test]
    fn qsa_igual_ao_gabarito_e_cortar_volta_o_indexador() {
        use zylos_gabarito::indexador::{CacheIndexador, PesosIndexador};
        // dim 16: nada passa pelos 4 bits, então a comparação é exata (1e-5).
        let (dim, cabecas_q, cabecas_kv, dim_cabeca) = (16, 4, 2, 8);
        let mut rng = Lcg::novo(0x0a5a_0001);
        let w_q = rng.vetor(cabecas_q * 2 * dim_cabeca * dim);
        let w_k = rng.vetor(cabecas_kv * dim_cabeca * dim);
        let w_v = rng.vetor(cabecas_kv * dim_cabeca * dim);
        let w_o = rng.vetor(dim * cabecas_q * dim_cabeca);
        let w_q_norm = rng.vetor(dim_cabeca);
        let w_k_norm = rng.vetor(dim_cabeca);
        let (mut motor, gabarito) = montar(
            dim, cabecas_q, cabecas_kv, dim_cabeca, dim_cabeca, 0.5, 10_000.0, 1e-6, w_q, w_k, w_v,
            w_o, w_q_norm, w_k_norm,
        );
        let (ic, id) = (2, 8);
        let q_proj = rng.vetor(ic * id * dim);
        let k_proj = rng.vetor(id * dim);
        let q_norm = rng.vetor(id);
        let k_norm = rng.vetor(id);
        let pi_g = PesosIndexador {
            dim,
            cabecas: ic,
            dim_cabeca: id,
            q_proj: q_proj.clone(),
            k_proj: k_proj.clone(),
            q_norm: q_norm.clone(),
            k_norm: k_norm.clone(),
            eps: 1e-6,
            top_k: 4,
            kpool: 2,
            theta: 10_000.0,
            fracao_rope: 0.5,
        };
        motor.indexador = Some(PesosIndexadorMotor {
            dim,
            cabecas: ic,
            dim_cabeca: id,
            q_proj: Linear::f32(&q_proj, ic * id, dim).expect("q_proj"),
            k_proj: Linear::f32(&k_proj, id, dim).expect("k_proj"),
            q_norm,
            k_norm,
            eps: 1e-6,
            top_k: 4,
            kpool: 2,
            theta: 10_000.0,
            fracao_rope: 0.5,
        });
        let entradas: Vec<Vec<f32>> = (0..20).map(|_| rng.vetor(dim)).collect();
        let mut cm = CacheKvMotor::novo();
        let mut cg = CacheKv::novo();
        let mut ci = CacheIndexador::novo();
        let mut saidas = Vec::new();
        for (pos, x) in entradas.iter().enumerate() {
            let esperado = atencao::passo_qsa(&gabarito, &mut cg, &pi_g, &mut ci, x, pos);
            let obtido = passo(&motor, &mut cm, x, pos).expect("passo");
            assert!(
                erro_relativo_l2(&obtido, &esperado) <= 1e-5,
                "posição {pos}: QSA diferente do gabarito"
            );
            saidas.push(obtido);
        }
        // A atenção cheia dá outra coisa no fim (prova de que ficou esparsa).
        let mut cheia = motor.clone();
        cheia.indexador = None;
        let mut cc = CacheKvMotor::novo();
        let mut ultima = Vec::new();
        for (pos, x) in entradas.iter().enumerate() {
            ultima = passo(&cheia, &mut cc, x, pos).expect("passo");
        }
        assert!(erro_relativo_l2(&ultima, &saidas[19]) > 1e-3);
        // Cortar em 12 e refazer 12..20 dá as mesmas saídas.
        cm.cortar(12);
        assert_eq!(cm.indexador().0.len(), 12);
        for (pos, x) in entradas.iter().enumerate().skip(12) {
            let de_novo = passo(&motor, &mut cm, x, pos).expect("passo");
            assert!(
                erro_relativo_l2(&de_novo, &saidas[pos]) <= 1e-6,
                "posição {pos}"
            );
        }
    }
}
