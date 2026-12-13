//! `zylos-cli mcp login <servidor>` e `mcp logout <servidor>` (F37.16): login OAuth num
//! servidor MCP remoto do `mcp.toml`. Abre o navegador (e mostra o endereço, caso não abra),
//! espera a volta no próprio computador e guarda os tokens só para o usuário.

use anyhow::{anyhow, bail, Result};
use clap::Subcommand;
use zylos_ferramentas::mcp::{caminho_do_ambiente, ArquivoMcp, ConfigServidor};
use zylos_ferramentas::mcp_oauth;

#[derive(Subcommand, Debug, Clone)]
pub enum McpAcao {
    /// Faz login OAuth num servidor MCP remoto do mcp.toml
    Login { nome: String },
    /// Esquece o login de um servidor MCP
    Logout { nome: String },
    /// Põe o zylos como servidor MCP na config de outro programa (F57.1), sem estragar o
    /// arquivo: original em .bak, comentários mantidos
    Inscrever {
        #[arg(value_enum)]
        cliente: crate::mcp_inscrever::Cliente,
        /// Só este bot (`zylos-cli mcp --bot X`)
        #[arg(long)]
        bot: Option<String>,
        /// Tira a entrada do zylos em vez de pôr
        #[arg(long)]
        desfazer: bool,
        /// Outro arquivo de config em vez do padrão do programa
        #[arg(long)]
        arquivo: Option<std::path::PathBuf>,
    },
}

pub async fn rodar(acao: McpAcao) -> Result<()> {
    match acao {
        McpAcao::Login { nome } => login(&nome).await,
        McpAcao::Logout { nome } => logout(&nome),
        McpAcao::Inscrever {
            cliente,
            bot,
            desfazer,
            arquivo,
        } => crate::mcp_inscrever::inscrever(cliente, bot.as_deref(), desfazer, arquivo),
    }
}

fn servidor(nome: &str) -> Result<ConfigServidor> {
    let caminho = caminho_do_ambiente(&|k| std::env::var(k).ok());
    let arquivo = ArquivoMcp::ler(&caminho).map_err(|e| anyhow!(e))?;
    arquivo
        .servidores
        .into_iter()
        .find(|s| s.nome == nome)
        .ok_or_else(|| anyhow!("não há servidor MCP {nome:?} em {}", caminho.display()))
}

/// Abre o endereço no navegador padrão, sem passar por um shell.
fn abrir_navegador(url: &str) {
    eprintln!("Abra este endereço no navegador para fazer o login:\n{url}");
    #[cfg(windows)]
    let r = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    if let Err(e) = r {
        eprintln!("(não consegui abrir o navegador sozinho: {e})");
    }
}

pub async fn login(nome: &str) -> Result<()> {
    let s = servidor(nome)?;
    let Some(url) = s.url.as_deref() else {
        bail!("o servidor MCP {nome} roda no computador (comando), não pede login");
    };
    mcp_oauth::entrar(nome, url, s.oauth_client_id.as_deref(), abrir_navegador)
        .await
        .map_err(|e| anyhow!(e))?;
    eprintln!("Login feito em {nome}. Recarregue os servidores MCP do gateway para usar.");
    Ok(())
}

pub fn logout(nome: &str) -> Result<()> {
    if mcp_oauth::apagar(nome).map_err(|e| anyhow!(e))? {
        eprintln!("Login de {nome} esquecido.");
    } else {
        eprintln!("Não havia login guardado para {nome}.");
    }
    Ok(())
}
