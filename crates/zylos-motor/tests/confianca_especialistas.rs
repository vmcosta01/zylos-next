//! Menos especialistas quando o roteador está seguro (68.7) e a contagem de
//! especialistas por palavra. Num binário à parte porque a chave e os
//! contadores valem para o processo inteiro.
#![allow(clippy::unwrap_used, reason = "teste")]

use zylos_motor::linear::Linear;
use zylos_motor::moe::{
    acerto_da_prebusca, contagem_de_especialistas, cortar_especialistas_em,
    especialistas_por_confianca, especialistas_por_confianca_em, zerar_contagem_de_especialistas,
    CamadaMoeQ4k, EspecialistaQ4k,
};

fn especialista(dim: usize) -> EspecialistaQ4k {
    let m = |l: usize, c: usize| Linear::f32(&vec![0.01; l * c], l, c).unwrap();
    EspecialistaQ4k::de_lineares(m(4, dim), m(4, dim), m(dim, 4)).unwrap()
}

#[test]
fn confianca_usa_menos_quando_um_domina_e_mantem_os_pesos() {
    let (n, dim, k) = (16usize, 4usize, 8usize);
    // Com x = [1, 0, 0, 0], o especialista 15 tem logit 8 e os outros, i * 0,1:
    // ele leva quase todo o peso dos 8 maiores.
    let mut roteador = vec![0.0f32; n * dim];
    for i in 0..n {
        roteador[i * dim] = i as f32 * 0.1;
    }
    roteador[15 * dim] = 8.0;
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

    // Massa 1: os mesmos 8, com os mesmos bits.
    especialistas_por_confianca_em(Some((1, 1.0)));
    assert_eq!(especialistas_por_confianca(), Some((1, 1.0)));
    assert_eq!(camada.escolher(&x).unwrap(), normal);

    // Massa 0,9: o 15 sozinho já passa; os pesos continuam divididos pela soma dos 8.
    especialistas_por_confianca_em(Some((1, 0.9)));
    assert_eq!(camada.escolher(&x).unwrap(), normal[..1].to_vec());
    especialistas_por_confianca_em(Some((2, 0.9)));
    assert_eq!(camada.escolher(&x).unwrap(), normal[..2].to_vec());

    // O corte, se ligado, vale no lugar da confiança.
    cortar_especialistas_em(Some((4, 8)));
    assert_eq!(camada.escolher(&x).unwrap().len(), 4);
    cortar_especialistas_em(None);

    // Contagem: aplicar soma a palavra e os especialistas usados; a
    // pré-busca deixa um palpite, conferido na conta seguinte.
    especialistas_por_confianca_em(Some((1, 0.9)));
    zerar_contagem_de_especialistas();
    camada.adiantar(&x, 1).unwrap();
    assert_eq!(contagem_de_especialistas(), (0, 0), "pré-busca não conta");
    camada.aplicar(&x).unwrap();
    assert_eq!(contagem_de_especialistas(), (1, 1));
    assert_eq!(acerto_da_prebusca(), (1, 1));
    especialistas_por_confianca_em(None);
    camada.aplicar(&x).unwrap();
    assert_eq!(contagem_de_especialistas(), (2, 9));
    assert_eq!(
        acerto_da_prebusca(),
        (1, 1),
        "sem palpite novo, nada a conferir"
    );

    especialistas_por_confianca_em(Some((0, 0.5)));
    assert_eq!(especialistas_por_confianca(), None, "k_min 0 desliga");
    assert_eq!(camada.escolher(&x).unwrap(), normal);
}
