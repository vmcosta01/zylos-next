//! 04 — Aprovação humana: a ferramenta só roda depois que uma pessoa aprova.
//!
//! `cargo run -p zylos-exemplos --example 04_aprovacao_humana`

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::{Decisao, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;

#[tokio::main]
async fn main() {
    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "matematica.calcular".into(),
            argumentos: json!({"expressao": "1200 * 0.15"}),
        },
        Some(r) => Volta::Texto(format!("O desconto é {r}.")),
    });
    let agente = agente(roteiro, Registro::com_embutidas());

    // `sempre`: estas ferramentas pedem aprovação mesmo sendo só leitura.
    let mut e = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "financeiro".into(),
                sistema: "Calcule descontos.".into(),
                tarefa: "Qual é 15% de 1200?".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: SecaoAprovacao {
                    sempre: vec!["matematica.calcular".into()],
                    nunca: vec![],
                    ..Default::default()
                },
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;

    assert_eq!(
        e.estado,
        EstadoExecucao::AguardandoAprovacao,
        "erro: {:?}",
        e.erro
    );
    for c in &e.pendentes {
        println!("pedido de aprovação: {} {}", c.nome, c.argumentos);
    }

    // A pessoa aprova (no gateway isso vem do cockpit, da CLI, do Telegram...).
    agente
        .retomar(
            &mut e,
            Decisao {
                aprovar: true,
                motivo: Some("conferido".into()),
                quem: Some("ana".into()),
                resposta: None,
                valor_usd: None,
                pedido: None,
            },
            CancellationToken::new(),
        )
        .await
        .expect("estava aguardando");

    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    if !modelo_real() {
        assert!(e.resposta.unwrap().contains("180"));
    }
}
