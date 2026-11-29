//! O "cérebro": quem responde a cada volta. Um trait para os testes poderem usar um roteiro.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use zylos_pensar::chaves::Segredo;
use zylos_pensar::conversa::{
    conversar, DefinicaoFerramenta, EscolhaFerramenta, Mensagem, PedidoConversa, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;
use zylos_pensar::provedores::Provedor;
use zylos_pensar::BotPronto;

/// Uma volta: o histórico entra, a resposta do modelo sai.
#[async_trait]
pub trait Cerebro: Send + Sync {
    /// Nome do provedor (para a tabela de preços).
    fn provedor(&self) -> &str;
    fn modelo(&self) -> &str;
    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor>;
}

/// Política de repetição para erros passageiros (429, 5xx, rede).
#[derive(Debug, Clone, Copy)]
pub struct Repeticao {
    pub tentativas: u32,
    pub espera_inicial: Duration,
}

impl Default for Repeticao {
    fn default() -> Self {
        Repeticao {
            tentativas: 3,
            espera_inicial: Duration::from_millis(500),
        }
    }
}

/// Erro que vale tentar de novo.
pub fn passageiro(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, .. } => *status == 429 || *status >= 500,
        ErroProvedor::Rede { .. } => true,
        ErroProvedor::TempoEsgotado { .. } | ErroProvedor::RespostaEstranha { .. } => false,
    }
}

/// Cérebro de verdade: fala com o provedor do bot.
pub struct CerebroProvedor {
    cliente: reqwest::Client,
    provedor: Provedor,
    modelo: String,
    chave: Segredo,
    tempo_limite: Duration,
    max_tokens: Option<u32>,
    temperatura: Option<f32>,
    repeticao: Repeticao,
}

impl CerebroProvedor {
    pub fn novo(cliente: reqwest::Client, bot: &BotPronto) -> Self {
        CerebroProvedor {
            cliente,
            provedor: bot.provedor.clone(),
            modelo: bot.modelo.clone(),
            chave: bot.chave.clone(),
            tempo_limite: bot.tempo_limite,
            max_tokens: None,
            temperatura: None,
            repeticao: Repeticao::default(),
        }
    }

    pub fn com_repeticao(mut self, r: Repeticao) -> Self {
        self.repeticao = r;
        self
    }

    pub fn com_max_tokens(mut self, n: u32) -> Self {
        self.max_tokens = Some(n);
        self
    }

    pub fn em_arc(self) -> Arc<dyn Cerebro> {
        Arc::new(self)
    }
}

#[async_trait]
impl Cerebro for CerebroProvedor {
    fn provedor(&self) -> &str {
        &self.provedor.nome
    }

    fn modelo(&self) -> &str {
        &self.modelo
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let mut espera = self.repeticao.espera_inicial;
        let mut tentativa = 0;
        loop {
            let pedido = PedidoConversa {
                provedor: &self.provedor,
                modelo: &self.modelo,
                chave: &self.chave,
                sistema,
                mensagens,
                ferramentas,
                escolha: EscolhaFerramenta::Auto,
                max_tokens: self.max_tokens,
                temperatura: self.temperatura,
                tempo_limite: self.tempo_limite,
            };
            match conversar(&self.cliente, pedido).await {
                Ok(r) => return Ok(r),
                Err(e) if passageiro(&e) && tentativa < self.repeticao.tentativas => {
                    tentativa += 1;
                    tracing::warn!(
                        tentativa,
                        "provedor falhou de forma passageira; tentando de novo"
                    );
                    tokio::time::sleep(espera).await;
                    espera = espera.saturating_mul(2);
                }
                Err(e) => return Err(e),
            }
        }
    }
}
