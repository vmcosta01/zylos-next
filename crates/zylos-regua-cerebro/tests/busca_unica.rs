//! A busca única (F89.4) e a conferência das origens (F89.5) nas 120 perguntas.

use std::path::Path;
use std::sync::Arc;

use zylos_agente::origens::{self, Decisao, Origens};
use zylos_cerebro::busca;
use zylos_rag::Hash;
use zylos_regua_cerebro::base::{Base, Fonte, Pergunta, TipoPergunta};
use zylos_regua_cerebro::nota::medir_busca;
use zylos_regua_cerebro::unica::Unica;

fn base() -> (Vec<Fonte>, Vec<Pergunta>) {
    let base =
        Base::carregar(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/cerebro")).unwrap();
    (
        base.fontes_prontas().unwrap(),
        base.perguntas_prontas().unwrap(),
    )
}

fn decidir(o: &mut Origens, texto: &str, pergunta: &str) -> Decisao {
    let p = origens::conferir(o, texto, pergunta, true);
    origens::decidir(o, texto, p)
}

/// O aceite do 89.4. `--nocapture` mostra as linhas de `evals/cerebro/RESULTADO.md`.
#[tokio::test]
async fn acerta_a_origem_em_85_por_cento_sem_misturar_cliente() {
    let (fontes, perguntas) = base();
    let unica = Unica::nova(Arc::new(Hash::default()), &fontes)
        .await
        .unwrap();
    let mut melhor_sozinho = 0.0_f64;
    for l in &unica.0 {
        let so_ele = Unica(vec![l.clone()]);
        let nota = medir_busca(&so_ele, &fontes, &perguntas).await.unwrap();
        melhor_sozinho = melhor_sozinho.max(nota.geral.acerto_5);
    }
    let nota = medir_busca(&unica, &fontes, &perguntas).await.unwrap();
    for (tipo, n) in nota.tipos.iter().chain([(&"geral", &nota.geral)]) {
        println!(
            "| busca única | {tipo} | {:.2} | {:.2} | {:.2} | {:.2} |",
            n.acerto_1, n.acerto_5, n.mrr_10, n.vazamento
        );
    }
    println!("melhor lugar sozinho: {melhor_sozinho:.2}");
    assert!(nota.geral.acerto_5 >= 0.85, "{:?}", nota.geral);
    assert!(nota.geral.acerto_5 > melhor_sozinho);
    assert_eq!(nota.geral.vazamento, 0.0);
}

/// Quem copia o trecho e põe a marca passa sempre; quem inventa a origem ou o número, nunca.
#[tokio::test]
async fn conferencia_aceita_a_copia_fiel_e_nunca_deixa_sair_origem_inventada() {
    let (fontes, perguntas) = base();
    let unica = Unica::nova(Arc::new(Hash::default()), &fontes)
        .await
        .unwrap();
    for p in &perguntas {
        let r = busca::buscar(&unica.0, &p.pergunta, Some(&p.cliente), 5).await;
        let mut o = Origens::default();
        o.guardar(&r.dados(None));
        let fiel: String = r
            .achados
            .iter()
            .map(|a| format!("{} [{}]\n", a.trecho, a.marca()))
            .collect();
        match decidir(&mut o, &fiel, &p.pergunta) {
            Decisao::Entregar(t, _) => assert!(!t.contains("[c-") && !t.contains("Aviso"), "{t}"),
            Decisao::Voltar(nota, _) => panic!("{}: {nota}", p.id),
        }

        let falsa = "O valor é 987.654,32 [c-000000].";
        assert!(matches!(
            decidir(&mut o, falsa, &p.pergunta),
            Decisao::Voltar(..)
        ));
        let Decisao::Entregar(t, _) = decidir(&mut o, falsa, &p.pergunta) else {
            panic!("só volta uma vez")
        };
        assert!(
            !t.contains("c-000000") && !t.contains(origens::TITULO),
            "{t}"
        );

        if let Some(a) = r.achados.first() {
            let numero = format!("O valor é 987.654,32 [{}].", a.marca());
            let c = origens::conferir(&o, &numero, &p.pergunta, true);
            assert_eq!(c.numeros, ["987654,32"]);
        }
    }
}

/// F89.16: com 5 trechos por parte, chega o trecho de cada assunto (sem dividir, em 29 das 35), e
/// a pergunta de um assunto só não é dividida.
#[tokio::test]
async fn pergunta_de_varios_assuntos_recebe_o_trecho_de_cada_um() {
    let (fontes, perguntas) = base();
    let unica = Unica::nova(Arc::new(Hash::default()), &fontes)
        .await
        .unwrap();
    let junto = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    for p in &perguntas {
        let r = busca::buscar(&unica.0, &p.pergunta, Some(&p.cliente), 5).await;
        if p.tipo != TipoPergunta::Varios {
            assert!(
                r.partes.is_empty() && r.achados.len() <= 5,
                "{}",
                p.pergunta
            );
            continue;
        }
        for o in &p.origens {
            let veio = r
                .achados
                .iter()
                .any(|a| a.id == o.fonte && junto(&a.trecho).contains(&junto(&o.trecho)));
            assert!(veio, "{}: {}", p.id, o.trecho);
        }
    }
}
