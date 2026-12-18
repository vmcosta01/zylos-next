//! F61.6: perto do teto de gasto, o agente troca sozinho para um modelo mais barato.
//!
//! Com `limites.max_custo_usd` e um modelo econômico configurado (`[modelos] economico`, ou a
//! reserva mais barata que o principal), quando o gasto passa de [`FRACAO_TROCA`] do teto as
//! próximas chamadas vão ao econômico, e a troca fica no rastro. O teto continua valendo: ao
//! passar dele a execução para, como antes (35.2). A troca só acontece uma vez por execução.

use crate::tipos::Execucao;

/// Fração do teto de gasto a partir da qual o agente troca para o modelo econômico.
pub const FRACAO_TROCA: f64 = 0.8;
/// Com o econômico já em uso, o aviso de fechamento por custo só vem nesta fração.
pub const FRACAO_FECHAMENTO_ECONOMICO: f64 = 0.95;

/// Verdadeiro quando há teto, o gasto passou de [`FRACAO_TROCA`] dele e a troca ainda não
/// foi feita.
pub fn deve_trocar(e: &Execucao) -> bool {
    !e.modelo_economico
        && matches!(
            (e.gasto.custo_usd, e.limites.max_custo_usd),
            (Some(gasto), Some(max)) if max > 0.0 && gasto >= FRACAO_TROCA * max
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn execucao(gasto: Option<f64>, teto: Option<f64>) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.gasto.custo_usd = gasto;
        e.limites.max_custo_usd = teto;
        e
    }

    #[test]
    fn troca_so_perto_do_teto_e_uma_vez() {
        assert!(!deve_trocar(&execucao(Some(0.5), Some(1.0))));
        assert!(!deve_trocar(&execucao(Some(0.9), None)));
        assert!(!deve_trocar(&execucao(None, Some(1.0))));
        let mut e = execucao(Some(0.8), Some(1.0));
        assert!(deve_trocar(&e));
        e.modelo_economico = true;
        assert!(!deve_trocar(&e));
    }
}
