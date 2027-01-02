//! Leitura de textos longos em blocos (81.7).
//!
//! `tronco::passo` lê um texto palavra a palavra: cada especialista é buscado de novo a
//! cada palavra que o escolhe, e a cabeça calcula os logits de todas, embora só os da
//! última sirvam para começar a responder. Aqui cada camada recebe um bloco inteiro: as
//! palavras são agrupadas pelo especialista que pedem, cada especialista é lido uma vez
//! por bloco, e os logits só saem no fim.
//!
//! O trabalho que não depende da palavra anterior (projeções, consultas da atenção e
//! especialistas) se divide entre os núcleos por palavra, e a recorrência do GDN, por
//! cabeça. A fusão PLE segue em ordem, porque carrega estado. O resultado é idêntico, bit a bit, ao de
//! `tronco::passo` palavra a palavra, com qualquer tamanho de bloco e de tarefas.
//!
//! Para conferir rascunhos, em que o lote pode ser desfeito, veja `lote`.

use std::sync::Arc;
use std::time::Instant;

use crate::acelerador::{gdn_na_placa, hc_na_placa, EntradaMisturada, GdnNaPlaca, HcNaPlaca};
use crate::atencao;
use crate::cronometro::{self, Parte};
use crate::fusao_ple;
use crate::gdn::{self, EntradaGdn, EstadoGdnMotor, PesosGdnMotor};
use crate::hiperconexoes;
use crate::linear::Linear;
use crate::paralelo;
use crate::passada::ErroPassada;
use crate::tronco::{EstadoMotor, MisturaMotor, ModeloMotor};

/// Palavras por bloco, por padrão.
pub const BLOCO_PADRAO: usize = 256;

/// Como ler: tamanho do bloco e quantas linhas de execução usar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opcoes {
    /// Palavras por bloco.
    pub bloco: usize,
    /// Linhas de execução para o trabalho que se divide.
    pub tarefas: usize,
}

impl Default for Opcoes {
    fn default() -> Self {
        Self {
            bloco: BLOCO_PADRAO,
            tarefas: paralelo::tarefas_da_maquina(),
        }
    }
}

/// O que sai da última palavra lida.
#[derive(Clone, Debug)]
pub struct FimDaLeitura {
    /// Logits da última palavra.
    pub logits: Vec<f32>,
    /// Fluxos da última palavra antes da cabeça (a entrada do rascunho MTP).
    pub h_nextn: Vec<f32>,
}

fn erro(esperado: usize, recebido: usize) -> ErroPassada {
    ErroPassada::Tamanho { esperado, recebido }
}

/// Lê `tokens` (a partir da posição `posicao0`) em blocos e devolve o fim da leitura.
///
/// `ple_embs[t]` é o embedding PLE do token `t`, como em `tronco::passo`. Em erro, o
/// estado volta ao de antes da chamada.
pub fn ler(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    opcoes: Opcoes,
) -> Result<FimDaLeitura, ErroPassada> {
    if tokens.is_empty() || opcoes.bloco == 0 {
        return Err(erro(1, 0));
    }
    if ple_embs.len() != tokens.len() {
        return Err(erro(tokens.len(), ple_embs.len()));
    }
    for cache in e.kv.iter().flatten() {
        if cache.posicoes() != posicao0 {
            return Err(erro(posicao0, cache.posicoes()));
        }
    }
    let antes = e.clone();
    let lido = ler_blocos(m, e, tokens, posicao0, ple_embs, opcoes);
    if lido.is_err() {
        *e = antes;
    }
    lido
}

/// Passa uma palavra só, dividindo as contas grandes entre `tarefas` linhas de execução.
///
/// O resultado é idêntico, bit a bit, ao de `tronco::passo`. Como nele, um erro no meio
/// deixa o estado pela metade: copiar o estado a cada palavra custaria caro.
pub fn escrever(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    token: usize,
    posicao: usize,
    ple_emb: Option<&[f32]>,
    tarefas: usize,
) -> Result<FimDaLeitura, ErroPassada> {
    let opcoes = Opcoes { bloco: 1, tarefas };
    ler_blocos(m, e, &[token], posicao, &[ple_emb], opcoes)
}

fn ler_blocos(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    opcoes: Opcoes,
) -> Result<FimDaLeitura, ErroPassada> {
    let mut h_nextn = Vec::new();
    let mut posicao = posicao0;
    for (bloco, embs) in tokens
        .chunks(opcoes.bloco)
        .zip(ple_embs.chunks(opcoes.bloco))
    {
        h_nextn = ler_bloco(m, e, bloco, posicao, embs, opcoes.tarefas)?
            .pop()
            .ok_or(erro(1, 0))?;
        posicao += bloco.len();
    }
    let cabeca = Instant::now();
    let (cur, _) = hiperconexoes::misturar_entrada_com(&m.hc_saida, &h_nextn, opcoes.tarefas)?;
    let logits = m.lm_head.matmat_com(&[&cur], opcoes.tarefas)?;
    cronometro::somar(Parte::Cabeca, cronometro::nanos_desde(cabeca));
    let logits = logits.into_iter().next().ok_or(erro(1, 0))?;
    Ok(FimDaLeitura { logits, h_nextn })
}

// peça solta: só a medição de qualidade (exemplo medir_formatos) precisa de todas as palavras
/// Lê `tokens` num bloco só e devolve os logits de cada palavra, e não só da última.
///
/// Em erro, o estado fica pela metade.
pub fn logits_de_cada(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    if ple_embs.len() != tokens.len() {
        return Err(erro(tokens.len(), ple_embs.len()));
    }
    let mut entradas = Vec::with_capacity(tokens.len());
    for fluxos in ler_bloco(m, e, tokens, posicao0, ple_embs, tarefas)? {
        entradas.push(hiperconexoes::misturar_entrada_com(&m.hc_saida, &fluxos, tarefas)?.0);
    }
    let entradas: Vec<&[f32]> = entradas.iter().map(Vec::as_slice).collect();
    m.lm_head.matmat_com(&entradas, tarefas)
}

/// Passa um bloco por todas as camadas e devolve os fluxos de cada palavra.
fn ler_bloco(
    m: &ModeloMotor,
    e: &mut EstadoMotor,
    tokens: &[usize],
    posicao0: usize,
    ple_embs: &[Option<&[f32]>],
    tarefas: usize,
) -> Result<Vec<Vec<f32>>, ErroPassada> {
    let mut res = Vec::with_capacity(tokens.len());
    for &t in tokens {
        res.push(m.embedding(t)?.repeat(m.hc));
    }
    for (idx, camada) in m.camadas.iter().enumerate() {
        if let Some(p) = &camada.ple {
            let _medida = Medida::de(Parte::Ple);
            let estado = do_estado(&mut e.ple, idx)?;
            let embs = ple_embs
                .iter()
                .map(|emb| emb.ok_or(erro(p.dim_chave, 0)))
                .collect::<Result<Vec<_>, _>>()?;
            let projetadas = fusao_ple::projetar(p, &embs, tarefas)?;
            for (fluxos, projetada) in res.iter_mut().zip(&projetadas) {
                fusao_ple::fundir_projetada(p, estado, projetada, fluxos)?;
            }
        }
        let moe = |xs: &[&[f32]]| {
            // Na escrita, adivinha os especialistas da próxima camada e já pede a leitura
            // deles, como em `tronco::passo`. Num bloco seriam quase todos.
            if let ([x], Some(proxima)) = (xs, m.camadas.get(idx + 1)) {
                proxima.moe.adiantar(x, tarefas)?;
            }
            cronometro::medir(Parte::Moe, || camada.moe.aplicar_lote_com(xs, tarefas))
        };
        // Uma palavra com a camada na placa: as duas misturas e o GDN numa ida
        // e volta só (a atenção em duas, com o cache na CPU); na CPU ficam os
        // especialistas.
        let pronta = match (&mut res[..], &camada.mistura) {
            ([fluxos], MisturaMotor::Gdn(p)) => cronometro::medir(Parte::Gdn, || {
                meia_camada_na_placa(camada, p, do_estado(&mut e.gdn, idx)?, fluxos)
            })?,
            ([fluxos], MisturaMotor::Atencao(p)) => cronometro::medir(Parte::Atencao, || {
                atencao_na_placa(camada, p, do_estado(&mut e.kv, idx)?, fluxos, posicao0)
            })?,
            _ => None,
        };
        if let Some(entrada) = pronta {
            com_entrada(&camada.hc_ffn, &mut res, vec![entrada], moe)?;
            continue;
        }
        por_camada(&camada.hc_atencao, &mut res, tarefas, |xs| {
            match &camada.mistura {
                MisturaMotor::Gdn(p) => cronometro::medir(Parte::Gdn, || {
                    let estado = do_estado(&mut e.gdn, idx)?;
                    // Uma palavra, com a camada na placa: o estado mora lá.
                    if let ([x], Some(g)) = (xs, crate::acelerador::gdn_na_placa(p)) {
                        if let Some(y) = estado.passo_na_placa(&g, x)? {
                            return Ok(vec![y]);
                        }
                    }
                    Ok(gdn_em_bloco(p, estado, xs, tarefas)?.0)
                }),
                MisturaMotor::Atencao(p) => cronometro::medir(Parte::Atencao, || {
                    atencao::passo_lote(p, do_estado(&mut e.kv, idx)?, xs, posicao0, tarefas)
                }),
            }
        })?;
        por_camada(&camada.hc_ffn, &mut res, tarefas, moe)?;
    }
    Ok(res)
}

/// As peças de uma camada GDN que juntas fazem a meia camada na placa: o GDN, a mistura
/// da atenção e a dos especialistas. `None` se falta alguma lá.
pub(crate) type PecasGdn = (Arc<dyn GdnNaPlaca>, Arc<dyn HcNaPlaca>, Arc<dyn HcNaPlaca>);
pub(crate) fn pecas_na_placa(
    camada: &crate::tronco::CamadaMotor,
    p: &PesosGdnMotor,
) -> Option<PecasGdn> {
    Some((
        gdn_na_placa(p)?,
        hc_na_placa(&camada.hc_atencao)?,
        hc_na_placa(&camada.hc_ffn)?,
    ))
}

/// A mistura da atenção, o GDN e a mistura dos especialistas da `camada`
/// numa ida e volta à placa, quando as três peças estão lá. `None`: faça
/// peça por peça (os `fluxos` não mudaram).
fn meia_camada_na_placa(
    camada: &crate::tronco::CamadaMotor,
    p: &PesosGdnMotor,
    estado: &mut EstadoGdnMotor,
    fluxos: &mut [f32],
) -> Result<Option<EntradaMisturada>, ErroPassada> {
    let Some((g, hc_a, hc_f)) = pecas_na_placa(camada, p) else {
        return Ok(None);
    };
    estado.meia_camada_na_placa(&g, &*hc_a, &*hc_f, fluxos)
}

/// Uma palavra da atenção com as duas misturas na placa, quando as peças estão lá (veja
/// [`atencao::passo_na_placa`]).
pub(crate) fn atencao_na_placa(
    camada: &crate::tronco::CamadaMotor,
    p: &atencao::PesosAtencaoMotor,
    cache: &mut atencao::CacheKvMotor,
    fluxos: &mut [f32],
    posicao: usize,
) -> Result<Option<EntradaMisturada>, ErroPassada> {
    let (Some(hc_a), Some(hc_f)) = (hc_na_placa(&camada.hc_atencao), hc_na_placa(&camada.hc_ffn))
    else {
        return Ok(None);
    };
    atencao::passo_na_placa(p, cache, &*hc_a, &*hc_f, fluxos, posicao)
}

/// Estado da camada `idx`, ou erro se o estado não é deste modelo.
pub(crate) fn do_estado<T>(estados: &mut [Option<T>], idx: usize) -> Result<&mut T, ErroPassada> {
    estados
        .get_mut(idx)
        .and_then(Option::as_mut)
        .ok_or(erro(1, 0))
}

/// Mistura os fluxos de cada palavra, aplica `f` ao bloco e combina a saída de volta.
pub(crate) fn por_camada(
    hc: &hiperconexoes::PesosHcMotor,
    res: &mut [Vec<f32>],
    tarefas: usize,
    f: impl FnOnce(&[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada>,
) -> Result<(), ErroPassada> {
    // O tempo de `f` vai para a parte dela; o resto daqui é a mistura dos fluxos.
    let inicio = Instant::now();
    let mut dentro = 0u64;
    let f = |xs: &[&[f32]]| {
        let t = Instant::now();
        let saida = f(xs);
        dentro = cronometro::nanos_desde(t);
        saida
    };
    let entradas = misturar(hc, res, tarefas)?;
    let xs: Vec<&[f32]> = entradas.iter().map(|(cur, _)| cur.as_slice()).collect();
    let saidas = f(&xs)?;
    combinar(hc, res, &saidas, &entradas)?;
    let total = cronometro::nanos_desde(inicio);
    cronometro::somar(Parte::Fluxos, total.saturating_sub(dentro));
    Ok(())
}

/// A entrada da camada e o inject de cada palavra.
pub(crate) fn misturar(
    hc: &hiperconexoes::PesosHcMotor,
    res: &[Vec<f32>],
    tarefas: usize,
) -> Result<Vec<EntradaMisturada>, ErroPassada> {
    // Com menos palavras que linhas de execução, divide a conta de cada palavra.
    let (por_palavra, na_conta) = if res.len() < tarefas {
        (1, tarefas)
    } else {
        (tarefas, 1)
    };
    // Várias palavras com a mistura na placa: todas numa ida e volta.
    match hiperconexoes::misturar_na_placa(hc, res) {
        Some(e) => Ok(e),
        None => paralelo::em_partes(res, por_palavra, |parte| {
            parte
                .iter()
                .map(|fluxos| hiperconexoes::misturar_entrada_com(hc, fluxos, na_conta))
                .collect()
        }),
    }
}

/// Como [`por_camada`], com as entradas já misturadas (pela placa).
pub(crate) fn com_entrada(
    hc: &hiperconexoes::PesosHcMotor,
    res: &mut [Vec<f32>],
    entradas: Vec<(Vec<f32>, Vec<f32>)>,
    f: impl FnOnce(&[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada>,
) -> Result<(), ErroPassada> {
    let xs: Vec<&[f32]> = entradas.iter().map(|(cur, _)| cur.as_slice()).collect();
    let saidas = f(&xs)?;
    let _medida = Medida::de(Parte::Fluxos);
    combinar(hc, res, &saidas, &entradas)
}

fn combinar(
    hc: &hiperconexoes::PesosHcMotor,
    res: &mut [Vec<f32>],
    saidas: &[Vec<f32>],
    entradas: &[(Vec<f32>, Vec<f32>)],
) -> Result<(), ErroPassada> {
    if saidas.len() != res.len() || entradas.len() != res.len() {
        return Err(erro(res.len(), saidas.len()));
    }
    for ((fluxos, saida), (_, inject)) in res.iter_mut().zip(saidas).zip(entradas) {
        hiperconexoes::combinar_saida(fluxos, saida, inject, hc.hc, hc.dim)?;
    }
    Ok(())
}

/// Soma à parte, ao sair do escopo, o tempo desde que foi criada.
struct Medida(Parte, Instant);

impl Medida {
    fn de(parte: Parte) -> Self {
        Self(parte, Instant::now())
    }
}

impl Drop for Medida {
    fn drop(&mut self) {
        cronometro::somar(self.0, cronometro::nanos_desde(self.1));
    }
}

/// GDN no bloco: projeções divididas por palavra e recorrência dividida por cabeça. Devolve
/// também as entradas da recorrência, para quem precisar refazê-la.
pub(crate) fn gdn_em_bloco(
    p: &PesosGdnMotor,
    estado: &mut EstadoGdnMotor,
    xs: &[&[f32]],
    tarefas: usize,
) -> Result<(Vec<Vec<f32>>, Vec<EntradaGdn>), ErroPassada> {
    let projetar = |w: &Linear, xs: &[&[f32]]| w.matmat_com(xs, tarefas);
    let qkv = projetar(&p.w_qkv, xs)?;
    let z = projetar(&p.w_z, xs)?;
    let a = projetar(&p.w_a, xs)?;
    let b = projetar(&p.w_b, xs)?;
    let entradas: Vec<EntradaGdn> = qkv
        .into_iter()
        .zip(z)
        .zip(a.into_iter().zip(b))
        .map(|((qkv, z), (a, b))| EntradaGdn { qkv, z, a, b })
        .collect();
    let normas = gdn::recorrer_lote(p, estado, &entradas, tarefas)?;
    let normas: Vec<&[f32]> = normas.iter().map(Vec::as_slice).collect();
    Ok((projetar(&p.w_out, &normas)?, entradas))
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::tronco::passo;
    use crate::tronco::testes::{com_qsa, do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};

    pub(crate) fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    /// Tudo o que o estado guarda, em bits, camada por camada.
    pub(crate) fn bits_do_estado(e: &EstadoMotor) -> Vec<Vec<u32>> {
        let mut partes = Vec::new();
        for g in e.gdn.iter().flatten() {
            partes.extend([bits(g.conv()), bits(g.s())]);
        }
        for kv in e.kv.iter().flatten() {
            let (indice, _) = kv.indexador();
            partes.extend([bits(&kv.chaves()), bits(&kv.valores())]);
            partes.extend([bits(&indice.chaves()), bits(indice.blocos())]);
            partes.push(indice.posicoes().iter().map(|&p| p as u32).collect());
        }
        for p in e.ple.iter().flatten() {
            partes.push(bits(&p.historico));
        }
        partes
    }

    pub(crate) fn modelo_com_qsa() -> ModeloMotor {
        let mut m = modelo_sem_qsa();
        com_qsa(&mut m);
        m
    }

    fn modelo_sem_qsa() -> ModeloMotor {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        do_gabarito(&g)
    }

    /// Um embedding PLE diferente por palavra, para uma troca de ordem aparecer.
    pub(crate) fn ples(n: usize) -> Vec<Vec<f32>> {
        (0..n)
            .map(|i| {
                let escala = 1.0 + i as f32 / 16.0;
                ple_emb_fixo().iter().map(|v| v * escala).collect()
            })
            .collect()
    }

    pub(crate) fn refs(ples: &[Vec<f32>]) -> Vec<Option<&[f32]>> {
        ples.iter().map(|p| Some(p.as_slice())).collect()
    }

    fn texto(n: usize) -> Vec<usize> {
        (0..n).map(|i| (i * 7 + 3) % 60).collect()
    }

    #[test]
    fn logits_de_cada_iguais_aos_da_leitura_palavra_a_palavra() {
        let m = modelo_com_qsa();
        let (tokens, ples) = (texto(20), ples(20));
        let embs = refs(&ples);
        let mut lote = EstadoMotor::novo(&m);
        let todos = logits_de_cada(&m, &mut lote, &tokens, 0, &embs, 2).unwrap();
        assert_eq!(todos.len(), tokens.len());
        let mut um = EstadoMotor::novo(&m);
        for (i, logits) in todos.iter().enumerate() {
            let fim = escrever(&m, &mut um, tokens[i], i, embs[i], 2).unwrap();
            assert_eq!(bits(logits), bits(&fim.logits), "palavra {i}");
        }
        assert_eq!(bits_do_estado(&lote), bits_do_estado(&um));
    }

    /// Lê palavra a palavra com `tronco::passo` e devolve os bits de logits e fluxos.
    fn palavra_a_palavra(
        m: &ModeloMotor,
        e: &mut EstadoMotor,
        tokens: &[usize],
        posicao0: usize,
        ples: &[Option<&[f32]>],
    ) -> (Vec<u32>, Vec<u32>) {
        let mut fim = (Vec::new(), Vec::new());
        for (t, &token) in tokens.iter().enumerate() {
            let saida = passo(m, e, token, posicao0 + t, ples[t]).unwrap();
            fim = (bits(&saida.logits), bits(&saida.h_nextn));
        }
        fim
    }

    #[test]
    fn blocos_e_tarefas_dao_o_mesmo_que_palavra_a_palavra() {
        let ples = ples(26);
        let ples = refs(&ples);
        let tokens = texto(26);
        for m in [modelo_sem_qsa(), modelo_com_qsa()] {
            // As 5 primeiras palavras já foram lidas antes.
            let mut comecada = EstadoMotor::novo(&m);
            palavra_a_palavra(&m, &mut comecada, &tokens[..5], 0, &ples[..5]);
            let mut esperado = comecada.clone();
            let fim_esperado = palavra_a_palavra(&m, &mut esperado, &tokens[5..], 5, &ples[5..]);
            for bloco in [1, 4, 7, 64] {
                for tarefas in [1, 3] {
                    let mut e = comecada.clone();
                    let opcoes = Opcoes { bloco, tarefas };
                    let fim = ler(&m, &mut e, &tokens[5..], 5, &ples[5..], opcoes).unwrap();
                    assert_eq!(
                        (bits(&fim.logits), bits(&fim.h_nextn)),
                        fim_esperado,
                        "{opcoes:?}"
                    );
                    assert_eq!(bits_do_estado(&e), bits_do_estado(&esperado), "{opcoes:?}");
                }
            }
        }
    }

    #[test]
    fn escrever_da_o_mesmo_que_o_passo() {
        for m in [modelo_com_qsa(), modelo_sem_qsa()] {
            let ples = ples(20);
            let ples = refs(&ples);
            for tarefas in [1, 3] {
                let (mut a, mut b) = (EstadoMotor::novo(&m), EstadoMotor::novo(&m));
                for (pos, &t) in texto(20).iter().enumerate() {
                    let x = escrever(&m, &mut a, t, pos, ples[pos], tarefas).unwrap();
                    let y = passo(&m, &mut b, t, pos, ples[pos]).unwrap();
                    assert_eq!(bits(&x.logits), bits(&y.logits));
                    assert_eq!(bits(&x.h_nextn), bits(&y.h_nextn));
                }
                assert_eq!(bits_do_estado(&a), bits_do_estado(&b));
            }
        }
    }

    #[test]
    fn erro_deixa_o_estado_como_estava() {
        let m = modelo_com_qsa();
        let ples = ples(12);
        let ples = refs(&ples);
        let tokens = texto(12);
        let opcoes = Opcoes {
            bloco: 4,
            tarefas: 3,
        };
        let mut e = EstadoMotor::novo(&m);
        palavra_a_palavra(&m, &mut e, &tokens[..3], 0, &ples[..3]);
        let antes = bits_do_estado(&e);
        // Palavra que não existe, já no terceiro bloco.
        let mut trocada = tokens.clone();
        trocada[10] = m.vocab;
        assert!(ler(&m, &mut e, &trocada, 3, &ples, opcoes).is_err());
        assert_eq!(bits_do_estado(&e), antes);
        // Falta o PLE de uma palavra do segundo bloco.
        let mut sem_ple = ples.clone();
        sem_ple[6] = None;
        assert!(ler(&m, &mut e, &tokens, 3, &sem_ple, opcoes).is_err());
        assert_eq!(bits_do_estado(&e), antes);
        // Entradas recusadas de saída: vazia, PLE a menos, bloco zero, posição errada.
        assert!(ler(&m, &mut e, &[], 3, &[], opcoes).is_err());
        assert!(ler(&m, &mut e, &tokens, 3, &ples[..11], opcoes).is_err());
        let sem_bloco = Opcoes { bloco: 0, ..opcoes };
        assert!(ler(&m, &mut e, &tokens, 3, &ples, sem_bloco).is_err());
        assert!(ler(&m, &mut e, &tokens, 0, &ples, opcoes).is_err());
        assert_eq!(bits_do_estado(&e), antes);
    }
}
