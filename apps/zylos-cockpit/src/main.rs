//! Zylos Cockpit — Leptos WASM Frontend (ADR-042)
//!
//! Supports both CSR-only and SSR+hydration modes via feature flags.
//! In hydrate mode, uses `hydrate_body` to attach to server-rendered HTML.
//! In CSR mode, uses `mount_to_body` for client-only rendering.
#![recursion_limit = "256"]
#![forbid(unsafe_code)]

use leptos::prelude::*;

mod app;
mod streaming;
use app::App;
// Módulos compartilhados vêm da lib (evita compilar duas cópias e código morto no bin).
use zylos_cockpit::{
    atalhos, auth, chat_store, components, gateway_config, gateway_http, i18n, nativo, spaces,
    tabs, ui_error,
};
#[allow(
    unused_imports,
    reason = "macros de tradução reexportadas para os outros módulos"
)]
use zylos_cockpit::{t, tf};

fn main() {
    console_error_panic_hook::set_once();
    components::skin_themes::reaplicar_salvo();

    #[cfg(feature = "hydrate")]
    {
        hydrate_body(App);
    }

    #[cfg(not(feature = "hydrate"))]
    {
        // No desktop, espera o gateway embutido subir (ou mostra a tela de erro de partida).
        // A janela de pergunta rápida (F19.B6) é a mesma página com `?rapida`.
        // F49.4: o link da sala abre só a página da sala, sem o cockpit nem login.
        let caminho = web_sys::window()
            .and_then(|w| w.location().pathname().ok())
            .unwrap_or_default();
        if components::sala::na_sala(&caminho).is_some() {
            nativo::tirar_splash();
            // A página da sala (WebRTC e a cifra MLS) vem do módulo extras: no principal ela
            // passava o limite de 1 MB gzip da abertura do cockpit.
            mount_to_body(|| view! { <components::extra_host::ExtraPorChave chave="sala" /> });
        } else if components::app_artefato::no_app().is_some() {
            // Artefato instalado como app (F47.9): só a moldura isolada da página.
            mount_to_body(|| {
                view! {
                    <nativo::PartidaDesktop>
                        // Do módulo de extras: no principal passava o limite de 1 MB gzip.
                        <components::extra_host::ExtraPorChave chave="app-artefato" />
                    </nativo::PartidaDesktop>
                }
            });
        } else if components::pergunta_rapida::na_rapida() {
            mount_to_body(|| {
                view! {
                    <nativo::PartidaDesktop>
                        <components::pergunta_rapida::PerguntaRapida/>
                    </nativo::PartidaDesktop>
                }
            });
        } else {
            mount_to_body(|| {
                view! {
                    <nativo::PartidaDesktop>
                        <components::celular_primeira::PartidaCelular><App/></components::celular_primeira::PartidaCelular>
                    </nativo::PartidaDesktop>
                }
            });
        }
    }
}
