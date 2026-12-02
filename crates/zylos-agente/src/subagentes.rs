//! Subagentes (fase F6): `agente.delegar` cria uma execução filha com a conversa limpa.
//!
//! O laço não sabe carregar bots; quem sabe é o [`Delegador`] (o gateway implementa). O
//! laço calcula o orçamento da filha a partir do que sobra no pai, dividido pelas delegações
//! da mesma volta, e soma o custo da filha no gasto do pai: pai + filhos nunca passam do
//! limite do pai.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::{EstadoExecucao, Gasto, LimitesPedidos};

/// Profundidade máxima: o pai, a filha e a neta.
pub const MAX_PROFUNDIDADE: u32 = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoDelegacao {
    pub pai_id: String,
    /// Bot do pai (usado quando não vem `perfil`).
    pub bot_pai: String,
    pub perfil: Option<String>,
    pub tarefa: String,
    /// Já apertados pelo orçamento que sobra no pai.
    pub limites: LimitesPedidos,
    /// 1 para filha, 2 para neta.
    pub profundidade: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Delegado {
    pub execucao_id: String,
    pub estado: EstadoExecucao,
    pub resposta: Option<String>,
    pub erro: Option<String>,
    pub gasto: Gasto,
    /// URLs que a filha (e as netas) leram com `web.ler`, normalizadas (F25.1d): o pai pode
    /// citá-las no relatório.
    #[serde(default)]
    pub fontes_lidas: Vec<String>,
}

/// Mais caracteres da resposta da filha que voltam ao pai. O contexto da filha (as buscas, as
/// páginas lidas, as tentativas) nunca volta; só a resposta, e cortada aqui se for enorme.
pub const MAX_RESPOSTA_FILHA: usize = 12_000;

#[async_trait]
pub trait Delegador: Send + Sync {
    /// Cria e põe para rodar a execução filha; devolve o id.
    async fn iniciar(&self, pedido: PedidoDelegacao) -> Result<String, String>;
    /// Espera a filha terminar (cancelando-a se `cancelar` disparar).
    async fn esperar(&self, execucao_id: &str, cancelar: CancellationToken) -> Delegado;
}

/// O texto que volta ao pai como resultado da ferramenta.
pub fn resultado_para_o_pai(perfil: &str, d: &Delegado) -> (String, bool) {
    let custo = d
        .gasto
        .custo_usd
        .map(|c| format!(", US$ {c:.4}"))
        .unwrap_or_default();
    let cab = format!(
        "Subagente {perfil} (execução {}) terminou em {:?}{custo}.",
        d.execucao_id, d.estado
    );
    match (&d.resposta, d.estado) {
        (Some(r), EstadoExecucao::Concluida) => {
            let n = r.chars().count();
            let r = if n > MAX_RESPOSTA_FILHA {
                let corte: String = r.chars().take(MAX_RESPOSTA_FILHA).collect();
                format!(
                    "{corte}\n\n[resposta cortada: {n} caracteres; a inteira está na execução {}]",
                    d.execucao_id
                )
            } else {
                r.clone()
            };
            (format!("{cab}\n\n{r}"), false)
        }
        _ => {
            let motivo = d.erro.clone().unwrap_or_else(|| "sem resposta".into());
            (format!("{cab} Não concluiu: {motivo}"), true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resposta_enorme_da_filha_volta_cortada() {
        let d = Delegado {
            execucao_id: "f1".into(),
            estado: EstadoExecucao::Concluida,
            resposta: Some("x".repeat(MAX_RESPOSTA_FILHA + 500)),
            erro: None,
            gasto: Gasto::default(),
            fontes_lidas: vec![],
        };
        let (t, falhou) = resultado_para_o_pai("pesquisador", &d);
        assert!(!falhou);
        assert!(t.chars().count() < MAX_RESPOSTA_FILHA + 300, "{}", t.len());
        assert!(t.contains("resposta cortada") && t.contains("execução f1"));
    }
}
