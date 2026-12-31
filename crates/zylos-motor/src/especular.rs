//! Rascunho rápido conferido pelo tronco (68.8 e ligação do 78.12).
//!
//! Três jeitos de gerar, todos com o mesmo texto final (greedy, sem sorteio):
//! - [`gerar_simples`]: uma passada do tronco por palavra;
//! - [`gerar_com_ngramas`]: o rascunho vem do próprio texto repetido
//!   ([`crate::rascunho::BuscaNgrama`]), e o [`crate::rascunho::Regulador`]
//!   desliga quando não compensa;
//! - [`gerar_com_mtp`]: o rascunho vem da camada MTP que o Qwen4 traz
//!   (`blk.40`, seção 4.9 da especificação do loopy).
//!
//! A conferência lê a palavra certa e o rascunho numa passada só do tronco
//! ([`crate::lote`]); as palavras recusadas são desfeitas (o GDN refaz só as
//! aceitas, a atenção corta o cache). O cache próprio da camada MTP é cortado
//! de volta quando o rascunho erra e refeito com os fluxos verdadeiros do tronco.

use crate::atencao::{self, CacheKvMotor};
use crate::hiperconexoes::{self, PesosHcMotor};
use crate::leitura::por_camada;
use crate::linear::Linear;
use crate::lote;
use crate::passada::ErroPassada;
use crate::rascunho::{BuscaNgrama, Regulador};
use crate::tronco::{self, CamadaMotor, EstadoMotor, MisturaMotor, ModeloMotor};

/// Pesos da camada MTP (`blk.40.*` e `blk.40.nextn.*`).
#[derive(Clone, Debug)]
pub struct PesosMtpMotor {
    /// `nextn.enorm` `[dim]`: norma do embedding da próxima palavra.
    pub enorm: Vec<f32>,
    /// `nextn.hnorm` `[hc × dim]`: norma agrupada (por fluxo) dos fluxos do tronco.
    pub hnorm: Vec<f32>,
    /// `nextn.eh_proj` `[dim × 2·dim]`: projeta `[enorm(e) ; hnorm(h)_s]` por fluxo.
    pub eh_proj: Linear,
    /// A camada em si (atenção + MoE, sem PLE).
    pub camada: CamadaMotor,
    /// `nextn.hc_head_*`: mistura de saída antes da cabeça compartilhada.
    pub hc_cabeca: PesosHcMotor,
    /// Épsilon das normas (1e-6 no Qwen4).
    pub eps: f32,
}

/// Estado da camada MTP entre palavras: o cache de atenção dela.
#[derive(Clone, Debug, Default)]
pub struct EstadoMtpMotor {
    kv: CacheKvMotor,
}

impl EstadoMtpMotor {
    /// Estado vazio. A camada MTP do Qwen4 é de atenção (`blk.40`, QSA); outra
    /// mistura é recusada em [`passo_mtp`].
    pub fn novo(_p: &PesosMtpMotor) -> Self {
        Self {
            kv: CacheKvMotor::novo(),
        }
    }

    /// Posições já guardadas no cache da camada.
    pub fn posicoes(&self) -> usize {
        self.kv.posicoes()
    }

    /// Esvazia o estado (nova conversa).
    pub fn zerar(&mut self) {
        self.kv.limpar();
    }

    /// Fica só com as `posicoes` primeiras entradas do cache (corta rascunhos).
    pub fn cortar(&mut self, posicoes: usize) {
        self.kv.cortar(posicoes);
    }
}

/// Saída de um passo da camada MTP.
pub struct SaidaMtp {
    /// Logits do rascunho `[vocab]`, quando pedidos.
    pub logits: Option<Vec<f32>>,
    /// Fluxos novos `[hc × dim]`, para encadear o próximo rascunho.
    pub h_nextn: Vec<f32>,
}

fn rms_norm(x: &[f32], w: &[f32], eps: f32) -> Vec<f32> {
    let media = x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
    let escala = 1.0 / (media + eps).sqrt();
    x.iter().zip(w).map(|(v, p)| v * escala * p).collect()
}

/// Maior logit (empate: menor índice). Vetor vazio dá 0.
pub fn maior(logits: &[f32]) -> usize {
    let mut melhor = 0;
    for (i, &v) in logits.iter().enumerate() {
        if v > logits[melhor] {
            melhor = i;
        }
    }
    melhor
}

/// Um passo da camada MTP (seção 4.9): a palavra `token` (a próxima, já
/// conhecida ou rascunhada) e os fluxos `h` do passo anterior, na `posicao`
/// do passo anterior. Com `com_logits = false`, pula a cabeça (só alimenta o
/// cache, o que poupa a multiplicação pelo vocabulário inteiro).
pub fn passo_mtp(
    m: &ModeloMotor,
    p: &PesosMtpMotor,
    e: &mut EstadoMtpMotor,
    token: usize,
    h: &[f32],
    posicao: usize,
    com_logits: bool,
) -> Result<SaidaMtp, ErroPassada> {
    passo_mtp_com(m, p, e, token, h, posicao, com_logits, 1)
}

/// [`passo_mtp`] com até `tarefas` linhas de execução e o mesmo resultado, bit a bit.
#[allow(clippy::too_many_arguments, reason = "pesos e estados vêm em partes")]
pub fn passo_mtp_com(
    m: &ModeloMotor,
    p: &PesosMtpMotor,
    e: &mut EstadoMtpMotor,
    token: usize,
    h: &[f32],
    posicao: usize,
    com_logits: bool,
    tarefas: usize,
) -> Result<SaidaMtp, ErroPassada> {
    let (dim, hc) = (m.dim, m.hc);
    let tamanho = hc.checked_mul(dim).ok_or(ErroPassada::Tamanho {
        esperado: dim,
        recebido: hc,
    })?;
    if h.len() != tamanho {
        return Err(ErroPassada::Tamanho {
            esperado: tamanho,
            recebido: h.len(),
        });
    }
    if p.enorm.len() != dim {
        return Err(ErroPassada::Tamanho {
            esperado: dim,
            recebido: p.enorm.len(),
        });
    }
    if p.hnorm.len() != tamanho {
        return Err(ErroPassada::Tamanho {
            esperado: tamanho,
            recebido: p.hnorm.len(),
        });
    }
    if p.eh_proj.linhas() != dim {
        return Err(ErroPassada::Tamanho {
            esperado: dim,
            recebido: p.eh_proj.linhas(),
        });
    }
    if p.eh_proj.colunas() != 2 * dim {
        return Err(ErroPassada::Tamanho {
            esperado: 2 * dim,
            recebido: p.eh_proj.colunas(),
        });
    }
    // Só atenção: o corte do rascunho volta o cache KV, não um estado GDN.
    let (MisturaMotor::Atencao(atencao), None) = (&p.camada.mistura, &p.camada.ple) else {
        return Err(ErroPassada::Tamanho {
            esperado: 0,
            recebido: 1,
        });
    };
    let emb = m.embedding(token)?;
    let emb = emb.as_slice();
    // 1-3. [enorm(e) ; hnorm(h)_s] projetado por fluxo.
    let e_norm = rms_norm(emb, &p.enorm, p.eps);
    let entradas: Vec<Vec<f32>> = h
        .chunks(dim)
        .zip(p.hnorm.chunks(dim))
        .map(|(h, w)| [e_norm.as_slice(), &rms_norm(h, w, p.eps)].concat())
        .collect();
    let entradas: Vec<&[f32]> = entradas.iter().map(Vec::as_slice).collect();
    let res_hc = p.eh_proj.matmat_com(&entradas, tarefas)?.concat();
    // 4. A camada, com o estado próprio.
    let mut res = [res_hc];
    por_camada(&p.camada.hc_atencao, &mut res, tarefas, |xs| {
        atencao::passo_lote(atencao, &mut e.kv, xs, posicao, tarefas)
    })?;
    por_camada(&p.camada.hc_ffn, &mut res, tarefas, |xs| {
        p.camada.moe.aplicar_lote_com(xs, tarefas)
    })?;
    let [res_hc] = res;
    // 6. Cabeça MTP -> cabeça de logits compartilhada.
    let logits = if com_logits {
        let (cur, _) = hiperconexoes::misturar_entrada_com(&p.hc_cabeca, &res_hc, tarefas)?;
        m.lm_head.matmat_com(&[&cur], tarefas)?.pop()
    } else {
        None
    };
    Ok(SaidaMtp {
        logits,
        h_nextn: res_hc,
    })
}

/// Contas de uma geração com rascunho.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contas {
    /// Palavras rascunhadas.
    pub propostas: usize,
    /// Palavras rascunhadas que o tronco confirmou.
    pub aceitas: usize,
    /// Passadas do tronco (prompt incluído); cada conferência em lote conta uma.
    pub passadas_tronco: usize,
    /// Passos da camada MTP.
    pub passos_mtp: usize,
}

/// Lê o `prompt` no tronco; devolve os logits do fim e os fluxos de cada posição.
fn ler_prompt(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    prompt: &[usize],
    ple: Option<&[f32]>,
    contas: &mut Contas,
) -> Result<(Vec<f32>, Vec<Vec<f32>>), ErroPassada> {
    if prompt.is_empty() {
        return Err(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        });
    }
    let mut ultimo = Vec::new();
    let mut fluxos = Vec::with_capacity(prompt.len());
    for (pos, &t) in prompt.iter().enumerate() {
        let s = tronco::passo(m, e, t, pos, ple)?;
        contas.passadas_tronco += 1;
        ultimo = s.logits;
        fluxos.push(s.h_nextn);
    }
    Ok((ultimo, fluxos))
}

// peça solta: geração sem rascunho, a referência dos testes do rascunho
/// Geração greedy sem rascunho: a referência das outras duas.
pub fn gerar_simples(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    prompt: &[usize],
    n: usize,
    ple: Option<&[f32]>,
) -> Result<Vec<usize>, ErroPassada> {
    let mut contas = Contas::default();
    let (mut ultimo, _) = ler_prompt(m, e, prompt, ple, &mut contas)?;
    let mut pos = prompt.len();
    let mut saida = Vec::with_capacity(n);
    while saida.len() < n {
        let t = maior(&ultimo);
        saida.push(t);
        if saida.len() == n {
            break;
        }
        ultimo = tronco::passo(m, e, t, pos, ple)?.logits;
        pos += 1;
    }
    Ok(saida)
}

/// Confere `rascunho` depois da palavra certa `certa`, numa passada só do tronco.
///
/// A passada em lote ([`crate::lote::passo_lote`]) lê `certa` e as palavras do
/// rascunho que ainda cabem; aceitam-se as do rascunho enquanto batem com o maior
/// logit da posição anterior, e [`crate::lote::aceitar`] deixa o estado como se só
/// as palavras lidas e aceitas tivessem passado. Devolve as palavras dadas ao tronco
/// (com `certa`), os fluxos de cada uma e os logits do fim.
#[allow(clippy::too_many_arguments, reason = "estado da geração vem em partes")]
fn conferir(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    ple: Option<&[f32]>,
    certa: usize,
    rascunho: &[usize],
    pos: &mut usize,
    restam: usize,
    contas: &mut Contas,
) -> Result<Conferencia, ErroPassada> {
    // Só contam as propostas que ainda cabiam na resposta.
    contas.propostas += rascunho.len().min(restam);
    // `restam` conta as palavras que ainda cabem depois de `certa`; a última
    // aceita não precisa passar pelo tronco se a resposta acaba nela.
    let lidas_no_maximo = restam.max(1);
    let mut lote = Vec::with_capacity(lidas_no_maximo);
    lote.push(certa);
    lote.extend(rascunho.iter().take(lidas_no_maximo - 1));
    let embs = vec![ple; lote.len()];
    let (saidas, desfazer) = lote::passo_lote(m, e, &lote, *pos, &embs)?;
    contas.passadas_tronco += 1;
    let mut aceitas = 0usize;
    for (i, &d) in rascunho.iter().enumerate().take(restam) {
        match saidas.get(i) {
            Some(s) if maior(&s.logits) == d => aceitas += 1,
            _ => break,
        }
    }
    contas.aceitas += aceitas;
    let lidas = (1 + aceitas).min(lidas_no_maximo);
    lote::aceitar(m, e, desfazer, lidas)?;
    *pos += lidas;
    let mut dadas = vec![certa];
    dadas.extend_from_slice(&rascunho[..aceitas]);
    let mut saidas = saidas;
    saidas.truncate(lidas);
    let ultimo = saidas.last().map(|s| s.logits.clone()).unwrap_or_default();
    let fluxos = saidas.into_iter().map(|s| s.h_nextn).collect();
    Ok((dadas, fluxos, ultimo))
}

/// Palavras dadas ao tronco, fluxos de cada uma e logits do fim.
type Conferencia = (Vec<usize>, Vec<Vec<f32>>, Vec<f32>);

/// Geração greedy com rascunho do próprio texto (78.12). Mesmo texto que
/// [`gerar_simples`].
#[allow(
    clippy::too_many_arguments,
    reason = "busca e regulador são do chamador"
)]
// peça solta: laço do rascunho por repetição dos testes; o servidor usa `Adiante`
pub fn gerar_com_ngramas(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    prompt: &[usize],
    n: usize,
    ple: Option<&[f32]>,
    busca: &BuscaNgrama,
    regulador: &mut Regulador,
) -> Result<(Vec<usize>, Contas), ErroPassada> {
    let mut contas = Contas::default();
    let (mut ultimo, _) = ler_prompt(m, e, prompt, ple, &mut contas)?;
    let mut pos = prompt.len();
    let mut texto: Vec<u32> = prompt.iter().map(|&t| t as u32).collect();
    let mut saida: Vec<usize> = Vec::with_capacity(n);
    while saida.len() < n {
        let certa = maior(&ultimo);
        let restam = n - saida.len() - 1;
        if restam == 0 {
            saida.push(certa);
            break;
        }
        texto.push(certa as u32);
        let rascunho: Vec<usize> = if regulador.ligado() || regulador.sondar() {
            busca
                .propor(&texto)
                .into_iter()
                .map(|t| t as usize)
                .collect()
        } else {
            Vec::new()
        };
        texto.pop();
        let antes = contas.aceitas;
        let (dadas, _, fim) = conferir(m, e, ple, certa, &rascunho, &mut pos, restam, &mut contas)?;
        if !rascunho.is_empty() {
            regulador.registrar(rascunho.len().min(restam), contas.aceitas - antes);
        }
        texto.extend(dadas.iter().map(|&t| t as u32));
        saida.extend_from_slice(&dadas);
        ultimo = fim;
    }
    saida.truncate(n);
    Ok((saida, contas))
}

// peça solta: laço do rascunho dos testes; o servidor usa `Adiante`
/// Geração greedy com rascunho da camada MTP (68.8), `k` palavras por vez.
/// Mesmo texto que [`gerar_simples`].
///
/// Regra do cache MTP: a posição `i` guarda o passo (palavra `i+1`, fluxos do
/// tronco em `i`). O primeiro passo de cada rascunho já é exato; os seguintes
/// usam fluxos rascunhados e são cortados depois da conferência, e as palavras
/// aceitas entram de novo com os fluxos verdadeiros.
#[allow(clippy::too_many_arguments, reason = "pesos e estados vêm em partes")]
pub fn gerar_com_mtp(
    m: &ModeloMotor,
    p: &PesosMtpMotor,
    e: &mut EstadoMotor,
    em: &mut EstadoMtpMotor,
    prompt: &[usize],
    n: usize,
    ple: Option<&[f32]>,
    k: usize,
) -> Result<(Vec<usize>, Contas), ErroPassada> {
    let mut contas = Contas::default();
    let (mut ultimo, fluxos_prompt) = ler_prompt(m, e, prompt, ple, &mut contas)?;
    // Alimenta o cache MTP com o prompt: posição i = (prompt[i+1], h_i).
    for i in 0..prompt.len() - 1 {
        passo_mtp(m, p, em, prompt[i + 1], &fluxos_prompt[i], i, false)?;
        contas.passos_mtp += 1;
    }
    let mut h_ultimo = fluxos_prompt.last().cloned().unwrap_or_default();
    let mut pos = prompt.len();
    let mut saida: Vec<usize> = Vec::with_capacity(n);
    while saida.len() < n {
        let certa = maior(&ultimo);
        let restam = n - saida.len() - 1;
        if restam == 0 {
            saida.push(certa);
            break;
        }
        // Rascunho encadeado: começa em (certa, h do tronco em pos-1).
        let base = em.posicoes();
        let mut rascunho = Vec::with_capacity(k);
        let (mut tok, mut h) = (certa, h_ultimo.clone());
        for j in 0..k.min(restam) {
            let s = passo_mtp(m, p, em, tok, &h, pos - 1 + j, true)?;
            contas.passos_mtp += 1;
            tok = maior(s.logits.as_deref().unwrap_or_default());
            rascunho.push(tok);
            h = s.h_nextn;
        }
        let (dadas, fluxos, fim) =
            conferir(m, e, ple, certa, &rascunho, &mut pos, restam, &mut contas)?;
        // Volta o cache MTP ao primeiro passo (exato) e refaz as aceitas com os
        // fluxos verdadeiros: posição base+j = (dadas[j+1], fluxos[j]).
        if rascunho.is_empty() {
            passo_mtp(m, p, em, certa, &h_ultimo, base, false)?;
            contas.passos_mtp += 1;
        } else {
            em.kv.cortar(base + 1);
        }
        for j in 0..dadas.len().saturating_sub(1) {
            // No fim da resposta a última aceita não passou pelo tronco: sem fluxo.
            if j < fluxos.len() {
                passo_mtp(m, p, em, dadas[j + 1], &fluxos[j], base + 1 + j, false)?;
                contas.passos_mtp += 1;
            }
        }
        if let Some(f) = fluxos.last() {
            h_ultimo = f.clone();
        }
        saida.extend_from_slice(&dadas);
        ultimo = fim;
    }
    saida.truncate(n);
    Ok((saida, contas))
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::tronco::testes::{do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};

    fn modelo() -> ModeloMotor {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        do_gabarito(&g)
    }

    /// Camada MTP de teste: cópia da primeira camada de atenção do tronco, sem
    /// PLE, com projeção sorteada por LCG.
    pub(crate) fn mtp(m: &ModeloMotor) -> PesosMtpMotor {
        let mut camada = m
            .camadas
            .iter()
            .find(|c| matches!(c.mistura, MisturaMotor::Atencao(_)))
            .expect("miniatura tem atenção")
            .clone();
        camada.ple = None;
        let mut x: u64 = 0x0123_4567_89ab_cdef;
        let pesos: Vec<f32> = (0..m.dim * 2 * m.dim)
            .map(|_| {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                ((x >> 40) as f32 / (1u64 << 24) as f32 - 0.5) * 0.4
            })
            .collect();
        PesosMtpMotor {
            enorm: vec![1.0; m.dim],
            hnorm: vec![1.0; m.hc * m.dim],
            eh_proj: Linear::f32(&pesos, m.dim, 2 * m.dim).expect("eh_proj"),
            camada,
            hc_cabeca: m.hc_saida.clone(),
            eps: 1e-6,
        }
    }

    const PROMPTS: [&[usize]; 3] = [&[3, 17, 5, 40], &[1], &[9, 9, 21, 2, 9, 9, 21]];

    #[test]
    fn mtp_da_o_mesmo_texto_que_sem_rascunho() {
        let m = modelo();
        let p = mtp(&m);
        let ple = ple_emb_fixo();
        for prompt in PROMPTS {
            let referencia =
                gerar_simples(&m, &mut EstadoMotor::novo(&m), prompt, 9, Some(&ple)).unwrap();
            for k in 0..=4 {
                let mut e = EstadoMotor::novo(&m);
                let mut em = EstadoMtpMotor::novo(&p);
                let (texto, contas) =
                    gerar_com_mtp(&m, &p, &mut e, &mut em, prompt, 9, Some(&ple), k).unwrap();
                assert_eq!(texto, referencia, "k = {k}, prompt {prompt:?}");
                assert!(contas.aceitas <= contas.propostas);
                // Uma passada por conferência: com rascunho, menos passadas que
                // palavras; o tronco lê prompt + (n - 1) palavras no total.
                assert!(contas.passadas_tronco < prompt.len() + 9, "k = {k}");
            }
        }
    }

    #[test]
    fn cache_mtp_igual_ao_refeito_com_os_fluxos_verdadeiros() {
        let m = modelo();
        let p = mtp(&m);
        let ple = ple_emb_fixo();
        let prompt = PROMPTS[0];
        let n = 9;
        let mut e = EstadoMotor::novo(&m);
        let mut em = EstadoMtpMotor::novo(&p);
        let (texto, contas) =
            gerar_com_mtp(&m, &p, &mut e, &mut em, prompt, n, Some(&ple), 3).unwrap();
        assert!(contas.propostas > 0);
        // Referência: o tronco lê tudo, e o MTP recebe (palavra i+1, fluxos i).
        let seq: Vec<usize> = prompt.iter().copied().chain(texto).collect();
        let mut er = EstadoMotor::novo(&m);
        let mut fluxos = Vec::new();
        for (pos, &t) in seq.iter().enumerate() {
            fluxos.push(
                tronco::passo(&m, &mut er, t, pos, Some(&ple))
                    .unwrap()
                    .h_nextn,
            );
        }
        let mut refeito = EstadoMtpMotor::novo(&p);
        for i in 0..seq.len() - 1 {
            passo_mtp(&m, &p, &mut refeito, seq[i + 1], &fluxos[i], i, false).unwrap();
        }
        let feitas = em.posicoes();
        assert!(feitas > prompt.len());
        let por = refeito.kv.chaves().len() / refeito.posicoes();
        assert_eq!(
            em.kv.chaves(),
            refeito.kv.chaves()[..feitas * por],
            "cache MTP guardou passo de rascunho que errou"
        );
    }

    #[test]
    fn ngramas_dao_o_mesmo_texto_e_propoem_no_texto_repetido() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let busca = BuscaNgrama::nova(1, 3, 4).unwrap();
        for prompt in PROMPTS {
            let referencia =
                gerar_simples(&m, &mut EstadoMotor::novo(&m), prompt, 12, Some(&ple)).unwrap();
            let mut regulador = Regulador::novo(8, 0.15).unwrap();
            let (texto, contas) = gerar_com_ngramas(
                &m,
                &mut EstadoMotor::novo(&m),
                prompt,
                12,
                Some(&ple),
                &busca,
                &mut regulador,
            )
            .unwrap();
            assert_eq!(texto, referencia, "prompt {prompt:?}");
            assert!(contas.passadas_tronco <= prompt.len() + 11);
        }
    }

    #[test]
    fn passo_mtp_recusa_entrada_errada() {
        let m = modelo();
        let p = mtp(&m);
        let mut em = EstadoMtpMotor::novo(&p);
        let h = vec![0.0; m.hc * m.dim];
        assert!(passo_mtp(&m, &p, &mut em, 3, &h[1..], 0, true).is_err());
        assert!(passo_mtp(&m, &p, &mut em, m.vocab, &h, 0, true).is_err());
        assert!(passo_mtp(&m, &p, &mut em, 3, &h, 0, true).is_ok());
        assert_eq!(em.posicoes(), 1);
        em.zerar();
        assert_eq!(em.posicoes(), 0);
        assert!(gerar_simples(&m, &mut EstadoMotor::novo(&m), &[], 3, None).is_err());
    }

    #[test]
    fn cortar_volta_o_cache() {
        let mut c = CacheKvMotor::de_partes(vec![1.0; 12], vec![2.0; 6], 3).unwrap();
        c.cortar(5);
        assert_eq!(c.posicoes(), 3);
        c.cortar(1);
        assert_eq!(
            (c.posicoes(), c.chaves().len(), c.valores().len()),
            (1, 4, 2)
        );
        c.cortar(0);
        assert_eq!(c.posicoes(), 0);
    }

    #[test]
    fn conferir_aceita_rascunho_perfeito_e_para_no_fim() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let prompt = PROMPTS[0];
        let referencia =
            gerar_simples(&m, &mut EstadoMotor::novo(&m), prompt, 8, Some(&ple)).unwrap();
        for (restam, esperado) in [(7usize, 4usize), (2, 2), (0, 0)] {
            let mut e = EstadoMotor::novo(&m);
            let mut contas = Contas::default();
            let (_, _) = ler_prompt(&m, &mut e, prompt, Some(&ple), &mut contas).unwrap();
            let mut pos = prompt.len();
            let (dadas, fluxos, fim) = conferir(
                &m,
                &mut e,
                Some(&ple),
                referencia[0],
                &referencia[1..5],
                &mut pos,
                restam,
                &mut contas,
            )
            .unwrap();
            assert_eq!(contas.aceitas, esperado, "restam {restam}");
            assert_eq!(dadas, referencia[..=esperado], "restam {restam}");
            // A última aceita que fecha a resposta não passa pelo tronco.
            let lidas = if esperado == restam && esperado > 0 {
                esperado
            } else {
                esperado + 1
            };
            assert_eq!(fluxos.len(), lidas, "restam {restam}");
            assert_eq!(pos, prompt.len() + lidas);
            if lidas == esperado + 1 {
                assert_eq!(maior(&fim), referencia[esperado + 1]);
            }
        }
        // Rascunho errado na primeira: só a certa entra.
        let mut e = EstadoMotor::novo(&m);
        let mut contas = Contas::default();
        let _ = ler_prompt(&m, &mut e, prompt, Some(&ple), &mut contas).unwrap();
        let mut pos = prompt.len();
        let errado = (referencia[1] + 1) % m.vocab;
        let (dadas, _, _) = conferir(
            &m,
            &mut e,
            Some(&ple),
            referencia[0],
            &[errado, referencia[2]],
            &mut pos,
            7,
            &mut contas,
        )
        .unwrap();
        assert_eq!(dadas, vec![referencia[0]]);
        assert_eq!(contas.propostas, 2);
    }

    #[test]
    fn camada_mtp_que_nao_e_atencao_e_recusada() {
        let m = modelo();
        let mut p = mtp(&m);
        p.camada = m
            .camadas
            .iter()
            .find(|c| matches!(c.mistura, MisturaMotor::Gdn(_)))
            .expect("miniatura tem GDN")
            .clone();
        p.camada.ple = None;
        let mut em = EstadoMtpMotor::novo(&p);
        let h = vec![0.0; m.hc * m.dim];
        assert!(passo_mtp(&m, &p, &mut em, 3, &h, 0, true).is_err());
    }
}
