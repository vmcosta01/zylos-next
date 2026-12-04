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
    /// Skill que a filha segue (F37.12, `context: fork`): o papel vem dela, não de um bot.
    #[serde(default)]
    pub skill: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Delegado {
    pub execucao_id: String,
    pub estado: EstadoExecucao,
    pub resposta: Option<String>,
    pub erro: Option<String>,
    pub gasto: Gasto,
    /// Quanto a filha (ou uma neta) ficou parada esperando uma pessoa: o pai desconta isso
    /// do próprio limite de tempo.
    #[serde(default)]
    pub segundos_parado: f64,
}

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
        (Some(r), EstadoExecucao::Concluida) => (format!("{cab}\n\n{r}"), false),
        _ => {
            let motivo = d.erro.clone().unwrap_or_else(|| "sem resposta".into());
            (format!("{cab} Não concluiu: {motivo}"), true)
        }
    }
}
