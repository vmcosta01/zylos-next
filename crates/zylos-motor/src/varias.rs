//! Várias conversas numa passada só: uma palavra de cada, lidas juntas.
//!
//! As matrizes que todo token usa (projeções, PLE, saídas, especialistas e a
//! cabeça) passam de uma vez pelas palavras de todas as conversas, e os pesos
//! saem da RAM uma vez só. O que é de cada conversa (estado GDN, cache de
//! atenção, histórico PLE) continua separado. Com o zylos rodando vários
//! agentes ao mesmo tempo, é assim que o motor atende todos sem dividir a
//! velocidade por eles. O resultado é o mesmo, bit a bit, de escrever cada
//! conversa sozinha com [`crate::leitura::escrever`].

use crate::atencao;
use crate::cronometro::{medir, Parte};
use crate::fusao_ple;
use crate::gdn::{self, EntradaGdn};
use crate::hiperconexoes;
use crate::leitura::{self, FimDaLeitura};
use crate::passada::ErroPassada;
use crate::tronco::{EstadoMotor, MisturaMotor, ModeloMotor};

fn erro(esperado: usize, recebido: usize) -> ErroPassada {
    ErroPassada::Tamanho { esperado, recebido }
}

/// Item `idx` de cada estado, ou erro se algum não tiver.
fn de_cada<'a, T>(
    estados: &'a mut [&mut EstadoMotor],
    campo: impl Fn(&'a mut EstadoMotor) -> &'a mut [Option<T>],
    idx: usize,
) -> Result<Vec<&'a mut T>, ErroPassada> {
    estados
        .iter_mut()
        .map(|e| {
            campo(e)
                .get_mut(idx)
                .and_then(Option::as_mut)
                .ok_or(erro(1, 0))
        })
        .collect()
}

/// Escreve `tokens[i]` na posição `posicoes[i]` da conversa `estados[i]`, todas
/// numa passada. Devolve os logits e os fluxos finais de cada uma. Como em
/// `escrever`, um erro no meio deixa os estados pela metade.
pub fn escrever_varias(
    m: &ModeloMotor,
    estados: &mut [&mut EstadoMotor],
    tokens: &[usize],
    posicoes: &[usize],
    ple_embs: &[Option<&[f32]>],
    tarefas: usize,
) -> Result<Vec<FimDaLeitura>, ErroPassada> {
    let n = estados.len();
    if tokens.len() != n || posicoes.len() != n || ple_embs.len() != n {
        return Err(erro(
            n,
            tokens.len().min(posicoes.len()).min(ple_embs.len()),
        ));
    }
    if n == 0 {
        return Ok(Vec::new());
    }
    if n == 1 {
        let fim = leitura::escrever(m, estados[0], tokens[0], posicoes[0], ple_embs[0], tarefas)?;
        return Ok(vec![fim]);
    }
    let mut res = Vec::with_capacity(n);
    for &t in tokens {
        res.push(m.embedding(t)?.repeat(m.hc));
    }
    for (idx, camada) in m.camadas.iter().enumerate() {
        if let Some(p) = &camada.ple {
            let embs = ple_embs
                .iter()
                .map(|emb| emb.ok_or(erro(p.dim_chave, 0)))
                .collect::<Result<Vec<_>, _>>()?;
            let projetadas = fusao_ple::projetar(p, &embs, tarefas)?;
            let ples = de_cada(estados, |e| &mut e.ple, idx)?;
            for ((fluxos, projetada), estado) in res.iter_mut().zip(&projetadas).zip(ples) {
                fusao_ple::fundir_projetada(p, estado, projetada, fluxos)?;
            }
        }
        // Mistura de tokens: projeções juntas, estado de cada conversa.
        leitura::por_camada(&camada.hc_atencao, &mut res, tarefas, |xs| {
            match &camada.mistura {
                MisturaMotor::Gdn(p) => medir(Parte::Gdn, || {
                    let mut gdns = de_cada(estados, |e| &mut e.gdn, idx)?;
                    // A conversa cujo estado já mora na placa segue lá, sozinha:
                    // trazer para a RAM e levar de volta a cada troca entre uma
                    // conversa e várias custaria mais que a conta. As outras vão
                    // juntas na CPU.
                    let mut saidas: Vec<Option<Vec<f32>>> = vec![None; n];
                    if let Some(g) = crate::acelerador::gdn_na_placa(p) {
                        for (i, estado) in gdns.iter_mut().enumerate() {
                            if estado.na_placa() {
                                saidas[i] = estado.passo_na_placa(&g, xs[i])?;
                            }
                        }
                    }
                    let resto: Vec<usize> = (0..n).filter(|&i| saidas[i].is_none()).collect();
                    if !resto.is_empty() {
                        let xs_resto: Vec<&[f32]> = resto.iter().map(|&i| xs[i]).collect();
                        let qkv = p.w_qkv.matmat_com(&xs_resto, tarefas)?;
                        let z = p.w_z.matmat_com(&xs_resto, tarefas)?;
                        let a = p.w_a.matmat_com(&xs_resto, tarefas)?;
                        let b = p.w_b.matmat_com(&xs_resto, tarefas)?;
                        let mut normas = Vec::with_capacity(resto.len());
                        for ((((&i, qkv), z), a), b) in resto.iter().zip(qkv).zip(z).zip(a).zip(b) {
                            let entrada = [EntradaGdn { qkv, z, a, b }];
                            normas.extend(gdn::recorrer_lote(p, gdns[i], &entrada, tarefas)?);
                        }
                        let refs: Vec<&[f32]> = normas.iter().map(Vec::as_slice).collect();
                        for (&i, y) in resto.iter().zip(p.w_out.matmat_com(&refs, tarefas)?) {
                            saidas[i] = Some(y);
                        }
                    }
                    Ok(saidas.into_iter().flatten().collect())
                }),
                MisturaMotor::Atencao(p) => medir(Parte::Atencao, || {
                    let mut caches = de_cada(estados, |e| &mut e.kv, idx)?;
                    atencao::passo_varias(p, &mut caches, xs, posicoes, tarefas)
                }),
            }
        })?;
        leitura::por_camada(&camada.hc_ffn, &mut res, tarefas, |xs| {
            medir(Parte::Moe, || camada.moe.aplicar_lote_com(xs, tarefas))
        })?;
    }
    let logits = medir(Parte::Cabeca, || {
        let curs = res
            .iter()
            .map(|h| hiperconexoes::misturar_entrada_com(&m.hc_saida, h, tarefas))
            .collect::<Result<Vec<_>, _>>()?;
        let refs: Vec<&[f32]> = curs.iter().map(|(cur, _)| cur.as_slice()).collect();
        m.lm_head.matmat_com(&refs, tarefas)
    })?;
    Ok(logits
        .into_iter()
        .zip(res)
        .map(|(logits, h_nextn)| FimDaLeitura { logits, h_nextn })
        .collect())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tronco::testes::{com_qsa, do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};

    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    #[test]
    fn varias_conversas_juntas_dao_o_mesmo_que_cada_uma_sozinha() {
        for qsa in [false, true] {
            let mut g = miniatura_teste();
            quantizar(&mut g);
            let mut m = do_gabarito(&g);
            if qsa {
                com_qsa(&mut m);
            }
            let ple = ple_emb_fixo();
            // Três conversas, com começos de tamanhos diferentes.
            let comecos: [&[usize]; 3] = [&[3, 17, 5], &[9], &[1, 2, 3, 4, 50, 6]];
            let mut sozinhas: Vec<EstadoMotor> = Vec::new();
            let mut juntas: Vec<EstadoMotor> = Vec::new();
            for c in comecos {
                let mut e = EstadoMotor::novo(&m);
                for (pos, &t) in c.iter().enumerate() {
                    leitura::escrever(&m, &mut e, t, pos, Some(&ple), 2).unwrap();
                }
                juntas.push(e.clone());
                sozinhas.push(e);
            }
            let mut posicoes: Vec<usize> = comecos.iter().map(|c| c.len()).collect();
            for passo in 0..6 {
                let tokens: Vec<usize> = (0..3).map(|i| (passo * 31 + i * 7 + 2) % 60).collect();
                let esperado: Vec<FimDaLeitura> = sozinhas
                    .iter_mut()
                    .zip(&tokens)
                    .zip(&posicoes)
                    .map(|((e, &t), &p)| leitura::escrever(&m, e, t, p, Some(&ple), 2).unwrap())
                    .collect();
                let mut refs: Vec<&mut EstadoMotor> = juntas.iter_mut().collect();
                let embs = vec![Some(ple.as_slice()); 3];
                let obtido = escrever_varias(&m, &mut refs, &tokens, &posicoes, &embs, 2).unwrap();
                for (i, (a, b)) in esperado.iter().zip(&obtido).enumerate() {
                    assert_eq!(
                        bits(&a.logits),
                        bits(&b.logits),
                        "qsa {qsa}, passo {passo}, conversa {i}"
                    );
                    assert_eq!(bits(&a.h_nextn), bits(&b.h_nextn));
                }
                for p in &mut posicoes {
                    *p += 1;
                }
            }
        }
    }
}
