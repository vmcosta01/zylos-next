//! Conta rápida: produto direto nos pesos quantizados, como o llama.cpp.
//!
//! A ativação é quantizada uma vez por vetor (Q8_K para Q4_K, Q5_K, Q6_K e
//! IQ4_XS; Q8_0 para Q8_0; BF16 usa a ativação em `f32`) e cada linha de pesos é multiplicada sem virar
//! `f32`, com AVX2 quando a CPU tem. O resultado não é bit a bit igual ao
//! caminho exato (a ativação perde precisão ao virar 8 bits), por isso vem
//! desligada: o gabarito usa o caminho exato e o servidor liga esta.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::blocos::{ErroBlocos, MatrizBlocos, TipoBloco};
use crate::quant::{quantizar_q8k, BlocoQ8K};
use crate::{produto, produto_bf16, produto_k, produto_k2};

static LIGADA: AtomicBool = AtomicBool::new(false);

/// Formatos que podem usar a conta rápida, um bit por formato (ver `bit`).
static FORMATOS: AtomicU32 = AtomicU32::new(u32::MAX);

/// Bit do formato na máscara de `FORMATOS`.
fn bit(tipo: TipoBloco) -> u32 {
    1 << (tipo as u32 % 32)
}

// peça solta: a medição por formato e os testes ligam a conta rápida só em alguns pesos
/// Deixa a conta rápida só nos formatos de `tipos` (os outros vão pelo
/// caminho exato). Serve para medir quanto cada formato muda a resposta.
/// `None` volta a todos.
pub fn so_nos_formatos(tipos: Option<&[TipoBloco]>) {
    let mascara = tipos.map_or(u32::MAX, |t| t.iter().fold(0, |m, &x| m | bit(x)));
    FORMATOS.store(mascara, Ordering::Relaxed);
}

/// Liga ou desliga a conta rápida para o processo inteiro.
pub fn ligar(ligada: bool) {
    LIGADA.store(ligada, Ordering::Relaxed);
}

/// `true` quando a conta rápida está ligada.
pub fn ligada() -> bool {
    LIGADA.load(Ordering::Relaxed)
}

/// `true` quando `tipo` tem produto rápido.
fn tem_produto(tipo: TipoBloco) -> bool {
    matches!(
        tipo,
        TipoBloco::Q4K
            | TipoBloco::Q5K
            | TipoBloco::Q6K
            | TipoBloco::Iq4Xs
            | TipoBloco::Q8_0
            | TipoBloco::Bf16
    )
}

/// Produto das `linhas` de `m` por cada `x`, pela conta rápida. `None` quando
/// ela está desligada ou o tipo não tem produto rápido (o chamador usa o
/// caminho exato). Os tamanhos de `xs` já foram conferidos pelo chamador.
pub(crate) fn tentar(
    m: &MatrizBlocos,
    xs: &[&[f32]],
    linhas: Range<usize>,
) -> Option<Result<Vec<Vec<f32>>, ErroBlocos>> {
    if !ligada() || !tem_produto(m.tipo()) || FORMATOS.load(Ordering::Relaxed) & bit(m.tipo()) == 0
    {
        return None;
    }
    Some(calcular(m, xs, linhas))
}

fn calcular(
    m: &MatrizBlocos,
    xs: &[&[f32]],
    linhas: Range<usize>,
) -> Result<Vec<Vec<f32>>, ErroBlocos> {
    let erro = |e: String| ErroBlocos::Conta(e);
    let mut saidas = vec![Vec::with_capacity(linhas.len()); xs.len()];
    // Linha por fora e vetores por dentro: cada linha de pesos sai da RAM uma vez
    // para todos os vetores (fica no cache entre eles). Cada produto é o mesmo de
    // antes, então o resultado não muda.
    match m.tipo() {
        TipoBloco::Bf16 => {
            for i in linhas {
                let pesos = m.bytes_da_linha_crua(i)?;
                for (x, saida) in xs.iter().zip(&mut saidas) {
                    let v = produto_bf16::produto_bf16_f32(pesos, x)
                        .map_err(|e| erro(e.to_string()))?;
                    saida.push(v);
                }
            }
        }
        TipoBloco::Q8_0 => {
            let ativs = xs
                .iter()
                .map(|x| produto_k2::quantizar_q8_0(x).map_err(|e| erro(e.to_string())))
                .collect::<Result<Vec<_>, _>>()?;
            for i in linhas {
                let pesos = m.bytes_da_linha_crua(i)?;
                for (ativ, saida) in ativs.iter().zip(&mut saidas) {
                    let v = produto_k2::produto_q8_0_q8_0(pesos, ativ)
                        .map_err(|e| erro(e.to_string()))?;
                    saida.push(v);
                }
            }
        }
        tipo => {
            let ativs = xs
                .iter()
                .map(|x| quantizar_q8k(x).map_err(|e| erro(e.to_string())))
                .collect::<Result<Vec<_>, _>>()?;
            let refs: Vec<&[BlocoQ8K]> = ativs.iter().map(Vec::as_slice).collect();
            let mut juntos = [0.0f32; 4];
            for i in linhas {
                let pesos = m.bytes_da_linha_crua(i)?;
                let mut v0 = 0;
                // Até 4 vetores por vez abrem o bloco de pesos uma vez só.
                while v0 < refs.len() {
                    let grupo = &refs[v0..(v0 + 4).min(refs.len())];
                    let saida_grupo = &mut juntos[..grupo.len()];
                    let feito = grupo.len() > 1
                        && match tipo {
                            TipoBloco::Q4K => {
                                produto::produto_q4k_q8k_varios(pesos, grupo, saida_grupo)
                            }
                            TipoBloco::Q6K => {
                                produto_k2::produto_q6k_q8k_varios(pesos, grupo, saida_grupo)
                            }
                            _ => produto_k::produto_varios_k(tipo, pesos, grupo, saida_grupo),
                        };
                    if !feito {
                        for (k, ativ) in grupo.iter().enumerate() {
                            saida_grupo[k] = match tipo {
                                TipoBloco::Q4K => produto::produto_q4k_q8k(pesos, ativ),
                                TipoBloco::Q5K => produto_k::produto_q5k_q8k(pesos, ativ),
                                TipoBloco::Q6K => produto_k2::produto_q6k_q8k(pesos, ativ),
                                _ => produto_k::produto_iq4xs_q8k(pesos, ativ),
                            }
                            .map_err(|e| erro(e.to_string()))?;
                        }
                    }
                    for (k, &v) in saida_grupo.iter().enumerate() {
                        saidas[v0 + k].push(v);
                    }
                    v0 += grupo.len();
                }
            }
        }
    }
    Ok(saidas)
}

// Os testes ligam a chave do processo inteiro: ficam em tests/conta_rapida.rs,
// num binário à parte, para não mudar os testes bit a bit do resto do crate.
