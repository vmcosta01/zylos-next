//! Tronco do motor: a passada inteira, na mesma ordem do gabarito.
//!
//! Junta as peças já prontas do crate (GDN, atenção, hiperconexões, MoE e
//! fusão PLE) e reproduz `zylos_gabarito::miniatura::passo`, com erros em
//! vez de pânicos e sem chamar o gabarito fora dos testes.

use crate::atencao::{self, CacheKvMotor, PesosAtencaoMotor};
use crate::fusao_ple::{self, EstadoPleMotor, PesosPleMotor};
use crate::gdn::{self, EstadoGdnMotor, PesosGdnMotor};
use crate::hiperconexoes::{self, PesosHcMotor};
use crate::linear::Linear;
use crate::moe::CamadaMoeQ4k;
use crate::passada::ErroPassada;
use crate::sob_demanda::{ArquivoEspecialistas, Trecho};

/// Bloco de mistura de tokens de uma camada.
#[derive(Clone, Debug)]
pub enum MisturaMotor {
    /// Gated DeltaNet (camadas `i % 4 != 3`).
    Gdn(PesosGdnMotor),
    /// Atenção cheia (camadas `i % 4 == 3`).
    Atencao(PesosAtencaoMotor),
}

/// Uma camada do tronco.
#[derive(Clone, Debug)]
pub struct CamadaMotor {
    /// Fusão PLE no começo da camada (só a camada 1 no Qwen4).
    pub ple: Option<PesosPleMotor>,
    /// Mistura de entrada da mistura de tokens.
    pub hc_atencao: PesosHcMotor,
    /// Mistura de tokens (GDN ou atenção).
    pub mistura: MisturaMotor,
    /// Mistura de entrada do FFN.
    pub hc_ffn: PesosHcMotor,
    /// MoE com especialista compartilhado.
    pub moe: CamadaMoeQ4k,
}

/// Modelo inteiro do motor.
#[derive(Clone, Debug)]
pub struct ModeloMotor {
    /// Dimensão do fluxo (dim).
    pub dim: usize,
    /// Número de fluxos de hiperconexão (hc).
    pub hc: usize,
    /// Tamanho do vocabulário.
    pub vocab: usize,
    /// Tabela de embeddings `[vocab × dim]`, linha `t` = embedding do token `t`.
    /// Fica no formato do arquivo (no Qwen4 real, Q8_0) e só a linha do token
    /// é desquantizada.
    pub embed: Linear,
    /// Quando presente, a tabela de embeddings fica no arquivo e só a linha do
    /// token é lida (economiza ~417 MB de RAM no Qwen4 real); `embed` fica vazio.
    pub embed_no_arquivo: Option<EmbedNoArquivo>,
    /// Camadas do tronco, em ordem.
    pub camadas: Vec<CamadaMotor>,
    /// Mistura de entrada da cabeça final.
    pub hc_saida: PesosHcMotor,
    /// Cabeça de logits `[vocab × dim]`.
    pub lm_head: Linear,
}

impl ModeloMotor {
    /// Embedding do token (linha da tabela), com erro se o token não existe.
    pub fn embedding(&self, token: usize) -> Result<Vec<f32>, ErroPassada> {
        if let Some(e) = &self.embed_no_arquivo {
            return e.linha(token);
        }
        if token >= self.vocab || self.embed.colunas() != self.dim {
            return Err(ErroPassada::Tamanho {
                esperado: self.vocab,
                recebido: token,
            });
        }
        self.embed.linha(token)
    }
}

/// Tabela de embeddings que fica no arquivo do modelo: cada palavra lê só a
/// sua linha (no Qwen4 real, 1.680 bytes em Q6_K).
#[derive(Clone, Debug)]
pub struct EmbedNoArquivo {
    /// Arquivo do modelo, o mesmo dos especialistas.
    pub arquivo: std::sync::Arc<ArquivoEspecialistas>,
    /// Onde está a tabela inteira (`vocab` linhas de `dim` colunas).
    pub tabela: Trecho,
}

impl EmbedNoArquivo {
    /// Lê e desquantiza a linha do token.
    pub fn linha(&self, token: usize) -> Result<Vec<f32>, ErroPassada> {
        let fora = ErroPassada::Tamanho {
            esperado: self.tabela.linhas,
            recebido: token,
        };
        if token >= self.tabela.linhas {
            return Err(fora);
        }
        let bytes = self
            .tabela
            .tipo
            .bytes_da_linha(self.tabela.colunas)
            .ok_or(fora)?;
        let posicao = self.tabela.posicao + (token * bytes) as u64;
        let crus = self.arquivo.ler(posicao, bytes)?;
        let m = crate::blocos::MatrizBlocos::nova(self.tabela.tipo, 1, self.tabela.colunas, crus)?;
        let mut saida = vec![0.0f32; self.tabela.colunas];
        m.linha(0, &mut saida)?;
        Ok(saida)
    }
}

/// Estado entre tokens, um item por camada (None quando a camada não usa).
#[derive(Clone)]
pub struct EstadoMotor {
    /// Estado GDN por camada (None nas camadas de atenção).
    pub gdn: Vec<Option<EstadoGdnMotor>>,
    /// Cache KV por camada (None nas camadas GDN).
    pub kv: Vec<Option<CacheKvMotor>>,
    /// Estado PLE por camada (None nas camadas sem PLE).
    pub ple: Vec<Option<EstadoPleMotor>>,
}

impl EstadoMotor {
    /// Traz para a RAM os estados GDN que estiverem morando na placa. Chame
    /// antes de guardar, fotografar ou gravar a conversa.
    pub fn trazer_da_placa(&mut self) -> Result<(), ErroPassada> {
        for g in self.gdn.iter_mut().flatten() {
            g.trazer_da_placa()?;
        }
        Ok(())
    }

    /// Cria o estado zerado para o modelo `m`, com um item por camada.
    pub fn novo(m: &ModeloMotor) -> Self {
        let mut gdn = Vec::with_capacity(m.camadas.len());
        let mut kv = Vec::with_capacity(m.camadas.len());
        let mut ple = Vec::with_capacity(m.camadas.len());
        for camada in &m.camadas {
            match &camada.mistura {
                MisturaMotor::Gdn(p) => {
                    let canais = 2 * p.hk * p.dk + p.hv * p.dv;
                    gdn.push(Some(EstadoGdnMotor::novo(canais, p.hv, p.dk, p.dv)));
                    kv.push(None);
                }
                MisturaMotor::Atencao(_) => {
                    gdn.push(None);
                    kv.push(Some(CacheKvMotor::novo()));
                }
            }
            match &camada.ple {
                Some(p) => ple.push(Some(EstadoPleMotor::novo(p.dim, p.hc, 4, 3))),
                None => ple.push(None),
            }
        }
        EstadoMotor { gdn, kv, ple }
    }

    /// Zera todo o estado (nova conversa).
    pub fn zerar(&mut self) {
        for item in self.gdn.iter_mut().flatten() {
            item.zerar();
        }
        for item in self.kv.iter_mut().flatten() {
            item.limpar();
        }
        for item in self.ple.iter_mut().flatten() {
            item.zerar();
        }
    }
}

/// Saída de um passo.
pub struct SaidaMotor {
    /// Logits `[vocab]`.
    pub logits: Vec<f32>,
    /// Fotos dos fluxos (hc dim) depois de cada combinação: 2 por camada
    /// (depois da mistura e depois do MoE), mais o `cur` final da cabeça (dim).
    pub marcas: Vec<Vec<f32>>,
    /// Fluxos `[hc × dim]` depois da última camada, antes da cabeça: a entrada
    /// `h` da camada de rascunho MTP (68.8).
    pub h_nextn: Vec<f32>,
}

/// Roda uma camada (PLE, mistura de tokens, MoE) sobre os fluxos `res_hc`.
///
/// Recebe o estado só da própria camada; serve ao tronco e à camada MTP, que
/// tem cache próprio. Empurra em `marcas` os fluxos depois da mistura e
/// depois do MoE.
#[allow(clippy::too_many_arguments, reason = "estado da camada vem em partes")]
pub fn rodar_camada(
    camada: &CamadaMotor,
    gdn: Option<&mut EstadoGdnMotor>,
    kv: Option<&mut CacheKvMotor>,
    ple: Option<&mut EstadoPleMotor>,
    ple_emb: Option<&[f32]>,
    res_hc: &mut [f32],
    posicao: usize,
    marcas: &mut Vec<Vec<f32>>,
    proxima: Option<&CamadaMotor>,
) -> Result<(), ErroPassada> {
    let (hc, dim) = (camada.hc_ffn.hc, camada.hc_ffn.dim);
    // 4.3 Fusão PLE (só nas camadas com ple).
    if let Some(p) = &camada.ple {
        let pe = ple_emb.ok_or(ErroPassada::Tamanho {
            esperado: p.dim_chave,
            recebido: 0,
        })?;
        let estado = ple.ok_or(ErroPassada::Tamanho {
            esperado: p.dim,
            recebido: 0,
        })?;
        fusao_ple::fundir(p, estado, pe, res_hc)?;
    }
    // 4.4 Mistura de entrada da atenção.
    let (cur, inject) = hiperconexoes::misturar_entrada(&camada.hc_atencao, res_hc)?;
    // 4.5 GDN ou 4.6 atenção.
    let saida = match &camada.mistura {
        MisturaMotor::Gdn(p) => {
            let estado = gdn.ok_or(ErroPassada::Tamanho {
                esperado: p.dim,
                recebido: 0,
            })?;
            gdn::passo(p, estado, &cur)?
        }
        MisturaMotor::Atencao(p) => {
            let cache = kv.ok_or(ErroPassada::Tamanho {
                esperado: p.dim,
                recebido: 0,
            })?;
            atencao::passo(p, cache, &cur, posicao)?
        }
    };
    hiperconexoes::combinar_saida(res_hc, &saida, &inject, hc, dim)?;
    marcas.push(res_hc.to_vec());
    // Mistura de entrada do FFN -> MoE + especialista compartilhado -> combinação.
    let (cur, inject) = hiperconexoes::misturar_entrada(&camada.hc_ffn, res_hc)?;
    // Adivinha os especialistas da próxima camada com o estado de agora e
    // pede que sejam lidos do disco enquanto este MoE e a próxima mistura
    // são calculados (RouterLookahead do Tundra). Só muda o cache.
    if let Some(p) = proxima {
        p.moe.adiantar(&cur, 1)?;
    }
    let ffn = camada.moe.aplicar(&cur)?;
    hiperconexoes::combinar_saida(res_hc, &ffn, &inject, hc, dim)?;
    marcas.push(res_hc.to_vec());
    Ok(())
}

/// Executa um token pelo tronco inteiro, na ordem do gabarito.
pub fn passo(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    token: usize,
    posicao: usize,
    ple_emb: Option<&[f32]>,
) -> Result<SaidaMotor, ErroPassada> {
    let dim = m.dim;
    let hc = m.hc;
    // 4.1 Token embedding (sem sqrt(d)) -> replicado nos fluxos hc.
    let emb = m.embedding(token)?;
    let emb = emb.as_slice();
    let mut res_hc = vec![0.0f32; hc * dim];
    for s in 0..hc {
        res_hc[s * dim..(s + 1) * dim].copy_from_slice(emb);
    }
    let mut marcas: Vec<Vec<f32>> = Vec::with_capacity(m.camadas.len() * 2 + 1);
    for (idx, camada) in m.camadas.iter().enumerate() {
        let gdn = e.gdn.get_mut(idx).and_then(Option::as_mut);
        let kv = e.kv.get_mut(idx).and_then(Option::as_mut);
        let ple = e.ple.get_mut(idx).and_then(Option::as_mut);
        rodar_camada(
            camada,
            gdn,
            kv,
            ple,
            ple_emb,
            &mut res_hc,
            posicao,
            &mut marcas,
            m.camadas.get(idx + 1),
        )?;
    }
    // 4.8 Cabeça final.
    let (cur, _inject) = hiperconexoes::misturar_entrada(&m.hc_saida, &res_hc)?;
    marcas.push(cur.clone());
    let logits = m.lm_head.matvec(&cur)?;
    Ok(SaidaMotor {
        logits,
        marcas,
        h_nextn: res_hc,
    })
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::moe::EspecialistaQ4k;
    use crate::passada::MatrizQ4k;
    use zylos_gabarito::miniatura::{self, ConfigMini, Mistura, Modelo};

    /// Erro relativo L2 entre dois vetores.
    fn erro_relativo(a: &[f32], b: &[f32]) -> f32 {
        let mut num = 0.0f32;
        let mut den = 0.0f32;
        for (x, y) in a.iter().zip(b.iter()) {
            num += (x - y) * (x - y);
            den += y * y;
        }
        if den == 0.0 {
            return num;
        }
        num.sqrt() / den.sqrt()
    }

    fn argmax(v: &[f32]) -> usize {
        let mut melhor = 0usize;
        for i in 1..v.len() {
            if v[i] > v[melhor] {
                melhor = i;
            }
        }
        melhor
    }

    /// ConfigMini de teste: dim 256, hc 2, posto_hc 8, vocab 64, camadas 4,
    /// camada_ple Some(1), dim_ple 8, especialistas 4, top_k 2, interno 256.
    fn config_teste() -> ConfigMini {
        ConfigMini {
            dim: 256,
            hc: 2,
            posto_hc: 8,
            vocab: 64,
            camadas: 4,
            camada_ple: Some(1),
            dim_ple: 8,
            especialistas: 4,
            top_k: 2,
            interno: 256,
        }
    }

    /// Monta a miniatura de teste com pesos aleatórios determinísticos.
    pub(crate) fn miniatura_teste() -> Modelo {
        let cfg = config_teste();
        Modelo::aleatorio(&cfg, 0x5eed_1234_5678_9abc)
    }

    /// Passe os pesos da miniatura pelos 4 bits (gabarito e motor veem os mesmos).
    pub(crate) fn quantizar(m: &mut Modelo) {
        let d = m.config.dim;
        let q = |v: &mut Vec<f32>, c: usize| {
            let _ = crate::passada::ida_e_volta_q4k(v, c);
        };
        q(&mut m.embed, d);
        q(&mut m.lm_head, d);
        for c in &mut m.camadas {
            q(&mut c.moe.roteador, d);
            for e in c
                .moe
                .especialistas
                .iter_mut()
                .chain(std::iter::once(&mut c.moe.compartilhado))
            {
                q(&mut e.porta, d);
                q(&mut e.cima, d);
                let i = e.interno;
                q(&mut e.baixo, i);
            }
            match &mut c.mistura {
                Mistura::Gdn(p) => {
                    q(&mut p.w_qkv, d);
                    q(&mut p.w_z, d);
                    q(&mut p.w_a, d);
                    q(&mut p.w_b, d);
                    let c2 = p.hv * p.dv;
                    q(&mut p.w_out, c2);
                }
                Mistura::Atencao(p, _) => {
                    q(&mut p.w_q, d);
                    q(&mut p.w_k, d);
                    q(&mut p.w_v, d);
                    let c2 = p.cabecas_q * p.dim_saida;
                    q(&mut p.w_o, c2);
                }
            }
        }
    }

    /// Converte a miniatura para o motor (só `Mistura::Atencao(p, None)`).
    pub(crate) fn do_gabarito(g: &Modelo) -> ModeloMotor {
        let cfg = &g.config;
        let dim = cfg.dim;
        let hc = cfg.hc;
        let mut camadas = Vec::with_capacity(g.camadas.len());
        for camada in &g.camadas {
            let ple = camada.ple.as_ref().map(|p| PesosPleMotor {
                ple_key: Linear::f32(&p.ple_key, p.hc * dim, p.dim_chave).expect("ple_key"),
                ple_value: Linear::f32(&p.ple_value, dim, p.dim_chave).expect("ple_value"),
                norm_key: p.norm_key.clone(),
                norm_query: p.norm_query.clone(),
                norm_conv: p.norm_conv.clone(),
                conv1d: p.conv1d.clone(),
                dim: p.dim,
                hc: p.hc,
                dim_chave: p.dim_chave,
                eps: p.eps,
            });
            let hc_atencao = PesosHcMotor {
                norm: camada.hc_atencao.norm.clone(),
                down: Linear::f32(
                    &camada.hc_atencao.down,
                    camada.hc_atencao.posto + hc,
                    hc * dim,
                )
                .expect("hc down"),
                up: Linear::f32(&camada.hc_atencao.up, hc * dim, camada.hc_atencao.posto)
                    .expect("hc up"),
                hc: camada.hc_atencao.hc,
                dim: camada.hc_atencao.dim,
                posto: camada.hc_atencao.posto,
                eps: camada.hc_atencao.eps,
            };
            let hc_ffn = PesosHcMotor {
                norm: camada.hc_ffn.norm.clone(),
                down: Linear::f32(&camada.hc_ffn.down, camada.hc_ffn.posto + hc, hc * dim)
                    .expect("hc down"),
                up: Linear::f32(&camada.hc_ffn.up, hc * dim, camada.hc_ffn.posto).expect("hc up"),
                hc: camada.hc_ffn.hc,
                dim: camada.hc_ffn.dim,
                posto: camada.hc_ffn.posto,
                eps: camada.hc_ffn.eps,
            };
            let mistura = match &camada.mistura {
                Mistura::Gdn(p) => MisturaMotor::Gdn(PesosGdnMotor {
                    dim: p.dim,
                    hk: p.hk,
                    hv: p.hv,
                    dk: p.dk,
                    dv: p.dv,
                    layout: match p.layout {
                        zylos_gabarito::gdn::Layout::Gguf => crate::gdn::LayoutGdn::Gguf,
                        zylos_gabarito::gdn::Layout::Safetensors => {
                            crate::gdn::LayoutGdn::Safetensors
                        }
                    },
                    w_qkv: Linear::quantizando(&p.w_qkv, 2 * p.hk * p.dk + p.hv * p.dv, dim)
                        .expect("w_qkv"),
                    w_z: Linear::quantizando(&p.w_z, p.hv * p.dv, dim).expect("w_z"),
                    w_a: Linear::quantizando(&p.w_a, p.hv, dim).expect("w_a"),
                    w_b: Linear::quantizando(&p.w_b, p.hv, dim).expect("w_b"),
                    conv: p.conv.clone(),
                    a_log: p.a_log.clone(),
                    dt_bias: p.dt_bias.clone(),
                    w_norm: p.w_norm.clone(),
                    w_out: Linear::quantizando(&p.w_out, dim, p.hv * p.dv).expect("w_out"),
                    eps: p.eps,
                }),
                Mistura::Atencao(p, None) => MisturaMotor::Atencao(PesosAtencaoMotor {
                    dim: p.dim,
                    cabecas_q: p.cabecas_q,
                    cabecas_kv: p.cabecas_kv,
                    dim_cabeca: p.dim_cabeca,
                    dim_saida: p.dim_saida,
                    fracao_rope: p.fracao_rope,
                    theta: p.theta,
                    eps: p.eps,
                    w_q: Linear::quantizando(&p.w_q, p.cabecas_q * 2 * p.dim_cabeca, dim)
                        .expect("w_q"),
                    w_k: Linear::quantizando(&p.w_k, p.cabecas_kv * p.dim_cabeca, dim)
                        .expect("w_k"),
                    w_v: Linear::quantizando(&p.w_v, p.cabecas_kv * p.dim_saida, dim).expect("w_v"),
                    w_o: Linear::quantizando(&p.w_o, dim, p.cabecas_q * p.dim_saida).expect("w_o"),
                    w_q_norm: p.w_q_norm.clone(),
                    w_k_norm: p.w_k_norm.clone(),
                    indexador: None,
                }),
                Mistura::Atencao(_, Some(_)) => panic!("miniatura de teste não usa indexador"),
            };
            let mut especialistas = Vec::with_capacity(camada.moe.especialistas.len());
            for e in &camada.moe.especialistas {
                especialistas.push(
                    EspecialistaQ4k::novo(
                        MatrizQ4k::de_f32(&e.porta, e.interno, dim).expect("porta"),
                        MatrizQ4k::de_f32(&e.cima, e.interno, dim).expect("cima"),
                        MatrizQ4k::de_f32(&e.baixo, dim, e.interno).expect("baixo"),
                    )
                    .expect("especialista"),
                );
            }
            let compartilhado = EspecialistaQ4k::novo(
                MatrizQ4k::de_f32(
                    &camada.moe.compartilhado.porta,
                    camada.moe.compartilhado.interno,
                    dim,
                )
                .expect("porta"),
                MatrizQ4k::de_f32(
                    &camada.moe.compartilhado.cima,
                    camada.moe.compartilhado.interno,
                    dim,
                )
                .expect("cima"),
                MatrizQ4k::de_f32(
                    &camada.moe.compartilhado.baixo,
                    dim,
                    camada.moe.compartilhado.interno,
                )
                .expect("baixo"),
            )
            .expect("compartilhado");
            let moe = CamadaMoeQ4k::nova(
                camada.moe.roteador.clone(),
                especialistas,
                camada.moe.k,
                compartilhado,
                camada.moe.portao_compartilhado.clone(),
                dim,
            )
            .expect("moe");
            camadas.push(CamadaMotor {
                ple,
                hc_atencao,
                mistura,
                hc_ffn,
                moe,
            });
        }
        let hc_saida = PesosHcMotor {
            norm: g.hc_saida.norm.clone(),
            down: Linear::f32(&g.hc_saida.down, g.hc_saida.posto + hc, hc * dim).expect("hc down"),
            up: Linear::f32(&g.hc_saida.up, hc * dim, g.hc_saida.posto).expect("hc up"),
            hc: g.hc_saida.hc,
            dim: g.hc_saida.dim,
            posto: g.hc_saida.posto,
            eps: g.hc_saida.eps,
        };
        ModeloMotor {
            dim,
            hc,
            vocab: cfg.vocab,
            embed: Linear::f32(&g.embed, cfg.vocab, dim).expect("embed"),
            embed_no_arquivo: None,
            camadas,
            hc_saida,
            lm_head: Linear::quantizando(&g.lm_head, cfg.vocab, dim).expect("lm_head"),
        }
    }

    /// Vetor fixo de 8 valores 0.1 para o `ple_emb`.
    pub(crate) fn ple_emb_fixo() -> Vec<f32> {
        vec![0.1; 8]
    }

    #[test]
    fn quatro_tokens_com_marcas_e_argmax() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let mut eg = miniatura::Estado::novo(&g);
        let mut em = EstadoMotor::novo(&m);
        let ple = ple_emb_fixo();
        for (pos, &token) in [3usize, 17, 5, 40].iter().enumerate() {
            let sg = miniatura::passo(&g, &mut eg, token, pos, Some(&ple));
            let sm = passo(&m, &mut em, token, pos, Some(&ple)).expect("passo do motor");
            assert_eq!(sg.marcas.len(), sm.marcas.len());
            // A contribuição de cada bloco (mistura ou MoE) é pequena perto do fluxo
            // residual; conferir também a diferença entre marcas seguidas, para um erro
            // num bloco não ficar escondido no fluxo. No 4º token o ruído de 8 bits troca
            // um especialista escolhido na camada 2 (quase empate no roteador), e aí a
            // diferença do bloco é de verdade; por isso só os 3 primeiros tokens.
            for i in (1..sg.marcas.len() - 1).filter(|_| pos < 3) {
                let dg: Vec<f32> = sg.marcas[i]
                    .iter()
                    .zip(&sg.marcas[i - 1])
                    .map(|(x, y)| x - y)
                    .collect();
                let dm: Vec<f32> = sm.marcas[i]
                    .iter()
                    .zip(&sm.marcas[i - 1])
                    .map(|(x, y)| x - y)
                    .collect();
                assert!(
                    erro_relativo(&dm, &dg) <= 0.1,
                    "bloco da marca {i}: erro relativo {}",
                    erro_relativo(&dm, &dg)
                );
            }
            for (i, (a, b)) in sg.marcas.iter().zip(sm.marcas.iter()).enumerate() {
                assert_eq!(a.len(), b.len(), "marca {i}: tamanhos diferentes");
                // As cabeças da miniatura têm só 4 valores: a norma por cabeça do GDN
                // aumenta o ruído da ativação em 8 bits (0,3% no qkv vira ~3% na saída).
                assert!(
                    erro_relativo(b, a) <= 0.1,
                    "marca {i} divergiu: erro relativo {}",
                    erro_relativo(b, a)
                );
            }
            assert_eq!(
                argmax(&sg.logits),
                argmax(&sm.logits),
                "argmax divergiu na posição {pos}"
            );
        }
    }

    #[test]
    fn zerar_repete_primeiro_token() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let mut em = EstadoMotor::novo(&m);
        let ple = ple_emb_fixo();
        let primeiro = passo(&m, &mut em, 3, 0, Some(&ple)).expect("primeiro passo");
        em.zerar();
        let repetido = passo(&m, &mut em, 3, 0, Some(&ple)).expect("passo após zerar");
        assert_eq!(primeiro.logits, repetido.logits);
    }

    #[test]
    fn erros_de_entrada() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let mut em = EstadoMotor::novo(&m);
        let ple = ple_emb_fixo();
        assert!(
            passo(&m, &mut em, 64, 0, Some(&ple)).is_err(),
            "token 64 deve dar erro"
        );
        assert!(
            passo(&m, &mut em, 3, 0, None).is_err(),
            "camada com PLE sem ple_emb deve dar erro"
        );
    }

    #[test]
    fn erro_plantado_aparece_na_marca_da_camada_2() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let ple = ple_emb_fixo();
        let rodar = |m: &ModeloMotor| {
            let mut em = EstadoMotor::novo(m);
            passo(m, &mut em, 3, 0, Some(&ple)).expect("passo do motor")
        };
        let mut eg = miniatura::Estado::novo(&g);
        let sg = miniatura::passo(&g, &mut eg, 3, 0, Some(&ple));
        // Ruído normal entre motor e gabarito, marca a marca (maior desvio absoluto).
        let certo = rodar(&do_gabarito(&g));
        let ruido = sg
            .marcas
            .iter()
            .zip(&certo.marcas)
            .flat_map(|(a, b)| a.iter().zip(b).map(|(x, y)| (x - y).abs()))
            .fold(0.0f32, f32::max);
        assert!(miniatura::primeira_divergencia(&sg.marcas, &certo.marcas, 3.0 * ruido).is_none());
        // Erro plantado só do lado do motor: a saída do MoE da camada 2 triplica
        // (pesos de baixo de todos os especialistas × 3).
        let mut g_motor = miniatura_teste();
        quantizar(&mut g_motor);
        let moe = &mut g_motor.camadas[2].moe;
        for e in moe
            .especialistas
            .iter_mut()
            .chain(std::iter::once(&mut moe.compartilhado))
        {
            for v in &mut e.baixo {
                *v *= 3.0;
            }
        }
        let errado = rodar(&do_gabarito(&g_motor));
        let idx = miniatura::primeira_divergencia(&sg.marcas, &errado.marcas, 3.0 * ruido);
        // Marca 5 = depois do MoE da camada 2.
        assert_eq!(idx.map(|(i, _)| i), Some(5), "ruído {ruido}");
    }

    /// 68.9 + nota do Betelgeuse: fotografar o estado no meio da conversa e restaurar
    /// num estado novo dá quase o mesmo resultado do que continuar sem parar.
    #[test]
    fn foto_no_meio_da_conversa_continua_a_conversa() {
        use crate::foto::{fotografar, restaurar, ChaveFoto};
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let ple = ple_emb_fixo();
        let chave = ChaveFoto {
            dono: "dono".to_string(),
            conversa: "c1".to_string(),
            modelo: "miniatura".to_string(),
            contexto: 4096,
            formato: "q4k".to_string(),
            modelo_conversa: "chatml".to_string(),
        };
        let tokens = [3u32, 17, 5];
        let mut direto = EstadoMotor::novo(&m);
        for (pos, &t) in tokens.iter().enumerate() {
            passo(&m, &mut direto, t as usize, pos, Some(&ple)).expect("passo");
        }
        let foto = fotografar(&chave, &tokens, &direto).expect("foto");
        let (mut voltou, lidos) =
            restaurar(&chave, &foto, &EstadoMotor::novo(&m)).expect("restaurar");
        assert_eq!(lidos, tokens);
        let a = passo(&m, &mut direto, 40, 3, Some(&ple)).expect("passo");
        let b = passo(&m, &mut voltou, 40, 3, Some(&ple)).expect("passo");
        quase_iguais(&a.logits, &b.logits);
    }

    /// A foto guarda o estado em 16 bits: os logits voltam quase iguais, não bit a bit.
    fn quase_iguais(a: &[f32], b: &[f32]) {
        assert_eq!(a.len(), b.len());
        let maior = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        for (x, y) in a.iter().zip(b) {
            assert!((x - y).abs() <= maior * 1e-2, "{x} e {y}");
        }
    }

    /// Geração greedy: lê o `prompt` e escreve `n` palavras (argmax, sem sorteio).
    fn responder(
        m: &ModeloMotor,
        e: &mut EstadoMotor,
        prompt: &[usize],
        n: usize,
        ple: &[f32],
    ) -> Vec<usize> {
        let mut pos = 0;
        let mut ultimo = Vec::new();
        for &t in prompt {
            ultimo = passo(m, e, t, pos, Some(ple)).expect("passo").logits;
            pos += 1;
        }
        let mut saida = Vec::new();
        for _ in 0..n {
            let t = ultimo
                .iter()
                .enumerate()
                .fold((0, f32::MIN), |a, (i, &v)| if v > a.1 { (i, v) } else { a })
                .0;
            saida.push(t);
            ultimo = passo(m, e, t, pos, Some(ple)).expect("passo").logits;
            pos += 1;
        }
        saida
    }

    /// 81.3 no motor de verdade: pergunta, conversa intrusa, mesma pergunta → mesma
    /// resposta; e cada sobra plantada (GDN, KV ou PLE sem zerar) é pega.
    #[test]
    fn conversa_limpa_e_sobra_plantada() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let ple = ple_emb_fixo();
        let pergunta = [3usize, 17, 5, 40];
        let intrusa = [9usize, 9, 21, 2, 33, 7];
        let mut e = EstadoMotor::novo(&m);
        let primeira = responder(&m, &mut e, &pergunta, 6, &ple);
        e.zerar();
        let _ = responder(&m, &mut e, &intrusa, 6, &ple);
        e.zerar();
        let terceira = responder(&m, &mut e, &pergunta, 6, &ple);
        assert_eq!(primeira, terceira, "sobrou estado da conversa intrusa");

        // Sobras plantadas: zera tudo menos uma parte.
        for parte in ["gdn", "kv", "ple"] {
            let mut e = EstadoMotor::novo(&m);
            let _ = responder(&m, &mut e, &intrusa, 6, &ple);
            if parte != "gdn" {
                e.gdn.iter_mut().flatten().for_each(|x| x.zerar());
            }
            if parte != "kv" {
                e.kv.iter_mut().flatten().for_each(|x| x.limpar());
            }
            if parte != "ple" {
                e.ple.iter_mut().flatten().for_each(|x| x.zerar());
            }
            let mut limpo = EstadoMotor::novo(&m);
            let mut ultimo_sujo = Vec::new();
            let mut ultimo_limpo = Vec::new();
            for (pos, &t) in pergunta.iter().enumerate() {
                ultimo_sujo = passo(&m, &mut e, t, pos, Some(&ple)).expect("passo").logits;
                ultimo_limpo = passo(&m, &mut limpo, t, pos, Some(&ple))
                    .expect("passo")
                    .logits;
            }
            assert_ne!(
                ultimo_sujo, ultimo_limpo,
                "sobra de {parte} passou despercebida"
            );
        }
    }

    /// Camada de atenção da miniatura com indexador QSA (top_k 2, kpool 1: fica
    /// esparsa a partir da 4ª palavra).
    pub(crate) fn com_qsa(m: &mut ModeloMotor) {
        use crate::indexador::PesosIndexadorMotor;
        let mut x: u64 = 0x0a5a_cafe;
        let mut vetor = |n: usize| -> Vec<f32> {
            (0..n)
                .map(|_| {
                    x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    ((x >> 40) as f32 / (1u64 << 24) as f32) - 0.5
                })
                .collect()
        };
        let dim = m.dim;
        for camada in &mut m.camadas {
            if let MisturaMotor::Atencao(p) = &mut camada.mistura {
                p.indexador = Some(PesosIndexadorMotor {
                    dim,
                    cabecas: 2,
                    dim_cabeca: 8,
                    q_proj: Linear::f32(&vetor(16 * dim), 16, dim).expect("q_proj"),
                    k_proj: Linear::f32(&vetor(8 * dim), 8, dim).expect("k_proj"),
                    q_norm: vec![1.0; 8],
                    k_norm: vec![1.0; 8],
                    eps: 1e-6,
                    top_k: 2,
                    kpool: 1,
                    theta: 10_000.0,
                    fracao_rope: 0.5,
                });
            }
        }
    }

    #[test]
    fn qsa_no_tronco_foto_e_restaura() {
        use crate::foto::{fotografar, restaurar, ChaveFoto};
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let mut m = do_gabarito(&g);
        let cheio = m.clone();
        com_qsa(&mut m);
        let ple = ple_emb_fixo();
        let chave = ChaveFoto {
            dono: "dono".to_string(),
            conversa: "qsa".to_string(),
            modelo: "miniatura".to_string(),
            contexto: 4096,
            formato: "q4k".to_string(),
            modelo_conversa: "chatml".to_string(),
        };
        let tokens = [3u32, 17, 5, 40, 9, 21];
        let mut direto = EstadoMotor::novo(&m);
        let mut denso = EstadoMotor::novo(&cheio);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for (pos, &t) in tokens.iter().enumerate() {
            a = passo(&m, &mut direto, t as usize, pos, Some(&ple))
                .expect("passo")
                .logits;
            b = passo(&cheio, &mut denso, t as usize, pos, Some(&ple))
                .expect("passo")
                .logits;
        }
        assert_ne!(a, b, "com 6 palavras o QSA já devia estar esparso");
        let foto = fotografar(&chave, &tokens, &direto).expect("foto");
        let (mut voltou, _) = restaurar(&chave, &foto, &EstadoMotor::novo(&m)).expect("restaurar");
        for (pos, t) in [(6usize, 2usize), (7, 33)] {
            let x = passo(&m, &mut direto, t, pos, Some(&ple)).expect("passo");
            let y = passo(&m, &mut voltou, t, pos, Some(&ple)).expect("passo");
            quase_iguais(&x.logits, &y.logits);
        }
    }
}
