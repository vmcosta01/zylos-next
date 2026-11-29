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

/// Vale trocar de modelo? Só não troca quando o pedido em si está errado (400, 413, 422):
/// outro provedor recusaria igual. Fora do ar, sem cota, chave recusada, modelo inexistente,
/// tempo esgotado e resposta estranha trocam.
pub fn vale_trocar(e: &ErroProvedor) -> bool {
    !matches!(e, ErroProvedor::Recusou { status, .. } if matches!(*status, 400 | 413 | 422))
}

/// O principal e as reservas de `[modelos] reserva`, em ordem. Quando um cai, o próximo
/// responde a mesma volta e continua respondendo as seguintes (não volta ao que caiu na
/// mesma execução). `provedor()` e `modelo()` dizem quem respondeu por último, para o
/// preço e o rastro saírem certos.
pub struct CerebroComReserva {
    cerebros: Vec<Arc<dyn Cerebro>>,
    atual: std::sync::atomic::AtomicUsize,
    trocas: std::sync::atomic::AtomicU32,
}

impl CerebroComReserva {
    /// `cerebros[0]` é o principal. Precisa de pelo menos um.
    pub fn novo(cerebros: Vec<Arc<dyn Cerebro>>) -> Self {
        assert!(!cerebros.is_empty(), "CerebroComReserva sem cérebro");
        CerebroComReserva {
            cerebros,
            atual: Default::default(),
            trocas: Default::default(),
        }
    }

    /// Um só cérebro dispensa o envelope.
    pub fn ou_unico(mut cerebros: Vec<Arc<dyn Cerebro>>) -> Arc<dyn Cerebro> {
        if cerebros.len() == 1 {
            cerebros.remove(0)
        } else {
            Arc::new(Self::novo(cerebros))
        }
    }

    /// Quantas vezes trocou de modelo.
    pub fn trocas(&self) -> u32 {
        self.trocas.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn agora(&self) -> &Arc<dyn Cerebro> {
        let i = self.atual.load(std::sync::atomic::Ordering::Relaxed);
        &self.cerebros[i.min(self.cerebros.len() - 1)]
    }
}

#[async_trait]
impl Cerebro for CerebroComReserva {
    fn provedor(&self) -> &str {
        self.agora().provedor()
    }

    fn modelo(&self) -> &str {
        self.agora().modelo()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        use std::sync::atomic::Ordering;
        let mut i = self.atual.load(Ordering::Relaxed);
        loop {
            let c = &self.cerebros[i];
            match c.pensar(sistema, mensagens, ferramentas).await {
                Ok(r) => return Ok(r),
                Err(e) if vale_trocar(&e) && i + 1 < self.cerebros.len() => {
                    tracing::warn!(
                        de = %format!("{}/{}", c.provedor(), c.modelo()),
                        para = %format!("{}/{}", self.cerebros[i + 1].provedor(), self.cerebros[i + 1].modelo()),
                        erro = ?e,
                        "modelo caiu; usando a reserva"
                    );
                    i += 1;
                    self.atual.store(i, Ordering::Relaxed);
                    self.trocas.fetch_add(1, Ordering::Relaxed);
                }
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_pensar::conversa::{MotivoParada, Parte};

    struct Falso {
        nome: &'static str,
        erro: Option<u16>,
    }

    #[async_trait]
    impl Cerebro for Falso {
        fn provedor(&self) -> &str {
            self.nome
        }
        fn modelo(&self) -> &str {
            "m"
        }
        async fn pensar(
            &self,
            _: &str,
            _: &[Mensagem],
            _: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            match self.erro {
                Some(status) => Err(ErroProvedor::Recusou {
                    status,
                    trecho: "x".into(),
                }),
                None => Ok(RespostaConversa {
                    partes: vec![Parte::texto(self.nome)],
                    chamadas: vec![],
                    motivo_parada: MotivoParada::Fim,
                    uso: None,
                }),
            }
        }
    }

    fn f(nome: &'static str, erro: Option<u16>) -> Arc<dyn Cerebro> {
        Arc::new(Falso { nome, erro })
    }

    #[tokio::test]
    async fn cai_para_a_reserva_e_fica_nela() {
        let c = CerebroComReserva::novo(vec![f("a", Some(503)), f("b", Some(401)), f("c", None)]);
        let r = c.pensar("", &[], &[]).await.unwrap();
        assert_eq!(r.texto(), "c");
        assert_eq!(c.provedor(), "c");
        assert_eq!(c.trocas(), 2);
        c.pensar("", &[], &[]).await.unwrap();
        assert_eq!(c.trocas(), 2, "não volta ao que caiu");
    }

    #[tokio::test]
    async fn pedido_ruim_nao_troca() {
        let c = CerebroComReserva::novo(vec![f("a", Some(400)), f("b", None)]);
        assert!(c.pensar("", &[], &[]).await.is_err());
        assert_eq!(c.provedor(), "a");
        let c = CerebroComReserva::novo(vec![f("a", Some(503)), f("b", Some(503))]);
        assert!(
            c.pensar("", &[], &[]).await.is_err(),
            "acabaram as reservas"
        );
    }
}
