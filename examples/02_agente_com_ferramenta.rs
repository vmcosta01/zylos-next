//! 02 — O agente usa uma ferramenta embutida (`matematica.calcular`) e responde com o resultado.
//!
//! `cargo run -p zylos-exemplos --example 02_agente_com_ferramenta`

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao, TipoPasso};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;

#[tokio::main]
async fn main() {
    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "matematica.calcular".into(),
            argumentos: json!({"expressao": "17 * 23"}),
        },
        Some(r) => Volta::Texto(format!("Dá {r}.")),
    });
    // As embutidas não tocam disco nem rede: relógio, matemática, texto, JSON...
    let agente = agente(roteiro, Registro::com_embutidas());

    let e = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "calculadora".into(),
                sistema: "Use as ferramentas para contas.".into(),
                tarefa: "Quanto é 17 * 23?".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    zylos_exemplos::gravar_para_portao(&e);

    for p in &e.passos {
        println!("passo {} {:?}: {}", p.numero, p.tipo, p.detalhe);
    }
    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    assert!(e.passos.iter().any(|p| p.tipo == TipoPasso::Ferramenta));
    if !modelo_real() {
        assert!(e.resposta.unwrap().contains("391"));
    }
}
