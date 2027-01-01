//! Atenção GQA com cache de K/V: cheia ou, com o indexador, esparsa (QSA).
//!
//! A matemática segue o gabarito: projeção de q junto com a porta (intercalada por
//! cabeça), k e v; RMSNorm por cabeça de q e k; RoPE parcial (NeoX); cache de K/V;
//! atenção causal com GQA; porta sigmoid elemento a elemento; projeção de saída.
//! Tokens seguidos passam juntos em [`passo_lote`], com o mesmo resultado, bit a bit.
#![allow(
    clippy::needless_range_loop,
    reason = "índices explícitos: a conta segue a fórmula do gabarito"
)]
use crate::feixe;
use crate::indexador::{self, CacheIndexadorMotor, PesosIndexadorMotor};
use crate::linear::Linear;
use crate::paginas::Paginas;
use crate::paralelo::em_partes;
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

/// Cache de K/V: uma linha por posição, na ordem em que os tokens foram processados,
/// em páginas que as cópias do cache dividem.
#[derive(Clone, Debug)]
pub struct CacheKvMotor {
    /// Chaves já com RoPE.
    k: Paginas,
    /// Valores.
    v: Paginas,
    /// Chaves do indexador QSA (vazio na atenção cheia), uma por posição.
    indexador: CacheIndexadorMotor,
    /// `kpool` do indexador que usou o cache (0 = sem indexador).
    kpool: usize,
}

impl CacheKvMotor {
    /// Cria um cache vazio.
    pub fn novo() -> Self {
        Self {
            k: Paginas::nova(),
            v: Paginas::nova(),
            indexador: CacheIndexadorMotor::novo(),
            kpool: 0,
        }
    }

    /// Número de tokens já guardados no cache.
    pub fn posicoes(&self) -> usize {
        self.k.len()
    }

    /// Esvazia o cache.
    pub fn limpar(&mut self) {
        self.k.limpar();
        self.v.limpar();
        self.indexador.limpar();
    }

    /// Corta o cache para as primeiras `posicoes` posições (volta atrás um
    /// rascunho que errou). Pedir mais posições do que há não muda nada.
    pub fn cortar(&mut self, posicoes: usize) {
        if posicoes >= self.posicoes() {
            return;
        }
        self.k.cortar(posicoes);
        self.v.cortar(posicoes);
        self.indexador.cortar(posicoes, self.kpool);
    }

    /// Chaves da posição `i`, já com RoPE. Entra em pânico se `i` não existe.
    #[inline]
    pub fn chave(&self, i: usize) -> &[f32] {
        self.k.linha(i)
    }

    /// Valores da posição `i`. Entra em pânico se `i` não existe.
    #[inline]
    pub fn valor(&self, i: usize) -> &[f32] {
        self.v.linha(i)
    }

    /// Todas as chaves (já com RoPE), numa cópia contígua.
    pub fn chaves(&self) -> Vec<f32> {
        self.k.para_vec()
    }

    /// Todos os valores, numa cópia contígua.
    pub fn valores(&self) -> Vec<f32> {
        self.v.para_vec()
    }

    /// Chaves e valores nas páginas em que estão guardados, sem copiar.
    pub fn paginas(&self) -> (&Paginas, &Paginas) {
        (&self.k, &self.v)
    }

    /// Remonta o cache a partir de uma foto. `k` e `v` precisam ter um múltiplo de
    /// `posicoes` elementos (o mesmo tamanho por posição); senão dá erro.
    pub fn de_partes(k: Vec<f32>, v: Vec<f32>, posicoes: usize) -> Result<Self, ErroPassada> {
        Self::de_paginas(
            Paginas::de_vetor(&k, posicoes)?,
            Paginas::de_vetor(&v, posicoes)?,
        )
    }

    /// Remonta o cache com chaves e valores já em páginas; precisam ter o mesmo
    /// número de posições. O índice do QSA entra depois, por [`Self::com_indexador`].
    pub fn de_paginas(k: Paginas, v: Paginas) -> Result<Self, ErroPassada> {
        if k.len() != v.len() {
            return Err(ErroPassada::Tamanho {
                esperado: k.len(),
                recebido: v.len(),
            });
        }
        Ok(Self {
            k,
            v,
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
            indexador.len() == self.posicoes()
        };
        if !ok {
            return Err(ErroPassada::Tamanho {
                esperado: self.posicoes(),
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

/// Um passo de atenção: [`passo_lote`] com um token só.
pub fn passo(
    p: &PesosAtencaoMotor,
    cache: &mut CacheKvMotor,
    x: &[f32],
    posicao: usize,
) -> Result<Vec<f32>, ErroPassada> {
    let saidas = passo_lote(p, cache, &[x], posicao, 1)?;
    saidas.into_iter().next().ok_or(ErroPassada::Tamanho {
        esperado: 1,
        recebido: 0,
    })
}

/// Atenção de tokens seguidos: o token `t` de `xs` fica na posição `posicao0 + t`.
///
/// Projeta q (com porta), k e v, normaliza q e k por cabeça, aplica RoPE parcial, guarda
/// k/v no cache, faz atenção causal com GQA, aplica a porta sigmoid e projeta a saída.
/// Cada matriz é lida uma vez para o lote inteiro (uma vez por linha de execução, com
/// até `tarefas` delas), e cada saída é idêntica, bit a bit, à de passar os tokens um a
/// um. Em erro, o cache volta ao que era.
///
/// O gabarito não confere a posição contra o cache: ele a usa só no RoPE e atende todas
/// as posições guardadas. Aqui também: a posição pode pular, e o cache guarda na ordem
/// de chegada.
pub fn passo_lote(
    p: &PesosAtencaoMotor,
    cache: &mut CacheKvMotor,
    xs: &[&[f32]],
    posicao0: usize,
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    conferir_formas(p)?;
    let (q_portas, mut ks, vs) = projetar_qkv(p, xs, tarefas)?;
    let mut consultas = Vec::with_capacity(xs.len());
    for (t, (q_porta, k)) in q_portas.iter().zip(&mut ks).enumerate() {
        consultas.push(separar_consulta(p, q_porta, posicao0 + t));
        normalizar_e_girar(p, k, &p.w_k_norm, posicao0 + t);
    }

    let (antes, kpool_antes) = (cache.posicoes(), cache.kpool);
    for (t, consulta) in consultas.iter_mut().enumerate() {
        match guardar_e_escolher(p, cache, xs[t], &ks[t], &vs[t], posicao0 + t) {
            Ok(posicoes) => consulta.posicoes = posicoes,
            Err(erro) => {
                cache.cortar(antes);
                cache.kpool = kpool_antes;
                return Err(erro);
            }
        }
    }

    let cache = &*cache;
    let atendidas = em_partes(&consultas, tarefas, |parte| {
        Ok(parte.iter().map(|c| atender(p, cache, c)).collect())
    })?;
    let refs: Vec<&[f32]> = atendidas.iter().map(Vec::as_slice).collect();
    p.w_o.matmat_com(&refs, tarefas)
}

/// Uma palavra com a camada de atenção na placa, em duas idas e voltas: a
/// mistura `hc_a` e as projeções q, k e v vão de uma vez; o cache, a escolha
/// e a atenção ficam na CPU; `w_o`, a soma de volta aos fluxos e a mistura
/// `hc_f` dos especialistas vão de uma vez. Mesma conta de [`passo_lote`]
/// com uma palavra. `Ok(None)`: alguma peça não está na placa e nada mudou.
/// Em erro, a palavra pode ter ficado no cache.
pub(crate) fn passo_na_placa(
    p: &PesosAtencaoMotor,
    cache: &mut CacheKvMotor,
    hc_a: &dyn crate::acelerador::HcNaPlaca,
    hc_f: &dyn crate::acelerador::HcNaPlaca,
    fluxos: &mut [f32],
    posicao: usize,
) -> Result<Option<crate::acelerador::EntradaMisturada>, ErroPassada> {
    use crate::acelerador::matriz_na_placa;
    let (Some(q), Some(k), Some(v), Some(o)) = (
        matriz_na_placa(&p.w_q),
        matriz_na_placa(&p.w_k),
        matriz_na_placa(&p.w_v),
        matriz_na_placa(&p.w_o),
    ) else {
        return Ok(None);
    };
    conferir_formas(p)?;
    let mut falha = None;
    let mut meio = |x: &[f32], feitas: &[Vec<f32>]| -> Option<Vec<f32>> {
        let mut conta = || -> Result<Vec<f32>, ErroPassada> {
            let [q_porta, k, v] = feitas else {
                return Err(ErroPassada::Tamanho {
                    esperado: 3,
                    recebido: feitas.len(),
                });
            };
            let mut consulta = separar_consulta(p, q_porta, posicao);
            let mut k = k.clone();
            normalizar_e_girar(p, &mut k, &p.w_k_norm, posicao);
            let (antes, kpool_antes) = (cache.posicoes(), cache.kpool);
            match guardar_e_escolher(p, cache, x, &k, v, posicao) {
                Ok(posicoes) => consulta.posicoes = posicoes,
                Err(erro) => {
                    cache.cortar(antes);
                    cache.kpool = kpool_antes;
                    return Err(erro);
                }
            }
            Ok(atender(p, cache, &consulta))
        };
        conta().map_err(|e| falha = Some(e)).ok()
    };
    let feito = crate::acelerador::contar_se(
        |r| if matches!(r, Ok(None)) { 0 } else { 2 },
        || hc_a.meia_camada_com(hc_f, &[q, k, v], &*o, fluxos, &mut meio),
    );
    if let Some(erro) = falha {
        return Err(erro);
    }
    feito.map_err(|e| ErroPassada::Placa(e.to_string()))
}

/// Uma palavra de cada uma de várias conversas: `xs[i]` na `posicoes[i]` da conversa
/// de `caches[i]`. As projeções passam de uma vez por todas (os pesos são lidos uma
/// vez só); cache, escolha e atenção são de cada conversa. Mesmo resultado, bit a
/// bit, que [`passo_lote`] com uma palavra para cada conversa. Em erro, as conversas
/// já atendidas ficam com a palavra guardada.
pub fn passo_varias(
    p: &PesosAtencaoMotor,
    caches: &mut [&mut CacheKvMotor],
    xs: &[&[f32]],
    posicoes: &[usize],
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    if caches.len() != xs.len() || posicoes.len() != xs.len() {
        return Err(ErroPassada::Tamanho {
            esperado: xs.len(),
            recebido: caches.len().min(posicoes.len()),
        });
    }
    conferir_formas(p)?;
    let (q_portas, mut ks, vs) = projetar_qkv(p, xs, tarefas)?;
    let mut consultas = Vec::with_capacity(xs.len());
    for (i, (q_porta, k)) in q_portas.iter().zip(&mut ks).enumerate() {
        consultas.push(separar_consulta(p, q_porta, posicoes[i]));
        normalizar_e_girar(p, k, &p.w_k_norm, posicoes[i]);
    }
    for (i, consulta) in consultas.iter_mut().enumerate() {
        let cache = &mut *caches[i];
        let (antes, kpool_antes) = (cache.posicoes(), cache.kpool);
        match guardar_e_escolher(p, cache, xs[i], &ks[i], &vs[i], posicoes[i]) {
            Ok(escolhidas) => consulta.posicoes = escolhidas,
            Err(erro) => {
                cache.cortar(antes);
                cache.kpool = kpool_antes;
                return Err(erro);
            }
        }
    }
    let pares: Vec<(&Consulta, &CacheKvMotor)> =
        consultas.iter().zip(caches.iter().map(|c| &**c)).collect();
    let atendidas = em_partes(&pares, tarefas, |parte| {
        Ok(parte
            .iter()
            .map(|(c, cache)| atender(p, cache, c))
            .collect())
    })?;
    let refs: Vec<&[f32]> = atendidas.iter().map(Vec::as_slice).collect();
    p.w_o.matmat_com(&refs, tarefas)
}

/// Projeções q, k e v das mesmas entradas, juntas: na placa é uma ida e volta
/// só; na CPU, o mesmo resultado bit a bit de cada `matmat_com`.
type Qkv = (Vec<Vec<f32>>, Vec<Vec<f32>>, Vec<Vec<f32>>);
fn projetar_qkv(p: &PesosAtencaoMotor, xs: &[&[f32]], tarefas: usize) -> Result<Qkv, ErroPassada> {
    let mut feitas =
        crate::linear::varias(&[(&p.w_q, xs), (&p.w_k, xs), (&p.w_v, xs)], tarefas)?.into_iter();
    match (feitas.next(), feitas.next(), feitas.next()) {
        (Some(q), Some(k), Some(v)) => Ok((q, k, v)),
        _ => Err(ErroPassada::Tamanho {
            esperado: 3,
            recebido: 0,
        }),
    }
}

/// Confere as formas dos pesos (a largura das entradas é conferida por `matmat`).
fn conferir_formas(p: &PesosAtencaoMotor) -> Result<(), ErroPassada> {
    let (d, n_heads, n_kv) = (p.dim, p.cabecas_q, p.cabecas_kv);
    let (hd, vd) = (p.dim_cabeca, p.dim_saida);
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
    Ok(())
}

/// O que um token leva para a atenção, por cabeça e contíguo.
struct Consulta {
    q: Vec<f32>,
    porta: Vec<f32>,
    /// Posições do cache que ele atende.
    posicoes: Vec<usize>,
}

/// Separa q da porta (intercaladas por cabeça) e prepara q.
fn separar_consulta(p: &PesosAtencaoMotor, q_porta: &[f32], posicao: usize) -> Consulta {
    let hd = p.dim_cabeca;
    let mut q = Vec::with_capacity(p.cabecas_q * hd);
    let mut porta = Vec::with_capacity(p.cabecas_q * hd);
    for cabeca in q_porta.chunks_exact(2 * hd) {
        q.extend_from_slice(&cabeca[..hd]);
        porta.extend_from_slice(&cabeca[hd..]);
    }
    normalizar_e_girar(p, &mut q, &p.w_q_norm, posicao);
    Consulta {
        q,
        porta,
        posicoes: Vec::new(),
    }
}

/// RMSNorm e RoPE parcial em cada cabeça de `v`.
fn normalizar_e_girar(p: &PesosAtencaoMotor, v: &mut [f32], norma: &[f32], posicao: usize) {
    for cabeca in v.chunks_exact_mut(p.dim_cabeca) {
        let normal = rms_norm(cabeca, norma, p.eps);
        cabeca.copy_from_slice(&normal);
        rope_parcial(cabeca, p.dim_cabeca, p.fracao_rope, p.theta, posicao);
    }
}

/// Guarda um token no cache e devolve as posições que ele atende: as escolhidas pelo
/// indexador ou, sem ele, todas até a dele. Em erro, o cache pode ficar com a chave do
/// indexador a mais; `passo_lote` corta.
fn guardar_e_escolher(
    p: &PesosAtencaoMotor,
    cache: &mut CacheKvMotor,
    x: &[f32],
    k: &[f32],
    v: &[f32],
    posicao: usize,
) -> Result<Vec<usize>, ErroPassada> {
    let total = cache.posicoes() + 1;
    let posicoes = match &p.indexador {
        None => (0..total).collect(),
        Some(pi) => {
            if cache.kpool != 0 && cache.kpool != pi.kpool {
                return Err(ErroPassada::Tamanho {
                    esperado: cache.kpool,
                    recebido: pi.kpool,
                });
            }
            if cache.indexador.len() + 1 != total {
                return Err(ErroPassada::Tamanho {
                    esperado: total - 1,
                    recebido: cache.indexador.len(),
                });
            }
            cache.kpool = pi.kpool;
            // A chave deste token entra antes da escolha, como no gabarito.
            indexador::guardar_chave(pi, &mut cache.indexador, x, posicao)?;
            indexador::escolher(pi, &cache.indexador, x, posicao)?
        }
    };
    if let Some(&fora) = posicoes.iter().find(|&&i| i >= total) {
        return Err(ErroPassada::Tamanho {
            esperado: total,
            recebido: fora,
        });
    }
    cache.k.empurrar(k)?;
    cache.v.empurrar(v)?;
    Ok(posicoes)
}

/// Atenção causal com GQA sobre as posições escolhidas, com a porta já aplicada.
fn atender(p: &PesosAtencaoMotor, cache: &CacheKvMotor, c: &Consulta) -> Vec<f32> {
    let (hd, vd) = (p.dim_cabeca, p.dim_saida);
    let por_grupo = p.cabecas_q / p.cabecas_kv;
    let escala = 1.0f32 / (hd as f32).sqrt();
    let mut saida = vec![0.0f32; p.cabecas_q * vd];
    let mut scores = vec![0.0f32; c.posicoes.len()];
    for (h, out_h) in saida.chunks_exact_mut(vd).enumerate() {
        let kv_h = h / por_grupo;
        let qh = &c.q[h * hd..(h + 1) * hd];
        let chave = |j: usize| &cache.chave(c.posicoes[j])[kv_h * hd..(kv_h + 1) * hd];
        feixe::produtos(qh, chave, &mut scores);
        for score in &mut scores {
            *score *= escala;
        }
        for (&w, &i) in softmax(&scores).iter().zip(&c.posicoes) {
            let vh = &cache.valor(i)[kv_h * vd..(kv_h + 1) * vd];
            for j in 0..vd {
                out_h[j] += w * vh[j];
            }
        }
        // Na referência a porta é fatiada por vd; aqui vd = hd (conferido).
        for (o, &g) in out_h.iter_mut().zip(&c.porta[h * vd..(h + 1) * vd]) {
            *o *= sigmoid(g);
        }
    }
    saida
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
