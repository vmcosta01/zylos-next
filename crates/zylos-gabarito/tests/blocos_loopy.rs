//! Confere a desquantização de `zylos_motor::blocos` contra a do loopy
//! (porte em Rust do ggml), bloco a bloco, em bytes pseudo-aleatórios.
//!
//! O loopy só entra nos testes (decisão do Victor em 24/12).

use loopy_gguf::{dequantize_row, GgmlType};
use zylos_motor::blocos::{desquantizar_bloco, TipoBloco};

/// Gerador congruencial linear simples, determinístico.
struct Lcg(u64);

impl Lcg {
    fn byte(&mut self) -> u8 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 56) as u8
    }
}

/// Monta `blocos` blocos aleatórios, com cada f16 de escala trocado por um
/// valor finito (bytes de expoente controlados) para não comparar NaN.
fn bytes_aleatorios(tipo: TipoBloco, blocos: usize, semente: u64) -> Vec<u8> {
    let mut lcg = Lcg(semente);
    let tam = tipo.bytes_por_bloco();
    let mut bytes: Vec<u8> = (0..tam * blocos).map(|_| lcg.byte()).collect();
    for b in 0..blocos {
        let base = b * tam;
        // Posições dos f16 de escala em cada formato.
        let escalas: &[usize] = match tipo {
            TipoBloco::Q4_0 | TipoBloco::Q5_0 | TipoBloco::Q8_0 | TipoBloco::Iq4Nl => &[0],
            TipoBloco::Iq4Xs => &[0],
            TipoBloco::Q4K | TipoBloco::Q5K => &[0, 2],
            TipoBloco::Q6K => &[208],
            TipoBloco::F16 => &[0],
            TipoBloco::Bf16 | TipoBloco::F32 => &[],
        };
        for &e in escalas {
            // Expoente f16 entre 8 e 15: valores normais entre ~2^-7 e ~1.
            bytes[base + e + 1] = (bytes[base + e + 1] & 0x83) | 0x20;
        }
        if tipo == TipoBloco::Bf16 {
            bytes[base + 1] = (bytes[base + 1] & 0x80) | 0x3E;
        }
        if tipo == TipoBloco::F32 {
            bytes[base + 3] = (bytes[base + 3] & 0x80) | 0x3E;
        }
    }
    bytes
}

fn conferir(tipo: TipoBloco, loopy: GgmlType) {
    let blocos = 8;
    for semente in 1..=4u64 {
        let bytes = bytes_aleatorios(tipo, blocos, semente);
        let n = blocos * tipo.pesos_por_bloco();
        let mut nosso = vec![0.0f32; n];
        let mut deles = vec![0.0f32; n];
        desquantizar_bloco(tipo, &bytes, &mut nosso).unwrap();
        dequantize_row(loopy, &bytes, &mut deles).unwrap();
        for (i, (a, b)) in nosso.iter().zip(&deles).enumerate() {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "{tipo:?} semente {semente} posição {i}: {a} vs {b}"
            );
        }
    }
}

#[test]
fn todos_os_formatos_batem_com_o_loopy_bit_a_bit() {
    conferir(TipoBloco::F32, GgmlType::F32);
    conferir(TipoBloco::F16, GgmlType::F16);
    conferir(TipoBloco::Bf16, GgmlType::BF16);
    conferir(TipoBloco::Q4_0, GgmlType::Q4_0);
    conferir(TipoBloco::Q5_0, GgmlType::Q5_0);
    conferir(TipoBloco::Q8_0, GgmlType::Q8_0);
    conferir(TipoBloco::Iq4Nl, GgmlType::IQ4_NL);
    conferir(TipoBloco::Iq4Xs, GgmlType::IQ4_XS);
    conferir(TipoBloco::Q4K, GgmlType::Q4_K);
    conferir(TipoBloco::Q5K, GgmlType::Q5_K);
    conferir(TipoBloco::Q6K, GgmlType::Q6_K);
}
