//! Com a conta rápida ligada, dividir entre núcleos não muda nenhum bit.
//! Fica num teste à parte porque a chave da conta rápida vale para o processo inteiro.

use zylos_motor::blocos::{MatrizBlocos, TipoBloco};
use zylos_motor::conta_rapida;
use zylos_motor::linear::Linear;

fn bits(vs: &[Vec<f32>]) -> Vec<Vec<u32>> {
    vs.iter()
        .map(|v| v.iter().map(|x| x.to_bits()).collect())
        .collect()
}

#[test]
fn dividir_entre_nucleos_da_o_mesmo_que_uma_conta_so() {
    // Um pouco mais que 4 partes, e um número de linhas que não divide por igual.
    let (linhas, colunas) = (1031, 512);
    let xs: Vec<Vec<f32>> = (0..3)
        .map(|k| {
            (0..colunas)
                .map(|i| ((i * 37 + k * 11) % 101) as f32 / 50.0 - 1.0)
                .collect()
        })
        .collect();
    let xs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
    for (tipo, escalas) in [
        (TipoBloco::Q4K, &[0, 2][..]),
        (TipoBloco::Q5K, &[0, 2]),
        (TipoBloco::Q6K, &[208]),
        (TipoBloco::Iq4Xs, &[0]),
        (TipoBloco::Q8_0, &[0]),
    ] {
        let n = tipo.bytes_da_linha(colunas).unwrap() * linhas;
        let mut dados: Vec<u8> = (0..n).map(|i| (i * 131 % 251) as u8).collect();
        for bloco in dados.chunks_mut(tipo.bytes_por_bloco()) {
            for &e in escalas {
                // Escala f16 perto de 0,01.
                bloco[e..e + 2].copy_from_slice(&[0x1E, 0x21]);
            }
        }
        let m = Linear::Blocos(MatrizBlocos::nova(tipo, linhas, colunas, dados).unwrap());

        conta_rapida::ligar(false);
        let exata = m.matmat(&xs).unwrap();
        conta_rapida::ligar(true);
        let inteira = m.matmat(&xs).unwrap();
        assert_ne!(
            bits(&exata),
            bits(&inteira),
            "{tipo:?}: a rápida não entrou"
        );
        for (x, saida) in xs.iter().zip(&inteira) {
            let sozinha = vec![m.matvec(x).unwrap()];
            assert_eq!(
                bits(&sozinha),
                bits(std::slice::from_ref(saida)),
                "{tipo:?}"
            );
        }
        for tarefas in [2, 3, 4, 8] {
            for quantos in [1, 3] {
                let dividida = m.matmat_com(&xs[..quantos], tarefas).unwrap();
                assert_eq!(
                    bits(&dividida),
                    bits(&inteira[..quantos]),
                    "{tipo:?}, {tarefas} tarefas, {quantos} vetores"
                );
            }
        }
    }
}
