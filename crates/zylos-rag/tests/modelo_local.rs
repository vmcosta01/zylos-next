//! O modelo local de verdade (F22.1). Precisa dos arquivos em `ZYLOS_MODELOS_DIR`
//! (`zylos modelos baixar` ou o job `rag-modelo` do CI, que guarda o modelo em cache).
//! Sem o modelo, os testes avisam e passam — a não ser que `ZYLOS_EXIGIR_MODELO=1`
//! (o CI liga), e aí falham.
#![cfg(feature = "local")]

use std::sync::Arc;

use zylos_rag::embeddings_onnx::{especificacao_do_ambiente, pasta_modelos, Local};
use zylos_rag::{cosseno, Embeddings, Indice};

fn modelo() -> Option<Local> {
    let amb = |k: &str| std::env::var(k).ok();
    let l = Local::com(
        especificacao_do_ambiente(&amb),
        &pasta_modelos(&amb),
        false,
        None,
    );
    if l.presente() {
        return Some(l);
    }
    if std::env::var("ZYLOS_EXIGIR_MODELO").as_deref() == Ok("1") {
        panic!(
            "ZYLOS_EXIGIR_MODELO=1 e o modelo não está em {}",
            l.pasta().display()
        );
    }
    eprintln!(
        "modelo local ausente em {}; teste pulado (rode `zylos modelos baixar`)",
        l.pasta().display()
    );
    None
}

#[tokio::test]
async fn entende_significado_em_portugues() {
    let Some(l) = modelo() else { return };
    let e = *l.especificacao();
    assert_eq!(l.nome(), e.nome);
    let q = l
        .vetores_consulta(&["como cancelar um contrato de aluguel?".into()])
        .await
        .unwrap()
        .remove(0);
    let t = l
        .vetores(&[
            "A rescisão da locação pode ser pedida pelo inquilino com aviso prévio de 30 dias."
                .into(),
            "Receita de bolo de chocolate com cobertura de brigadeiro.".into(),
            "Tenancy termination: the tenant may end the lease with 30 days notice.".into(),
        ])
        .await
        .unwrap();
    assert_eq!(q.len(), e.dimensao);
    let (locacao, bolo, ingles) = (cosseno(&q, &t[0]), cosseno(&q, &t[1]), cosseno(&q, &t[2]));
    // Sem nenhuma palavra em comum ("cancelar"/"rescisão", "aluguel"/"locação"), o
    // trecho certo ganha; o mesmo em inglês também.
    assert!(locacao > bolo + 0.03, "locação {locacao} x bolo {bolo}");
    assert!(ingles > bolo, "inglês {ingles} x bolo {bolo}");
    assert!(locacao > e.limiar, "{locacao}");
}

#[tokio::test]
async fn lote_e_um_a_um_dao_o_mesmo_vetor() {
    let Some(l) = modelo() else { return };
    let textos: Vec<String> = (0..70)
        .map(|i| {
            format!(
                "Texto número {i} sobre {}",
                "assuntos variados ".repeat(i % 7)
            )
        })
        .collect();
    let juntos = l.vetores(&textos).await.unwrap();
    assert_eq!(juntos.len(), 70);
    for i in [0, 33, 69] {
        let so = l.vetores(&[textos[i].clone()]).await.unwrap().remove(0);
        let c = cosseno(&so, &juntos[i]);
        // A quantização dinâmica (int8) calcula a escala sobre o lote inteiro, então
        // o enchimento muda um pouco o vetor; a máscara garante que é só isso.
        assert!(c > 0.99, "texto {i}: {c}");
    }
}

#[tokio::test]
async fn indice_acha_por_significado_sem_palavra_em_comum() {
    let Some(l) = modelo() else { return };
    let i = Indice::em_memoria(Arc::new(l)).unwrap();
    for (nome, texto) in [
        (
            "ferias",
            "O funcionário tem direito a trinta dias de descanso remunerado por ano trabalhado.",
        ),
        (
            "bolo",
            "Misture farinha, ovos e chocolate e leve ao forno por quarenta minutos.",
        ),
        (
            "carro",
            "Troque o óleo do motor a cada dez mil quilômetros rodados.",
        ),
    ] {
        i.adicionar("c", nome, "teste", texto).await.unwrap();
    }
    let r = i.buscar("c", "quantas férias eu ganho?", 3).await.unwrap();
    assert_eq!(r[0].documento, "ferias", "{r:#?}");
    let r = i.buscar("c", "manutenção do veículo", 3).await.unwrap();
    assert_eq!(r[0].documento, "carro", "{r:#?}");
}

/// O reordenador de verdade (F22.5): o trecho que responde fica acima do que só
/// repete palavras da pergunta.
#[tokio::test]
async fn reordenador_poe_a_resposta_em_cima() {
    use zylos_rag::embeddings_onnx::{Reordenador, JINA_V2};
    use zylos_rag::Reordenar;
    let amb = |k: &str| std::env::var(k).ok();
    let r = Reordenador::com(JINA_V2, &pasta_modelos(&amb), false, None);
    if !r.presente() {
        if std::env::var("ZYLOS_EXIGIR_MODELO").as_deref() == Ok("1") {
            panic!(
                "ZYLOS_EXIGIR_MODELO=1 e o reordenador não está em {}",
                r.pasta().display()
            );
        }
        eprintln!("reordenador ausente; teste pulado");
        return;
    }
    let textos = vec![
        "Quantos dias de férias? A pergunta sobre dias aparece no formulário.".to_string(),
        "Cada colaborador tem direito a 30 dias corridos de descanso remunerado por ano."
            .to_string(),
    ];
    let n = r
        .notas("quantos dias de férias eu tenho por ano", &textos)
        .await
        .unwrap();
    assert_eq!(n.len(), 2);
    assert!(n[1] > n[0], "notas {n:?}");
}
