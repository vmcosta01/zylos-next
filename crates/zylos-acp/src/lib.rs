//! Agent Client Protocol (ACP) no zylos, nos dois sentidos (F27C).
//!
//! - [`agente`]: o zylos como agente que editores abrem por stdio (`zylos-cli acp`). O
//!   [`agente::Motor`] decide o que responder; a [`agente::Sessao`] fala com o editor.
//! - [`cliente`]: o zylos como cliente de agentes ACP (Claude Code, Codex, Gemini CLI pelos
//!   adaptadores deles). O [`cliente::Anfitriao`] atende o que o agente externo pede
//!   (permissão, arquivos, terminal); [`cliente::AnfitriaoPasta`] é o pronto, preso a uma
//!   pasta.
//! - [`fichas`]: `~/.zylos/agentes_acp.toml` e as fichas de fábrica.
//! - [`rpc`]: JSON-RPC 2.0 nos dois sentidos, uma mensagem por linha.
//!
//! Versão do protocolo: 1 (conferida contra `agent-client-protocol-schema` 1.22 nos testes).
//! As mensagens são montadas como JSON; os testes de conformidade leem cada uma com os
//! tipos oficiais.

pub mod agente;
pub mod cliente;
pub mod fichas;
pub mod rpc;

/// A versão do ACP que o zylos fala.
pub const VERSAO_PROTOCOLO: u64 = 1;

/// Por que um turno terminou (`stopReason`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoFim {
    /// O agente terminou de responder.
    Fim,
    /// Acabaram os tokens.
    LimiteTokens,
    /// Passou do limite de passos.
    LimitePassos,
    /// O modelo se recusou.
    Recusa,
    Cancelado,
}

impl MotivoFim {
    pub fn como_texto(self) -> &'static str {
        match self {
            MotivoFim::Fim => "end_turn",
            MotivoFim::LimiteTokens => "max_tokens",
            MotivoFim::LimitePassos => "max_turn_requests",
            MotivoFim::Recusa => "refusal",
            MotivoFim::Cancelado => "cancelled",
        }
    }

    pub fn de_texto(s: &str) -> Option<Self> {
        Some(match s {
            "end_turn" => MotivoFim::Fim,
            "max_tokens" => MotivoFim::LimiteTokens,
            "max_turn_requests" => MotivoFim::LimitePassos,
            "refusal" => MotivoFim::Recusa,
            "cancelled" => MotivoFim::Cancelado,
            _ => return None,
        })
    }
}

/// O texto de uma lista de `ContentBlock` (texto direto, recursos embutidos com texto e
/// links de recurso viram linhas; imagens viram `[imagem]`).
pub fn texto_dos_blocos(blocos: &[serde_json::Value]) -> String {
    let mut partes = Vec::new();
    for b in blocos {
        match b["type"].as_str() {
            Some("text") => partes.push(b["text"].as_str().unwrap_or("").to_string()),
            Some("resource") => {
                let r = &b["resource"];
                let uri = r["uri"].as_str().unwrap_or("");
                if let Some(t) = r["text"].as_str() {
                    partes.push(format!("<arquivo uri=\"{uri}\">\n{t}\n</arquivo>"));
                }
            }
            Some("resource_link") => partes.push(format!(
                "[arquivo citado: {}]",
                b["uri"].as_str().unwrap_or("")
            )),
            Some("image") => partes.push("[imagem]".into()),
            Some("audio") => partes.push("[áudio]".into()),
            _ => {}
        }
    }
    partes.join("\n\n")
}
