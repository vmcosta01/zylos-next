//! Ícone na bandeja do sistema.
//!
//! Nesta etapa: abrir a janela (clique ou menu), pasta de dados, sair, e a dica com o estado do
//! gateway. O contador de aprovações, os três estados do ícone e o submenu de pendentes
//! (F19.B1) chegam junto com o canal de eventos do gateway (F19.B2).

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

pub const ID: &str = "principal";

pub fn criar<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<TrayIcon<R>> {
    let abrir = MenuItem::with_id(app, "abrir", "Abrir Zylos", true, None::<&str>)?;
    let dados = MenuItem::with_id(
        app,
        "pasta_dados",
        "Abrir pasta de dados",
        true,
        None::<&str>,
    )?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        app,
        &[&abrir, &PredefinedMenuItem::separator(app)?, &dados, &sair],
    )?;

    let mut b = TrayIconBuilder::with_id(ID)
        .tooltip("Zylos: iniciando")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "abrir" => crate::mostrar_principal(app),
            "pasta_dados" => {
                if let Some(st) = app.try_state::<crate::estado::AppState>() {
                    use tauri_plugin_opener::OpenerExt;
                    let _ = app
                        .opener()
                        .open_path(st.caminhos.dados.display().to_string(), None::<&str>);
                }
            }
            "sair" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|icone, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                crate::mostrar_principal(icone.app_handle());
            }
        });
    if let Some(icone) = app.default_window_icon() {
        b = b.icon(icone.clone());
    }
    b.build(app)
}

/// Troca a dica do ícone ("Zylos: pronto", "Zylos: o gateway caiu 3 vezes"...).
pub fn dica<R: Runtime>(app: &AppHandle<R>, texto: &str) {
    if let Some(t) = app.tray_by_id(ID) {
        let _ = t.set_tooltip(Some(texto));
    }
}
