//! Janela comum do Chrome, visível, num perfil próprio, para a pessoa entrar num site com a
//! própria mão (F32.14). Depois o mesmo perfil é aberto pelo robô ([`crate::cdp::Navegador`]).
//!
//! Sem porta de depuração: alguns sites recusam login em navegador controlado.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::Value;

use crate::cdp::{achar_executavel, sem_sandbox, ErroCdp, Navegador, OpcoesNavegador, Resultado};

/// Marca "Continuar de onde você parou" nas configurações do perfil de `op`. Sem isso o Chrome
/// joga fora, ao fechar a última janela, os cookies que só valem até sair, e o site pede o login
/// de novo.
///
/// Pela tela de configurações do próprio Chrome: no Windows ele assina esta opção e desfaz o que
/// outro programa escreve direto no arquivo do perfil.
pub async fn manter_login(op: &OpcoesNavegador) -> Resultado<()> {
    if op.perfil.as_deref().is_some_and(mantem) {
        return Ok(());
    }
    const MARCAR: &str = "new Promise((ok) => chrome.settingsPrivate.setPref(\
        'session.restore_on_startup', 1, '', ok))";
    let nav = Navegador::abrir(op).await?;
    let feito = async {
        let aba = nav.nova_aba().await?;
        aba.navegar("chrome://settings/").await?;
        aba.avaliar(MARCAR).await
    }
    .await;
    nav.encerrar().await;
    if feito? != Value::Bool(true) {
        return Err(ErroCdp::NaoAbriu("o Chrome não guardou a opção".into()));
    }
    Ok(())
}

fn mantem(perfil: &Path) -> bool {
    ["Secure Preferences", "Preferences"].iter().any(|nome| {
        std::fs::read(perfil.join("Default").join(nome))
            .ok()
            .and_then(|t| serde_json::from_slice::<Value>(&t).ok())
            .is_some_and(|v| v["session"]["restore_on_startup"] == 1)
    })
}

/// A janela aberta para a pessoa. É dela: não fecha com o zylos.
pub struct Janela {
    processo: tokio::process::Child,
}

impl Janela {
    /// Abre a janela no perfil pedido, já na `url`.
    pub fn abrir(
        executavel: Option<PathBuf>,
        perfil: &Path,
        url: &str,
        argumentos: &[String],
    ) -> Resultado<Janela> {
        // O endereço vai na linha de comando: nunca pode virar opção do Chrome.
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(ErroCdp::NaoAbriu(
                "o endereço precisa começar com http:// ou https://".into(),
            ));
        }
        let exe = executavel
            .or_else(achar_executavel)
            .ok_or(ErroCdp::SemNavegador)?;
        std::fs::create_dir_all(perfil).map_err(|e| ErroCdp::NaoAbriu(e.to_string()))?;
        let mut cmd = tokio::process::Command::new(&exe);
        cmd.arg(format!("--user-data-dir={}", perfil.display()))
            .args([
                "--new-window",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-mode",
                "--disable-sync",
                "--disable-extensions",
                // Iguais às do `cdp`, senão o robô não lê os cookies que a janela gravou.
                "--password-store=basic",
                "--use-mock-keychain",
            ])
            .args(argumentos);
        if sem_sandbox() {
            cmd.arg("--no-sandbox");
        }
        let processo = cmd
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(false)
            .spawn()
            .map_err(|e| ErroCdp::NaoAbriu(format!("{}: {e}", exe.display())))?;
        Ok(Janela { processo })
    }

    /// A pessoa ainda não fechou a janela?
    pub fn aberta(&mut self) -> bool {
        matches!(self.processo.try_wait(), Ok(None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endereco_nunca_vira_opcao_do_chrome() {
        let r = Janela::abrir(None, Path::new("nao-usada"), "--headless", &[]);
        assert!(matches!(r, Err(ErroCdp::NaoAbriu(_))));
        assert!(!Path::new("nao-usada").exists());
    }
}
