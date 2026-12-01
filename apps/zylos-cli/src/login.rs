//! `zylos-cli login` e `logout` (F16 16.6): guardam um token pessoal em `~/.zylos/cli.toml`
//! (ou `ZYLOS_CLI_CONFIG`), usado quando não há `--token` nem `ZYLOS_TOKEN`.
//!
//! O token se cria no gateway (`POST /api/v1/tokens`, ou a aba Tokens do cockpit) e aparece
//! uma vez só; o `login` lê o valor da entrada padrão (nunca da linha de comando, que fica no
//! histórico do shell), confere com o gateway e grava o arquivo só para o usuário.

use std::io::BufRead;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};

/// O arquivo de configuração da CLI.
pub fn arquivo() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ZYLOS_CLI_CONFIG").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    let casa = std::env::var_os("USERPROFILE")
        .filter(|p| !p.is_empty())
        .or_else(|| std::env::var_os("HOME").filter(|p| !p.is_empty()))?;
    Some(PathBuf::from(casa).join(".zylos").join("cli.toml"))
}

/// O token guardado pelo `login`, se houver.
pub fn token_guardado() -> Option<String> {
    let texto = std::fs::read_to_string(arquivo()?).ok()?;
    let v: toml::Value = toml::from_str(&texto).ok()?;
    v.get("token")?
        .as_str()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}

fn gravar(conteudo: &str) -> Result<PathBuf> {
    let a = arquivo().context("sem pasta do usuário (HOME/USERPROFILE) nem ZYLOS_CLI_CONFIG")?;
    if let Some(p) = a.parent() {
        std::fs::create_dir_all(p).with_context(|| p.display().to_string())?;
    }
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&a)
            .with_context(|| a.display().to_string())?;
        f.write_all(conteudo.as_bytes())?;
    }
    #[cfg(not(unix))]
    std::fs::write(&a, conteudo).with_context(|| a.display().to_string())?;
    Ok(a)
}

/// Lê o token da entrada padrão, confere no gateway e grava.
pub async fn login(gateway: &str) -> Result<()> {
    eprintln!(
        "Crie um token pessoal no cockpit (aba Tokens) ou com POST {gateway}/api/v1/tokens \
         e cole aqui (Enter no fim):"
    );
    let mut linha = String::new();
    std::io::stdin().lock().read_line(&mut linha)?;
    let token = linha.trim().to_string();
    if token.is_empty() {
        bail!("nenhum token colado");
    }
    if token.chars().any(|c| c.is_whitespace() || c.is_control()) {
        bail!("o token tem espaços ou caracteres de controle");
    }
    let r = reqwest::Client::new()
        .get(format!("{}/api/v1/tokens", gateway.trim_end_matches('/')))
        .bearer_auth(&token)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
        .context("o gateway não respondeu")?;
    if !r.status().is_success() {
        bail!("o gateway recusou o token ({})", r.status());
    }
    let a = gravar(&format!("token = {}\n", toml::Value::String(token)))?;
    println!("token guardado em {}", a.display());
    Ok(())
}

pub fn logout() -> Result<()> {
    match arquivo() {
        Some(a) if a.exists() => {
            gravar("")?;
            println!("token apagado de {}", a.display());
        }
        _ => println!("nenhum token guardado"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarda_e_le_o_token() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("cli.toml");
        // Só este teste mexe nessa variável.
        std::env::set_var("ZYLOS_CLI_CONFIG", &a);
        assert_eq!(token_guardado(), None);
        gravar("token = \"zyl_pat_abc_def\"\n").unwrap();
        assert_eq!(token_guardado().as_deref(), Some("zyl_pat_abc_def"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&a).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo, 0o600);
        }
        logout().unwrap();
        assert_eq!(token_guardado(), None);
        std::env::remove_var("ZYLOS_CLI_CONFIG");
    }
}
