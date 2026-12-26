//! Schema de dados para Approval Gates HITL
//!
//! Tipos serializáveis para persistência SQLite e comunicação via API REST.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Decisão do usuário para uma ação que requer aprovação
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    /// Aprova apenas esta instância
    AllowOnce,
    /// Aprova para esta sessão (até fechar o cockpit)
    AllowSession,
    /// Aprova permanentemente para este bot + ferramenta
    AllowAlways,
    /// Recusa esta instância (pode pedir motivo)
    Refuse,
}

impl ApprovalDecision {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AllowOnce => "allow_once",
            Self::AllowSession => "allow_session",
            Self::AllowAlways => "allow_always",
            Self::Refuse => "refuse",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "allow_once" => Some(Self::AllowOnce),
            "allow_session" => Some(Self::AllowSession),
            "allow_always" => Some(Self::AllowAlways),
            "refuse" => Some(Self::Refuse),
            _ => None,
        }
    }
}

/// Estado de uma requisição de aprovação
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Refused,
    Expired,
    Cancelled,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Refused => "refused",
            Self::Expired => "expired",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "refused" => Some(Self::Refused),
            "expired" => Some(Self::Expired),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

/// Categoria de ação que determina se precisa de approval
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionCategory {
    /// Envia mensagem para pessoa externa (sempre pede approval)
    SendMessage,
    /// Faz deploy/mutação de infraestrutura (sempre pede)
    Deploy,
    /// Faz pagamento/transferência financeira (sempre pede)
    Payment,
    /// Assina documento legal (sempre pede)
    SignDocument,
    /// Deleta recurso (pede se for produção)
    DeleteResource,
    /// Lê dados sensíveis (pede se PII)
    ReadSensitive,
    /// Ação de baixo risco (não pede por padrão)
    LowRisk,
}

impl ActionCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SendMessage => "send_message",
            Self::Deploy => "deploy",
            Self::Payment => "payment",
            Self::SignDocument => "sign_document",
            Self::DeleteResource => "delete_resource",
            Self::ReadSensitive => "read_sensitive",
            Self::LowRisk => "low_risk",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "send_message" => Some(Self::SendMessage),
            "deploy" => Some(Self::Deploy),
            "payment" => Some(Self::Payment),
            "sign_document" => Some(Self::SignDocument),
            "delete_resource" => Some(Self::DeleteResource),
            "read_sensitive" => Some(Self::ReadSensitive),
            "low_risk" => Some(Self::LowRisk),
            _ => None,
        }
    }

    /// Se true, sempre exige approval independente de regras
    pub fn always_requires_approval(&self) -> bool {
        matches!(
            self,
            Self::SendMessage | Self::Deploy | Self::Payment | Self::SignDocument
        )
    }
}

/// Por que um pedido precisa de aprovação. Um pedido pode ter vários motivos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum MotivoAprovacao {
    /// O efeito da ferramenta passa do limite de risco do bot.
    Risco { nivel: u8 },
    /// Dados sensíveis (PII, segredo) iriam sair para fora.
    Egress { detalhe: String },
    /// O custo previsto passa do teto.
    Custo { usd: f64 },
    /// Uma regra configurada pede aprovação.
    Regra { regra: String },
}

impl MotivoAprovacao {
    /// Texto em português simples do motivo.
    pub fn texto(&self) -> String {
        match self {
            Self::Risco { nivel } => match nivel {
                4 => "apaga ou não dá para desfazer",
                3 => "manda algo para fora",
                2 => "lê dado sensível",
                _ => "mexe algo nesta máquina ou usa a rede",
            }
            .to_string(),
            Self::Egress { detalhe } => format!("dados sensíveis sairiam: {detalhe}"),
            Self::Custo { usd } => format!("pode custar até US$ {usd:.2}"),
            Self::Regra { regra } => regra.clone(),
        }
    }
}

/// De onde o pedido foi aberto ou decidido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanalAprovacao {
    Cockpit,
    Desktop,
    Cli,
    Telegram,
    Email,
    Api,
}

impl CanalAprovacao {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cockpit => "cockpit",
            Self::Desktop => "desktop",
            Self::Cli => "cli",
            Self::Telegram => "telegram",
            Self::Email => "email",
            Self::Api => "api",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "cockpit" => Some(Self::Cockpit),
            "desktop" => Some(Self::Desktop),
            "cli" => Some(Self::Cli),
            "telegram" => Some(Self::Telegram),
            "email" => Some(Self::Email),
            "api" => Some(Self::Api),
            _ => None,
        }
    }
}

/// Uma requisição de aprovação. É o único tipo de pedido de aprovação do zylos
/// (ADR-014): o painel HITL, a caixa das execuções, o SOAR e os canais usam este.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ApprovalRequest {
    pub id: String,
    pub bot_id: String,
    pub tool_name: String,
    pub action_category: String,
    pub summary: String,
    pub arguments_json: String,
    pub status: String,
    pub decision: Option<String>,
    pub refuse_reason: Option<String>,
    pub created_at: String,
    pub decided_at: Option<String>,
    pub expires_at: Option<String>,
    pub receipt_json: Option<String>,
    /// Tenant dono do pedido (F16). `None` = instalação de um usuário só.
    #[sqlx(default)]
    pub tenant: Option<String>,
    /// Pessoa que pode decidir (dono do bot ou da execução).
    #[sqlx(default)]
    pub dono: Option<String>,
    /// Execução do agente que está parada esperando este pedido.
    #[sqlx(default)]
    pub execucao_id: Option<String>,
    /// Passo da execução em que o pedido foi aberto.
    #[sqlx(default)]
    pub passo: Option<i64>,
    /// Hash de equivalência ([`crate::politica::hash_equivalencia`]): pedidos iguais
    /// ficam agrupados e podem ser decididos juntos.
    #[sqlx(default)]
    pub hash_equivalencia: Option<String>,
    /// Lista de [`MotivoAprovacao`] em JSON.
    #[sqlx(default)]
    pub motivos_json: Option<String>,
    /// Nível da política que abriu o pedido ([`crate::politica::Nivel`]).
    #[sqlx(default)]
    pub nivel: Option<String>,
    /// [`CanalAprovacao`] de origem.
    #[sqlx(default)]
    pub canal_origem: Option<String>,
    /// Quem decidiu (o `sub` do token de quem aprovou ou negou).
    #[sqlx(default)]
    pub decidido_por: Option<String>,
    /// Quando saiu o lembrete da metade do prazo (F15.6).
    #[sqlx(default)]
    pub lembrete_em: Option<String>,
}

impl ApprovalRequest {
    pub fn is_expired(&self) -> bool {
        // Compara instantes, não texto: "Z" e "+00:00" (ou outro fuso) são o mesmo formato
        // ISO 8601 mas não ordenam igual como texto. Prazo ilegível conta como vencido: na
        // dúvida, a aprovação não vale.
        self.expires_at.as_deref().is_some_and(|e| {
            chrono::DateTime::parse_from_rfc3339(e).map_or(true, |d| d <= chrono::Utc::now())
        })
    }

    /// Como `is_expired`, mas com o instante dado (use `ApprovalStore::agora`, que resiste
    /// a relógio voltado).
    pub fn is_expired_em(&self, agora: chrono::DateTime<chrono::Utc>) -> bool {
        match self
            .expires_at
            .as_deref()
            .map(chrono::DateTime::parse_from_rfc3339)
        {
            Some(Ok(expira)) => expira.with_timezone(&chrono::Utc) < agora,
            // Data ilegível: trata como vencida (falha fechada).
            Some(Err(_)) => true,
            None => false,
        }
    }

    pub fn is_pending(&self) -> bool {
        self.status == "pending"
    }

    pub fn action_category_enum(&self) -> Option<ActionCategory> {
        ActionCategory::parse(&self.action_category)
    }

    pub fn status_enum(&self) -> Option<ApprovalStatus> {
        ApprovalStatus::parse(&self.status)
    }

    pub fn decision_enum(&self) -> Option<ApprovalDecision> {
        self.decision.as_deref().and_then(ApprovalDecision::parse)
    }

    /// Motivos do pedido (lista vazia quando não há ou o JSON é inválido).
    pub fn motivos(&self) -> Vec<MotivoAprovacao> {
        self.motivos_json
            .as_deref()
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default()
    }

    pub fn canal_origem_enum(&self) -> Option<CanalAprovacao> {
        self.canal_origem.as_deref().and_then(CanalAprovacao::parse)
    }

    /// Motivos em linguagem simples, um por linha.
    pub fn por_que(&self) -> Vec<String> {
        self.motivos().iter().map(MotivoAprovacao::texto).collect()
    }
}

/// Regra de approval persistente (allow-always)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ApprovalRule {
    pub id: String,
    pub bot_id: String,
    pub tool_name: String,
    pub action_category: String,
    pub arguments_pattern: Option<String>,
    pub decision: String,
    pub created_at: String,
    pub created_by: String,
    /// Até quando a regra vale (F15.5). `None` = até ser revogada.
    #[sqlx(default)]
    pub expira_em: Option<String>,
    /// Quando foi revogada. Regra revogada não aprova nada, mas fica no histórico.
    #[sqlx(default)]
    pub revogada_em: Option<String>,
    #[sqlx(default)]
    pub revogada_por: Option<String>,
    /// Tenant da regra (F16): só vale para os pedidos desse tenant.
    #[sqlx(default)]
    #[serde(default = "tenant_local")]
    pub tenant: String,
}

fn tenant_local() -> String {
    crate::store::TENANT_LOCAL.to_string()
}

/// Request body para decidir uma aprovação
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecideRequest {
    pub decision: String,
    pub refuse_reason: Option<String>,
}

/// Response body após decisão
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecideResponse {
    pub id: String,
    pub status: String,
    pub decided_at: String,
}

/// Request body para criar nova requisição de aprovação
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateApprovalRequest {
    pub bot_id: String,
    pub tool_name: String,
    pub action_category: String,
    pub summary: String,
    pub arguments_json: String,
    pub expires_in_seconds: Option<u64>,
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default)]
    pub dono: Option<String>,
    #[serde(default)]
    pub execucao_id: Option<String>,
    #[serde(default)]
    pub passo: Option<i64>,
    /// Se vier vazio, o store calcula a partir de bot, ferramenta e argumentos.
    #[serde(default)]
    pub hash_equivalencia: Option<String>,
    #[serde(default)]
    pub motivos: Vec<MotivoAprovacao>,
    #[serde(default)]
    pub nivel: Option<String>,
    #[serde(default)]
    pub canal_origem: Option<CanalAprovacao>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn texto_por_variante() {
        assert_eq!(
            MotivoAprovacao::Risco { nivel: 4 }.texto(),
            "apaga ou não dá para desfazer"
        );
        assert_eq!(
            MotivoAprovacao::Risco { nivel: 3 }.texto(),
            "manda algo para fora"
        );
        assert_eq!(
            MotivoAprovacao::Risco { nivel: 2 }.texto(),
            "lê dado sensível"
        );
        assert_eq!(
            MotivoAprovacao::Risco { nivel: 1 }.texto(),
            "mexe algo nesta máquina ou usa a rede"
        );
        assert_eq!(
            MotivoAprovacao::Risco { nivel: 9 }.texto(),
            "mexe algo nesta máquina ou usa a rede"
        );
        assert_eq!(
            MotivoAprovacao::Egress {
                detalhe: "e-mail do dono".into()
            }
            .texto(),
            "dados sensíveis sairiam: e-mail do dono"
        );
        assert_eq!(
            MotivoAprovacao::Custo { usd: 0.4 }.texto(),
            "pode custar até US$ 0.40"
        );
        assert_eq!(
            MotivoAprovacao::Regra {
                regra: "só para o dono".into()
            }
            .texto(),
            "só para o dono"
        );
    }

    #[test]
    fn por_que_lista_os_motivos() {
        let mut pedido = ApprovalRequest {
            id: String::new(),
            bot_id: String::new(),
            tool_name: String::new(),
            action_category: String::new(),
            summary: String::new(),
            arguments_json: String::new(),
            status: String::new(),
            decision: None,
            refuse_reason: None,
            created_at: String::new(),
            decided_at: None,
            expires_at: None,
            receipt_json: None,
            tenant: None,
            dono: None,
            execucao_id: None,
            passo: None,
            hash_equivalencia: None,
            motivos_json: Some(
                serde_json::to_string(&[
                    MotivoAprovacao::Risco { nivel: 3 },
                    MotivoAprovacao::Custo { usd: 1.5 },
                ])
                .unwrap(),
            ),
            nivel: None,
            canal_origem: None,
            decidido_por: None,
            lembrete_em: None,
        };
        assert_eq!(
            pedido.por_que(),
            vec![
                "manda algo para fora".to_string(),
                "pode custar até US$ 1.50".to_string(),
            ]
        );
        pedido.motivos_json = None;
        assert!(pedido.por_que().is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn com_prazo(expira: Option<&str>) -> ApprovalRequest {
        serde_json::from_value(serde_json::json!({
            "id": "1", "bot_id": "b", "tool_name": "t", "action_category": "low_risk",
            "summary": "s", "arguments_json": "{}", "status": "pending", "decision": null,
            "refuse_reason": null, "created_at": "x", "decided_at": null, "expires_at": expira,
            "receipt_json": null
        }))
        .unwrap()
    }

    #[test]
    fn vencimento_compara_instantes_e_nao_texto() {
        let futuro = chrono::Utc::now() + chrono::Duration::hours(1);
        // Mesmo instante futuro em três grafias: nenhuma vence.
        for e in [
            futuro.to_rfc3339(),
            futuro.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            futuro
                .with_timezone(&chrono::FixedOffset::west_opt(3 * 3600).unwrap())
                .to_rfc3339(),
        ] {
            assert!(!com_prazo(Some(&e)).is_expired(), "{e}");
        }
        let passado = chrono::Utc::now() - chrono::Duration::hours(1);
        let em_sp = passado.with_timezone(&chrono::FixedOffset::west_opt(3 * 3600).unwrap());
        assert!(com_prazo(Some(&em_sp.to_rfc3339())).is_expired());
        assert!(com_prazo(Some("lixo")).is_expired());
        assert!(!com_prazo(None).is_expired());
    }

    #[test]
    fn test_approval_decision_roundtrip() {
        let decisions = [
            ApprovalDecision::AllowOnce,
            ApprovalDecision::AllowSession,
            ApprovalDecision::AllowAlways,
            ApprovalDecision::Refuse,
        ];
        for d in decisions {
            let s = d.as_str();
            let parsed = ApprovalDecision::parse(s).unwrap();
            assert_eq!(d, parsed);
        }
    }

    #[test]
    fn test_action_category_always_requires() {
        assert!(ActionCategory::SendMessage.always_requires_approval());
        assert!(ActionCategory::Deploy.always_requires_approval());
        assert!(ActionCategory::Payment.always_requires_approval());
        assert!(ActionCategory::SignDocument.always_requires_approval());
        assert!(!ActionCategory::DeleteResource.always_requires_approval());
        assert!(!ActionCategory::ReadSensitive.always_requires_approval());
        assert!(!ActionCategory::LowRisk.always_requires_approval());
    }

    #[test]
    fn test_status_roundtrip() {
        let statuses = [
            ApprovalStatus::Pending,
            ApprovalStatus::Approved,
            ApprovalStatus::Refused,
            ApprovalStatus::Expired,
            ApprovalStatus::Cancelled,
        ];
        for s in statuses {
            let str_val = s.as_str();
            let parsed = ApprovalStatus::parse(str_val).unwrap();
            assert_eq!(s, parsed);
        }
    }

    #[test]
    fn test_invalid_from_str_returns_none() {
        assert!(ApprovalDecision::parse("invalid").is_none());
        assert!(ApprovalStatus::parse("invalid").is_none());
        assert!(ActionCategory::parse("invalid").is_none());
    }
}
