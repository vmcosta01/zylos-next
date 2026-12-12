//! F57.11 (a)+(b): o que vai fixo para o modelo (sistema e lista de ferramentas) sai igual
//! byte a byte em inícios seguidos e não traz data, hora, caminho de usuário nem id, que
//! quebrariam o cache de prompt. Confere o texto já montado pelo agente, não o arquivo fonte.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::cache::valores_variaveis;
use zylos_pensar::conversa::{
    DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Guarda o sistema e as ferramentas da primeira chamada e responde na hora.
#[derive(Default)]
struct Gravador {
    primeira: Mutex<Option<(String, String)>>,
}

#[async_trait]
impl Cerebro for Gravador {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        sistema: &str,
        _: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let mut p = self.primeira.lock().unwrap();
        if p.is_none() {
            let lista: Vec<_> = ferramentas
                .iter()
                .map(|f| serde_json::json!([f.nome, f.descricao, f.esquema]))
                .collect();
            *p = Some((sistema.to_string(), serde_json::to_string(&lista).unwrap()));
        }
        Ok(RespostaConversa {
            partes: vec![Parte::texto("pronto")],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: None,
        })
    }
}

async fn inicio(tarefa: &str) -> (String, String) {
    let g = Arc::new(Gravador::default());
    let a = Agente::novo(g.clone(), Registro::com_embutidas());
    a.executar(
        PedidoExecucao {
            bot: "assistente".into(),
            sistema: "Você é um assistente.".into(),
            tarefa: tarefa.into(),
            historico: vec![],
            limites: Limites::default(),
            aprovacao: SecaoAprovacao::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        },
        CancellationToken::new(),
    )
    .await;
    let p = g.primeira.lock().unwrap().clone();
    p.expect("o modelo foi chamado")
}

#[tokio::test]
async fn cinco_inicios_mandam_os_mesmos_bytes_fixos() {
    let primeiro = inicio("tarefa 0").await;
    for i in 1..5 {
        // Tarefas diferentes, como conversas novas: o fixo não pode mudar.
        assert_eq!(inicio(&format!("tarefa {i}")).await, primeiro, "início {i}");
    }
    let (sistema, ferramentas) = primeiro;
    assert!(!ferramentas.is_empty());
    for texto in [&sistema, &ferramentas] {
        let achados = valores_variaveis(texto);
        assert!(
            achados.is_empty(),
            "valor que muda entre inícios no texto fixo: {achados:?}"
        );
    }
}
