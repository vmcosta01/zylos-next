//! Subagentes (fase F6): `agente.delegar` cria uma execução filha com a conversa limpa.
//!
//! O laço não sabe carregar bots; quem sabe é o [`Delegador`] (o gateway implementa). O
//! laço calcula o orçamento da filha a partir do que sobra no pai, dividido pelas delegações
//! da mesma volta, e soma o custo da filha no gasto do pai: pai + filhos nunca passam do
//! limite do pai.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_pensar::conversa::ChamadaFerramenta;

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
}

#[async_trait]
pub trait Delegador: Send + Sync {
    /// Cria e põe para rodar a execução filha; devolve o id.
    async fn iniciar(&self, pedido: PedidoDelegacao) -> Result<String, String>;
    /// Espera a filha terminar (cancelando-a se `cancelar` disparar).
    async fn esperar(&self, execucao_id: &str, cancelar: CancellationToken) -> Delegado;
}

/// A ferramenta que fala com agentes ACP (27.25).
pub const DELEGAR_ACP: &str = "codigo.delegar_acp";

/// `agente.delegar` com `destino = "acp:<agente>"` (27.26) vira uma chamada de
/// `codigo.delegar_acp` só leitura, com o mesmo id: passa pela lista de ferramentas do bot,
/// pela aprovação e pelo egress como qualquer outra. `None` = não é para um agente ACP.
pub fn destino_acp(c: &ChamadaFerramenta) -> Option<ChamadaFerramenta> {
    if c.nome != zylos_ferramentas::DELEGAR {
        return None;
    }
    let agente = c.argumentos["destino"]
        .as_str()?
        .trim()
        .strip_prefix("acp:")?
        .trim();
    Some(ChamadaFerramenta {
        id: c.id.clone(),
        nome: DELEGAR_ACP.into(),
        argumentos: json!({
            "agente": agente,
            "tarefa": c.argumentos["tarefa"],
            "permissoes": "so_leitura",
        }),
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destino_acp_vira_delegacao_acp_so_leitura() {
        let c = |a: serde_json::Value| ChamadaFerramenta {
            id: "c1".into(),
            nome: zylos_ferramentas::DELEGAR.into(),
            argumentos: a,
        };
        let n = destino_acp(&c(json!({"tarefa": "revise", "destino": "acp:gemini"}))).unwrap();
        assert_eq!(n.id, "c1");
        assert_eq!(n.nome, DELEGAR_ACP);
        assert_eq!(
            n.argumentos,
            json!({"agente": "gemini", "tarefa": "revise", "permissoes": "so_leitura"})
        );
        assert!(destino_acp(&c(json!({"tarefa": "x", "perfil": "revisor"}))).is_none());
        assert!(destino_acp(&c(json!({"tarefa": "x", "destino": "bot"}))).is_none());
    }
}
