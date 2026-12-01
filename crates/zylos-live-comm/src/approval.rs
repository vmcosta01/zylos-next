//! Eventos de aprovação no barramento (F15.3).
//!
//! O live-comm não guarda pedidos de aprovação: o único tipo e o único store são
//! os do `zylos-approval` (ADR-014). Aqui só ficam os dois eventos que o gateway
//! publica para o cockpit, o desktop e os canais acompanharem as aprovações:
//!
//! - [`aprovacao_criada`](crate::approval::aprovacao_criada): um pedido novo esperando uma pessoa;
//! - [`aprovacao_decidida`](crate::approval::aprovacao_decidida): o pedido foi aprovado, negado, expirou ou uma regra o resolveu.
//!
//! O formato no fio é o que o cockpit já lê (`ApprovalRequested` e o evento
//! customizado `ApprovalResolved`), então nenhum cliente muda.

use crate::event_types::{ApprovalRequested, CustomEvent, ZylosEvent};
use serde::{Deserialize, Serialize};
use zylos_approval::ApprovalRequest;

/// Tópico do evento de pedido criado.
pub const TOPICO_CRIADA: &str = "approvals.requested";
/// Tópico do evento de pedido decidido.
pub const TOPICO_DECIDIDA: &str = "approvals.resolved";
/// Nome do evento customizado de decisão.
pub const EVENTO_DECIDIDA: &str = "ApprovalResolved";

/// Evento de pedido criado, a partir do tipo canônico.
pub fn aprovacao_criada(pedido: &ApprovalRequest) -> ZylosEvent {
    ZylosEvent::ApprovalRequested(ApprovalRequested {
        approval_id: pedido.id.clone(),
        requester_id: pedido.bot_id.clone(),
        action_description: pedido.summary.clone(),
        expires_at: pedido
            .expires_at
            .as_deref()
            .and_then(|e| chrono::DateTime::parse_from_rfc3339(e).ok())
            .map(|d| d.with_timezone(&chrono::Utc)),
    })
}

/// Corpo do evento de decisão. Os campos opcionais ficam fora do JSON quando vazios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AprovacaoDecidida {
    pub approval_id: String,
    /// `approved`, `refused`, `expired` ou `auto_approved`.
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decidido_por: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

/// Evento de pedido decidido.
pub fn aprovacao_decidida(decisao: &AprovacaoDecidida) -> ZylosEvent {
    ZylosEvent::Custom(CustomEvent {
        name: EVENTO_DECIDIDA.to_string(),
        payload: serde_json::to_value(decisao).unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pedido() -> ApprovalRequest {
        serde_json::from_value(serde_json::json!({
            "id": "a1", "bot_id": "bot", "tool_name": "github.abrir_pr",
            "action_category": "low_risk", "summary": "Abrir PR", "arguments_json": "{}",
            "status": "pending", "decision": null, "refuse_reason": null,
            "created_at": "2026-12-01T00:00:00Z", "decided_at": null,
            "expires_at": "2026-12-01T01:00:00Z", "receipt_json": null
        }))
        .unwrap()
    }

    #[test]
    fn criada_usa_o_tipo_canonico_no_formato_que_o_cockpit_le() {
        match aprovacao_criada(&pedido()) {
            ZylosEvent::ApprovalRequested(r) => {
                assert_eq!(r.approval_id, "a1");
                assert_eq!(r.requester_id, "bot");
                assert_eq!(r.action_description, "Abrir PR");
                assert!(r.expires_at.is_some());
            }
            outro => panic!("esperava ApprovalRequested, veio {outro:?}"),
        }
    }

    #[test]
    fn decidida_omite_campos_vazios() {
        let ev = aprovacao_decidida(&AprovacaoDecidida {
            approval_id: "a1".into(),
            status: "approved".into(),
            decidido_por: None,
            motivo: None,
        });
        match ev {
            ZylosEvent::Custom(c) => {
                assert_eq!(c.name, "ApprovalResolved");
                assert_eq!(
                    c.payload,
                    serde_json::json!({"approval_id": "a1", "status": "approved"})
                );
            }
            outro => panic!("esperava Custom, veio {outro:?}"),
        }
    }
}
