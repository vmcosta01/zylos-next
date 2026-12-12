//! `zylos-cli mcp inscrever <cliente>` (F57.1): põe o zylos como servidor MCP na config de
//! outro programa (Claude Code, Claude Desktop, Cursor, VS Code, Zed) sem estragar o arquivo:
//! grava de uma vez, guarda o original em `.bak`, mantém comentários, BOM e CRLF e devolve o
//! original se o resultado não conferir (`zylos_pensar::escrita_segura`).
//! `--desfazer` tira só a entrada do zylos. O Codex usa TOML: lá a linha vai à mão
//! (`docs/mcp.md`).

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use clap::ValueEnum;
use serde_json::{json, Value};
use zylos_pensar::escrita_segura::{editar, jsonc_por, jsonc_tirar, jsonc_valido};

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cliente {
    ClaudeCode,
    ClaudeDesktop,
    Cursor,
    /// `.vscode/mcp.json` da pasta atual
    Vscode,
    Zed,
}

/// Onde fica a config de cada cliente, a partir das variáveis de ambiente (`HOME` ou
/// `USERPROFILE`, `APPDATA` no Windows) e da pasta atual.
pub fn arquivo(
    cliente: Cliente,
    ambiente: &dyn Fn(&str) -> Option<String>,
    pasta_atual: &Path,
) -> Result<PathBuf> {
    let casa = || {
        ambiente("USERPROFILE")
            .or_else(|| ambiente("HOME"))
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("não achei a pasta do usuário (HOME/USERPROFILE)"))
    };
    let appdata = ambiente("APPDATA").map(PathBuf::from);
    Ok(match cliente {
        Cliente::ClaudeCode => casa()?.join(".claude.json"),
        Cliente::Cursor => casa()?.join(".cursor").join("mcp.json"),
        Cliente::Vscode => pasta_atual.join(".vscode").join("mcp.json"),
        Cliente::ClaudeDesktop => match appdata {
            Some(a) => a.join("Claude"),
            None if cfg!(target_os = "macos") => casa()?.join("Library/Application Support/Claude"),
            None => casa()?.join(".config/Claude"),
        }
        .join("claude_desktop_config.json"),
        Cliente::Zed => match appdata {
            Some(a) => a.join("Zed"),
            None => casa()?.join(".config/zed"),
        }
        .join("settings.json"),
    })
}

/// O caminho da entrada (`["mcpServers", nome]` etc.) e o valor no formato do cliente.
pub fn entrada(
    cliente: Cliente,
    nome: &str,
    comando: &str,
    args: &[String],
) -> (Vec<String>, Value) {
    let (raiz, valor) = match cliente {
        Cliente::Vscode => (
            "servers",
            json!({"type": "stdio", "command": comando, "args": args}),
        ),
        Cliente::Zed => (
            "context_servers",
            json!({"command": {"path": comando, "args": args}}),
        ),
        Cliente::ClaudeCode => (
            "mcpServers",
            json!({"type": "stdio", "command": comando, "args": args}),
        ),
        Cliente::ClaudeDesktop | Cliente::Cursor => {
            ("mcpServers", json!({"command": comando, "args": args}))
        }
    };
    (vec![raiz.to_string(), nome.to_string()], valor)
}

pub fn inscrever(
    cliente: Cliente,
    bot: Option<&str>,
    desfazer: bool,
    arquivo_dado: Option<PathBuf>,
) -> Result<()> {
    let caminho = match arquivo_dado {
        Some(c) => c,
        None => arquivo(
            cliente,
            &|k| std::env::var(k).ok(),
            &std::env::current_dir()?,
        )?,
    };
    let nome = bot.map_or_else(|| "zylos".to_string(), |b| format!("zylos-{b}"));
    let comando = std::env::current_exe()?.display().to_string();
    let mut args = vec!["mcp".to_string()];
    if let Some(b) = bot {
        args.extend(["--bot".to_string(), b.to_string()]);
    }
    let (chaves, valor) = entrada(cliente, &nome, &comando, &args);
    let chaves: Vec<&str> = chaves.iter().map(String::as_str).collect();

    if let Some(pasta) = caminho.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let carimbo = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let bak = editar(
        &caminho,
        &carimbo,
        |texto| {
            if desfazer {
                jsonc_tirar(texto, &chaves)
            } else {
                jsonc_por(texto, &chaves, &valor)
            }
        },
        jsonc_valido,
    )
    .map_err(|e| anyhow!("{e}"))?;

    let feito = if desfazer { "tirei" } else { "inscrevi" };
    println!("{feito} \"{nome}\" em {}", caminho.display());
    if let Some(bak) = bak {
        println!("o original ficou em {}", bak.display());
    }
    if !desfazer {
        println!("reinicie o programa para ele ver o zylos");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arquivos_por_cliente() {
        let unix = |k: &str| (k == "HOME").then(|| "/home/ana".to_string());
        let pasta = Path::new("/proj");
        assert_eq!(
            arquivo(Cliente::ClaudeCode, &unix, pasta).unwrap(),
            PathBuf::from("/home/ana/.claude.json")
        );
        assert_eq!(
            arquivo(Cliente::Vscode, &unix, pasta).unwrap(),
            PathBuf::from("/proj/.vscode/mcp.json")
        );
        let win = |k: &str| match k {
            "USERPROFILE" => Some("C:/U/ana".to_string()),
            "APPDATA" => Some("C:/U/ana/AppData/Roaming".to_string()),
            _ => None,
        };
        assert_eq!(
            arquivo(Cliente::ClaudeDesktop, &win, pasta).unwrap(),
            PathBuf::from("C:/U/ana/AppData/Roaming/Claude/claude_desktop_config.json")
        );
        assert_eq!(
            arquivo(Cliente::Zed, &win, pasta).unwrap(),
            PathBuf::from("C:/U/ana/AppData/Roaming/Zed/settings.json")
        );
        assert!(arquivo(Cliente::Cursor, &|_| None, pasta).is_err());
    }

    #[test]
    fn inscreve_e_desfaz_sem_mexer_no_resto() {
        let dir = std::env::temp_dir().join(format!("zylos-inscrever-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("settings.json");
        let original = "{\r\n  // meu tema\r\n  \"theme\": \"One Dark\",\r\n}\r\n";
        std::fs::write(&cfg, original).unwrap();

        inscrever(Cliente::Zed, Some("pesquisa"), false, Some(cfg.clone())).unwrap();
        let depois = std::fs::read_to_string(&cfg).unwrap();
        assert!(depois.contains("// meu tema") && depois.contains("\"zylos-pesquisa\""));
        assert!(depois.contains("\"--bot\"") && !depois.replace("\r\n", "").contains('\n'));

        inscrever(Cliente::Zed, Some("pesquisa"), true, Some(cfg.clone())).unwrap();
        let desfeito = std::fs::read_to_string(&cfg).unwrap();
        assert!(!desfeito.contains("zylos-pesquisa"), "{desfeito}");
        assert!(desfeito.contains("// meu tema") && desfeito.contains("\"theme\": \"One Dark\""));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
