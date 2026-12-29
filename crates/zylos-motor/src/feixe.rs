//! Produtos escalares em feixe: várias linhas contra o mesmo vetor, ao mesmo tempo.
//!
//! Somar um produto escalar em ordem prende o processador, porque cada soma espera a
//! anterior. Trocar a ordem das somas resolveria, mas mudaria os bits do resultado. Aqui
//! cada linha mantém a própria soma na ordem de sempre, e o processador avança
//! [`FEIXE`] linhas independentes de uma vez. O resultado é idêntico, bit a bit, ao de
//! uma linha por vez.

/// Quantas linhas andam juntas.
pub const FEIXE: usize = 8;

/// Escreve em `saida[j]` o produto escalar de `linha(j)` com `x`, somado em ordem.
///
/// Toda linha tem de ter pelo menos `x.len()` valores.
pub fn produtos<'a>(x: &[f32], linha: impl Fn(usize) -> &'a [f32], saida: &mut [f32]) {
    let n = x.len();
    let mut feixes = saida.chunks_exact_mut(FEIXE);
    let mut j = 0;
    for feixe in &mut feixes {
        let linhas: [&[f32]; FEIXE] = std::array::from_fn(|r| &linha(j + r)[..n]);
        let mut somas = [0.0f32; FEIXE];
        for (i, &xi) in x.iter().enumerate() {
            for (soma, l) in somas.iter_mut().zip(&linhas) {
                *soma += l[i] * xi;
            }
        }
        feixe.copy_from_slice(&somas);
        j += FEIXE;
    }
    for (r, s) in feixes.into_remainder().iter_mut().enumerate() {
        let mut soma = 0.0f32;
        for (&l, &xi) in linha(j + r)[..n].iter().zip(x) {
            soma += l * xi;
        }
        *s = soma;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn igual_a_somar_uma_linha_por_vez() {
        // Magnitudes bem diferentes: qualquer troca de ordem muda o resultado.
        let valor = |i: usize| ((i * 7919 % 101) as f32 - 50.0) * 10f32.powi((i % 9) as i32 - 4);
        let n = 37;
        let x: Vec<f32> = (0..n).map(|i| valor(i + 5)).collect();
        for linhas in [0, 1, 7, 8, 9, 20] {
            let dados: Vec<f32> = (0..linhas * n).map(valor).collect();
            let esperado: Vec<u32> = dados
                .chunks_exact(n)
                .map(|l| l.iter().zip(&x).fold(0.0f32, |s, (a, b)| s + a * b))
                .map(f32::to_bits)
                .collect();
            let mut saida = vec![f32::NAN; linhas];
            produtos(&x, |j| &dados[j * n..(j + 1) * n], &mut saida);
            let saida: Vec<u32> = saida.iter().map(|v| v.to_bits()).collect();
            assert_eq!(saida, esperado, "{linhas} linhas");
        }
    }
}
