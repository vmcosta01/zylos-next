//! Ponte entre o decisor e o cérebro do agente.
//!
//! Um [`Perguntador`] que fala com o [`Cerebro`] do zylos-agente: monta
//! uma conversa de uma única mensagem de usuário e devolve o texto da
//! resposta, convertendo erros do provedor em [`ErroDecisor::Indisponivel`].

use std::sync::Arc;

use async_trait::async_trait;
use zylos_decisor::chat::Perguntador;
use zylos_decisor::ErroDecisor;
use zylos_pensar::conversa::Mensagem;

use crate::cerebro::Cerebro;

/// Perguntador que delega a pergunta ao cérebro do agente.
pub struct PerguntadorCerebro {
    /// Cérebro que responde às perguntas.
    cerebro: Arc<dyn Cerebro>,
    /// Nome no formato "provedor/modelo".
    nome: String,
}

impl PerguntadorCerebro {
    /// Cria um perguntador a partir de um cérebro.
    pub fn novo(cerebro: Arc<dyn Cerebro>) -> Self {
        let nome = format!("{}/{}", cerebro.provedor(), cerebro.modelo());
        Self { cerebro, nome }
    }
}

#[async_trait]
impl Perguntador for PerguntadorCerebro {
    /// Nome do perguntador, no formato "provedor/modelo".
    fn nome(&self) -> &str {
        &self.nome
    }

    /// Pergunta ao cérebro, devolvendo o texto da resposta.
    async fn perguntar(&self, sistema: &str, pergunta: &str) -> Result<String, ErroDecisor> {
        let mensagens = [Mensagem::usuario(pergunta)];
        let resposta = self
            .cerebro
            .pensar(sistema, &mensagens, &[])
            .await
            .map_err(|e| ErroDecisor::Indisponivel(format!("{e:?}")))?;
        Ok(resposta.texto())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    /// Cérebro falso que devolve sempre a mesma resposta.
    struct CerebroFalso {
        /// Texto devolvido em cada chamada.
        resposta: String,
    }

    #[async_trait]
    impl Cerebro for CerebroFalso {
        fn provedor(&self) -> &str {
            "falso"
        }

        fn modelo(&self) -> &str {
            "modelo-falso"
        }

        async fn pensar(
            &self,
            _sistema: &str,
            _mensagens: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            Ok(RespostaConversa {
                partes: vec![Parte::texto(&self.resposta)],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    /// Cérebro falso que sempre falha.
    struct CerebroQuebrado;

    #[async_trait]
    impl Cerebro for CerebroQuebrado {
        fn provedor(&self) -> &str {
            "quebrado"
        }

        fn modelo(&self) -> &str {
            "modelo-quebrado"
        }

        async fn pensar(
            &self,
            _sistema: &str,
            _mensagens: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            Err(ErroProvedor::Rede {
                motivo: "sem rede".to_string(),
            })
        }
    }

    #[tokio::test]
    async fn devolve_o_texto_do_cerebro() {
        let cerebro: Arc<dyn Cerebro> = Arc::new(CerebroFalso {
            resposta: r#"{"a": 0.7, "b": 0.3}"#.to_string(),
        });
        let perguntador = PerguntadorCerebro::novo(cerebro);
        assert_eq!(perguntador.nome(), "falso/modelo-falso");
        let resposta = perguntador.perguntar("sistema", "pergunta").await.unwrap();
        assert_eq!(resposta, r#"{"a": 0.7, "b": 0.3}"#);
    }

    #[tokio::test]
    async fn erro_do_provedor_vira_indisponivel() {
        let cerebro: Arc<dyn Cerebro> = Arc::new(CerebroQuebrado);
        let perguntador = PerguntadorCerebro::novo(cerebro);
        let resultado = perguntador.perguntar("sistema", "pergunta").await;
        assert!(matches!(resultado, Err(ErroDecisor::Indisponivel(_))));
    }
}
