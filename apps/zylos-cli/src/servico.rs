//! `zylos servico ...` (F20.7): atalho para os comandos do `zylos-daemon`, o serviço do
//! sistema que mantém o gateway vivo sem ninguém logado.
//!
//! A CLI não reimplementa nada: acha o binário `zylos-daemon` (ao lado da CLI, em
//! `ZYLOS_DAEMON_BIN` ou no PATH) e repassa o comando, com a entrada e a saída do terminal.
//!
//! Também mora aqui a leitura do `gateway.json` (escrito pelo daemon, F20.1), que a
//! CLI usa como endereço padrão do gateway quando nem `--gateway-url` nem
//! `ZYLOS_GATEWAY_URL` foram dados.

use anyhow::{Context, Result};
use clap::Subcommand;
use std::path::{Path, PathBuf};

#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum ServicoAcao {
    /// Instala o zylos como serviço do sistema (no Windows, rode o terminal como administrador)
    Instalar,
    /// Para e remove o serviço
    Remover,
    /// Inicia o serviço já instalado
    Iniciar,
    /// Para o serviço
    Parar,
    /// Mostra se o serviço está instalado e rodando, e como está o gateway
    Estado {
        /// Saída em JSON
        #[arg(long)]
        json: bool,
    },
}

impl ServicoAcao {
    /// Argumentos passados ao `zylos-daemon`.
    pub fn argumentos(&self) -> Vec<&'static str> {
        match self {
            ServicoAcao::Instalar => vec!["instalar"],
            ServicoAcao::Remover => vec!["remover"],
            ServicoAcao::Iniciar => vec!["iniciar"],
            ServicoAcao::Parar => vec!["parar"],
            ServicoAcao::Estado { json: false } => vec!["estado"],
            ServicoAcao::Estado { json: true } => vec!["estado", "--json"],
        }
    }
}

fn nome_daemon() -> &'static str {
    if cfg!(windows) {
        "zylos-daemon.exe"
    } else {
        "zylos-daemon"
    }
}

/// Onde está o `zylos-daemon`: `ZYLOS_DAEMON_BIN`, ao lado da CLI, ou o nome puro (PATH).
pub fn achar_daemon() -> PathBuf {
    if let Some(p) = std::env::var_os("ZYLOS_DAEMON_BIN") {
        return PathBuf::from(p);
    }
    let ao_lado = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join(nome_daemon())));
    match ao_lado {
        Some(p) if p.exists() => p,
        _ => PathBuf::from(nome_daemon()),
    }
}

/// Roda `zylos-daemon <acao>` no terminal atual e devolve erro se ele falhar.
pub fn rodar(acao: &ServicoAcao) -> Result<()> {
    let daemon = achar_daemon();
    let status = std::process::Command::new(&daemon)
        .args(acao.argumentos())
        .status()
        .with_context(|| {
            format!(
                "não achei o zylos-daemon ({}). Ele vem junto com a CLI; \
                 ou aponte ZYLOS_DAEMON_BIN para ele",
                daemon.display()
            )
        })?;
    if !status.success() {
        anyhow::bail!("o zylos-daemon terminou com erro ({status})");
    }
    Ok(())
}

/// URL do gateway anunciado em `gateway.json`, se o arquivo existe e aponta para esta máquina.
pub fn url_anunciada(arquivo: &Path) -> Option<String> {
    let txt = std::fs::read_to_string(arquivo).ok()?;
    let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
    let porta = u16::try_from(v.get("porta")?.as_u64()?).ok()?;
    let host = v
        .get("host")
        .and_then(|h| h.as_str())
        .unwrap_or("127.0.0.1");
    matches!(host, "127.0.0.1" | "localhost" | "::1").then(|| format!("http://127.0.0.1:{porta}"))
}

/// Endereço do gateway: o dado na linha de comando ou em `ZYLOS_GATEWAY_URL`; senão o
/// anunciado pelo serviço (`gateway.json` em `ZYLOS_DADOS` ou `~/.zylos`); senão `http://localhost:3000`.
pub fn resolver_gateway(dado: Option<String>) -> String {
    dado.or_else(|| {
        use zylos_contrato::gateway::env;
        env::arquivo_anuncio(std::env::var_os(env::DADOS), dirs_casa())
            .and_then(|a| url_anunciada(&a))
    })
    .unwrap_or_else(|| "http://localhost:3000".to_string())
}

fn dirs_casa() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argumentos_repassados_ao_daemon() {
        assert_eq!(ServicoAcao::Instalar.argumentos(), ["instalar"]);
        assert_eq!(
            ServicoAcao::Estado { json: true }.argumentos(),
            ["estado", "--json"]
        );
    }

    #[test]
    fn gateway_json_vira_url_local() {
        let dir = tempfile::tempdir().unwrap();
        let arq = dir.path().join("gateway.json");
        assert_eq!(url_anunciada(&arq), None);
        std::fs::write(&arq, r#"{"porta":3917,"pid":10,"host":"127.0.0.1"}"#).unwrap();
        assert_eq!(
            url_anunciada(&arq).as_deref(),
            Some("http://127.0.0.1:3917")
        );
        // Host de fora nunca vira padrão.
        std::fs::write(&arq, r#"{"porta":3917,"host":"10.0.0.2"}"#).unwrap();
        assert_eq!(url_anunciada(&arq), None);
        std::fs::write(&arq, "lixo").unwrap();
        assert_eq!(url_anunciada(&arq), None);
    }

    #[test]
    fn url_dada_ganha_do_anuncio() {
        assert_eq!(
            resolver_gateway(Some("http://x:1".into())),
            "http://x:1".to_string()
        );
    }
}
