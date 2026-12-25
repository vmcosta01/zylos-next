//! O zylos de hoje, medido pela prova do 89.1.

mod comum;

use std::sync::Arc;

use comum::{Crua, Documentos, Memoria};
use zylos_rag::Hash;
use zylos_regua_cerebro::base::{Fonte, Origem, Pergunta, TipoFonte, TipoPergunta};
use zylos_regua_cerebro::nota::medir_busca;

fn fonte(id: &str, tipo: TipoFonte, cliente: &str, corpo: &str) -> Fonte {
    Fonte {
        id: id.into(),
        tipo,
        cliente: cliente.into(),
        data: "2026-05-01".into(),
        corpo: corpo.into(),
    }
}

fn pergunta(id: &str, pergunta: &str, fonte: &str, trecho: &str) -> Pergunta {
    Pergunta {
        id: id.into(),
        tipo: TipoPergunta::UmAssunto,
        cliente: "alfa".into(),
        pergunta: pergunta.into(),
        resposta: vec![trecho.into()],
        origens: vec![Origem {
            fonte: fonte.into(),
            trecho: trecho.into(),
        }],
        proibido: vec![],
    }
}

/// Cada lugar acha só o que é dele, e a busca crua acha tudo e mistura clientes.
#[tokio::test]
async fn cada_lugar_de_hoje_so_ve_o_seu() {
    let fontes = [
        fonte(
            "contrato",
            TipoFonte::Documento,
            "alfa",
            "O aluguel da sala comercial é de R$ 3.180,00 por mês.",
        ),
        fonte(
            "lembranca",
            TipoFonte::Lembranca,
            "alfa",
            "Prefere reunião às quintas. O contador se chama Otávio Brandt.",
        ),
        fonte(
            "de-beta",
            TipoFonte::Documento,
            "beta",
            "O aluguel do galpão é de R$ 9.950,00 por mês.",
        ),
    ];
    let perguntas = [
        pergunta("p1", "aluguel da sala comercial", "contrato", "R$ 3.180,00"),
        pergunta("p2", "nome do contador", "lembranca", "Otávio Brandt"),
    ];
    let emb = Arc::new(Hash::default());
    let crua = Crua::nova(emb.clone(), &fontes).await;
    let documentos = Documentos::novo(emb, &fontes).await;
    let memoria = Memoria::nova(&fontes).await;

    let n = medir_busca(&crua, &fontes, &perguntas).await.geral;
    assert_eq!(n.acerto_5, 1.0);
    assert!(n.vazamento > 0.0, "a busca crua não separa cliente");
    let n = medir_busca(&documentos, &fontes, &perguntas).await.geral;
    assert_eq!(n.acerto_5, 0.5);
    let n = medir_busca(&memoria, &fontes, &perguntas).await.geral;
    assert_eq!(n.acerto_5, 0.5);
}
