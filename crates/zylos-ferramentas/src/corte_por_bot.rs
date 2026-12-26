//! O corte por modelo de linguagem (F74.9), respondido por um bot do zylos.
//!
//! Desligado por padrão: precisa de `modelo` na receita (`ZYLOS_RAG_CORTE`) e do nome do bot em
//! `ZYLOS_RAG_CORTE_BOT`. O texto dos documentos vai para o provedor desse bot.
//!
//! O bot de `ZYLOS_RAG_FIGURAS_BOT`, também desligado por padrão, descreve as figuras na
//! importação (34.7): as imagens do documento vão para o provedor dele.

use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine;
use zylos_pensar::conversa::{conversar, EscolhaFerramenta, Mensagem, Parte, PedidoConversa};
use zylos_pensar::precos::{self, Preco};
use zylos_rag::corte::Receita;
use zylos_rag::descrever::{Enxergar, Visto};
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
        // Provedor que não diz o gasto: conta pelo tamanho do texto.
        let (entrada, saida) = match r.uso {
            Some(u) => (u.entrada as f64, u.saida as f64),
            None => (
                zylos_tokens::estimar(pedido) as f64,
                zylos_tokens::estimar(&r.resposta) as f64,
            ),
        };
        Ok(Resposta {
            custo_usd: self.custo(&r.modelo, entrada, saida),
            texto: r.resposta,
        })
    }
}

impl PorBot {
    fn novo(ambiente: &dyn Fn(&str) -> Option<String>, bot: &str) -> Result<Self, String> {
        Ok(PorBot {
            cfg: zylos_pensar::Config::de(ambiente),
            cliente: zylos_pensar::cliente_provedor().map_err(|e| e.to_string())?,
            bot: bot.trim().to_string(),
            precos: precos::ler(&precos::caminho(&zylos_pensar::casa_zylos(ambiente))),
        })
    }

    fn custo(&self, modelo: &str, entrada: f64, saida: f64) -> f64 {
        let preco = self.precos.as_ref().and_then(|t| t.preco(modelo));
        let preco = preco.unwrap_or(SEM_PRECO);
        (entrada * preco.entrada_usd_por_milhao + saida * preco.saida_usd_por_milhao) / 1_000_000.0
    }
}

/// Uma imagem custa até uns 1.600 tokens nos provedores que dizem o tamanho; conta com folga.
const TOKENS_DA_IMAGEM: f64 = 2000.0;

#[async_trait]
impl Enxergar for PorBot {
    fn nome(&self) -> String {
        self.bot.clone()
    }

    async fn ver(&self, pedido: &str, mime: &str, bytes: &[u8]) -> Result<Visto, String> {
        let amb = |n: &str| std::env::var(n).ok();
        let p = zylos_pensar::preparar(&self.cfg, &amb, &self.bot).map_err(|e| e.to_string())?;
        if p.provedor.suporta_visao == Some(false) {
            return Err(format!("o modelo do bot {} não enxerga imagens", self.bot));
        }
        let imagem = Parte::Imagem {
            mime: mime.to_string(),
            base64: base64::engine::general_purpose::STANDARD.encode(bytes),
        };
        let mensagens = [Mensagem::Usuario {
            partes: vec![imagem, Parte::texto(pedido)],
        }];
        let r = conversar(
            &self.cliente,
            PedidoConversa {
                provedor: &p.provedor,
                modelo: &p.modelo,
                chave: &p.chave,
                sistema: "",
                mensagens: &mensagens,
                ferramentas: &[],
                escolha: EscolhaFerramenta::Nenhuma,
                max_tokens: Some(1000),
                temperatura: None,
                tempo_limite: p.tempo_limite,
                raciocinio: None,
                devolver_raciocinio: false,
                rapido: false,
            },
        )
        .await
        .map_err(|e| format!("{e:?}"))?;
        let texto = r.texto();
        let (entrada, saida) = match r.uso {
            Some(u) => (u.entrada as f64, u.saida as f64),
            None => (TOKENS_DA_IMAGEM, zylos_tokens::estimar(&texto) as f64),
        };
        Ok(Visto {
            custo_usd: self.custo(&p.modelo, entrada, saida),
            texto,
        })
    }
}

/// A receita de corte do ambiente ([`Receita::do_ambiente`]), já com o bot que responde quando
/// ela pede `modelo` e o que descreve as figuras.
pub fn receita_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Receita {
    let mut r = Receita::do_ambiente(ambiente);
    let bot = |n: &str| ambiente(n).filter(|b| !b.trim().is_empty());
    if let Some(b) = bot("ZYLOS_RAG_FIGURAS_BOT") {
        match PorBot::novo(ambiente, &b) {
            Ok(b) => r.olhos = Some(Arc::new(b)),
            Err(e) => tracing::warn!("descrição das figuras por bot desligada: {e}"),
        }
    }
    if !r.corte.modelo {
        return r;
    }
    let Some(bot) = bot("ZYLOS_RAG_CORTE_BOT") else {
        tracing::warn!("ZYLOS_RAG_CORTE pede `modelo`, mas falta o bot em ZYLOS_RAG_CORTE_BOT");
        return r;
    };
    match PorBot::novo(ambiente, &bot) {
        Ok(b) => r.decisor = Some(Arc::new(b)),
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

    #[test]
    fn figuras_so_vao_a_um_bot_se_ele_foi_escolhido() {
        let com = |bot: &str| {
            let bot = bot.to_string();
            receita_do_ambiente(&move |n| (n == "ZYLOS_RAG_FIGURAS_BOT").then(|| bot.clone()))
        };
        assert!(com("").olhos.is_none());
        assert!(com("  ").olhos.is_none());
        let r = com("leitor");
        assert_eq!(r.olhos.map(|o| o.nome()).as_deref(), Some("leitor"));
        assert!(r.decisor.is_none());
    }
}
