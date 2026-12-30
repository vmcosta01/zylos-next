//! Conta rápida contra o caminho exato. Fica num binário à parte porque
//! `conta_rapida::ligar` vale para o processo inteiro.

use std::sync::Mutex;
use std::time::Instant;

use zylos_motor::blocos::{MatrizBlocos, TipoBloco};
use zylos_motor::conta_rapida::{ligada, ligar, so_nos_formatos};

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
fn ligada_aproxima_o_exato_e_matmat_bate_com_matvec() {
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
        assert!(!ligada());
        let exato = m.matvec(&x).unwrap();
        ligar(true);
        let rapido = [m.matvec(&x).unwrap()[1..4].to_vec()];
        let lote = m.matmat(&[&x, &x]).unwrap();
        ligar(false);
        assert_ne!(rapido[0], exato[1..4], "{tipo:?}: a rápida não foi usada");
        for v in &lote {
            assert_eq!(
                &v[1..4],
                &rapido[0][..],
                "{tipo:?}: matmat difere de matvec"
            );
        }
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
    let pesos: Vec<u8> = (0..256u32)
        .flat_map(|i| (i as f32 / 7.0).to_le_bytes())
        .collect();
    let m = MatrizBlocos::nova(TipoBloco::F32, 1, 256, pesos).unwrap();
    let x: Vec<f32> = (0..256).map(|i| (i % 5) as f32 - 2.0).collect();
    let exato = m.matvec(&x).unwrap();
    ligar(true);
    let r = m.matvec(&x).unwrap();
    ligar(false);
    assert_eq!(r[0].to_bits(), exato[0].to_bits());
}

/// Medida de velocidade, fora da suíte: `cargo test --release -p zylos-motor
/// --test conta_rapida -- --ignored --nocapture`.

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
        TipoBloco::Bf16,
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

#[test]
fn so_nos_formatos_deixa_os_outros_no_exato() {
    let _t = TRAVA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut s = 11u64;
    let x: Vec<f32> = (0..512)
        .map(|_| f32::from(lcg(&mut s)) / 128.0 - 1.0)
        .collect();
    let q8 = matriz(TipoBloco::Q8_0, 3, 512, 5);
    let q4 = matriz(TipoBloco::Q4K, 3, 512, 5);
    let (exato_q8, exato_q4) = (q8.matvec(&x).unwrap(), q4.matvec(&x).unwrap());
    ligar(true);
    so_nos_formatos(Some(&[TipoBloco::Q4K]));
    let (r_q8, r_q4) = (q8.matvec(&x).unwrap(), q4.matvec(&x).unwrap());
    so_nos_formatos(None);
    let r_q8_todos = q8.matvec(&x).unwrap();
    ligar(false);
    assert_eq!(r_q8, exato_q8, "Q8_0 fora da lista tem de ir pelo exato");
    assert_ne!(r_q4, exato_q4, "Q4_K na lista tem de ir pela rápida");
    assert_ne!(r_q8_todos, exato_q8, "None volta a todos");
}

/// Medida de velocidade, fora da suíte: tempo por vetor com 1 e com 4 vetores
/// juntos (os pesos abertos uma vez para os 4). `cargo test --release -p
/// zylos-motor --test conta_rapida varios_vetores -- --ignored --nocapture`.
#[test]
#[ignore = "medida de velocidade, não é teste"]
fn varios_vetores_por_vez() {
    let (linhas, colunas) = (8192, 4096);
    for tipo in [
        TipoBloco::Q4K,
        TipoBloco::Q6K,
        TipoBloco::Q5K,
        TipoBloco::Iq4Xs,
    ] {
        let m = matriz(tipo, linhas, colunas, 0x77);
        let xs: Vec<Vec<f32>> = (0..4)
            .map(|k| {
                (0..colunas)
                    .map(|i| ((i * 37 + k * 11) % 101) as f32 / 50.0 - 1.0)
                    .collect()
            })
            .collect();
        ligar(true);
        let medir = |n: usize| {
            let refs: Vec<&[f32]> = xs[..n].iter().map(Vec::as_slice).collect();
            std::hint::black_box(m.matmat(&refs).unwrap());
            let t = Instant::now();
            for _ in 0..5 {
                std::hint::black_box(m.matmat(&refs).unwrap());
            }
            t.elapsed().as_secs_f64() / 5.0 / n as f64 * 1e3
        };
        let (um, quatro) = (medir(1), medir(4));
        ligar(false);
        eprintln!(
            "{tipo:?}: {um:.2} ms por vetor sozinho, {quatro:.2} ms por vetor com 4 ({:.2}x)",
            um / quatro
        );
    }
}
