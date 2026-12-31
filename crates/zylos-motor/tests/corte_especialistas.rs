//! Corte sem treino de especialistas ativos (arXiv 2609.04575). Num binário à
//! parte porque a chave vale para o processo inteiro.
#![allow(clippy::unwrap_used, reason = "teste")]

use zylos_motor::linear::Linear;
use zylos_motor::moe::{
    cortar_especialistas, cortar_especialistas_em, CamadaMoeQ4k, EspecialistaQ4k,
};

fn especialista(dim: usize) -> EspecialistaQ4k {
    let m = |l: usize, c: usize| Linear::f32(&vec![0.01; l * c], l, c).unwrap();
    EspecialistaQ4k::de_lineares(m(4, dim), m(4, dim), m(dim, 4)).unwrap()
}

#[test]
fn corte_usa_k1_e_divide_pela_soma_dos_k2_maiores() {
    let (n, dim, k) = (16usize, 4usize, 8usize);
    // Roteador: o especialista i tem logit i * 0,1 (com x = [1, 0, 0, 0]).
    let mut roteador = vec![0.0f32; n * dim];
    for i in 0..n {
        roteador[i * dim] = i as f32 * 0.1;
    }
    let camada = CamadaMoeQ4k::nova(
        roteador,
        (0..n).map(|_| especialista(dim)).collect(),
        k,
        especialista(dim),
        vec![0.0; dim],
        dim,
    )
    .unwrap();
    let x = [1.0f32, 0.0, 0.0, 0.0];

    let normal = camada.escolher(&x).unwrap();
    assert_eq!(normal.len(), 8);
    assert!((normal.iter().map(|e| e.1).sum::<f32>() - 1.0).abs() < 1e-5);

    cortar_especialistas_em(Some((4, 16)));
    assert_eq!(cortar_especialistas(), Some((4, 16)));
    let cortado = camada.escolher(&x).unwrap();
    cortar_especialistas_em(None);
    assert_eq!(cortar_especialistas(), None);

    let ids: Vec<usize> = cortado.iter().map(|e| e.0).collect();
    assert_eq!(ids, vec![15, 14, 13, 12]);
    // Pesos = p_i / soma dos 16 (todos aqui): a soma dos 4 fica abaixo de 1,
    // na proporção dos 4 maiores entre todos.
    let todos: f32 = (0..n).map(|i| (i as f32 * 0.1).exp()).sum();
    for (i, p) in &cortado {
        let esperado = (*i as f32 * 0.1).exp() / todos;
        assert!((p - esperado).abs() < 1e-6, "{i}: {p} vs {esperado}");
    }
    // Desligado volta ao normal.
    assert_eq!(camada.escolher(&x).unwrap(), normal);
}
