//! Agent Client Protocol (ACP) no zylos, nos dois sentidos (F27C).
//!
//! - [`agente`]: o zylos como agente que editores abrem por stdio (`zylos-cli acp`). O
//!   [`agente::Motor`] decide o que responder; a [`agente::Sessao`] fala com o editor.
//! - [`cliente`]: o zylos como cliente de agentes ACP (Claude Code, Codex, Gemini CLI pelos
//!   adaptadores deles). O [`cliente::Anfitriao`] atende o que o agente externo pede
//!   (permissão, arquivos, terminal); [`cliente::AnfitriaoPasta`] é o pronto, preso a uma
//!   pasta.
//! - [`fichas`]: `~/.zylos/agentes_acp.toml` e as fichas de fábrica.
//! - [`rastro`]: rastro do fio por sessão (`ZYLOS_RASTRO_FIO`) e contagem dos métodos que faltam.
//! - [`rpc`]: JSON-RPC 2.0 nos dois sentidos, uma mensagem por linha.
//! - [`terminal`]: saída de terminal em pedaços (UTF-8 cortado, marcas OSC 633/133 do shell).
//!
//! Versão do protocolo: 1 (conferida contra `agent-client-protocol-schema` 1.22 nos testes).
//! As mensagens são montadas como JSON; os testes de conformidade leem cada uma com os
//! tipos oficiais.

#![forbid(unsafe_code)]

pub mod agente;
pub mod cliente;
pub mod fichas;
pub mod rastro;
pub mod rpc;
pub mod terminal;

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

/// Tira do ambiente herdado por um agente externo as variáveis com cara de segredo
/// (`*KEY*`, `*TOKEN*`, `*SECRET*`, `*PASSWORD*`, `*SENHA*`, `*CREDENTIAL*`), a não ser as
/// que começam com um dos prefixos de `manter` (as do próprio agente, ex. `ANTHROPIC_`).
/// O agente não precisa das chaves do zylos nem das de outros provedores.
pub fn segredos_a_tirar(nomes: impl Iterator<Item = String>, manter: &[String]) -> Vec<String> {
    const SINAIS: [&str; 6] = ["KEY", "TOKEN", "SECRET", "PASSWORD", "SENHA", "CREDENTIAL"];
    nomes
        .filter(|n| {
            let m = n.to_ascii_uppercase();
            SINAIS.iter().any(|s| m.contains(s))
                && !manter
                    .iter()
                    .any(|p| m.starts_with(&p.to_ascii_uppercase()))
        })
        .collect()
}

/// Aplica [`segredos_a_tirar`] num comando, com o ambiente deste processo.
pub fn limpar_ambiente(c: &mut tokio::process::Command, manter: &[String]) {
    for n in segredos_a_tirar(
        std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()),
        manter,
    ) {
        c.env_remove(n);
    }
}

#[cfg(test)]
mod testes_ambiente {
    use super::*;

    #[test]
    fn tira_segredos_alheios_e_mantem_os_do_agente() {
        let nomes = [
            "PATH",
            "HOME",
            "ANTHROPIC_API_KEY",
            "OPENAI_API_KEY",
            "ZYLOS_TOKEN",
            "GHOSTCLI_API_KEY",
            "ZYLOS_FALSO_ARGS",
            "github_token",
        ]
        .map(String::from);
        let t = segredos_a_tirar(nomes.into_iter(), &["ANTHROPIC_".into()]);
        assert_eq!(
            t,
            [
                "OPENAI_API_KEY",
                "ZYLOS_TOKEN",
                "GHOSTCLI_API_KEY",
                "github_token"
            ]
        );
    }
}
