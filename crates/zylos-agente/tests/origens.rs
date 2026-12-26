//! F89.5: a resposta que saiu da busca única passa pela conferência das origens no laço.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro {
    falas: Mutex<VecDeque<RespostaConversa>>,
    /// O último pedido que chegou ao modelo.
    ultimo: Mutex<String>,
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        _: &str,
        msgs: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        *self.ultimo.lock().unwrap() = format!("{:?}", msgs.last());
        Ok(self
            .falas
            .lock()
            .unwrap()
            .pop_front()
            .expect("o roteiro acabou"))
    }
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn busca() -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "c1".into(),
            nome: "cerebro.buscar".into(),
            argumentos: json!({"pergunta": "reajuste"}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

struct Busca(Perfil);

#[async_trait]
impl Ferramenta for Busca {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(
            Saida::texto("[c-aaaaaa] caderno › Aluguel\nO reajuste ficou em 5%.").com_dados(
                json!({"marcas": true, "fontes": [{
                    "marca": "c-aaaaaa", "colecao": "caderno", "documento": "Aluguel",
                    "data": "2026-03-10", "trecho": "O reajuste ficou em 5%.",
                }]}),
            ),
        )
    }
}

async fn rodar(falas: Vec<RespostaConversa>) -> (Execucao, String) {
    let mut r = Registro::com_embutidas();
    r.registrar(Busca(Perfil::novo(
        "cerebro.buscar",
        "busca",
        json!({"type": "object", "properties": {"pergunta": {"type": "string"}}}),
        Efeito::Leitura,
    )))
    .unwrap();
    let modelo = Arc::new(Roteiro {
        falas: Mutex::new(falas.into()),
        ultimo: Mutex::default(),
    });
    let pedido = PedidoExecucao {
        bot: "ana".into(),
        sistema: "teste".into(),
        tarefa: "qual foi o reajuste?".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let e = Agente::novo(modelo.clone(), r)
        .executar(pedido, CancellationToken::new())
        .await;
    let ultimo = modelo.ultimo.lock().unwrap().clone();
    (e, ultimo)
}

#[tokio::test]
async fn resposta_com_origem_sai_com_a_lista() {
    let (e, _) = rodar(vec![busca(), texto("Foi de 5% [c-aaaaaa].")]).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(
        e.resposta.as_deref(),
        Some("Foi de 5% [1].\n\nDe onde veio:\n\n- [1] Aluguel · caderno · 10/03/2026: “O reajuste ficou em 5%.”")
    );
}

#[tokio::test]
async fn origem_inventada_volta_ao_modelo_e_a_corrigida_e_entregue() {
    let falas = vec![
        busca(),
        texto("Foi de 9% [c-ffffff]."),
        texto("Foi de 5% [c-aaaaaa]."),
    ];
    let (e, ultimo) = rodar(falas).await;
    assert!(ultimo.contains("c-ffffff"), "{ultimo}");
    assert!(e.resposta.unwrap().starts_with("Foi de 5% [1]."));
}

#[tokio::test]
async fn modelo_teimoso_nao_entrega_origem_inventada() {
    let falas = vec![
        busca(),
        texto("Foi de 9% [c-ffffff]."),
        texto("Foi de 9% [c-ffffff]."),
    ];
    let (e, _) = rodar(falas).await;
    let r = e.resposta.unwrap();
    assert!(
        !r.contains("c-ffffff") && !r.contains("De onde veio"),
        "{r}"
    );
    assert!(r.contains("Aviso"), "{r}");
}
