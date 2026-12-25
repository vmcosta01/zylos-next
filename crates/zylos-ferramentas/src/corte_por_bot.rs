//! O corte por modelo de linguagem (F74.9), respondido por um bot do zylos.
//!
//! Desligado por padrão: precisa de `modelo` na receita (`ZYLOS_RAG_CORTE`) e do nome do bot em
//! `ZYLOS_RAG_CORTE_BOT`. O texto dos documentos vai para o provedor desse bot.

use std::sync::Arc;

use async_trait::async_trait;
use zylos_pensar::precos::{self, Preco};
use zylos_rag::corte::Receita;
use zylos_rag::por_modelo::{Decidir, Resposta};

/// Modelo sem preço conhecido conta como um caro: o teto de gasto vale do mesmo jeito.
const SEM_PRECO: Preco = Preco {
    entrada_usd_por_milhao: 5.0,
    saida_usd_por_milhao: 25.0,
};

struct PorBot {
    cfg: zylos_pensar::Config,
    cliente: reqwest::Client,
    bot: String,
    precos: Option<precos::TabelaPrecos>,
}

#[async_trait]
impl Decidir for PorBot {
    async fn perguntar(&self, pedido: &str) -> Result<Resposta, String> {
        let amb = |n: &str| std::env::var(n).ok();
        let r = zylos_pensar::perguntar(&self.cfg, &self.cliente, &amb, &self.bot, pedido)
            .await
            .map_err(|e| e.to_string())?;
        let preco = self.precos.as_ref().and_then(|t| t.preco(&r.modelo));
        let preco = preco.unwrap_or(SEM_PRECO);
        // Provedor que não diz o gasto: conta pelo tamanho do texto.
        let (entrada, saida) = match r.uso {
            Some(u) => (u.entrada as f64, u.saida as f64),
            None => (
                zylos_tokens::estimar(pedido) as f64,
                zylos_tokens::estimar(&r.resposta) as f64,
            ),
        };
        Ok(Resposta {
            custo_usd: (entrada * preco.entrada_usd_por_milhao
                + saida * preco.saida_usd_por_milhao)
                / 1_000_000.0,
            texto: r.resposta,
        })
    }
}

/// A receita de corte do ambiente ([`Receita::do_ambiente`]), já com o bot que responde quando
/// ela pede `modelo`.
pub fn receita_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Receita {
    let mut r = Receita::do_ambiente(ambiente);
    if !r.corte.modelo {
        return r;
    }
    let Some(bot) = ambiente("ZYLOS_RAG_CORTE_BOT").filter(|b| !b.trim().is_empty()) else {
        tracing::warn!("ZYLOS_RAG_CORTE pede `modelo`, mas falta o bot em ZYLOS_RAG_CORTE_BOT");
        return r;
    };
    match zylos_pensar::cliente_provedor() {
        Ok(cliente) => {
            let tabela = precos::caminho(&zylos_pensar::casa_zylos(ambiente));
            r.decisor = Some(Arc::new(PorBot {
                cfg: zylos_pensar::Config::de(ambiente),
                cliente,
                bot: bot.trim().to_string(),
                precos: precos::ler(&tabela),
            }));
        }
        Err(e) => tracing::warn!("corte por modelo desligado: {e}"),
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_liga_com_receita_e_bot() {
        let com = |corte: &str, bot: &str| {
            let (corte, bot) = (corte.to_string(), bot.to_string());
            receita_do_ambiente(&move |n| match n {
                "ZYLOS_RAG_CORTE" => Some(corte.clone()),
                "ZYLOS_RAG_CORTE_BOT" => Some(bot.clone()),
                _ => None,
            })
        };
        assert!(com("", "leitor").decisor.is_none());
        assert!(com("tokens:270;modelo", "").decisor.is_none());
        assert!(com("tokens:270;modelo", "leitor").decisor.is_some());
        assert_eq!(com("bobagem", "").versao(), "caracteres:800/120");
    }
}
