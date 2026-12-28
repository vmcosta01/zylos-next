//! Passada em lote: vários tokens seguidos da mesma conversa numa passada só (68.8).
//!
//! Serve para conferir um rascunho de várias palavras de uma vez. Cada camada recebe
//! todos os tokens do lote antes da próxima, então as matrizes grandes (projeções do
//! GDN, especialistas do MoE e a cabeça) são lidas uma vez para o lote inteiro
//! (`Linear::matmat`, `CamadaMoeQ4k::aplicar_lote`), e não uma vez por token. O GDN, a atenção e a fusão PLE continuam token a token, em ordem,
//! porque carregam estado.
//!
//! O resultado de cada token é idêntico, bit a bit, ao de chamar `tronco::passo` token
//! a token. A passada devolve um [`Desfazer`]: com ele, [`aceitar`] deixa o estado
//! como se só os `n` primeiros tokens tivessem passado. O GDN volta à cópia do começo
//! do lote e refaz a recorrência só dos aceitos, a partir das entradas guardadas, sem
//! ler os pesos de novo. A atenção corta o cache KV (e o índice do QSA), e o PLE volta
//! ao histórico guardado depois do último aceito. A ideia é a mesma do
//! `commit_verify_state_body` do qwen4_fast (Apache-2.0), escrita do zero.

use crate::atencao;
use crate::fusao_ple;
use crate::gdn::{self, EntradaGdn, EstadoGdnMotor};
use crate::hiperconexoes;
use crate::passada::ErroPassada;
use crate::tronco::{EstadoMotor, MisturaMotor, ModeloMotor, SaidaMotor};

/// O que é preciso para voltar o estado a "só os `n` primeiros tokens do lote".
pub struct Desfazer {
    /// Posição do primeiro token do lote.
    posicao0: usize,
    /// Quantos tokens o lote tinha.
    tokens: usize,
    /// Estado GDN de cada camada antes do lote (None nas camadas sem GDN).
    gdn0: Vec<Option<EstadoGdnMotor>>,
    /// Entradas do GDN por camada e por token: `entradas[camada][token]`.
    entradas: Vec<Vec<EntradaGdn>>,
    /// Histórico PLE por camada: `ple[camada][i]` é o histórico depois de `i` tokens
    /// (o índice 0 é o de antes do lote). Vazio nas camadas sem PLE.
    ple: Vec<Vec<Vec<f32>>>,
}

impl Desfazer {
    /// Quantos tokens o lote tinha.
    pub fn tokens(&self) -> usize {
        self.tokens
    }
}

/// Erro de tamanho com o número de camadas do estado.
fn erro_camadas(m: &ModeloMotor, recebido: usize) -> ErroPassada {
    ErroPassada::Tamanho {
        esperado: m.camadas.len(),
        recebido,
    }
}

/// Monta o `Desfazer` vazio, com a cópia do GDN e o histórico PLE de antes do lote.
fn preparar(
    m: &ModeloMotor,
    e: &EstadoMotor,
    posicao0: usize,
    tokens: usize,
) -> Result<Desfazer, ErroPassada> {
    let n = m.camadas.len();
    if e.gdn.len() != n {
        return Err(erro_camadas(m, e.gdn.len()));
    }
    if e.kv.len() != n {
        return Err(erro_camadas(m, e.kv.len()));
    }
    if e.ple.len() != n {
        return Err(erro_camadas(m, e.ple.len()));
    }
    let gdn0 = e.gdn.clone();
    let ple = e
        .ple
        .iter()
        .map(|p| match p {
            Some(estado) => vec![estado.historico.clone()],
            None => Vec::new(),
        })
        .collect();
    Ok(Desfazer {
        posicao0,
        tokens,
        gdn0,
        entradas: vec![Vec::with_capacity(tokens); n],
        ple,
    })
}

/// Fluxos iniciais de um token: o embedding replicado nos `hc` fluxos.
fn fluxos_iniciais(m: &ModeloMotor, token: usize) -> Result<Vec<f32>, ErroPassada> {
    let dim = m.dim;
    let erro = ErroPassada::Tamanho {
        esperado: dim,
        recebido: token,
    };
    let inicio = token.checked_mul(dim).ok_or(ErroPassada::Tamanho {
        esperado: dim,
        recebido: token,
    })?;
    let fim = inicio.checked_add(dim).ok_or(ErroPassada::Tamanho {
        esperado: dim,
        recebido: token,
    })?;
    let emb = m.embed.get(inicio..fim).ok_or(erro)?;
    let mut res = vec![0.0f32; m.hc * dim];
    for s in 0..m.hc {
        res[s * dim..(s + 1) * dim].copy_from_slice(emb);
    }
    Ok(res)
}

/// Corpo da passada; em erro, quem chama desfaz o lote inteiro.
fn rodar(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    d: &mut Desfazer,
) -> Result<Vec<SaidaMotor>, ErroPassada> {
    let k = tokens.len();
    let mut res: Vec<Vec<f32>> = tokens
        .iter()
        .map(|&t| fluxos_iniciais(m, t))
        .collect::<Result<_, _>>()?;
    let mut marcas: Vec<Vec<Vec<f32>>> = (0..k)
        .map(|_| Vec::with_capacity(m.camadas.len() * 2 + 1))
        .collect();
    for (idx, camada) in m.camadas.iter().enumerate() {
        let (hc, dim) = (camada.hc_ffn.hc, camada.hc_ffn.dim);
        // Fusão PLE, token a token (carrega o histórico).
        if let Some(p) = &camada.ple {
            let estado =
                e.ple
                    .get_mut(idx)
                    .and_then(Option::as_mut)
                    .ok_or(ErroPassada::Tamanho {
                        esperado: p.dim,
                        recebido: 0,
                    })?;
            for (t, fluxos) in res.iter_mut().enumerate() {
                let pe = ple_embs[t].ok_or(ErroPassada::Tamanho {
                    esperado: p.dim_chave,
                    recebido: 0,
                })?;
                fusao_ple::fundir(p, estado, pe, fluxos)?;
                d.ple[idx].push(estado.historico.clone());
            }
        }
        // Mistura de entrada da atenção, por token.
        let mut curs = Vec::with_capacity(k);
        let mut injects = Vec::with_capacity(k);
        for fluxos in &res {
            let (cur, inject) = hiperconexoes::misturar_entrada(&camada.hc_atencao, fluxos)?;
            curs.push(cur);
            injects.push(inject);
        }
        // GDN (projeções em lote, recorrência em ordem) ou atenção (token a token).
        let saidas: Vec<Vec<f32>> =
            match &camada.mistura {
                MisturaMotor::Gdn(p) => {
                    let estado = e.gdn.get_mut(idx).and_then(Option::as_mut).ok_or(
                        ErroPassada::Tamanho {
                            esperado: p.dim,
                            recebido: 0,
                        },
                    )?;
                    let refs: Vec<&[f32]> = curs.iter().map(Vec::as_slice).collect();
                    let qkv = p.w_qkv.matmat(&refs)?;
                    let z = p.w_z.matmat(&refs)?;
                    let a = p.w_a.matmat(&refs)?;
                    let b = p.w_b.matmat(&refs)?;
                    let mut normas = Vec::with_capacity(k);
                    for (((qkv, z), a), b) in qkv.into_iter().zip(z).zip(a).zip(b) {
                        let ent = EntradaGdn { qkv, z, a, b };
                        normas.push(gdn::recorrer(p, estado, &ent)?);
                        d.entradas[idx].push(ent);
                    }
                    let refs: Vec<&[f32]> = normas.iter().map(Vec::as_slice).collect();
                    p.w_out.matmat(&refs)?
                }
                MisturaMotor::Atencao(p) => {
                    let cache =
                        e.kv.get_mut(idx)
                            .and_then(Option::as_mut)
                            .ok_or(ErroPassada::Tamanho {
                                esperado: p.dim,
                                recebido: 0,
                            })?;
                    let mut saidas = Vec::with_capacity(k);
                    for (t, cur) in curs.iter().enumerate() {
                        saidas.push(atencao::passo(p, cache, cur, posicao0 + t)?);
                    }
                    saidas
                }
            };
        for t in 0..k {
            hiperconexoes::combinar_saida(&mut res[t], &saidas[t], &injects[t], hc, dim)?;
            marcas[t].push(res[t].clone());
        }
        // FFN: mistura de entrada por token -> MoE em lote (cada especialista lido
        // uma vez para os tokens que o escolheram) -> combinação por token.
        let mut curs = Vec::with_capacity(k);
        let mut injects = Vec::with_capacity(k);
        for fluxos in &res {
            let (cur, inject) = hiperconexoes::misturar_entrada(&camada.hc_ffn, fluxos)?;
            curs.push(cur);
            injects.push(inject);
        }
        let refs: Vec<&[f32]> = curs.iter().map(Vec::as_slice).collect();
        let ffns = camada.moe.aplicar_lote(&refs)?;
        for t in 0..k {
            hiperconexoes::combinar_saida(&mut res[t], &ffns[t], &injects[t], hc, dim)?;
            marcas[t].push(res[t].clone());
        }
    }
    // Cabeça final: a matriz grande é lida uma vez para o lote.
    let mut curs = Vec::with_capacity(k);
    for (t, fluxos) in res.iter().enumerate() {
        let (cur, _inject) = hiperconexoes::misturar_entrada(&m.hc_saida, fluxos)?;
        marcas[t].push(cur.clone());
        curs.push(cur);
    }
    let refs: Vec<&[f32]> = curs.iter().map(Vec::as_slice).collect();
    let logits = m.lm_head.matmat(&refs)?;
    Ok(logits
        .into_iter()
        .zip(marcas)
        .zip(res)
        .map(|((logits, marcas), h_nextn)| SaidaMotor {
            logits,
            marcas,
            h_nextn,
        })
        .collect())
}

/// Passa `tokens` (posições `posicao0..posicao0 + tokens.len()`) pelo tronco numa
/// passada só.
///
/// `ple_embs[t]` é o embedding PLE do token `t` (como em `tronco::passo`). Devolve uma
/// saída por token e o [`Desfazer`] para [`aceitar`]. Em erro, o estado volta a ser o
/// de antes do lote.
pub fn passo_lote(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
) -> Result<(Vec<SaidaMotor>, Desfazer), ErroPassada> {
    if tokens.is_empty() {
        return Err(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        });
    }
    if ple_embs.len() != tokens.len() {
        return Err(ErroPassada::Tamanho {
            esperado: tokens.len(),
            recebido: ple_embs.len(),
        });
    }
    for kv in e.kv.iter().flatten() {
        if kv.posicoes() != posicao0 {
            return Err(ErroPassada::Tamanho {
                esperado: posicao0,
                recebido: kv.posicoes(),
            });
        }
    }
    let mut d = preparar(m, e, posicao0, tokens.len())?;
    match rodar(m, e, tokens, posicao0, ple_embs, &mut d) {
        Ok(saidas) => Ok((saidas, d)),
        Err(erro) => {
            // Volta tudo; o erro original é o que importa a quem chamou.
            let _ = aceitar(m, e, d, 0);
            Err(erro)
        }
    }
}

/// Deixa o estado como se só os `n` primeiros tokens do lote tivessem passado.
///
/// `n == d.tokens()` mantém tudo; `n == 0` volta ao estado de antes do lote.
pub fn aceitar(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    d: Desfazer,
    n: usize,
) -> Result<(), ErroPassada> {
    if n > d.tokens {
        return Err(ErroPassada::Tamanho {
            esperado: d.tokens,
            recebido: n,
        });
    }
    if n == d.tokens {
        return Ok(());
    }
    // Sem as entradas dos n aceitos em toda camada GDN, não dá para refazer: recusa
    // antes de mexer em qualquer coisa, em vez de deixar camadas com contas diferentes.
    for (camada, entradas) in m.camadas.iter().zip(&d.entradas) {
        if matches!(camada.mistura, MisturaMotor::Gdn(_)) && entradas.len() < n {
            return Err(ErroPassada::Tamanho {
                esperado: n,
                recebido: entradas.len(),
            });
        }
    }
    let Desfazer {
        posicao0,
        gdn0,
        entradas,
        ple,
        ..
    } = d;
    for (idx, ((camada, original), entradas)) in
        m.camadas.iter().zip(gdn0).zip(entradas).enumerate()
    {
        if let (MisturaMotor::Gdn(p), Some(mut estado)) = (&camada.mistura, original) {
            for ent in entradas.iter().take(n) {
                gdn::recorrer(p, &mut estado, ent)?;
            }
            if let Some(alvo) = e.gdn.get_mut(idx) {
                *alvo = Some(estado);
            }
        }
    }
    for (estado, historicos) in e.ple.iter_mut().zip(ple) {
        if let Some(estado) = estado {
            // Se o lote parou antes desta camada, o último guardado é o vigente.
            let i = n.min(historicos.len().saturating_sub(1));
            if let Some(h) = historicos.into_iter().nth(i) {
                estado.historico = h;
            }
        }
    }
    for kv in e.kv.iter_mut().flatten() {
        kv.cortar(posicao0 + n);
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tronco::testes::{com_qsa, do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};
    use crate::tronco::{passo, EstadoMotor};

    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    /// Confere que dois estados são idênticos bit a bit.
    fn mesmo_estado(a: &EstadoMotor, b: &EstadoMotor) {
        for (x, y) in a.gdn.iter().zip(&b.gdn) {
            match (x, y) {
                (Some(x), Some(y)) => {
                    assert_eq!(bits(x.conv()), bits(y.conv()));
                    assert_eq!(bits(x.s()), bits(y.s()));
                }
                (None, None) => {}
                _ => panic!("gdn diferente"),
            }
        }
        for (x, y) in a.kv.iter().zip(&b.kv) {
            match (x, y) {
                (Some(x), Some(y)) => {
                    assert_eq!(x.posicoes(), y.posicoes());
                    assert_eq!(bits(x.chaves()), bits(y.chaves()));
                    assert_eq!(bits(x.valores()), bits(y.valores()));
                }
                (None, None) => {}
                _ => panic!("kv diferente"),
            }
        }
        for (x, y) in a.ple.iter().zip(&b.ple) {
            match (x, y) {
                (Some(x), Some(y)) => assert_eq!(bits(&x.historico), bits(&y.historico)),
                (None, None) => {}
                _ => panic!("ple diferente"),
            }
        }
    }

    fn modelo() -> ModeloMotor {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        do_gabarito(&g)
    }

    #[test]
    fn lote_igual_a_token_por_token_bit_a_bit() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let prompt = [3usize, 17, 5];
        let lote = [40usize, 2, 9, 33];
        let mut um = EstadoMotor::novo(&m);
        let mut varios = EstadoMotor::novo(&m);
        for (pos, &t) in prompt.iter().enumerate() {
            passo(&m, &mut um, t, pos, Some(&ple)).expect("passo");
            passo(&m, &mut varios, t, pos, Some(&ple)).expect("passo");
        }
        let embs = vec![Some(ple.as_slice()); lote.len()];
        let (saidas, d) = passo_lote(&m, &mut varios, &lote, prompt.len(), &embs).expect("lote");
        assert_eq!(d.tokens(), 4);
        for (i, &t) in lote.iter().enumerate() {
            let s = passo(&m, &mut um, t, prompt.len() + i, Some(&ple)).expect("passo");
            assert_eq!(bits(&s.logits), bits(&saidas[i].logits));
            assert_eq!(bits(&s.h_nextn), bits(&saidas[i].h_nextn));
            assert_eq!(s.marcas.len(), saidas[i].marcas.len());
        }
        mesmo_estado(&um, &varios);
    }

    #[test]
    fn aceitar_n_deixa_o_estado_de_quem_passou_so_n() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let prompt = [3usize, 17, 5];
        let lote = [40usize, 2, 9, 33];
        let embs = vec![Some(ple.as_slice()); lote.len()];
        for n in 0..=lote.len() {
            let mut referencia = EstadoMotor::novo(&m);
            let mut testado = EstadoMotor::novo(&m);
            for (pos, &t) in prompt.iter().enumerate() {
                passo(&m, &mut referencia, t, pos, Some(&ple)).expect("passo");
                passo(&m, &mut testado, t, pos, Some(&ple)).expect("passo");
            }
            for (i, &t) in lote.iter().take(n).enumerate() {
                passo(&m, &mut referencia, t, prompt.len() + i, Some(&ple)).expect("passo");
            }
            let (_, d) = passo_lote(&m, &mut testado, &lote, prompt.len(), &embs).expect("lote");
            aceitar(&m, &mut testado, d, n).expect("aceitar");
            mesmo_estado(&referencia, &testado);
            // E a próxima palavra sai igual nos dois.
            let pos = prompt.len() + n;
            let a = passo(&m, &mut referencia, 7, pos, Some(&ple)).expect("passo");
            let b = passo(&m, &mut testado, 7, pos, Some(&ple)).expect("passo");
            assert_eq!(bits(&a.logits), bits(&b.logits), "n = {n}");
        }
    }

    #[test]
    fn erros_nao_mexem_no_estado() {
        let m = modelo();
        let ple = ple_emb_fixo();
        let mut e = EstadoMotor::novo(&m);
        passo(&m, &mut e, 3, 0, Some(&ple)).expect("passo");
        let mut copia = EstadoMotor::novo(&m);
        passo(&m, &mut copia, 3, 0, Some(&ple)).expect("passo");
        let embs = vec![Some(ple.as_slice()); 2];
        // Lote vazio, embeddings em número errado e posição errada.
        assert!(passo_lote(&m, &mut e, &[], 1, &[]).is_err());
        assert!(passo_lote(&m, &mut e, &[4, 5], 1, &embs[..1]).is_err());
        assert!(passo_lote(&m, &mut e, &[4, 5], 2, &embs).is_err());
        // Token fora do vocabulário no meio do lote: nada fica pela metade.
        assert!(passo_lote(&m, &mut e, &[4, m.vocab + 3], 1, &embs).is_err());
        // Sem embedding PLE: a camada 1 falha depois de a camada 0 já ter rodado.
        assert!(passo_lote(&m, &mut e, &[4, 5], 1, &[None, None]).is_err());
        mesmo_estado(&copia, &e);
        // Aceitar mais do que o lote tem é erro.
        let (_, d) = passo_lote(&m, &mut e, &[4, 5], 1, &embs).expect("lote");
        assert!(aceitar(&m, &mut e, d, 3).is_err());
    }

    #[test]
    fn com_qsa_aceitar_corta_o_indice_e_continua_igual() {
        let mut m = modelo();
        com_qsa(&mut m);
        let ple = ple_emb_fixo();
        let prompt: Vec<usize> = (0..9).map(|i| (i * 7 + 3) % 60).collect();
        let lote = [40usize, 2, 9, 33, 12];
        let embs = vec![Some(ple.as_slice()); lote.len()];
        for n in [0usize, 2, 5] {
            let mut referencia = EstadoMotor::novo(&m);
            let mut testado = EstadoMotor::novo(&m);
            for (pos, &t) in prompt.iter().enumerate() {
                passo(&m, &mut referencia, t, pos, Some(&ple)).expect("passo");
                passo(&m, &mut testado, t, pos, Some(&ple)).expect("passo");
            }
            for (i, &t) in lote.iter().take(n).enumerate() {
                passo(&m, &mut referencia, t, prompt.len() + i, Some(&ple)).expect("passo");
            }
            let (_, d) = passo_lote(&m, &mut testado, &lote, prompt.len(), &embs).expect("lote");
            aceitar(&m, &mut testado, d, n).expect("aceitar");
            mesmo_estado(&referencia, &testado);
            for j in 0..4 {
                let pos = prompt.len() + n + j;
                let a = passo(&m, &mut referencia, 7 + j, pos, Some(&ple)).expect("passo");
                let b = passo(&m, &mut testado, 7 + j, pos, Some(&ple)).expect("passo");
                assert_eq!(bits(&a.logits), bits(&b.logits), "n = {n}, j = {j}");
            }
        }
    }
}
