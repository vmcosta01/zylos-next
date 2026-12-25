//! 05 — Execução durável: grava no SQLite, o programa "cai" e outro processo continua.
//!
//! `cargo run -p zylos-exemplos --example 05_retomar_execucao`

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::duravel::Banco;
use zylos_agente::{Agente, Decisao, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;

fn montar() -> Agente {
    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "matematica.calcular".into(),
            argumentos: json!({"expressao": "2 ^ 10"}),
        },
        Some(r) => Volta::Texto(format!("São {r}.")),
    });
    agente(roteiro, Registro::com_embutidas())
}

#[tokio::main]
async fn main() {
    let pasta = tempfile::tempdir().unwrap();
    let caminho = pasta.path().join("execucoes.db");

    // Primeiro "processo": roda até parar esperando aprovação e grava.
    let id = {
        let banco = Banco::abrir(&caminho).unwrap();
        let e = montar()
            .executar(
                PedidoExecucao {
                    espaco_modo: Default::default(),
                    bot: "duravel".into(),
                    sistema: "Faça contas.".into(),
                    tarefa: "Quanto é 2 elevado a 10?".into(),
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
        banco.salvar(&e).unwrap();
        println!(
            "gravada {} em {:?}; o processo termina aqui",
            e.id, e.estado
        );
        e.id
        // agente e banco somem aqui, como numa queda
    };

    // Segundo "processo": abre o mesmo banco, acha a execução e continua.
    let banco = Banco::abrir(&caminho).unwrap();
    let mut e = banco
        .carregar(10)
        .unwrap()
        .into_iter()
        .map(|g| g.execucao)
        .find(|e| e.id == id)
        .expect("a execução está no banco");
    println!("recarregada {} em {:?}", e.id, e.estado);
    montar()
        .retomar(
            &mut e,
            Decisao {
                aprovar: true,
                motivo: None,
                quem: Some("bruno".into()),
                resposta: None,
                valor_usd: None,
                pedido: None,
            },
            CancellationToken::new(),
        )
        .await
        .unwrap();
    banco.salvar(&e).unwrap();
    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    if !modelo_real() {
        assert!(e.resposta.unwrap().contains("1024"));
    }
}
