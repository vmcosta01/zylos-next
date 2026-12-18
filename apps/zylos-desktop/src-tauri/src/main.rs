//! Ponto de entrada do Zylos desktop: só chama [`zylos_desktop_app::run`].

// Sem janela de console no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    zylos_desktop_app::run();
}
