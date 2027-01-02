//! Passada em lote: vários tokens seguidos da mesma conversa numa passada só (68.8).
//!
//! Serve para conferir um rascunho de várias palavras de uma vez. Cada camada recebe
//! todos os tokens do lote antes da próxima, então as matrizes grandes (projeções do
//! GDN, especialistas do MoE e a cabeça) são lidas uma vez para o lote inteiro
//! e não uma vez por token, como na leitura em blocos ([`crate::leitura`]), com quem divide
//! as contas de cada camada.
//!
//! O resultado de cada token é idêntico, bit a bit, ao de chamar `tronco::passo` token
//! a token. A passada devolve um [`Desfazer`]: com ele, [`aceitar`] deixa o estado
//! como se só os `n` primeiros tokens tivessem passado. O GDN volta à cópia do começo
//! do lote e refaz a recorrência só dos aceitos, a partir das entradas guardadas, sem
//! ler os pesos de novo. Com a camada na placa, o lote segue o mesmo caminho da escrita
//! comum (108.2): a cópia do começo fica lá, e os aceitos passam de novo por ela. A
//! atenção corta o cache KV (e o índice do QSA), e o PLE volta
//! ao histórico guardado depois do último aceito. A ideia é a mesma do
//! `commit_verify_state_body` do qwen4_fast (Apache-2.0), escrita do zero.

use crate::acelerador::{placa_em_uso, EntradaMisturada};
use crate::atencao;
use crate::fusao_ple;
use crate::gdn::{self, EntradaGdn, EstadoGdnMotor};
use crate::hiperconexoes;
use crate::leitura::{
    atencao_na_placa, com_entrada, do_estado, gdn_em_bloco, misturar, pecas_na_placa, por_camada,
    PecasGdn,
};
use crate::passada::ErroPassada;
use crate::tronco::{EstadoMotor, MisturaMotor, ModeloMotor, SaidaMotor};

/// Como voltar o GDN de uma camada ao começo do lote.
enum Antes {
    SemGdn,
    /// O estado de antes do lote e a entrada de cada token.
    Ram(EstadoGdnMotor, Vec<EntradaGdn>),
    /// A cópia do estado ficou na placa; os fluxos que cada token trouxe à camada.
    Placa(PecasGdn, Vec<Vec<f32>>),
}

/// O que é preciso para voltar o estado a "só os `n` primeiros tokens do lote".
pub struct Desfazer {
    /// Posição do primeiro token do lote.
    posicao0: usize,
    /// Quantos tokens o lote tinha.
    tokens: usize,
    /// O GDN de cada camada.
    gdn: Vec<Antes>,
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
    e: &mut EstadoMotor,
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
    let mut gdn = Vec::with_capacity(n);
    for (camada, estado) in m.camadas.iter().zip(&mut e.gdn) {
        gdn.push(match (&camada.mistura, estado) {
            (MisturaMotor::Gdn(p), Some(estado)) => match pecas_na_placa(camada, p) {
                Some(pecas) if estado.marcar_na_placa(&pecas.0)? => Antes::Placa(pecas, Vec::new()),
                _ => Antes::Ram(estado.clone(), Vec::new()),
            },
            _ => Antes::SemGdn,
        });
    }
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
        gdn,
        ple,
    })
}

/// Fluxos iniciais de um token: o embedding replicado nos `hc` fluxos.
fn fluxos_iniciais(m: &ModeloMotor, token: usize) -> Result<Vec<f32>, ErroPassada> {
    let dim = m.dim;
    let emb = m.embedding(token)?;
    let emb = emb.as_slice();
    let mut res = vec![0.0f32; m.hc * dim];
    for s in 0..m.hc {
        res[s * dim..(s + 1) * dim].copy_from_slice(emb);
    }
    Ok(res)
}

/// A meia camada GDN de todas as palavras na placa, como na escrita comum. Vazio: a placa
/// não fez nada, e a camada passa a ser desfeita pela RAM.
fn gdn_do_lote(
    estado: &mut EstadoGdnMotor,
    antes: &mut Antes,
    res: &mut [Vec<f32>],
) -> Result<Vec<EntradaMisturada>, ErroPassada> {
    let Antes::Placa((g, hc_a, hc_f), fluxos) = antes else {
        return Ok(Vec::new());
    };
    if placa_em_uso() {
        *fluxos = res.to_vec();
        if let Some(prontas) = estado.meia_camada_varias(g, &**hc_a, &**hc_f, res)? {
            return Ok(prontas);
        }
    }
    *antes = Antes::Ram(estado.clone(), Vec::new());
    Ok(Vec::new())
}

/// Corpo da passada; em erro, quem chama desfaz o lote inteiro.
fn rodar(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    tarefas: usize,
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
        // Fusão PLE: projeção dividida, e o resto em ordem (carrega o histórico).
        if let Some(p) = &camada.ple {
            let estado = do_estado(&mut e.ple, idx)?;
            let embs = ple_embs
                .iter()
                .map(|emb| {
                    emb.ok_or(ErroPassada::Tamanho {
                        esperado: p.dim_chave,
                        recebido: 0,
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let projetadas = fusao_ple::projetar(p, &embs, tarefas)?;
            for (fluxos, projetada) in res.iter_mut().zip(&projetadas) {
                fusao_ple::fundir_projetada(p, estado, projetada, fluxos)?;
                d.ple[idx].push(estado.historico.clone());
            }
        }
        // As entradas dos especialistas das palavras cuja meia camada a placa fez.
        let mut prontas = match &camada.mistura {
            MisturaMotor::Gdn(_) => {
                gdn_do_lote(do_estado(&mut e.gdn, idx)?, &mut d.gdn[idx], &mut res)?
            }
            MisturaMotor::Atencao(p) => {
                let cache = do_estado(&mut e.kv, idx)?;
                let mut prontas = Vec::with_capacity(k);
                for (t, fluxos) in res.iter_mut().enumerate() {
                    match atencao_na_placa(camada, p, cache, fluxos, posicao0 + t)? {
                        Some(entrada) => prontas.push(entrada),
                        None => break,
                    }
                }
                prontas
            }
        };
        // Sem a placa, ou se ela parou no meio, o resto é feito na CPU.
        let feitas = prontas.len();
        if feitas < k {
            let resto = &mut res[feitas..];
            por_camada(&camada.hc_atencao, resto, tarefas, |xs| {
                match &camada.mistura {
                    MisturaMotor::Gdn(p) => {
                        let estado = do_estado(&mut e.gdn, idx)?;
                        let (saidas, feitas) = gdn_em_bloco(p, estado, xs, tarefas)?;
                        if let Antes::Ram(_, entradas) = &mut d.gdn[idx] {
                            *entradas = feitas;
                        }
                        Ok(saidas)
                    }
                    MisturaMotor::Atencao(p) => {
                        let cache = do_estado(&mut e.kv, idx)?;
                        atencao::passo_lote(p, cache, xs, posicao0 + feitas, tarefas)
                    }
                }
            })?;
            prontas.extend(misturar(&camada.hc_ffn, resto, tarefas)?);
        }
        for (marcas, fluxos) in marcas.iter_mut().zip(&res) {
            marcas.push(fluxos.clone());
        }
        com_entrada(&camada.hc_ffn, &mut res, prontas, |xs| {
            // Pede já a leitura dos especialistas prováveis da próxima camada.
            if let Some(proxima) = m.camadas.get(idx + 1) {
                for x in xs {
                    proxima.moe.adiantar(x, tarefas)?;
                }
            }
            camada.moe.aplicar_lote_com(xs, tarefas)
        })?;
        for (marcas, fluxos) in marcas.iter_mut().zip(&res) {
            marcas.push(fluxos.clone());
        }
    }
    // Cabeça final: a matriz grande é lida uma vez para o lote.
    let mut curs = Vec::with_capacity(k);
    for (t, fluxos) in res.iter().enumerate() {
        let (cur, _inject) = hiperconexoes::misturar_entrada_com(&m.hc_saida, fluxos, tarefas)?;
        marcas[t].push(cur.clone());
        curs.push(cur);
    }
    let refs: Vec<&[f32]> = curs.iter().map(Vec::as_slice).collect();
    let logits = m.lm_head.matmat_com(&refs, tarefas)?;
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
    passo_lote_com(m, e, tokens, posicao0, ple_embs, 1)
}

/// [`passo_lote`] com até `tarefas` linhas de execução e o mesmo resultado, bit a bit.
pub fn passo_lote_com(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    tarefas: usize,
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
    match rodar(m, e, tokens, posicao0, ple_embs, tarefas, &mut d) {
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
    for antes in &d.gdn {
        let feitos = match antes {
            Antes::SemGdn => continue,
            Antes::Ram(_, entradas) => entradas.len(),
            Antes::Placa(_, fluxos) => fluxos.len(),
        };
        if feitos < n {
            return Err(ErroPassada::Tamanho {
                esperado: n,
                recebido: feitos,
            });
        }
    }
    let Desfazer {
        posicao0, gdn, ple, ..
    } = d;
    for (idx, (camada, antes)) in m.camadas.iter().zip(gdn).enumerate() {
        match (&camada.mistura, antes) {
            (MisturaMotor::Gdn(p), Antes::Ram(mut estado, entradas)) => {
                for ent in entradas.iter().take(n) {
                    gdn::recorrer(p, &mut estado, ent)?;
                }
                if let Some(alvo) = e.gdn.get_mut(idx) {
                    *alvo = Some(estado);
                }
            }
            (_, Antes::Placa((g, hc_a, hc_f), mut fluxos)) => {
                let estado = do_estado(&mut e.gdn, idx)?;
                estado.voltar_na_placa()?;
                // As mesmas contas do lote, só dos aceitos; as saídas já foram usadas.
                fluxos.truncate(n);
                if n > 0 {
                    estado
                        .meia_camada_varias(&g, &*hc_a, &*hc_f, &mut fluxos)?
                        .ok_or_else(|| {
                            ErroPassada::Placa("a placa não refez o rascunho aceito".into())
                        })?;
                }
            }
            _ => {}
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
    use crate::acelerador::{
        self, ErroPlaca, GdnNaPlaca, HcNaPlaca, MatrizNaPlaca, Meio, PartesGdn, PartesHc, Placa,
        Plano,
    };
    use crate::blocos::{MatrizBlocos, TipoBloco};
    use crate::gdn::{LayoutGdn, PesosGdnMotor};
    use crate::hiperconexoes::PesosHcMotor;
    use crate::linear::Linear;
    use crate::tronco::testes::{com_qsa, do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};
    use crate::tronco::{passo, EstadoMotor};
    use std::sync::{Arc, Mutex};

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
                    assert_eq!(bits(&x.chaves()), bits(&y.chaves()));
                    assert_eq!(bits(&x.valores()), bits(&y.valores()));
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
        let (saidas, d) =
            passo_lote_com(&m, &mut varios, &lote, prompt.len(), &embs, 3).expect("lote");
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

    /// Placa de mentira que faz as contas pelos pesos abertos, em outra ordem: os
    /// resultados não saem iguais, bit a bit, aos da CPU, como na placa de verdade.
    struct PlacaFalsa;
    struct MatrizFalsa(MatrizBlocos);
    struct HcFalsa(PesosHcMotor);
    struct GdnFalsa {
        p: PesosGdnMotor,
        estado: Mutex<(u64, EstadoGdnMotor)>,
        marca: Mutex<Option<EstadoGdnMotor>>,
    }

    fn aberta(m: &Arc<dyn MatrizNaPlaca>) -> Linear {
        let MatrizFalsa(m) = m.como_any().unwrap().downcast_ref().unwrap();
        Linear::F32 {
            pesos: m.desquantizada().unwrap(),
            linhas: m.linhas(),
            colunas: m.colunas(),
        }
    }

    impl Placa for PlacaFalsa {
        fn nome(&self) -> String {
            "falsa".into()
        }
        fn memoria(&self) -> Result<(usize, usize), ErroPlaca> {
            Ok((1 << 30, 1 << 30))
        }
        fn suporta(&self, _: TipoBloco) -> bool {
            true
        }
        fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca> {
            Ok(Arc::new(MatrizFalsa(m.clone())))
        }
        fn subir_gdn(&self, p: &PartesGdn<'_>) -> Result<Arc<dyn GdnNaPlaca>, ErroPlaca> {
            let [w_qkv, w_z, w_a, w_b, w_out] = p.projecoes.each_ref().map(aberta);
            let canais = 2 * p.hk * p.dk + p.hv * p.dv;
            Ok(Arc::new(GdnFalsa {
                p: PesosGdnMotor {
                    dim: p.dim,
                    hk: p.hk,
                    hv: p.hv,
                    dk: p.dk,
                    dv: p.dv,
                    layout: if p.layout_gguf {
                        LayoutGdn::Gguf
                    } else {
                        LayoutGdn::Safetensors
                    },
                    w_qkv,
                    w_z,
                    w_a,
                    w_b,
                    conv: p.conv.to_vec(),
                    a_log: p.a_log.to_vec(),
                    dt_bias: p.dt_bias.to_vec(),
                    w_norm: p.w_norm.to_vec(),
                    w_out,
                    eps: p.eps,
                },
                estado: Mutex::new((0, EstadoGdnMotor::novo(canais, p.hv, p.dk, p.dv))),
                marca: Mutex::new(None),
            }))
        }
        fn subir_hc(&self, p: &PartesHc<'_>) -> Result<Arc<dyn HcNaPlaca>, ErroPlaca> {
            let [down, up] = p.projecoes.each_ref().map(aberta);
            Ok(Arc::new(HcFalsa(PesosHcMotor {
                norm: p.norm.to_vec(),
                down,
                up,
                hc: p.hc,
                dim: p.dim,
                posto: p.posto,
                eps: p.eps,
            })))
        }
    }

    impl MatrizNaPlaca for MatrizFalsa {
        fn linhas(&self) -> usize {
            self.0.linhas()
        }
        fn colunas(&self) -> usize {
            self.0.colunas()
        }
        fn bytes(&self) -> usize {
            self.0.bytes()
        }
        fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
            let pesos = self.0.desquantizada().unwrap();
            let linha = |l: &[f32]| l.iter().zip(x).rev().map(|(w, v)| w * v).sum();
            Ok(pesos.chunks_exact(x.len()).map(linha).collect())
        }
        fn como_any(&self) -> Option<&dyn std::any::Any> {
            Some(self)
        }
    }

    impl HcNaPlaca for HcFalsa {
        fn bytes(&self) -> usize {
            0
        }
        fn misturar(&self, fluxos: &[f32]) -> Result<EntradaMisturada, ErroPlaca> {
            Ok(hiperconexoes::misturar_entrada_com(&self.0, fluxos, 1).unwrap())
        }
        fn meia_camada_com(
            &self,
            hc_f: &dyn HcNaPlaca,
            entrada: &[Arc<dyn MatrizNaPlaca>],
            saida: &dyn MatrizNaPlaca,
            fluxos: &mut [f32],
            meio: &mut Meio<'_>,
        ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
            let (cur, inject) = self.misturar(fluxos)?;
            let feitas: Vec<_> = entrada.iter().map(|m| m.matvec(&cur).unwrap()).collect();
            let y = saida.matvec(&meio(&cur, &feitas).unwrap())?;
            hiperconexoes::combinar_saida(fluxos, &y, &inject, self.0.hc, self.0.dim).unwrap();
            hc_f.misturar(fluxos).map(Some)
        }
    }

    impl GdnNaPlaca for GdnFalsa {
        fn bytes(&self) -> usize {
            0
        }
        fn carregar(&self, dono: u64, historico: &[f32], s: &[f32]) -> Result<bool, ErroPlaca> {
            let mut atual = self.estado.lock().unwrap();
            if atual.0 != 0 {
                return Ok(false);
            }
            let canais = historico.len() / 3;
            let (hv, dk, dv) = (self.p.hv, self.p.dk, self.p.dv);
            let (historico, s) = (historico.to_vec(), s.to_vec());
            let estado = EstadoGdnMotor::de_partes(historico, s, canais, hv, dk, dv).unwrap();
            *atual = (dono, estado);
            Ok(true)
        }
        fn descarregar(
            &self,
            dono: u64,
            historico: &mut [f32],
            s: &mut [f32],
        ) -> Result<(), ErroPlaca> {
            self.copiar(dono, historico, s)?;
            self.soltar(dono);
            Ok(())
        }
        fn passo(&self, dono: u64, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
            let mut atual = self.estado.lock().unwrap();
            assert_eq!(atual.0, dono);
            Ok(gdn::passo(&self.p, &mut atual.1, x).unwrap())
        }
        fn copiar(&self, dono: u64, historico: &mut [f32], s: &mut [f32]) -> Result<(), ErroPlaca> {
            let atual = self.estado.lock().unwrap();
            assert_eq!(atual.0, dono);
            historico.copy_from_slice(atual.1.conv());
            s.copy_from_slice(atual.1.s());
            Ok(())
        }
        fn soltar(&self, _: u64) {
            self.estado.lock().unwrap().0 = 0;
        }
        fn meia_camada(
            &self,
            dono: u64,
            hc_a: &dyn HcNaPlaca,
            hc_f: &dyn HcNaPlaca,
            fluxos: &mut [f32],
        ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
            let (cur, inject) = hc_a.misturar(fluxos)?;
            let y = self.passo(dono, &cur)?;
            let hc = fluxos.len() / y.len();
            hiperconexoes::combinar_saida(fluxos, &y, &inject, hc, y.len()).unwrap();
            hc_f.misturar(fluxos).map(Some)
        }
        fn marcar(&self, _: u64) -> Result<bool, ErroPlaca> {
            *self.marca.lock().unwrap() = Some(self.estado.lock().unwrap().1.clone());
            Ok(true)
        }
        fn voltar(&self, _: u64) -> Result<(), ErroPlaca> {
            self.estado.lock().unwrap().1 = self.marca.lock().unwrap().clone().unwrap();
            Ok(())
        }
    }

    /// A mesma matriz no formato do arquivo, que é o que vai para a placa.
    fn em_blocos(l: &mut Linear, colunas: usize) {
        let unidade = |c: usize| (0..colunas).map(|i| f32::from(i == c)).collect::<Vec<_>>();
        let por_coluna: Vec<_> = (0..colunas)
            .map(|c| l.matvec(&unidade(c)).unwrap())
            .collect();
        let linhas = por_coluna[0].len();
        let pesos = (0..linhas).flat_map(|i| por_coluna.iter().map(move |c| c[i]));
        let bytes: Vec<u8> = pesos.flat_map(f32::to_le_bytes).collect();
        *l = Linear::Blocos(MatrizBlocos::nova(TipoBloco::F32, linhas, colunas, bytes).unwrap());
    }

    /// Com as camadas na placa, o rascunho conferido dá o mesmo que a escrita comum, bit a
    /// bit, e o estado não desce para a RAM (108.2).
    #[test]
    fn na_placa_o_lote_e_igual_a_escrita_comum() {
        let mut m = modelo();
        com_qsa(&mut m);
        for c in &mut m.camadas {
            for hc in [&mut c.hc_atencao, &mut c.hc_ffn] {
                em_blocos(&mut hc.down, hc.hc * hc.dim);
                em_blocos(&mut hc.up, hc.posto);
            }
            match &mut c.mistura {
                MisturaMotor::Gdn(p) => {
                    for w in [&mut p.w_qkv, &mut p.w_z, &mut p.w_a, &mut p.w_b] {
                        em_blocos(w, p.dim);
                    }
                    em_blocos(&mut p.w_out, p.hv * p.dv);
                }
                MisturaMotor::Atencao(p) => {
                    for w in [&mut p.w_q, &mut p.w_k, &mut p.w_v] {
                        em_blocos(w, m.dim);
                    }
                    em_blocos(&mut p.w_o, p.cabecas_q * p.dim_cabeca);
                }
            }
        }
        let ple = ple_emb_fixo();
        let prompt = [3usize, 17, 5];
        let lote = [40usize, 2, 9, 33];
        let embs = vec![Some(ple.as_slice()); lote.len()];
        let escrever = |e: &mut EstadoMotor, t: usize, pos: usize| {
            let fim = crate::leitura::escrever(&m, e, t, pos, Some(&ple), 8).unwrap();
            (bits(&fim.logits), bits(&fim.h_nextn))
        };
        // Cada camada da placa guarda uma conversa só: a de referência acaba antes.
        let referencia = |n: usize| {
            let mut e = EstadoMotor::novo(&m);
            let todos = prompt.iter().chain(&lote[..n]).enumerate();
            let saidas: Vec<_> = todos.map(|(pos, &t)| escrever(&mut e, t, pos)).collect();
            (saidas, e.clone())
        };
        let na_cpu = referencia(lote.len()).0;
        let plano = Plano {
            minimo_bytes: 0,
            ..Plano::default()
        };
        acelerador::instalar(Arc::new(PlacaFalsa), plano).unwrap();
        for c in &m.camadas {
            assert!(acelerador::oferecer_hc(&c.hc_atencao) && acelerador::oferecer_hc(&c.hc_ffn));
            match &c.mistura {
                MisturaMotor::Gdn(p) => assert!(acelerador::oferecer_gdn(p)),
                MisturaMotor::Atencao(p) => {
                    for w in [&p.w_q, &p.w_k, &p.w_v, &p.w_o] {
                        let Linear::Blocos(w) = w else { panic!() };
                        assert!(acelerador::oferecer(w));
                    }
                }
            }
        }
        for n in 0..=lote.len() {
            let (esperadas, estado) = referencia(n);
            let (todas, _) = referencia(lote.len());
            assert_ne!(todas, na_cpu, "a placa não foi usada");
            let mut e = EstadoMotor::novo(&m);
            for (pos, &t) in prompt.iter().enumerate() {
                assert_eq!(escrever(&mut e, t, pos), esperadas[pos]);
            }
            let (saidas, d) = passo_lote_com(&m, &mut e, &lote, prompt.len(), &embs, 8).unwrap();
            for (s, esperada) in saidas.iter().zip(&todas[prompt.len()..]) {
                assert_eq!((bits(&s.logits), bits(&s.h_nextn)), *esperada);
            }
            // O vigia pode pausar a placa com o rascunho aberto.
            acelerador::pausar_placa();
            let aceito = aceitar(&m, &mut e, d, n);
            acelerador::retomar_placa();
            aceito.unwrap();
            assert!(e.gdn.iter().flatten().all(EstadoGdnMotor::na_placa));
            mesmo_estado(&estado, &e.clone());
        }
        acelerador::desinstalar();
    }
}
