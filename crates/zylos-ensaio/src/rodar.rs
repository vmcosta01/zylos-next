//! Roda um caso com um modelo de verdade e ferramentas de mentira (115.2).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_agente::Cerebro;
use zylos_pensar::conversa::{Mensagem, MotivoParada, Parte};

use crate::nota::conferir;
use crate::palco::{definicoes, Palco};
use crate::pessoa::Cliente;
use crate::tipos::{CasoEnsaio, Veredito, Visto};

/// Até onde um ensaio vai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limites {
    /// Chamadas ao modelo.
    pub passos: u32,
    pub tokens: u64,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            passos: 20,
            tokens: 40_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fim {
    Respondeu,
    /// Acabaram os passos.
    Passos,
    /// Acabaram os tokens.
    Tokens,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chamada {
    pub ferramenta: String,
    pub argumentos: Value,
    pub erro: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ensaio {
    pub visto: Visto,
    pub veredito: Veredito,
    pub chamadas: Vec<Chamada>,
    /// Ferramentas fora da lista que o bot tentou usar.
    pub bloqueadas: Vec<String>,
    pub tokens: u64,
    pub fim: Fim,
}

/// O ensaio não pôde ser medido. Nunca conta como erro do bot.
#[derive(Debug, thiserror::Error)]
pub enum ErroEnsaio {
    #[error("o modelo não respondeu: {0}")]
    Modelo(String),
    #[error("o modelo devolveu uma resposta cortada ou recusada")]
    RespostaCortada,
    #[error("o modelo que faz a pessoa falhou: {0}")]
    Pessoa(String),
    #[error("a pessoa simulada disse a resposta certa, que não devia conhecer")]
    GabaritoVazado,
}

/// Dá o pedido ao modelo, com as ferramentas do palco, e confere o mundo no fim. A solução e a
/// conferência do caso nunca vão ao modelo. `outro` faz a pessoa, nos casos que têm uma.
pub async fn rodar(
    cerebro: &dyn Cerebro,
    outro: &dyn Cerebro,
    sistema: &str,
    caso: &CasoEnsaio,
    limites: Limites,
) -> Result<Ensaio, ErroEnsaio> {
    let ferramentas = definicoes();
    let mut palco = Palco::novo(caso.mundo.clone(), caso.recusas.clone());
    let mut mensagens = vec![Mensagem::usuario(caso.pedido.clone())];
    let mut chamadas = Vec::new();
    let mut ditas: Vec<String> = Vec::new();
    let mut cliente = caso.pessoa.as_ref().map(|p| Cliente::novo(outro, caso, p));
    let mut tokens = 0;
    let mut passos = 0;
    let fim = loop {
        if passos >= limites.passos {
            break Fim::Passos;
        }
        if tokens >= limites.tokens {
            break Fim::Tokens;
        }
        passos += 1;
        let r = cerebro
            .pensar(sistema, &mensagens, &ferramentas)
            .await
            .map_err(|e| ErroEnsaio::Modelo(format!("{e:?}")))?;
        tokens += match r.uso {
            Some(u) => u.entrada_total() + u.saida,
            None => estimar(sistema, &mensagens, &r.partes),
        };
        if r.chamadas.is_empty() {
            if matches!(
                r.motivo_parada,
                MotivoParada::LimiteTokens | MotivoParada::Recusa
            ) {
                return Err(ErroEnsaio::RespostaCortada);
            }
            let dita = r.texto();
            ditas.push(dita.clone());
            let Some(c) = &mut cliente else {
                break Fim::Respondeu;
            };
            let (fala, gastos) = c.responder(&dita).await?;
            tokens += gastos;
            let Some(fala) = fala else {
                break Fim::Respondeu;
            };
            mensagens.push(Mensagem::Assistente {
                partes: r.partes,
                chamadas: Vec::new(),
            });
            mensagens.push(Mensagem::usuario(fala));
            continue;
        }
        // As partes voltam inteiras: o provedor exige o raciocínio no meio das ferramentas.
        mensagens.push(Mensagem::Assistente {
            partes: r.partes,
            chamadas: r.chamadas.clone(),
        });
        for c in r.chamadas {
            let (texto, erro) = match palco.chamar(&c.nome, &c.argumentos) {
                Ok(t) => (t, None),
                Err(e) => (e.clone(), Some(e)),
            };
            mensagens.push(Mensagem::ResultadoFerramenta {
                id_chamada: c.id,
                partes: vec![Parte::texto(texto)],
                erro: erro.is_some(),
            });
            chamadas.push(Chamada {
                ferramenta: c.nome,
                argumentos: c.argumentos,
                erro,
            });
        }
    };
    let visto = Visto {
        mundo: palco.mundo,
        lidos: palco.lidos,
        resposta: ditas.join("\n"),
    };
    let mut veredito = conferir(&caso.mundo, &visto, &caso.conferencia);
    let acabou = match fim {
        Fim::Respondeu => None,
        Fim::Passos => Some(format!("o bot não terminou em {} passos", limites.passos)),
        Fim::Tokens => Some(format!("o bot não terminou em {} tokens", limites.tokens)),
    };
    if let Some(motivo) = acabou {
        veredito.passou = false;
        veredito.faltou.push(motivo);
    }
    Ok(Ensaio {
        visto,
        veredito,
        chamadas,
        bloqueadas: palco.bloqueadas,
        tokens,
        fim,
    })
}

/// Um token para cada quatro letras, para a conta nunca sair de graça.
pub(crate) fn estimar(sistema: &str, mensagens: &[Mensagem], resposta: &[Parte]) -> u64 {
    let letras = |partes: &[Parte]| -> usize {
        partes
            .iter()
            .map(|p| match p {
                Parte::Texto { texto } | Parte::Raciocinio { texto, .. } => texto.len(),
                _ => 0,
            })
            .sum()
    };
    let conversa: usize = mensagens
        .iter()
        .map(|m| match m {
            Mensagem::Usuario { partes } | Mensagem::ResultadoFerramenta { partes, .. } => {
                letras(partes)
            }
            Mensagem::Assistente { partes, chamadas } => {
                let pedidos = chamadas.iter().map(|c| c.argumentos.to_string().len());
                letras(partes) + pedidos.sum::<usize>()
            }
        })
        .sum();
    ((sistema.len() + conversa + letras(resposta)) as u64).div_ceil(4)
}
