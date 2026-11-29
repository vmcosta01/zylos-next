//! Peças comuns dos exemplos.
//!
//! Os exemplos rodam sem chave de API: por padrão usam um **cérebro de roteiro**, que
//! responde como um modelo responderia (pede uma ferramenta, depois responde com o
//! resultado). Assim cada exemplo roda no CI e mostra o fluxo inteiro.
//!
//! Para usar um modelo de verdade, defina `ZYLOS_BOT=<nome>` com um bot configurado em
//! `~/.zylos/bots/<nome>/bot.toml` (e a chave no `.env` do Hermes): [`cerebro`] passa a
//! devolver o provedor real desse bot.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::Value;
use zylos_agente::{Cerebro, CerebroProvedor};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Uma resposta do roteiro.
pub enum Volta {
    /// O modelo responde com texto e termina.
    Texto(String),
    /// O modelo pede uma ferramenta.
    Ferramenta { nome: String, argumentos: Value },
}

/// Monta a próxima volta a partir das mensagens até aqui.
pub type Roteiro = dyn Fn(&[Mensagem]) -> Volta + Send + Sync;

/// Cérebro que segue um roteiro, sem rede.
pub struct CerebroRoteiro {
    roteiro: Box<Roteiro>,
    voltas: Mutex<u32>,
}

impl CerebroRoteiro {
    pub fn novo(roteiro: impl Fn(&[Mensagem]) -> Volta + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(CerebroRoteiro {
            roteiro: Box::new(roteiro),
            voltas: Mutex::new(0),
        })
    }

    /// Quantas vezes o laço chamou o modelo.
    pub fn voltas(&self) -> u32 {
        *self.voltas.lock().unwrap()
    }
}

#[async_trait]
impl Cerebro for CerebroRoteiro {
    fn provedor(&self) -> &str {
        "roteiro"
    }
    fn modelo(&self) -> &str {
        "roteiro"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let n = {
            let mut v = self.voltas.lock().unwrap();
            *v += 1;
            *v
        };
        Ok(match (self.roteiro)(mensagens) {
            Volta::Texto(t) => RespostaConversa {
                partes: vec![Parte::texto(t)],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            },
            Volta::Ferramenta { nome, argumentos } => RespostaConversa {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: format!("chamada-{n}"),
                    nome,
                    argumentos,
                }],
                motivo_parada: MotivoParada::Ferramenta,
                uso: None,
            },
        })
    }
}

/// Texto do último resultado de ferramenta, se houver.
pub fn ultimo_resultado(mensagens: &[Mensagem]) -> Option<String> {
    mensagens.iter().rev().find_map(|m| match m {
        Mensagem::ResultadoFerramenta { partes, .. } => Some(
            partes
                .iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(texto.as_str()),
                    _ => None,
                })
                .collect::<String>(),
        ),
        _ => None,
    })
}

/// Quantos resultados de ferramenta já voltaram.
pub fn resultados(mensagens: &[Mensagem]) -> usize {
    mensagens
        .iter()
        .filter(|m| matches!(m, Mensagem::ResultadoFerramenta { .. }))
        .count()
}

/// O cérebro do exemplo: o provedor real do bot `ZYLOS_BOT`, se definido, senão o roteiro.
pub fn cerebro(roteiro: Arc<CerebroRoteiro>) -> Arc<dyn Cerebro> {
    match std::env::var("ZYLOS_BOT") {
        Ok(nome) if !nome.trim().is_empty() => {
            let cfg = zylos_pensar::Config::do_ambiente();
            let bot = zylos_pensar::preparar(&cfg, &|n| std::env::var(n).ok(), nome.trim())
                .unwrap_or_else(|e| panic!("não preparou o bot {nome}: {e}"));
            println!(
                "(usando o modelo real {}/{})",
                bot.provedor.nome, bot.modelo
            );
            Arc::new(CerebroProvedor::novo(reqwest::Client::new(), &bot))
        }
        _ => roteiro,
    }
}

/// `true` quando o exemplo roda com um modelo real (as checagens exatas não valem).
pub fn modelo_real() -> bool {
    std::env::var("ZYLOS_BOT").is_ok_and(|n| !n.trim().is_empty())
}
