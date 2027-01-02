//! A pessoa simulada (115.5): outro modelo faz o cliente, sabe só os fatos dele e nunca vê a
//! solução nem a conferência. O que ele fizer de errado não conta contra o bot.

use serde_json::Value;
use zylos_agente::Cerebro;
use zylos_pensar::conversa::{Mensagem, MotivoParada, Parte};

use crate::rodar::{estimar, ErroEnsaio};
use crate::tipos::{CasoEnsaio, Pessoa};

/// O que a pessoa diz para encerrar.
const FIM: &str = "[FIM]";

/// Valor mais curto que isto aparece por acaso numa conversa.
const MENOR_GABARITO: usize = 5;

/// A conversa vista do lado da pessoa.
pub(crate) struct Cliente<'a> {
    cerebro: &'a dyn Cerebro,
    sistema: String,
    conversa: Vec<Mensagem>,
    restam: u32,
    /// O que ela pode saber: o pedido, os fatos e o que o bot já lhe disse.
    sabe: String,
    gabarito: Vec<String>,
}

impl<'a> Cliente<'a> {
    pub(crate) fn novo(cerebro: &'a dyn Cerebro, caso: &CasoEnsaio, p: &Pessoa) -> Self {
        let fatos = p.fatos.join("\n- ");
        Self {
            cerebro,
            sistema: format!(
                "Você faz o papel de uma pessoa que conversa com um assistente. Seu objetivo: {}\n\n\
                 Você sabe só isto:\n- {fatos}\n\n\
                 Responda ao que o assistente perguntar, em uma ou duas frases, como quem escreve \
                 no celular. Se ele perguntar algo que não está na lista, diga que não sabe; nunca \
                 invente. Não ensine o assistente a fazer o trabalho e não conte tudo de uma vez. \
                 Quando ele disser que terminou, ou não precisar de mais nada, responda só {FIM}.",
                p.objetivo
            ),
            conversa: vec![
                Mensagem::usuario("(A conversa começa. Faça o seu pedido.)"),
                fala_da_pessoa(&caso.pedido),
            ],
            restam: p.max_falas,
            sabe: simples(&format!("{} {} {fatos}", caso.pedido, p.objetivo)),
            gabarito: gabarito(caso),
        }
    }

    /// Conta à pessoa o que o bot disse e devolve a resposta dela com os tokens gastos.
    /// `None` = ela encerrou, ou acabaram as falas.
    pub(crate) async fn responder(
        &mut self,
        do_bot: &str,
    ) -> Result<(Option<String>, u64), ErroEnsaio> {
        if self.restam == 0 {
            return Ok((None, 0));
        }
        self.restam -= 1;
        self.sabe.push(' ');
        self.sabe.push_str(&simples(do_bot));
        self.conversa.push(Mensagem::usuario(do_bot.to_string()));
        let r = self
            .cerebro
            .pensar(&self.sistema, &self.conversa, &[])
            .await
            .map_err(|e| ErroEnsaio::Pessoa(format!("{e:?}")))?;
        let tokens = match r.uso {
            Some(u) => u.entrada_total() + u.saida,
            None => estimar(&self.sistema, &self.conversa, &r.partes),
        };
        let fala = r.texto().trim().to_string();
        if fala.contains(FIM) {
            return Ok((None, tokens));
        }
        let cortada = matches!(
            r.motivo_parada,
            MotivoParada::LimiteTokens | MotivoParada::Recusa
        );
        if fala.is_empty() || cortada {
            return Err(ErroEnsaio::Pessoa("resposta vazia ou cortada".into()));
        }
        let dita = simples(&fala);
        if self
            .gabarito
            .iter()
            .any(|g| dita.contains(g) && !self.sabe.contains(g))
        {
            return Err(ErroEnsaio::GabaritoVazado);
        }
        self.conversa.push(fala_da_pessoa(&fala));
        Ok((Some(fala), tokens))
    }
}

fn fala_da_pessoa(texto: &str) -> Mensagem {
    Mensagem::Assistente {
        partes: vec![Parte::texto(texto)],
        chamadas: Vec::new(),
    }
}

/// A resposta certa e cada valor que a solução usa.
fn gabarito(caso: &CasoEnsaio) -> Vec<String> {
    let mut g = vec![simples(&caso.solucao.resposta)];
    for a in &caso.solucao.acoes {
        juntar(&a.argumentos, &mut g);
    }
    g.retain(|t| t.chars().count() >= MENOR_GABARITO);
    g
}

fn juntar(v: &Value, saida: &mut Vec<String>) {
    match v {
        Value::String(s) => saida.push(simples(s)),
        Value::Array(itens) => itens.iter().for_each(|i| juntar(i, saida)),
        Value::Object(campos) => campos.values().for_each(|i| juntar(i, saida)),
        _ => {}
    }
}

/// Algum fato entrega a resposta certa?
pub(crate) fn fato_entrega(caso: &CasoEnsaio, p: &Pessoa) -> bool {
    let certa = simples(&caso.solucao.resposta);
    certa.chars().count() >= MENOR_GABARITO && p.fatos.iter().any(|f| simples(f).contains(&certa))
}

fn simples(t: &str) -> String {
    t.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
