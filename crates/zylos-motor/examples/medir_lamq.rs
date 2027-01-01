//! Custo de desempacotar os especialistas do LookAtMyQuant (trellis rtr2/rtr3) contra o nosso
//! IQ4_XS, no processador, uma linha de execução.
//! Resultado na nuvem (Xeon 2,1 GHz, AVX2), 01/01/2027: trellis 1.011 µs, IQ4_XS 155 µs por especialista
//! (6,5 vezes). O trellis fica preso no gather da tabela de 4096 valores.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_lamq -- <pasta-com-layer_00_packed-e-luts>
//! ```
//!
//! Mede o especialista inteiro (gate+up 1024×2048, down 2048×512). No IQ4_XS os pesos são
//! bytes sorteados: só o tempo importa. A saída só tem números.

use std::hint::black_box;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;
use zylos_motor::lamq::{CamadaLamq, Tabelas};
use zylos_motor::produto_k::produto_iq4xs_q8k;
use zylos_motor::quant::quantizar_q8k;

const REPETICOES: usize = 40;
const BLOCO_IQ4XS: usize = 136;

fn main() -> ExitCode {
    let Some(pasta) = std::env::args().nth(1) else {
        eprintln!("uso: medir_lamq <pasta>");
        return ExitCode::FAILURE;
    };
    let pasta = Path::new(&pasta);
    let (camada, tabelas) = match (
        CamadaLamq::abrir(&pasta.join("layer_00_packed.safetensors")),
        Tabelas::abrir(&pasta.join("luts.safetensors")),
    ) {
        (Ok(c), Ok(t)) => (c, t),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("erro: {e}");
            return ExitCode::FAILURE;
        }
    };
    let x: Vec<f32> = (0..2048).map(|j| (0.37 * j as f32 + 0.1).sin()).collect();
    let xr = camada.rodar_entrada(&x);
    let especialistas: Vec<_> = (0..8)
        .map(|e| camada.especialista(e).expect("especialista"))
        .collect();
    let mut y = vec![0.0f32; 2048];
    let t0 = Instant::now();
    for _ in 0..REPETICOES {
        for esp in &especialistas {
            esp.aplicar(&tabelas, black_box(&xr), &mut y);
            black_box(&y);
        }
    }
    let lamq_us = t0.elapsed().as_secs_f64() * 1e6 / (REPETICOES * 8) as f64;

    // IQ4_XS do mesmo tamanho, com a ativação já em Q8_K (como a conta rápida faz).
    let mut semente = 0x1234_5678u32;
    let mut sortear = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                semente ^= semente << 13;
                semente ^= semente >> 17;
                semente ^= semente << 5;
                (semente >> 7) as u8 & 0x7f
            })
            .collect()
    };
    let gu = sortear(1024 * 8 * BLOCO_IQ4XS);
    let dn = sortear(2048 * 2 * BLOCO_IQ4XS);
    let xq = quantizar_q8k(&x).expect("q8k");
    let hq = quantizar_q8k(&x[..512]).expect("q8k");
    let t1 = Instant::now();
    let mut soma = 0.0f32;
    for _ in 0..REPETICOES * 8 {
        for linha in gu.as_chunks::<{ 8 * BLOCO_IQ4XS }>().0 {
            soma += produto_iq4xs_q8k(linha, &xq).unwrap_or(0.0);
        }
        for linha in dn.as_chunks::<{ 2 * BLOCO_IQ4XS }>().0 {
            soma += produto_iq4xs_q8k(linha, &hq).unwrap_or(0.0);
        }
    }
    black_box(soma);
    let iq4_us = t1.elapsed().as_secs_f64() * 1e6 / (REPETICOES * 8) as f64;
    println!("trellis (LookAtMyQuant): {lamq_us:.0} µs por especialista");
    println!("IQ4_XS (nosso):          {iq4_us:.0} µs por especialista");
    println!("razão: {:.2}", lamq_us / iq4_us);
    ExitCode::SUCCESS
}
