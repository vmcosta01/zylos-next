//! O zylos de hoje, medido pela prova do 89.1.

use std::path::Path;
use std::sync::Arc;

use zylos_rag::Hash;
use zylos_regua_cerebro::base::{Base, Fonte, Origem, Pergunta, TipoFonte, TipoPergunta};
use zylos_regua_cerebro::hoje::{Memoria, NoIndice};
use zylos_regua_cerebro::nota::{medir_busca, NotaBusca, PorTipo};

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
    let crua = NoIndice::tudo(emb.clone(), &fontes).await.unwrap();
    let documentos = NoIndice::documentos(emb.clone(), &fontes).await.unwrap();
    let memoria = Memoria::nova(emb, &fontes).await.unwrap();

    let n = medir_busca(&crua, &fontes, &perguntas).await.unwrap().geral;
    assert_eq!(n.acerto_5, 1.0);
    assert!(n.vazamento > 0.0, "a busca crua não separa cliente");
    let n = medir_busca(&documentos, &fontes, &perguntas)
        .await
        .unwrap()
        .geral;
    assert_eq!(n.acerto_5, 0.5);
    let n = medir_busca(&memoria, &fontes, &perguntas)
        .await
        .unwrap()
        .geral;
    assert_eq!(n.acerto_5, 0.5);
}

fn escritorio() -> Base {
    Base::carregar(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/cerebro")).unwrap()
}

async fn nota_crua(fontes: &[Fonte], base: &Base) -> PorTipo<NotaBusca> {
    let crua = NoIndice::tudo(Arc::new(Hash::default()), fontes)
        .await
        .unwrap();
    medir_busca(&crua, fontes, &base.perguntas_prontas().unwrap())
        .await
        .unwrap()
}

/// A nota de hoje em cada lugar. `--nocapture` mostra a tabela de `evals/cerebro/RESULTADO.md`.
#[tokio::test]
async fn nota_de_hoje_no_escritorio() {
    let base = escritorio();
    let fontes = base.fontes_prontas().unwrap();
    let perguntas = base.perguntas_prontas().unwrap();
    let emb = Arc::new(Hash::default());
    let documentos = NoIndice::documentos(emb.clone(), &fontes).await.unwrap();
    let memoria = Memoria::nova(emb, &fontes).await.unwrap();
    let crua = nota_crua(&fontes, &base).await;
    let documentos = medir_busca(&documentos, &fontes, &perguntas).await.unwrap();
    let memoria = medir_busca(&memoria, &fontes, &perguntas).await.unwrap();
    println!("| lugar | tipo | acerto@1 | acerto@5 | MRR@10 | mistura de cliente |");
    println!("|---|---|---|---|---|---|");
    for (lugar, nota) in [
        ("tudo junto", &crua),
        ("documentos", &documentos),
        ("lembranças", &memoria),
    ] {
        for (tipo, n) in nota.tipos.iter().chain([(&"geral", &nota.geral)]) {
            println!(
                "| {lugar} | {tipo} | {:.2} | {:.2} | {:.2} | {:.2} |",
                n.acerto_1, n.acerto_5, n.mrr_10, n.vazamento
            );
        }
    }
    assert!(crua.geral.acerto_5 > documentos.geral.acerto_5);
    assert!(crua.geral.acerto_5 > memoria.geral.acerto_5);
}

// Mudanças de propósito (34.20): cada uma tem um efeito conhecido na nota.

#[tokio::test]
async fn apagar_uma_fonte_derruba_so_as_perguntas_dela() {
    let mut base = escritorio();
    let apagada = "metal-rio-1";
    base.perguntas
        .retain(|p| p.origens.iter().any(|o| o.fonte == apagada));
    let todas = base.fontes_prontas().unwrap();
    assert!(nota_crua(&todas, &base).await.geral.acerto_5 > 0.0);
    let sem: Vec<Fonte> = todas.into_iter().filter(|f| f.id != apagada).collect();
    assert_eq!(nota_crua(&sem, &base).await.geral.acerto_5, 0.0);
}

#[tokio::test]
async fn trocar_um_fato_derruba_quem_guardou_o_valor_velho() {
    let mut base = escritorio();
    base.perguntas.retain(|p| p.id == "p-condominio-ipe-12");
    let velhas = base.fontes_prontas().unwrap();
    assert_eq!(nota_crua(&velhas, &base).await.geral.acerto_5, 1.0);
    base.fatos.get_mut("condominio_ipe_cota_v2").unwrap().valor = "R$ 1.007,77".into();
    assert_eq!(nota_crua(&velhas, &base).await.geral.acerto_5, 0.0);
    let novas = base.fontes_prontas().unwrap();
    assert_eq!(nota_crua(&novas, &base).await.geral.acerto_5, 1.0);
}

#[tokio::test]
async fn embaralhar_a_entrada_nao_muda_a_nota() {
    let base = escritorio();
    let mut fontes = base.fontes_prontas().unwrap();
    let antes = nota_crua(&fontes, &base).await.geral;
    fontes.reverse();
    let depois = nota_crua(&fontes, &base).await.geral;
    assert_eq!(antes.acerto_5, depois.acerto_5);
    assert_eq!(antes.mrr_10, depois.mrr_10);
}

/// A mesma fonte importada quatro vezes ocupa o lugar das outras: a nota tem de cair.
#[tokio::test]
async fn repetir_uma_fonte_empurra_as_outras() {
    let base = escritorio();
    let mut fontes = base.fontes_prontas().unwrap();
    let antes = nota_crua(&fontes, &base).await.geral;
    for id in ["prado-trab-1", "prado-loc-1", "lucia-tavora-1"] {
        let original = fontes.iter().find(|f| f.id == id).unwrap().clone();
        fontes.extend((1..=4).map(|n| Fonte {
            id: format!("{id}-copia-{n}"),
            ..original.clone()
        }));
    }
    let depois = nota_crua(&fontes, &base).await.geral;
    assert!(depois.acerto_5 < antes.acerto_5);
}
