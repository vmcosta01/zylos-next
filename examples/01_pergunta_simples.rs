//! 01 — Uma pergunta simples ao agente, sem ferramenta.
//!
//! `cargo run -p zylos-exemplos --example 01_pergunta_simples`
//! (com `ZYLOS_BOT=meu-bot` usa um modelo de verdade)

use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;

#[tokio::main]
async fn main() {
    let roteiro = CerebroRoteiro::novo(|_| Volta::Texto("A capital do Brasil é Brasília.".into()));
    let agente = agente(roteiro, Registro::novo());

    let execucao = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "exemplo".into(),
                sistema: "Você responde em uma frase.".into(),
                tarefa: "Qual é a capital do Brasil?".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;

    println!("estado: {:?}", execucao.estado);
    println!(
        "resposta: {}",
        execucao.resposta.clone().unwrap_or_default()
    );
    assert_eq!(
        execucao.estado,
        EstadoExecucao::Concluida,
        "erro: {:?}",
        execucao.erro
    );
    if !modelo_real() {
        assert!(execucao.resposta.unwrap().contains("Brasília"));
    }
}
