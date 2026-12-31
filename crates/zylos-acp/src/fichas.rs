//! Fichas de agentes ACP: como abrir cada agente externo (27.16).
//!
//! `~/.zylos/agentes_acp.toml`:
//!
//! ```toml
//! [[agente]]
//! nome = "claude"
//! comando = "npx"
//! args = ["--no", "@agentclientprotocol/claude-agent-acp@0.73.0"]
//! env = { }
//! ```
//!
//! As de fábrica seguem o registro oficial do ACP (cdn.agentclientprotocol.com, versão de
//! 2026-09-03): Claude Agent 0.73.0 e Codex 1.8.0 por `npx`, e o Gemini CLI com `--acp`.
//! Uma ficha do arquivo com o mesmo nome substitui a de fábrica. Os adaptadores são
//! programas de terceiros que o usuário instala; o zylos não traz código deles nem baixa: com
//! `--no` o `npx` só roda o que já está na máquina. Quem quer que ele baixe põe `-y` na ficha.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FichaAgente {
    pub nome: String,
    pub comando: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Pasta fixa (senão, a pasta da tarefa).
    #[serde(default)]
    pub pasta: Option<PathBuf>,
    /// Nome para pessoas.
    #[serde(default)]
    pub titulo: Option<String>,
    /// Começos de nome das variáveis de ambiente que o agente pode herdar além do básico do
    /// sistema; nenhuma outra passa. Ex.: `["GEMINI_", "GOOGLE_"]`.
    #[serde(default)]
    pub herdar_env: Vec<String>,
}

impl FichaAgente {
    /// O pacote que o `npx` da ficha roda, e se ela deixa baixar (`-y`). `None` = não é `npx`.
    pub fn pacote_npx(&self) -> Option<(&str, bool)> {
        let programa = Path::new(&self.comando).file_stem()?.to_str()?;
        if programa != "npx" {
            return None;
        }
        let pacote = self.args.iter().find(|a| !a.starts_with('-'))?;
        let baixa = self.args.iter().any(|a| a == "-y" || a == "--yes");
        Some((pacote, baixa))
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Arquivo {
    #[serde(default)]
    agente: Vec<FichaAgente>,
}

/// `npx` é `npx.cmd` no Windows (o `CreateProcess` não acha o script sem extensão).
fn npx() -> String {
    if cfg!(windows) { "npx.cmd" } else { "npx" }.into()
}

pub fn de_fabrica() -> Vec<FichaAgente> {
    vec![
        FichaAgente {
            nome: "claude".into(),
            comando: npx(),
            args: vec![
                "--no".into(),
                "@agentclientprotocol/claude-agent-acp@0.73.0".into(),
            ],
            env: BTreeMap::new(),
            pasta: None,
            titulo: Some("Claude Code (ACP)".into()),
            herdar_env: vec!["ANTHROPIC_".into(), "CLAUDE_".into()],
        },
        FichaAgente {
            nome: "codex".into(),
            comando: npx(),
            args: vec!["--no".into(), "@agentclientprotocol/codex-acp@1.8.0".into()],
            env: BTreeMap::new(),
            pasta: None,
            titulo: Some("Codex (ACP)".into()),
            herdar_env: vec!["OPENAI_".into(), "CODEX_".into()],
        },
        FichaAgente {
            nome: "gemini".into(),
            comando: "gemini".into(),
            args: vec!["--acp".into()],
            env: BTreeMap::new(),
            pasta: None,
            titulo: Some("Gemini CLI (ACP)".into()),
            herdar_env: vec!["GEMINI_".into(), "GOOGLE_".into()],
        },
        // Hermes Agent (Nous Research): `hermes acp`, com o extra `acp` instalado. As chaves
        // ficam em `~/.hermes/.env`, que o próprio Hermes lê.
        FichaAgente {
            nome: "hermes".into(),
            comando: "hermes".into(),
            args: vec!["acp".into()],
            env: BTreeMap::new(),
            pasta: None,
            titulo: Some("Hermes Agent (ACP)".into()),
            herdar_env: vec!["HERMES_".into(), "NOUS_".into(), "OPENROUTER_".into()],
        },
        // Google Antigravity: a CLI `agy` fala ACP com `agy acp`; o login fica guardado
        // pela própria CLI (`agy acp --login` uma vez).
        FichaAgente {
            nome: "antigravity".into(),
            comando: "agy".into(),
            args: vec!["acp".into()],
            env: BTreeMap::new(),
            pasta: None,
            titulo: Some("Google Antigravity (ACP)".into()),
            herdar_env: vec!["ANTIGRAVITY_".into(), "GEMINI_".into(), "GOOGLE_".into()],
        },
    ]
}

/// `~/.zylos/agentes_acp.toml` (ou `ZYLOS_AGENTES_ACP`).
pub fn caminho_padrao(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    if let Some(p) = ambiente("ZYLOS_AGENTES_ACP").filter(|v| !v.trim().is_empty()) {
        return PathBuf::from(p);
    }
    let casa = ambiente("USERPROFILE")
        .or_else(|| ambiente("HOME"))
        .filter(|s| !s.trim().is_empty())
        .map(|c| PathBuf::from(c).join(".zylos"))
        .unwrap_or_else(|| PathBuf::from(".zylos"));
    casa.join("agentes_acp.toml")
}

fn nome_ok(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 40
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// As de fábrica com as do arquivo por cima. Arquivo ausente = só as de fábrica.
pub fn carregar(caminho: &Path) -> Result<Vec<FichaAgente>, String> {
    let mut fichas = de_fabrica();
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(fichas),
        Err(e) => return Err(format!("{}: {e}", caminho.display())),
    };
    let a: Arquivo = toml::from_str(&texto).map_err(|e| format!("{}: {e}", caminho.display()))?;
    for f in a.agente {
        if !nome_ok(&f.nome) {
            return Err(format!(
                "{}: nome de agente {:?} inválido (use letras minúsculas, números, - e _)",
                caminho.display(),
                f.nome
            ));
        }
        if f.comando.trim().is_empty() {
            return Err(format!(
                "{}: agente {} sem comando",
                caminho.display(),
                f.nome
            ));
        }
        fichas.retain(|x| x.nome != f.nome);
        fichas.push(f);
    }
    Ok(fichas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arquivo_substitui_e_acrescenta() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.toml");
        std::fs::write(
            &p,
            r#"
[[agente]]
nome = "claude"
comando = "claude-agent-acp"

[[agente]]
nome = "meu-agente"
comando = "/opt/agente"
args = ["--acp"]
env = { MODO = "x" }
"#,
        )
        .unwrap();
        let f = carregar(&p).unwrap();
        assert_eq!(f.len(), 6);
        let c = f.iter().find(|x| x.nome == "claude").unwrap();
        assert_eq!(c.comando, "claude-agent-acp");
        let m = f.iter().find(|x| x.nome == "meu-agente").unwrap();
        assert_eq!(m.env["MODO"], "x");
        assert_eq!(carregar(&d.path().join("nada.toml")).unwrap().len(), 5);
    }

    #[test]
    fn nenhuma_ficha_de_fabrica_baixa_programa() {
        let npx: Vec<_> = de_fabrica()
            .iter()
            .filter_map(|f| f.pacote_npx().map(|(p, baixa)| (p.to_string(), baixa)))
            .collect();
        assert_eq!(npx.len(), 2);
        assert!(npx.iter().all(|(p, baixa)| p.starts_with('@') && !baixa));
    }

    #[test]
    fn nome_invalido_e_recusado() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.toml");
        std::fs::write(&p, "[[agente]]\nnome = \"../x\"\ncomando = \"a\"\n").unwrap();
        assert!(carregar(&p).unwrap_err().contains("inválido"));
    }
}
