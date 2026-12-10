//! O armazém em arquivo: sobrevive ao reinício e acha pelo significado (embeddings falsos
//! que juntam sinônimos), não só pelas palavras.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::json;
use zylos_grafo::{Armazem, ArmazemEmPasta};

/// Dimensões: [comida, viagem]. "pizza" e "jantar" são comida; "avião" e "férias", viagem.
struct Falso;

#[async_trait]
impl zylos_rag::Embeddings for Falso {
    fn nome(&self) -> String {
        "falso".into()
    }
    async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
        Ok(textos
            .iter()
            .map(|t| {
                let t = t.to_lowercase();
                let c = ["pizza", "jantar", "comida"]
                    .iter()
                    .filter(|p| t.contains(*p))
                    .count();
                let v = ["avião", "férias", "viagem"]
                    .iter()
                    .filter(|p| t.contains(*p))
                    .count();
                vec![c as f32 + 0.01, v as f32 + 0.01]
            })
            .collect())
    }
    fn limiar(&self) -> f32 {
        0.5
    }
}

#[tokio::test]
async fn guarda_reabre_e_acha_pelo_significado() {
    let d = tempfile::tempdir().unwrap();
    let arq = d.path().join("armazem.json");
    let ana = vec!["usuario".to_string(), "ana".to_string()];
    {
        let a = ArmazemEmPasta::novo(&arq, Some(Arc::new(Falso))).unwrap();
        a.guardar(&ana, "gosto", json!("ama pizza de calabresa"))
            .await
            .unwrap();
        a.guardar(&ana, "plano", json!("férias em julho, de avião"))
            .await
            .unwrap();
        a.guardar(&["usuario".into(), "bia".into()], "gosto", json!("pizza"))
            .await
            .unwrap();
    }
    let a = ArmazemEmPasta::novo(&arq, Some(Arc::new(Falso))).unwrap();
    assert_eq!(
        a.obter(&ana, "gosto").await.unwrap().unwrap().valor,
        json!("ama pizza de calabresa")
    );
    // "jantar" não aparece em nenhum item: só o significado acha.
    let r = a
        .buscar(&ana, Some("o que fazer no jantar"), 5)
        .await
        .unwrap();
    assert_eq!(r.len(), 1, "{r:?}");
    assert_eq!(r[0].chave, "gosto");
    let r = a.buscar(&ana, Some("viagem"), 5).await.unwrap();
    assert_eq!(r[0].chave, "plano");
    // Espaço de outro usuário não aparece.
    assert_eq!(a.buscar(&ana, None, 10).await.unwrap().len(), 2);
    assert!(a.apagar(&ana, "plano").await.unwrap());
    let a = ArmazemEmPasta::novo(&arq, None).unwrap();
    assert!(a.obter(&ana, "plano").await.unwrap().is_none());
    // Sem embeddings, só as palavras.
    assert!(a.buscar(&ana, Some("jantar"), 5).await.unwrap().is_empty());
}
