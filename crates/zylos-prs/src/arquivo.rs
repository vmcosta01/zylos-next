//! O arquivo de configuração da fila (`<dados>/prs/config.json`) e a montagem da forja e do
//! clone a partir dele. Usado pela CLI (`zylos prs`) e pelo gateway (rodada automática).

use crate::ciclo::Config;
use crate::forja::Github;
use crate::git::GitLocal;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A fila mais onde está o repositório e como testar o lote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigArquivo {
    /// `dono/nome` no GitHub.
    pub repositorio: String,
    #[serde(default = "api_padrao")]
    pub api: String,
    /// Comando do teste do lote, ex.: `["cargo", "test", "--workspace"]`.
    pub comando_teste: Vec<String>,
    #[serde(default = "minutos_padrao")]
    pub tempo_limite_min: u64,
    #[serde(flatten)]
    pub fila: Config,
    /// Caminhos exatos que o Victor aceitou na higiene do diff (F58.1): neles mudar
    /// `rust-toolchain.toml`, `.cargo/`, `AGENTS.override.md` etc. ou criar `build.rs` não barra o PR.
    #[serde(default)]
    pub higiene_aceitos: Vec<String>,
}

fn api_padrao() -> String {
    "https://api.github.com".into()
}
fn minutos_padrao() -> u64 {
    60
}

/// `<casa>/prs`: `config.json`, `estado.json` e o clone `repo/`.
pub fn pasta_em(casa: &Path) -> PathBuf {
    casa.join("prs")
}

/// Lê `config.json` da pasta da fila.
pub fn ler(pasta: &Path) -> Result<ConfigArquivo, String> {
    let caminho = pasta.join("config.json");
    let texto = std::fs::read_to_string(&caminho).map_err(|_| {
        format!(
            "sem configuração em {}; veja docs/fila-de-prs.md para o modelo",
            caminho.display()
        )
    })?;
    serde_json::from_str(&texto).map_err(|e| format!("config.json inválido: {e}"))
}

/// O acesso ao GitHub só da fila de PRs e da trilha D (defeito 107). As ferramentas dos agentes
/// usam `ZYLOS_GITHUB_TOKEN` e não leem esta; o gateway a apaga do ambiente ao subir.
pub const VAR_ACESSO_PROPRIO: &str = "ZYLOS_PRS_GITHUB_TOKEN";

/// O token de [`VAR_ACESSO_PROPRIO`] (vazio não conta).
pub fn acesso_proprio(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    primeiro(ambiente, &[VAR_ACESSO_PROPRIO])
}

/// O token do GitHub: [`VAR_ACESSO_PROPRIO`], `ZYLOS_GITHUB_TOKEN` ou `GITHUB_TOKEN`.
pub fn token(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    primeiro(
        ambiente,
        &[VAR_ACESSO_PROPRIO, "ZYLOS_GITHUB_TOKEN", "GITHUB_TOKEN"],
    )
}

fn primeiro(ambiente: &dyn Fn(&str) -> Option<String>, nomes: &[&str]) -> Option<String> {
    nomes
        .iter()
        .filter_map(|k| ambiente(k))
        .map(|t| t.trim().to_string())
        .find(|t| !t.is_empty())
}

/// Monta a forja e o clone da fila (com tempo limite e o token na lista do que esconder).
pub fn montar(c: &ConfigArquivo, pasta: &Path, token: &str) -> Result<(Github, GitLocal), String> {
    let (dono, nome) = c
        .repositorio
        .split_once('/')
        .filter(|(d, n)| !d.is_empty() && !n.is_empty() && !n.contains('/'))
        .ok_or_else(|| "repositorio deve ser dono/nome".to_string())?;
    let forja = Github::novo(&c.api, dono, nome, token, &c.fila.principal);
    let mut git = GitLocal::novo(pasta.join("repo"), c.comando_teste.clone());
    git.principal = c.fila.principal.clone();
    git.tempo_limite = Duration::from_secs(c.tempo_limite_min.max(1) * 60);
    git.segredos = vec![token.to_string()];
    git.higiene_aceitos = c.higiene_aceitos.clone();
    let arquivo_concessoes = pasta.join(crate::concessao::ARQUIVO);
    // Erro ao olhar o arquivo não pode virar "sem exigência".
    let exige = arquivo_concessoes
        .try_exists()
        .map_err(|e| format!("{}: {e}", arquivo_concessoes.display()))?;
    if exige {
        git.concessoes = Some(std::sync::Arc::new(crate::concessao::Concessoes::carregar(
            &arquivo_concessoes,
        )?));
    }
    Ok((forja, git))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMA: &str = r#"{"repositorio":"dono/nome","comando_teste":["cargo","test"],
        "login_zylos":"zylos","logins_victor":["v"]}"#;

    #[test]
    fn config_minima_com_padroes() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("config.json"), MINIMA).unwrap();
        let c = ler(d.path()).unwrap();
        assert_eq!(c.api, "https://api.github.com");
        assert_eq!(c.tempo_limite_min, 60);
        assert_eq!(c.fila.tamanho_lote, 5);
        let (_, git) = montar(&c, d.path(), "tok").unwrap();
        assert_eq!(git.segredos, vec!["tok".to_string()]);
    }

    #[test]
    fn montar_com_arquivo_de_concessoes_liga_a_exigencia() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("config.json"), MINIMA).unwrap();
        let c = ler(d.path()).unwrap();
        let (_, git) = montar(&c, d.path(), "tok").unwrap();
        assert!(git.concessoes.is_none());
        std::fs::write(
            d.path().join(crate::concessao::ARQUIVO),
            r#"[{"id":"c1-1","prefixos":["zylos/"],"ate_unix":9999999999,"revogada":false}]"#,
        )
        .unwrap();
        let (_, git) = montar(&c, d.path(), "tok").unwrap();
        assert!(git.concessoes.is_some());
    }

    /// Defeito 107: o acesso próprio da fila vale antes do que os agentes usam.
    #[test]
    fn acesso_proprio_vem_primeiro() {
        let com = |k: &str| match k {
            VAR_ACESSO_PROPRIO => Some("da-fila".to_string()),
            "ZYLOS_GITHUB_TOKEN" => Some("dos-agentes".to_string()),
            _ => None,
        };
        assert_eq!(token(&com).as_deref(), Some("da-fila"));
        let sem = |k: &str| com(k).filter(|_| k != VAR_ACESSO_PROPRIO);
        assert_eq!(token(&sem).as_deref(), Some("dos-agentes"));
        assert_eq!(acesso_proprio(&sem), None);
    }

    #[test]
    fn repositorio_errado_e_sem_arquivo() {
        let d = tempfile::tempdir().unwrap();
        assert!(ler(d.path()).is_err());
        let mut c: ConfigArquivo = serde_json::from_str(MINIMA).unwrap();
        for r in ["sembarra", "/x", "a/b/c"] {
            c.repositorio = r.into();
            assert!(montar(&c, d.path(), "t").is_err(), "{r}");
        }
    }

    #[test]
    fn token_ignora_vazio() {
        let amb = |k: &str| match k {
            "ZYLOS_GITHUB_TOKEN" => Some("  ".to_string()),
            "GITHUB_TOKEN" => Some("abc".to_string()),
            _ => None,
        };
        assert_eq!(token(&amb).as_deref(), Some("abc"));
        assert_eq!(token(&|_| None), None);
    }
}
