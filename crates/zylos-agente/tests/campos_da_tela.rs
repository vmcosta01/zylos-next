//! Defeito 244: quem vai montar uma tela ao vivo vê os campos que a `Query` dela recebe.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{
    interface, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida,
};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Chama as ferramentas na ordem, uma por passo, e termina.
struct Roteiro(Mutex<VecDeque<&'static str>>);

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let nome = self.0.lock().unwrap().pop_front();
        Ok(RespostaConversa {
            partes: vec![Parte::texto("pronto")],
            motivo_parada: match nome {
                Some(_) => MotivoParada::Ferramenta,
                None => MotivoParada::Fim,
            },
            chamadas: nome
                .map(|nome| ChamadaFerramenta {
                    id: nome.to_string(),
                    nome: nome.to_string(),
                    argumentos: json!({}),
                })
                .into_iter()
                .collect(),
            uso: None,
        })
    }
}

struct Fixa(Perfil);

#[async_trait]
impl Ferramenta for Fixa {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto("contrato.pdf").com_dados(json!({"itens": [{"caminho": "contrato.pdf"}]})))
    }
}

/// O que o modelo recebeu da última ferramenta do roteiro.
async fn ultima(roteiro: &[&'static str], efeito: Efeito) -> String {
    let mut registro = Registro::default();
    let esquema = json!({"type": "object"});
    registro
        .registrar(Fixa(Perfil::novo("teste.listar", "", esquema, efeito)))
        .unwrap();
    registro.registrar(interface::Tela::default()).unwrap();
    let roteiro = Roteiro(Mutex::new(roteiro.iter().copied().collect()));
    let pedido = PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "x".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let e = Agente::novo(Arc::new(roteiro), registro)
        .executar(pedido, CancellationToken::new())
        .await;
    let ultima = e.mensagens.iter().rev().find_map(|m| match m {
        Mensagem::ResultadoFerramenta { partes, .. } => Some(partes.clone()),
        _ => None,
    });
    interface::texto(&ultima.unwrap())
}

#[tokio::test]
async fn os_campos_aparecem_so_para_quem_leu_o_guia() {
    let campos = "Numa Query chega assim: {";
    let guiado = ultima(&["interface.tela", "teste.listar"], Efeito::Leitura).await;
    assert!(guiado.contains(campos), "{guiado}");
    assert!(guiado.contains("itens: [{caminho: texto}]"), "{guiado}");
    let sem_guia = ultima(&["teste.listar"], Efeito::Leitura).await;
    assert!(!sem_guia.contains(campos), "{sem_guia}");
}

#[tokio::test]
async fn os_campos_de_fora_ficam_dentro_da_cerca() {
    let t = ultima(&["interface.tela", "teste.listar"], Efeito::Rede).await;
    let campos = t.find("Numa Query chega assim").expect("os campos");
    println!("{t}");
    assert!(t[..campos].contains("contrato.pdf"), "{t}");
    assert!(t[campos..].contains("externo"), "a cerca fecha depois: {t}");
}
