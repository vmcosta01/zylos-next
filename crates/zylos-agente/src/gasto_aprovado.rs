//! Gasto aprovado e contabilizado em código (F35.2, ideia do `spend-consent.ts` do
//! rerun-build).
//!
//! Ferramenta paga é a que declara `custo_por_chamada_usd` no perfil. Ela só roda com saldo
//! aprovado por uma pessoa: sem saldo, a execução para com um pedido de `gasto` (o cartão
//! diz quanto falta, quanto já gastou e o que já obteve). O laço soma o custo de cada chamada
//! paga e recusa a chamada que passaria do valor aprovado, em todos os caminhos (inclusive
//! depois de uma aprovação comum e na retomada depois de uma queda).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_pensar::conversa::ChamadaFerramenta;

use crate::pedidos::{PedidoHumano, TipoPedido};

/// Folga para comparar valores em dólar.
const FOLGA: f64 = 1e-9;
/// Itens de "o que já obteve" guardados (os mais recentes).
const MAX_OBTIDO: usize = 20;

/// Uma aprovação de gasto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AprovacaoGasto {
    pub valor_usd: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quem: Option<String>,
    pub em: DateTime<Utc>,
}

/// Quanto uma pessoa aprovou e quanto as ferramentas pagas já gastaram nesta execução.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GastoAprovado {
    pub aprovado_usd: f64,
    pub gasto_usd: f64,
    /// Chamadas pagas: quantas rodaram.
    pub chamadas: u32,
    /// O que as chamadas pagas trouxeram (nome e começo do resultado).
    pub obtido: Vec<String>,
    pub aprovacoes: Vec<AprovacaoGasto>,
}

impl GastoAprovado {
    pub fn saldo(&self) -> f64 {
        (self.aprovado_usd - self.gasto_usd).max(0.0)
    }

    /// Uma chamada de `custo` cabe no saldo, já contando `reservado` desta volta?
    pub fn cabe(&self, reservado: f64, custo: f64) -> bool {
        self.gasto_usd + reservado + custo <= self.aprovado_usd + FOLGA
    }

    /// Soma uma aprovação. Valor inválido (negativo, zero, NaN) não soma nada.
    pub fn aprovar(&mut self, valor_usd: f64, quem: Option<String>) -> bool {
        if !valor_usd.is_finite() || valor_usd <= 0.0 {
            return false;
        }
        self.aprovado_usd += valor_usd;
        self.aprovacoes.push(AprovacaoGasto {
            valor_usd,
            quem,
            em: Utc::now(),
        });
        true
    }

    /// Registra uma chamada paga que rodou.
    pub fn registrar(&mut self, nome: &str, custo: f64, resumo: &str) {
        self.gasto_usd += custo;
        self.chamadas += 1;
        let curto: String = resumo.chars().take(120).collect();
        self.obtido.push(format!("{nome}: {curto}"));
        if self.obtido.len() > MAX_OBTIDO {
            let tirar = self.obtido.len() - MAX_OBTIDO;
            self.obtido.drain(..tirar);
        }
    }
}

/// `US$ 0,40` (quatro casas quando o valor é menor que um centavo).
pub fn dolares(v: f64) -> String {
    let casas = if v != 0.0 && v.abs() < 0.01 { 4 } else { 2 };
    format!("US$ {:.*}", casas, v).replace('.', ",")
}

/// O pedido de gasto para as chamadas pagas desta volta. `falta` é quanto precisa ser
/// aprovado a mais para todas rodarem.
pub fn pedido(
    bot: &str,
    pagas: &[(&ChamadaFerramenta, f64)],
    g: &GastoAprovado,
    falta: f64,
) -> PedidoHumano {
    let total: f64 = pagas.iter().map(|(_, c)| c).sum();
    let nomes: Vec<&str> = pagas.iter().map(|(c, _)| c.nome.as_str()).collect();
    let titulo = format!(
        "O bot {bot} quer gastar {} com {}",
        dolares(total),
        nomes.join(", ")
    );
    let detalhe = if g.aprovacoes.is_empty() {
        format!(
            "Estas ferramentas são pagas. Nada roda sem você aprovar um valor. Sugestão: aprovar {}.",
            dolares(falta)
        )
    } else {
        let obtido = if g.obtido.is_empty() {
            "nada ainda".to_string()
        } else {
            g.obtido.join("; ")
        };
        format!(
            "Já gastou {} dos {} aprovados ({} chamadas pagas). O que já obteve: {}. Para continuar precisa de mais {}.",
            dolares(g.gasto_usd),
            dolares(g.aprovado_usd),
            g.chamadas,
            obtido,
            dolares(falta)
        )
    };
    let mut p = PedidoHumano::novo(TipoPedido::Gasto, titulo, detalhe);
    p.dados = json!({
        "estimativa_usd": total,
        "falta_usd": falta,
        "aprovado_usd": g.aprovado_usd,
        "gasto_usd": g.gasto_usd,
        "obtido": g.obtido,
        "chamadas": pagas.iter().map(|(c, custo)| json!({
            "id": c.id, "nome": c.nome, "argumentos": c.argumentos, "custo_usd": custo,
        })).collect::<Vec<_>>(),
    });
    p.opcoes = vec![format!("Aprovar {}", dolares(falta)), "Negar".into()];
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saldo_e_cabe() {
        let mut g = GastoAprovado::default();
        assert!(!g.cabe(0.0, 0.01));
        assert!(g.aprovar(0.05, None));
        assert!(!g.aprovar(-1.0, None));
        assert!(!g.aprovar(f64::NAN, None));
        assert!(g.cabe(0.0, 0.05));
        assert!(g.cabe(0.04, 0.01));
        assert!(!g.cabe(0.04, 0.02));
        g.registrar("busca.paga", 0.03, "achou 3 artigos");
        assert!((g.saldo() - 0.02).abs() < 1e-12);
        assert_eq!(g.chamadas, 1);
        assert_eq!(g.obtido, vec!["busca.paga: achou 3 artigos"]);
    }

    #[test]
    fn dolares_em_portugues() {
        assert_eq!(dolares(0.4), "US$ 0,40");
        assert_eq!(dolares(0.0025), "US$ 0,0025");
        assert_eq!(dolares(12.0), "US$ 12,00");
    }
}
