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

/// O que um programa precisa do sistema para rodar no Linux, no macOS e no Windows.
const AMBIENTE_BASICO: &[&str] = &[
    // Sistema e pessoa.
    "PATH",
    "PATHEXT",
    "HOME",
    "USER",
    "LOGNAME",
    "USERNAME",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "SHELL",
    "COMSPEC",
    "SYSTEMROOT",
    "SYSTEMDRIVE",
    "WINDIR",
    "OS",
    "TEMP",
    "TMP",
    "TMPDIR",
    "APPDATA",
    "LOCALAPPDATA",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMW6432",
    "COMMONPROGRAMFILES",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
    // Idioma, hora e tela.
    "LANG",
    "LANGUAGE",
    "TZ",
    "TERM",
    "COLORTERM",
    "NO_COLOR",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    // Rede.
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NODE_EXTRA_CA_CERTS",
    // Onde ficam as linguagens instaladas.
    "CARGO_HOME",
    "RUSTUP_HOME",
    "NVM_DIR",
    "JAVA_HOME",
    "GOPATH",
    "GOROOT",
    // Onde a medição de cobertura grava: sem ela, o arquivo cai na pasta de trabalho do filho.
    "LLVM_PROFILE_FILE",
];

/// Um agente externo pode herdar esta variável? Só o básico do sistema e o que começa com um
/// dos `manter` (as do próprio agente, ex. `ANTHROPIC_`). É uma lista do que passa, e não do
/// que não passa: uma chave com um nome que ninguém previu fica de fora (defeito 99).
pub fn pode_herdar(nome: &str, manter: &[String]) -> bool {
    let m = nome.to_ascii_uppercase();
    AMBIENTE_BASICO.contains(&m.as_str())
        || m.starts_with("LC_")
        || m.starts_with("XDG_")
        || manter
            .iter()
            .any(|p| !p.is_empty() && m.starts_with(&p.to_ascii_uppercase()))
}

/// Deixa no comando só o que [`pode_herdar`] do ambiente deste processo. Apaga também o que já
/// foi posto com `env`: chame antes de pôr as variáveis do próprio comando.
pub fn limpar_ambiente(c: &mut tokio::process::Command, manter: &[String]) {
    c.env_clear();
    c.envs(std::env::vars_os().filter(|(n, _)| n.to_str().is_some_and(|n| pode_herdar(n, manter))));
}

#[cfg(test)]
mod testes_ambiente {
    use super::*;

    #[test]
    fn limpar_ambiente_deixa_so_o_basico_no_comando() {
        let manter = ["agentex_".to_string()];
        let mut c = tokio::process::Command::new("true");
        c.env("SERVICO_X_API", "segredo");
        limpar_ambiente(&mut c, &manter);
        let nomes: Vec<_> = c
            .as_std()
            .get_envs()
            .map(|(n, _)| n.to_string_lossy().into_owned())
            .collect();
        assert!(nomes.iter().all(|n| pode_herdar(n, &manter)), "{nomes:?}");
        assert!(nomes.iter().any(|n| n.eq_ignore_ascii_case("PATH")));
    }

    #[test]
    fn so_passa_o_basico_e_o_do_proprio_agente() {
        let manter = ["agentex_".to_string(), String::new()];
        for n in [
            "Path",
            "LLVM_PROFILE_FILE",
            "HOME",
            "lc_all",
            "ProgramFiles(x86)",
            "AGENTEX_CHAVE",
        ] {
            assert!(pode_herdar(n, &manter), "{n}");
        }
        for n in [
            "SERVICO_X_API",
            "MINHAAPICORRETA",
            "SERVICO_X_TOKEN",
            "BANCO_URL",
            "PATH_DO_SERVICO",
        ] {
            assert!(!pode_herdar(n, &manter), "{n}");
        }
        assert!(!pode_herdar("AGENTEX_CHAVE", &[]));
    }
}
