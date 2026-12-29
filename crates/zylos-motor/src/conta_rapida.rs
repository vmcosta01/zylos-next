//! Conta rápida: produto direto nos pesos quantizados, como o llama.cpp.
//!
//! A ativação é quantizada uma vez por vetor (Q8_K para Q4_K, Q5_K, Q6_K e
//! IQ4_XS; Q8_0 para Q8_0) e cada linha de pesos é multiplicada sem virar
//! `f32`, com AVX2 quando a CPU tem. O resultado não é bit a bit igual ao
//! caminho exato (a ativação perde precisão ao virar 8 bits), por isso vem
//! desligada: o gabarito usa o caminho exato e o servidor liga esta.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::blocos::{ErroBlocos, MatrizBlocos, TipoBloco};
use crate::quant::quantizar_q8k;
use crate::{produto, produto_k, produto_k2};

static LIGADA: AtomicBool = AtomicBool::new(false);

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
        TipoBloco::Q4K | TipoBloco::Q5K | TipoBloco::Q6K | TipoBloco::Iq4Xs | TipoBloco::Q8_0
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
    if !ligada() || !tem_produto(m.tipo()) {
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
    let mut saidas = Vec::with_capacity(xs.len());
    for x in xs {
        let mut saida = Vec::with_capacity(linhas.len());
        if m.tipo() == TipoBloco::Q8_0 {
            let ativ = produto_k2::quantizar_q8_0(x).map_err(|e| erro(e.to_string()))?;
            for i in linhas.clone() {
                let v = produto_k2::produto_q8_0_q8_0(m.bytes_da_linha_crua(i)?, &ativ)
                    .map_err(|e| erro(e.to_string()))?;
                saida.push(v);
            }
        } else {
            let ativ = quantizar_q8k(x).map_err(|e| erro(e.to_string()))?;
            for i in linhas.clone() {
                let pesos = m.bytes_da_linha_crua(i)?;
                let v = match m.tipo() {
                    TipoBloco::Q4K => produto::produto_q4k_q8k(pesos, &ativ),
                    TipoBloco::Q5K => produto_k::produto_q5k_q8k(pesos, &ativ),
                    TipoBloco::Q6K => produto_k2::produto_q6k_q8k(pesos, &ativ),
                    _ => produto_k::produto_iq4xs_q8k(pesos, &ativ),
                }
                .map_err(|e| erro(e.to_string()))?;
                saida.push(v);
            }
        }
        saidas.push(saida);
    }
    Ok(saidas)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;

    /// A chave é do processo: os testes que a mexem não podem rodar juntos.
    static TRAVA: Mutex<()> = Mutex::new(());

    fn lcg(s: &mut u64) -> u8 {
        *s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*s >> 56) as u8
    }

    /// Bytes aleatórios com escalas f16 pequenas e finitas nos lugares certos.
    fn matriz(tipo: TipoBloco, linhas: usize, colunas: usize, semente: u64) -> MatrizBlocos {
        let mut s = semente;
        let por_linha = tipo.bytes_da_linha(colunas).unwrap();
        let bpb = tipo.bytes_por_bloco();
        let mut dados: Vec<u8> = (0..linhas * por_linha).map(|_| lcg(&mut s)).collect();
        // d (e dmin) em f16 ≈ 0,01: 0x211E.
        let escalas: &[usize] = match tipo {
            TipoBloco::Q6K => &[208],
            TipoBloco::Q4K | TipoBloco::Q5K => &[0, 2],
            _ => &[0],
        };
        for bloco in dados.chunks_mut(bpb) {
            for &e in escalas {
                bloco[e] = 0x1E;
                bloco[e + 1] = 0x21;
            }
        }
        MatrizBlocos::nova(tipo, linhas, colunas, dados).unwrap()
    }

    #[test]
    fn desligada_devolve_none_e_ligada_aproxima_o_exato() {
        let _t = TRAVA
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut s = 7u64;
        let x: Vec<f32> = (0..512)
            .map(|_| f32::from(lcg(&mut s)) / 128.0 - 1.0)
            .collect();
        for tipo in [
            TipoBloco::Q4K,
            TipoBloco::Q5K,
            TipoBloco::Q6K,
            TipoBloco::Iq4Xs,
            TipoBloco::Q8_0,
        ] {
            let m = matriz(tipo, 5, 512, 3);
            ligar(false);
            assert!(tentar(&m, &[&x], 0..5).is_none());
            let exato = m.matvec(&x).unwrap();
            ligar(true);
            let rapido = tentar(&m, &[&x], 1..4).unwrap().unwrap();
            let via_matvec = m.matvec(&x).unwrap();
            ligar(false);
            assert_eq!(rapido[0].len(), 3);
            assert_eq!(
                &via_matvec[1..4],
                &rapido[0][..],
                "{tipo:?}: matvec usa a rápida"
            );
            let mut linha = vec![0.0f32; 512];
            for (i, r) in rapido[0].iter().enumerate() {
                let e = exato[i + 1];
                // Erro da ativação em 8 bits: ~1% da soma dos |w·x|.
                m.linha(i + 1, &mut linha).unwrap();
                let escala: f32 = linha.iter().zip(&x).map(|(w, v)| (w * v).abs()).sum();
                assert!(
                    (r - e).abs() <= 0.01 * escala.max(1e-3),
                    "{tipo:?} linha {}: rápida {r} exata {e}",
                    i + 1
                );
            }
        }
    }

    #[test]
    fn tipo_sem_produto_fica_no_exato() {
        let _t = TRAVA
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let m = MatrizBlocos::nova(TipoBloco::F32, 1, 256, vec![0u8; 1024]).unwrap();
        ligar(true);
        let r = tentar(&m, &[&[0.0; 256]], 0..1);
        ligar(false);
        assert!(r.is_none());
    }
}

/// Medida de velocidade, fora da suíte: `cargo test --release -p zylos-motor
/// conta_rapida::medida -- --ignored --nocapture`.
#[cfg(test)]
mod medida {
    use super::*;
    use std::time::Instant;

    #[test]
    #[ignore = "medida de velocidade, não é teste"]
    fn rapida_contra_exata() {
        let (linhas, colunas) = (2048, 2048);
        let x: Vec<f32> = (0..colunas)
            .map(|i| ((i * 37 % 101) as f32 - 50.0) / 50.0)
            .collect();
        for tipo in [
            TipoBloco::Q4K,
            TipoBloco::Q5K,
            TipoBloco::Q6K,
            TipoBloco::Iq4Xs,
            TipoBloco::Q8_0,
        ] {
            let n = tipo.bytes_da_linha(colunas).unwrap() * linhas;
            let mut dados: Vec<u8> = (0..n).map(|i| (i * 131 % 251) as u8).collect();
            let bpb = tipo.bytes_por_bloco();
            let e = if tipo == TipoBloco::Q6K { 208 } else { 0 };
            for b in dados.chunks_mut(bpb) {
                b[e] = 0x1E;
                b[e + 1] = 0x21;
            }
            let m = MatrizBlocos::nova(tipo, linhas, colunas, dados).unwrap();
            ligar(false);
            let t = Instant::now();
            for _ in 0..5 {
                std::hint::black_box(m.matvec(&x).unwrap());
            }
            let exata = t.elapsed().as_secs_f64() / 5.0;
            ligar(true);
            let t = Instant::now();
            for _ in 0..5 {
                std::hint::black_box(m.matvec(&x).unwrap());
            }
            let rapida = t.elapsed().as_secs_f64() / 5.0;
            ligar(false);
            eprintln!(
                "{tipo:?}: exata {:.2} ms, rápida {:.2} ms, {:.1}x",
                exata * 1e3,
                rapida * 1e3,
                exata / rapida
            );
        }
    }
}
