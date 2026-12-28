//! 06 — Subagentes: o agente principal delega uma parte do trabalho com `agente.delegar`.
//!
//! O `Delegador` decide como a filha roda. No gateway ela é uma execução durável com
//! rastro próprio; aqui, para mostrar o contrato, ela roda no mesmo processo.
//!
//! `cargo run -p zylos-exemplos --example 06_subagentes`

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::json;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use zylos_agente::subagentes::{Delegado, Delegador, PedidoDelegacao};
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;

/// Roda cada filha como um agente com a calculadora.
#[derive(Default)]
struct DelegadorLocal {
    filhas: Mutex<HashMap<String, tokio::task::JoinHandle<Delegado>>>,
}

#[async_trait]
impl Delegador for DelegadorLocal {
    async fn iniciar(&self, p: PedidoDelegacao) -> Result<String, String> {
        let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
            None => Volta::Ferramenta {
                nome: "matematica.calcular".into(),
                argumentos: json!({"expressao": "365 * 24"}),
            },
            Some(r) => Volta::Texto(format!("Um ano tem {r} horas.")),
        });
        let filha = agente(roteiro, Registro::com_embutidas());
        let pedido = PedidoExecucao {
            espaco_modo: Default::default(),
            bot: p.perfil.unwrap_or(p.bot_pai),
            sistema: "Você é um subagente que faz contas.".into(),
            tarefa: p.tarefa,
            historico: vec![],
            limites: limites(),
            aprovacao: Default::default(),
            conversa_id: None,
        };
        let id = format!("filha-de-{}", p.pai_id);
        let i = id.clone();
        let tarefa = tokio::spawn(async move {
            let e = filha.executar(pedido, CancellationToken::new()).await;
            Delegado {
                execucao_id: i,
                sem_testar: e.deixou_sem_testar(),
                estado: e.estado,
                resposta: e.resposta,
                erro: e.erro,
                gasto: e.gasto,
                fontes_lidas: e.fontes_lidas.into_iter().collect(),
                segundos_parado: 0.0,
            }
        });
        self.filhas.lock().await.insert(id.clone(), tarefa);
        Ok(id)
    }

    async fn esperar(&self, id: &str, _cancelar: CancellationToken) -> Delegado {
        let t = self.filhas.lock().await.remove(id).expect("filha existe");
        t.await.expect("a filha não entrou em pânico")
    }
}

#[tokio::main]
async fn main() {
    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "agente.delegar".into(),
            argumentos: json!({"tarefa": "Quantas horas tem um ano de 365 dias?", "perfil": "contador"}),
        },
        Some(r) => Volta::Texto(format!("Resumo do subagente: {r}")),
    });
    let chefe = agente(roteiro, Registro::com_embutidas())
        .com_delegador(Arc::new(DelegadorLocal::default()), 0);
    let e = chefe
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "chefe".into(),
                sistema: "Delegue contas a um subagente.".into(),
                tarefa: "Descubra quantas horas tem um ano.".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    if !modelo_real() {
        assert!(e.resposta.unwrap().contains("8760"));
    }
}
