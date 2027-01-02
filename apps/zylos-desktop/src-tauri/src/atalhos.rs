//! Atalho global e janela de pergunta rápida (F19.B6).
//!
//! O atalho (padrão `CmdOrCtrl+Shift+Space`, configurável em `desktop.json` como
//! `atalho_pergunta`; vazio desliga) mostra ou esconde a janela `rapida`: pequena, sem borda,
//! sempre na frente e fora da barra de tarefas. Ela carrega o mesmo cockpit com `?rapida=1`,
//! que monta só a pergunta rápida. A janela é criada na primeira vez e depois só escondida,
//! para a resposta que estava chegando continuar lá. Perder o foco também esconde.

use std::str::FromStr;

use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// Rótulo da janela (as capabilities usam o mesmo nome).
pub const JANELA_RAPIDA: &str = "rapida";

/// Atalho de fábrica.
pub const ATALHO_PADRAO: &str = "CmdOrCtrl+Shift+Space";

/// Script de `__ZYLOS__`, guardado no estado para a janela criada depois da partida.
pub struct ScriptInicial(pub String);

/// Lê o texto do atalho. `Ok(None)` = desligado (texto vazio).
pub fn ler_atalho(texto: &str) -> Result<Option<Shortcut>, String> {
    let t = texto.trim();
    if t.is_empty() {
        return Ok(None);
    }
    Shortcut::from_str(t)
        .map(Some)
        .map_err(|e| format!("atalho inválido \"{t}\": {e}"))
}

/// Plugin com o tratador: só a tecla apertada (não a solta) alterna a janela.
pub fn plugin<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, atalho, ev| {
            if ev.state() != ShortcutState::Pressed {
                return;
            }
            // Pausa e parada da gravação: o gravador decide, sem mexer na janela rápida.
            if *atalho == crate::gravacao::atalho_pausa() {
                if let Some(g) = app.try_state::<std::sync::Arc<crate::gravacao::Gravador>>() {
                    g.alternar_pausa();
                }
                return;
            }
            if *atalho == crate::gravacao::atalho_parada() {
                if let Some(g) = app.try_state::<std::sync::Arc<crate::gravacao::Gravador>>() {
                    g.parar();
                }
                return;
            }
            // Esc só fica registrado enquanto o agente controla o computador (19.G2).
            if *atalho == crate::computador::barra::esc() {
                if let Some(c) = app.try_state::<std::sync::Arc<crate::computador::Controle>>() {
                    c.parar_tudo("Esc");
                }
                return;
            }
            alternar(app);
        })
        .build()
}

/// Registra o atalho da configuração. Um atalho que outro programa já usa só vira aviso no log.
pub fn registrar<R: Runtime>(app: &AppHandle<R>, texto: &str) {
    match ler_atalho(texto) {
        Ok(Some(a)) => match app.global_shortcut().register(a) {
            Ok(()) => tracing::info!("atalho da pergunta rápida: {texto}"),
            Err(e) => tracing::warn!("atalho da pergunta rápida \"{texto}\" não registrado: {e}"),
        },
        Ok(None) => tracing::info!("atalho da pergunta rápida desligado"),
        Err(e) => tracing::warn!("{e}"),
    }
}

/// Troca o atalho quando a configuração muda.
pub fn trocar<R: Runtime>(app: &AppHandle<R>, antigo: &str, novo: &str) {
    if antigo.trim() == novo.trim() {
        return;
    }
    if let Ok(Some(a)) = ler_atalho(antigo) {
        let _ = app.global_shortcut().unregister(a);
    }
    registrar(app, novo);
}

/// Mostra a janela (criando na primeira vez) ou esconde se ela já está à vista.
pub fn alternar<R: Runtime>(app: &AppHandle<R>) {
    if let Some(j) = app.get_webview_window(JANELA_RAPIDA) {
        // Só `is_visible`: o foco guardado pelo GTK fica velho quando a janela some sem trocar
        // de foco (Esc). Visível já quer dizer "na frente", porque ela some ao perder o foco.
        if j.is_visible().unwrap_or(false) {
            crate::memoria_janela::esconder(&j);
        } else {
            let _ = j.center();
            crate::memoria_janela::mostrar(&j);
            let _ = j.set_focus();
        }
        return;
    }
    if let Err(e) = criar(app) {
        tracing::warn!("janela de pergunta rápida não abriu: {e}");
    }
}

/// Mostra a janela (bandeja e testes).
pub fn mostrar<R: Runtime>(app: &AppHandle<R>) {
    match app.get_webview_window(JANELA_RAPIDA) {
        Some(j) => {
            let _ = j.center();
            crate::memoria_janela::mostrar(&j);
            let _ = j.set_focus();
        }
        None => {
            if let Err(e) = criar(app) {
                tracing::warn!("janela de pergunta rápida não abriu: {e}");
            }
        }
    }
}

pub fn esconder<R: Runtime>(app: &AppHandle<R>) {
    if let Some(j) = app.get_webview_window(JANELA_RAPIDA) {
        crate::memoria_janela::esconder(&j);
    }
}

fn criar<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let script = app
        .try_state::<ScriptInicial>()
        .map(|s| s.0.clone())
        .unwrap_or_default();
    let mut b = WebviewWindowBuilder::new(
        app,
        JANELA_RAPIDA,
        WebviewUrl::App("index.html?rapida=1".into()),
    )
    .on_navigation(crate::navegacao::tratador(app.clone()));
    // Mesmos argumentos da janela principal: as duas dividem a pasta da WebView2.
    if let Some(args) = crate::depuracao::do_ambiente() {
        b = b.additional_browser_args(&args);
    }
    let j = b
        .title("Zylos: pergunta rápida")
        .inner_size(640.0, 420.0)
        .min_inner_size(420.0, 260.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .disable_drag_drop_handler()
        .center()
        .initialization_script(&script)
        .build()?;
    let _ = j.set_focus();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_o_atalho_padrao_e_os_da_pessoa() {
        assert!(ler_atalho(ATALHO_PADRAO).unwrap().is_some());
        assert!(ler_atalho("Alt+Space").unwrap().is_some());
        assert!(ler_atalho("CommandOrControl+Shift+K").unwrap().is_some());
        assert_eq!(ler_atalho("").unwrap(), None);
        assert_eq!(ler_atalho("   ").unwrap(), None);
        let e = ler_atalho("Ctrl+Nada+Ruim").unwrap_err();
        assert!(e.contains("atalho inválido"), "{e}");
    }
}
