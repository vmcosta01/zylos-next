//! O reordenador (F22.3) na busca: sobe o trecho que ele acha relevante, mistura com a
//! posição da fusão e pode ser desligado por busca.

use std::sync::Arc;

use async_trait::async_trait;
use zylos_rag::{Hash, Indice, OpcoesBusca, Reordenar};

/// Dá nota alta a quem fala de "reembolso".
struct Falso;

#[async_trait]
impl Reordenar for Falso {
    fn nome(&self) -> String {
        "falso".into()
    }

    async fn notas(&self, _consulta: &str, textos: &[String]) -> Result<Vec<f32>, String> {
        Ok(textos
            .iter()
            .map(|t| if t.contains("reembolso") { 10.0 } else { 0.0 })
            .collect())
    }
}

async fn indice(com: bool) -> Indice {
    let mut i = Indice::em_memoria(Arc::new(Hash::default())).unwrap();
    if com {
        i = i.com_reordenador(Arc::new(Falso));
    }
    for (n, t) in [
        (
            "a.md",
            "# Prazo\nO prazo de entrega do pedido é de dez dias úteis.",
        ),
        (
            "b.md",
            "# Prazo\nPrazo do pedido: o prazo conta a partir do pagamento do pedido.",
        ),
        (
            "c.md",
            "# Devolução\nO reembolso sai em até cinco dias depois que o produto chega.",
        ),
    ] {
        i.adicionar("c", n, "teste", t).await.unwrap();
    }
    i
}

#[tokio::test]
async fn reordenador_sobe_o_trecho_relevante() {
    let consulta = "prazo do pedido devolvido";
    let sem = indice(false).await.buscar("c", consulta, 3).await.unwrap();
    assert_ne!(
        sem[0].documento, "c.md",
        "sem reordenador o reembolso não vem primeiro"
    );
    assert!(sem.iter().all(|a| a.nota_reordenador.is_none()));

    let ind = indice(true).await;
    let com = ind.buscar("c", consulta, 3).await.unwrap();
    assert_eq!(com[0].documento, "c.md");
    assert_eq!(com[0].nota_reordenador, Some(10.0));

    let desligado = ind
        .buscar_com(
            "c",
            consulta,
            3,
            &OpcoesBusca {
                reordenar: false,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(
        desligado.iter().map(|a| &a.documento).collect::<Vec<_>>(),
        sem.iter().map(|a| &a.documento).collect::<Vec<_>>()
    );
}
