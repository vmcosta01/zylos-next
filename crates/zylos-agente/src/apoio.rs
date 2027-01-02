//! O modelo barato do bot (`[modelos] resumo`) emprestado às ferramentas (F92.1), como a busca de
//! código pelo sentido. O que ele gasta volta nos dados da ferramenta e entra na execução.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::busca_sentido::{Gasto, ModeloDeApoio};

use crate::lote_modelo::{em_lote, Regra};
use crate::{Cerebro, Precificador};

pub(crate) struct Apoio {
    pub cerebro: Arc<dyn Cerebro>,
    pub precificador: Option<Arc<dyn Precificador>>,
}

#[async_trait]
impl ModeloDeApoio for Apoio {
    fn modelo(&self) -> &str {
        self.cerebro.modelo()
    }

    async fn perguntar(
        &self,
        sistema: &str,
        pedidos: &[String],
        cancelar: &CancellationToken,
    ) -> (Vec<Option<String>>, Gasto) {
        let regra = Regra {
            // Um pedido de resumo descreve 30 arquivos: demora mais que o minuto do padrão.
            prazo: Duration::from_secs(180),
            ..Default::default()
        };
        let cerebro = self.cerebro.as_ref();
        let (respostas, _) = em_lote(cerebro, sistema, pedidos, &regra, cancelar).await;
        let mut gasto = Gasto::default();
        let textos = respostas.into_iter().map(|r| match r {
            Ok(r) => {
                let uso = r.uso.unwrap_or_default();
                let preco = self.precificador.as_ref();
                let custo_usd =
                    preco.and_then(|p| p.custo_usd(cerebro.provedor(), cerebro.modelo(), &uso));
                gasto.somar(Gasto { uso, custo_usd });
                Some(r.texto)
            }
            Err(e) => {
                tracing::warn!(%e, "o modelo de apoio não respondeu");
                None
            }
        });
        (textos.collect(), gasto)
    }
}
