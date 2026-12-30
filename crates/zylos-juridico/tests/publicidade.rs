//! Aceite da F93.17: num conjunto de textos com e sem problema, aponta o trecho e o artigo.

use zylos_juridico::publicidade::conferir;

#[test]
fn conjunto_de_frases() {
    let mut erros = Vec::new();
    for linha in include_str!("dados/publicidade.txt").lines().skip(1) {
        let (esperado, frase) = linha.split_once('|').expect("artigo|frase");
        let a = conferir(frase);
        let certo = if esperado == "OK" {
            a.is_empty()
        } else {
            a.iter()
                .any(|x| x.artigo.starts_with(esperado) && x.trecho == frase)
        };
        if !certo {
            let artigos: Vec<_> = a.iter().map(|x| x.artigo).collect();
            erros.push(format!("{esperado}: {frase} -> {artigos:?}"));
        }
    }
    assert!(erros.is_empty(), "{}", erros.join("\n"));
}
