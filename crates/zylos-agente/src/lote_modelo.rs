//! F71 — Lote de chamadas ao modelo com limite de concorrência, ordem mantida, repetição só do que vale repetir e contagem de tokens.

use std::fmt;
use std::time::Duration;

use futures::StreamExt;
use serde::Serialize;
use tokio::select;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::Cerebro;
use zylos_pensar::conversa::{Mensagem, UsoConversa};
use zylos_pensar::linguas::ErroProvedor;

/// Limite padrão de chamadas simultâneas ao modelo.
pub const PARALELO_PADRAO: usize = 5;

/// Regras de lote: paralelismo, tentativas, prazo e espera entre tentativas.
#[derive(Debug, Clone, Copy)]
pub struct Regra {
    /// Máximo de chamadas simultâneas.
    pub paralelo: usize,
    /// Número máximo de tentativas por pedido.
    pub tentativas: u32,
    /// Prazo de cada chamada ao modelo.
    pub prazo: Duration,
    /// Espera inicial entre tentativas, dobrando a cada repetição.
    pub espera: Duration,
}

impl Default for Regra {
    fn default() -> Self {
        Self {
            paralelo: PARALELO_PADRAO,
            tentativas: 2,
            prazo: Duration::from_secs(60),
            espera: Duration::from_secs(2),
        }
    }
}

/// Contagem acumulada de chamadas, repetições e tokens.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Telemetria {
    /// Total de idas ao modelo, incluindo repetições.
    pub chamadas: u32,
    /// Total de tentativas extras além da primeira.
    pub repeticoes: u32,
    /// Soma dos tokens de entrada reportados.
    pub tokens_entrada: u64,
    /// Soma dos tokens de saída reportados.
    pub tokens_saida: u64,
}

impl Telemetria {
    /// Soma outra contagem nesta, campo a campo.
    pub fn somar(&mut self, outra: &Telemetria) {
        self.chamadas = self.chamadas.saturating_add(outra.chamadas);
        self.repeticoes = self.repeticoes.saturating_add(outra.repeticoes);
        self.tokens_entrada = self.tokens_entrada.saturating_add(outra.tokens_entrada);
        self.tokens_saida = self.tokens_saida.saturating_add(outra.tokens_saida);
    }
}

/// Falha de um pedido do lote.
#[derive(Debug, Clone, PartialEq)]
pub enum Falha {
    /// O lote foi cancelado antes de concluir o pedido.
    Cancelado,
    /// O provedor respondeu com erro.
    Provedor(String),
}

impl fmt::Display for Falha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Falha::Cancelado => write!(f, "cancelado"),
            Falha::Provedor(motivo) => write!(f, "provedor: {motivo}"),
        }
    }
}

/// Resposta de um pedido concluído.
#[derive(Debug, Clone, PartialEq)]
pub struct Resposta {
    /// Texto da resposta do modelo.
    pub texto: String,
    /// Uso de tokens reportado, quando houver.
    pub uso: Option<UsoConversa>,
}

/// Diz se o erro vale uma nova tentativa.
pub fn vale_repetir(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::TempoEsgotado { .. } => true,
        ErroProvedor::Recusou {
            status, repetir, ..
        } => {
            if *repetir == Some(false) {
                return false;
            }
            *status == 429 || (500..=599).contains(status)
        }
        ErroProvedor::Rede { .. } | ErroProvedor::RespostaEstranha { .. } => false,
    }
}

/// Faz uma pergunta ao modelo, repetindo só quando vale a pena. Cancelar nunca repete.
pub async fn perguntar(
    c: &dyn Cerebro,
    sistema: &str,
    mensagens: &[Mensagem],
    regra: &Regra,
    cancelar: &CancellationToken,
) -> (Result<Resposta, Falha>, Telemetria) {
    let mut t = Telemetria::default();
    let mut espera = regra.espera;
    loop {
        if cancelar.is_cancelled() {
            return (Err(Falha::Cancelado), t);
        }
        t.chamadas += 1;
        let resultado = select! {
            biased;
            _ = cancelar.cancelled() => return (Err(Falha::Cancelado), t),
            r = timeout(regra.prazo, c.pensar(sistema, mensagens, &[])) => {
                r.unwrap_or(Err(ErroProvedor::TempoEsgotado { segundos: regra.prazo.as_secs() }))
            }
        };
        let erro = match resultado {
            Ok(r) => {
                if let Some(uso) = &r.uso {
                    t.tokens_entrada = uso.entrada_total();
                    t.tokens_saida = uso.saida;
                }
                let resposta = Resposta {
                    texto: r.texto(),
                    uso: r.uso,
                };
                return (Ok(resposta), t);
            }
            Err(e) => e,
        };
        if !vale_repetir(&erro) || t.chamadas >= regra.tentativas {
            let motivo = zylos_pensar::erro_do_provedor(erro).to_string();
            return (Err(Falha::Provedor(motivo)), t);
        }
        select! {
            biased;
            _ = cancelar.cancelled() => return (Err(Falha::Cancelado), t),
            _ = tokio::time::sleep(espera) => {}
        }
        espera = espera.saturating_mul(2);
        t.repeticoes += 1;
    }
}

/// Pergunta uma lista de pedidos ao modelo, mantendo a ordem dos resultados.
pub async fn em_lote(
    c: &dyn Cerebro,
    sistema: &str,
    pedidos: &[String],
    regra: &Regra,
    cancelar: &CancellationToken,
) -> (Vec<Result<Resposta, Falha>>, Telemetria) {
    // Os futuros prontos antes do fluxo: assim o empréstimo de cada pedido fica com ele.
    let chamadas: Vec<_> = pedidos
        .iter()
        .map(|p| async {
            perguntar(c, sistema, &[Mensagem::usuario(p.clone())], regra, cancelar).await
        })
        .collect();
    let respostas: Vec<_> = futures::stream::iter(chamadas)
        .buffered(regra.paralelo.max(1))
        .collect()
        .await;
    let mut total = Telemetria::default();
    let resultados = respostas
        .into_iter()
        .map(|(r, t)| {
            total.somar(&t);
            r
        })
        .collect();
    (resultados, total)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, RespostaConversa};

    /// Cérebro falso com respostas roteirizadas e contador de pico.
    struct Falso {
        roteiro: Mutex<VecDeque<Result<RespostaConversa, ErroProvedor>>>,
        atual: AtomicUsize,
        pico: AtomicUsize,
        atraso: Duration,
    }

    impl Falso {
        fn novo(roteiro: Vec<Result<RespostaConversa, ErroProvedor>>, atraso: Duration) -> Self {
            Self {
                roteiro: Mutex::new(roteiro.into()),
                atual: AtomicUsize::new(0),
                pico: AtomicUsize::new(0),
                atraso,
            }
        }

        fn pico(&self) -> usize {
            self.pico.load(Ordering::SeqCst)
        }
    }

    #[async_trait::async_trait]
    impl Cerebro for Falso {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "falso"
        }
        async fn pensar(
            &self,
            _sistema: &str,
            _mensagens: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            let atual = self.atual.fetch_add(1, Ordering::SeqCst) + 1;
            self.pico.fetch_max(atual, Ordering::SeqCst);
            if !self.atraso.is_zero() {
                tokio::time::sleep(self.atraso).await;
            }
            self.atual.fetch_sub(1, Ordering::SeqCst);
            let proxima = self.roteiro.lock().unwrap().pop_front();
            proxima.unwrap_or_else(|| Ok(resposta("padrao", 0, 0)))
        }
    }

    fn resposta(texto: &str, entrada: u64, saida: u64) -> RespostaConversa {
        RespostaConversa {
            partes: vec![Parte::texto(texto)],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: Some(UsoConversa {
                entrada,
                saida,
                ..Default::default()
            }),
        }
    }

    fn regra(paralelo: usize, tentativas: u32) -> Regra {
        Regra {
            paralelo,
            tentativas,
            prazo: Duration::from_secs(60),
            espera: Duration::from_millis(1),
        }
    }

    #[tokio::test]
    async fn vale_repetir_apenas_quando_compensa() {
        assert!(vale_repetir(&ErroProvedor::TempoEsgotado { segundos: 60 }));
        assert!(vale_repetir(&ErroProvedor::Recusou {
            status: 429,
            trecho: String::new(),
            espera_s: None,
            repetir: None,
        }));
        assert!(vale_repetir(&ErroProvedor::Recusou {
            status: 503,
            trecho: String::new(),
            espera_s: None,
            repetir: None,
        }));
        assert!(!vale_repetir(&ErroProvedor::Recusou {
            status: 400,
            trecho: String::new(),
            espera_s: None,
            repetir: None,
        }));
        assert!(!vale_repetir(&ErroProvedor::Recusou {
            status: 503,
            trecho: String::new(),
            espera_s: None,
            repetir: Some(false),
        }));
        assert!(!vale_repetir(&ErroProvedor::Rede {
            motivo: "queda".to_string(),
        }));
        assert!(!vale_repetir(&ErroProvedor::RespostaEstranha {
            motivo: "vazio".to_string(),
        }));
    }

    #[tokio::test]
    async fn perguntar_sucesso_conta_tokens() {
        let cerebro = Falso::novo(vec![Ok(resposta("oi", 10, 5))], Duration::ZERO);
        let mensagens = vec![Mensagem::usuario("ola".to_string())];
        let (resultado, telemetria) = perguntar(
            &cerebro,
            "sistema",
            &mensagens,
            &regra(1, 2),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(resultado.unwrap().texto, "oi");
        assert_eq!(telemetria.chamadas, 1);
        assert_eq!(telemetria.repeticoes, 0);
        assert_eq!(telemetria.tokens_entrada, 10);
        assert_eq!(telemetria.tokens_saida, 5);
    }

    #[tokio::test]
    async fn perguntar_repete_apos_503_e_soma_tokens() {
        let cerebro = Falso::novo(
            vec![
                Err(ErroProvedor::Recusou {
                    status: 503,
                    trecho: "indisponivel".to_string(),
                    espera_s: None,
                    repetir: None,
                }),
                Ok(resposta("depois", 3, 2)),
            ],
            Duration::ZERO,
        );
        let mensagens = vec![Mensagem::usuario("ola".to_string())];
        let (resultado, telemetria) = perguntar(
            &cerebro,
            "sistema",
            &mensagens,
            &regra(1, 2),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(resultado.unwrap().texto, "depois");
        assert_eq!(telemetria.chamadas, 2);
        assert_eq!(telemetria.repeticoes, 1);
        assert_eq!(telemetria.tokens_entrada, 3);
        assert_eq!(telemetria.tokens_saida, 2);
    }

    #[tokio::test]
    async fn perguntar_nao_repete_400() {
        let cerebro = Falso::novo(
            vec![Err(ErroProvedor::Recusou {
                status: 400,
                trecho: "ruim".to_string(),
                espera_s: None,
                repetir: None,
            })],
            Duration::ZERO,
        );
        let mensagens = vec![Mensagem::usuario("ola".to_string())];
        let (resultado, telemetria) = perguntar(
            &cerebro,
            "sistema",
            &mensagens,
            &regra(1, 3),
            &CancellationToken::new(),
        )
        .await;
        assert!(matches!(resultado, Err(Falha::Provedor(_))));
        assert_eq!(telemetria.chamadas, 1);
        assert_eq!(telemetria.repeticoes, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn perguntar_cancelado_no_meio_nao_repete() {
        let cerebro = Falso::novo(
            vec![
                Err(ErroProvedor::Recusou {
                    status: 503,
                    trecho: "indisponivel".to_string(),
                    espera_s: None,
                    repetir: None,
                }),
                Ok(resposta("nunca", 1, 1)),
            ],
            Duration::ZERO,
        );
        let mensagens = vec![Mensagem::usuario("ola".to_string())];
        let token = CancellationToken::new();
        let token2 = token.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            token2.cancel();
        });
        let r = Regra {
            espera: Duration::from_secs(5),
            ..regra(1, 3)
        };
        let (resultado, telemetria) = perguntar(&cerebro, "sistema", &mensagens, &r, &token).await;
        assert!(matches!(resultado, Err(Falha::Cancelado)));
        assert_eq!(telemetria.chamadas, 1);
        assert_eq!(telemetria.repeticoes, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn perguntar_prazo_estourado_conta_como_tempo_esgotado() {
        let cerebro = Falso::novo(
            vec![Ok(resposta("tarde", 1, 1)), Ok(resposta("tarde", 1, 1))],
            Duration::from_secs(10),
        );
        let mensagens = vec![Mensagem::usuario("ola".to_string())];
        let mut r = regra(1, 2);
        r.prazo = Duration::from_secs(1);
        let (resultado, telemetria) = perguntar(
            &cerebro,
            "sistema",
            &mensagens,
            &r,
            &CancellationToken::new(),
        )
        .await;
        assert!(matches!(resultado, Err(Falha::Provedor(_))));
        assert_eq!(telemetria.chamadas, 2);
        assert_eq!(telemetria.repeticoes, 1);
    }

    #[tokio::test(start_paused = true)]
    async fn em_lote_mantem_ordem_e_limite_de_paralelo() {
        let cerebro = Falso::novo(
            vec![
                Ok(resposta("um", 1, 1)),
                Ok(resposta("dois", 2, 2)),
                Ok(resposta("tres", 3, 3)),
                Ok(resposta("quatro", 4, 4)),
                Ok(resposta("cinco", 5, 5)),
            ],
            Duration::from_millis(20),
        );
        let pedidos: Vec<String> = (1..=5).map(|n| format!("pedido {n}")).collect();
        let (resultados, telemetria) = em_lote(
            &cerebro,
            "sistema",
            &pedidos,
            &regra(2, 1),
            &CancellationToken::new(),
        )
        .await;
        let textos: Vec<String> = resultados
            .iter()
            .map(|r| r.as_ref().unwrap().texto.clone())
            .collect();
        assert_eq!(textos, vec!["um", "dois", "tres", "quatro", "cinco"]);
        assert!(cerebro.pico() <= 2);
        assert_eq!(telemetria.chamadas, 5);
        assert_eq!(telemetria.tokens_entrada, 15);
        assert_eq!(telemetria.tokens_saida, 15);
    }

    #[tokio::test]
    async fn em_lote_falha_de_um_nao_derruba_os_outros() {
        let cerebro = Falso::novo(
            vec![
                Ok(resposta("ok", 1, 1)),
                Err(ErroProvedor::Recusou {
                    status: 400,
                    trecho: "ruim".to_string(),
                    espera_s: None,
                    repetir: None,
                }),
                Ok(resposta("fim", 2, 2)),
            ],
            Duration::ZERO,
        );
        let pedidos = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let (resultados, telemetria) = em_lote(
            &cerebro,
            "sistema",
            &pedidos,
            &regra(2, 1),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(resultados.len(), 3);
        assert_eq!(resultados[0].as_ref().unwrap().texto, "ok");
        assert!(matches!(resultados[1], Err(Falha::Provedor(_))));
        assert_eq!(resultados[2].as_ref().unwrap().texto, "fim");
        assert_eq!(telemetria.chamadas, 3);
    }

    #[test]
    fn telemetria_somar_acumula() {
        let mut a = Telemetria {
            chamadas: 2,
            repeticoes: 1,
            tokens_entrada: 10,
            tokens_saida: 5,
        };
        a.somar(&Telemetria {
            chamadas: 3,
            repeticoes: 2,
            tokens_entrada: 7,
            tokens_saida: 4,
        });
        assert_eq!(a.chamadas, 5);
        assert_eq!(a.repeticoes, 3);
        assert_eq!(a.tokens_entrada, 17);
        assert_eq!(a.tokens_saida, 9);
    }
}
