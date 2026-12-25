//! Corte onde o assunto muda (F74.7): os vetores das frases dizem quanto cada janela se parece
//! com a seguinte; a curva é suavizada (Savitzky-Golay) e os vales mais fundos viram cortes.

use crate::corte::Item;
use crate::{cosseno, Embeddings};

/// Frases em cada lado da comparação.
const JANELA: usize = 3;
/// Bloco com menos frases que isto não tem assunto para dividir.
const MIN_BLOCO: usize = 6;
/// Só os vales entre os 20% mais baixos do bloco cortam.
const PERCENTIL: f64 = 0.2;
/// Quanto acima do limiar do modelo dois grupos separados por um do meio contam como o mesmo
/// assunto (e o do meio vira parêntese dele).
const FOLGA: f32 = 0.08;

/// Marca em `itens` onde um assunto novo começa.
pub(crate) async fn marcar(
    itens: &mut [Item],
    min_frases: usize,
    emb: &dyn Embeddings,
) -> Result<(), String> {
    let mut blocos = Vec::new();
    let mut i = 0;
    while i < itens.len() {
        let mut fim = i + 1;
        while fim < itens.len() && !itens[i].inteiro && itens[fim].continua(&itens[i]) {
            fim += 1;
        }
        if fim - i >= MIN_BLOCO {
            blocos.push(i..fim);
        }
        i = fim;
    }
    let frases: Vec<String> = blocos
        .iter()
        .flat_map(|b| &itens[b.clone()])
        .map(|x| x.texto.trim().to_string())
        .collect();
    if frases.is_empty() {
        return Ok(());
    }
    let vetores = emb.vetores(&frases).await?;
    if vetores.len() != frases.len() {
        return Err("embeddings: faltaram vetores no corte semântico".into());
    }
    let mut resto = vetores.as_slice();
    for b in blocos {
        let (vs, r) = resto.split_at(b.len());
        resto = r;
        for q in quebras(vs, min_frases.max(2), emb.limiar() + FOLGA) {
            itens[b.start + q].quebra = true;
        }
    }
    Ok(())
}

/// As frases em que começa um assunto novo.
fn quebras(vs: &[Vec<f32>], min_frases: usize, mesmo: f32) -> Vec<usize> {
    let n = vs.len();
    let semelhanca: Vec<f64> = (1..n)
        .map(|i| {
            let antes = media(&vs[i.saturating_sub(JANELA)..i]);
            let depois = media(&vs[i..(i + JANELA).min(n)]);
            f64::from(cosseno(&antes, &depois))
        })
        .collect();
    juntar_parecidos(vs, vales(&suavizar(&semelhanca), min_frases), mesmo)
}

fn media(vs: &[Vec<f32>]) -> Vec<f32> {
    let mut m = vec![0.0; vs.first().map_or(0, Vec::len)];
    for v in vs {
        m.iter_mut().zip(v).for_each(|(a, b)| *a += b);
    }
    // O cosseno não depende do tamanho: não é preciso dividir.
    m
}

/// Savitzky-Golay de janela 5 e grau 2; as pontas ficam como estão.
fn suavizar(y: &[f64]) -> Vec<f64> {
    const PESOS: [f64; 5] = [-3.0, 12.0, 17.0, 12.0, -3.0];
    let mut s = y.to_vec();
    for (i, w) in y.windows(5).enumerate() {
        s[i + 2] = w.iter().zip(PESOS).map(|(a, b)| a * b).sum::<f64>() / 35.0;
    }
    s
}

/// Mínimos locais entre os mais baixos da curva; `y[i]` é a passagem para a frase `i + 1`.
/// Entre dois próximos demais vence o mais fundo.
fn vales(y: &[f64], min_frases: usize) -> Vec<usize> {
    let mut ordenado = y.to_vec();
    ordenado.sort_by(f64::total_cmp);
    let teto = ordenado[((y.len() - 1) as f64 * PERCENTIL).ceil() as usize];
    // Curva reta: não há mudança de assunto.
    if ordenado[y.len() - 1] - ordenado[0] < 1e-6 {
        return vec![];
    }
    let mut fundos: Vec<usize> = (0..y.len())
        .filter(|&i| {
            let desce = i == 0 || y[i] < y[i - 1];
            // Num platô só a primeira posição conta, e só se depois a curva sobe.
            let sobe = y[i..]
                .iter()
                .find(|v| **v != y[i])
                .is_none_or(|v| *v > y[i]);
            y[i] <= teto && desce && sobe
        })
        .collect();
    fundos.sort_by(|a, b| y[*a].total_cmp(&y[*b]));
    let mut out: Vec<usize> = Vec::new();
    for f in fundos {
        let c = f + 1;
        let longe = out.iter().all(|o| o.abs_diff(c) >= min_frases);
        if longe && c >= min_frases && y.len() + 1 - c >= min_frases {
            out.push(c);
        }
    }
    out.sort_unstable();
    out
}

/// Grupo parecido com o seguinte do vizinho: o do meio é um parêntese, e os três ficam juntos.
fn juntar_parecidos(vs: &[Vec<f32>], mut cortes: Vec<usize>, mesmo: f32) -> Vec<usize> {
    let mut i = 0;
    while i + 1 < cortes.len() {
        let ini = if i == 0 { 0 } else { cortes[i - 1] };
        let fim = cortes.get(i + 2).copied().unwrap_or(vs.len());
        let (a, c) = (media(&vs[ini..cortes[i]]), media(&vs[cortes[i + 1]..fim]));
        if cosseno(&a, &c) >= mesmo {
            cortes.drain(i..i + 2);
        } else {
            i += 1;
        }
    }
    cortes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assunto(quais: &str) -> Vec<Vec<f32>> {
        quais
            .chars()
            .map(|c| match c {
                'a' => vec![1.0, 0.1, 0.0],
                'b' => vec![0.0, 1.0, 0.1],
                _ => vec![0.1, 0.0, 1.0],
            })
            .collect()
    }

    #[test]
    fn corta_na_mudanca() {
        assert_eq!(quebras(&assunto("aaaaaabbbbbb"), 2, 0.9), [6]);
        assert_eq!(quebras(&assunto("aaaaaa"), 2, 0.9), Vec::<usize>::new());
        assert_eq!(quebras(&assunto("aaaaaabbbbbbcccccc"), 2, 0.9), [6, 12]);
    }

    #[test]
    fn o_parentese_fica_com_o_assunto() {
        assert!(quebras(&assunto("aaaaaabbbbbbaaaaaa"), 2, 0.9).is_empty());
    }

    #[test]
    fn curva_curta_plato_e_minimo() {
        assert_eq!(suavizar(&[1.0, 0.0, 1.0]), [1.0, 0.0, 1.0]);
        // A parábola passa sem mudar.
        let y: Vec<f64> = (0..9).map(|x| f64::from(x * x)).collect();
        assert!(suavizar(&y)
            .iter()
            .zip(&y)
            .all(|(a, b)| (a - b).abs() < 1e-9));
        assert_eq!(vales(&[1.0, 1.0, 0.2, 0.2, 1.0, 1.0], 2), [3]);
        assert_eq!(vales(&[0.0, 1.0, 1.0, 1.0, 1.0], 2), Vec::<usize>::new());
    }
}
