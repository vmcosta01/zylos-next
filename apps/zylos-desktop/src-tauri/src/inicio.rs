//! Iniciar com o sistema (F19.B10).
//!
//! Desligado por padrão. Quando liga (bandeja, assistente ou preferências), o sistema abre o
//! Zylos no login com `--minimizado`: o gateway sobe e o app fica só na bandeja, sem janela.
//! O estado verdadeiro é o do sistema (entrada de registro no Windows, `~/.config/autostart`
//! no Linux, item de login no macOS), lido sempre de lá.

use tauri::{AppHandle, Runtime};
use tauri_plugin_autostart::ManagerExt;

/// Argumento que o sistema passa no login.
pub const ARG_MINIMIZADO: &str = "--minimizado";

/// Plugin com o argumento de partida minimizada.
pub fn plugin<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_autostart::Builder::new()
        .app_name("Zylos")
        .arg(ARG_MINIMIZADO)
        .build()
}

/// A partida veio do login (só bandeja, sem janela)?
pub fn minimizado<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|a| a.as_ref() == ARG_MINIMIZADO)
}

/// Está ligado no sistema?
pub fn ligado<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// Liga ou desliga e devolve o estado que ficou valendo.
pub fn definir<R: Runtime>(app: &AppHandle<R>, ligar: bool) -> Result<bool, String> {
    let m = app.autolaunch();
    let r = if ligar { m.enable() } else { m.disable() };
    r.map_err(|e| format!("não deu para mudar o início com o sistema: {e}"))?;
    let agora = ligado(app);
    tracing::info!(
        "iniciar com o sistema: {}",
        if agora { "ligado" } else { "desligado" }
    );
    Ok(agora)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_o_argumento_exato_liga_a_partida_minimizada() {
        assert!(minimizado(["zylos-desktop", "--minimizado"]));
        assert!(!minimizado(["zylos-desktop"]));
        assert!(!minimizado([
            "zylos-desktop",
            "--minimizado=0",
            "zylos://chat/x"
        ]));
    }
}
