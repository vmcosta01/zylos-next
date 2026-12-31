//! Aviso de tela do celular (F29) — faixa fixa no alto enquanto um celular usa a tela deste PC.
//!
//! Consome o gateway (`apps/zylos-gateway/src/relay_api.rs`):
//! - `GET  /api/v1/hermes/desktop/relay/tela` — `{aberta, nome?, modo?, segundos?}`
//! - `POST /api/v1/hermes/desktop/relay/tela/parar` — fecha a tela no celular
//!
//! Só roda fora do celular: no celular, o aviso é do próprio app.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};

use crate::gateway_http::{get_json_http, post_json_http};

const BASE: &str = "/api/v1/hermes/desktop/relay";

/// Frase da faixa, ou `None` quando a tela está fechada.
///
/// Lê o JSON sem um tipo próprio: o módulo principal está no limite de 1 MB gzip.
fn frase_tela(estado: &Value) -> Option<String> {
    if estado["aberta"] != true {
        return None;
    }
    let nome = estado["nome"].as_str().unwrap_or_default();
    if estado["modo"] == "mexer" {
        Some(crate::tf!(
            "O celular {nome} está mexendo neste PC.",
            "The phone {nome} is using this PC."
        ))
    } else {
        Some(crate::tf!(
            "O celular {nome} está vendo a tela deste PC.",
            "The phone {nome} is viewing this PC's screen."
        ))
    }
}

fn pagina_visivel() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_none_or(|d| d.visibility_state() == web_sys::VisibilityState::Visible)
}

#[component]
pub fn AvisoTelaCelular() -> impl IntoView {
    if crate::nativo::no_celular() {
        return ().into_any();
    }
    let frase = RwSignal::new(None::<String>);
    // Depois de um 401 ou 403, o gateway não vai responder: para de perguntar.
    let parado = RwSignal::new(false);

    let ler = move || async move {
        if parado.get_untracked() {
            return;
        }
        match get_json_http::<Value>(&format!("{BASE}/tela")).await {
            Ok(e) => {
                let nova = frase_tela(&e);
                if frase.get_untracked() != nova {
                    frase.set(nova);
                }
            }
            Err(e) if matches!(e.status, Some(401) | Some(403)) => parado.set(true),
            Err(_) => {}
        }
    };

    let parar = move || {
        spawn_local(async move {
            let _ = post_json_http::<Value, Value>(&format!("{BASE}/tela/parar"), &json!({})).await;
            ler().await;
        });
    };

    spawn_local(async move {
        while !frase.is_disposed() {
            if pagina_visivel() {
                ler().await;
            }
            gloo_timers::future::sleep(Duration::from_secs(3)).await;
        }
    });

    view! {
        {move || frase.get().map(|frase| view! {
            <div role="status" style="position:fixed;top:0;left:0;right:0;z-index:9999;display:flex;gap:12px;align-items:center;justify-content:center;padding:8px 12px;background:var(--accent);color:var(--on-accent);font:inherit">
                <span>{frase}</span>
                <button type="button" style="min-height:44px;padding:8px 16px;border:1px solid currentColor;border-radius:8px;background:transparent;color:inherit;cursor:pointer" on:click=move |_| parar()>
                    {crate::t!("Parar", "Stop")}
                </button>
            </div>
        })}
    }
    .into_any()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn estado(aberta: bool, modo: Option<&str>) -> Value {
        json!({ "aberta": aberta, "nome": "Celular de teste", "modo": modo })
    }

    #[test]
    fn fechada_nao_tem_frase() {
        assert_eq!(frase_tela(&estado(false, Some("mexer"))), None);
    }

    #[test]
    fn mexer_avisa_que_esta_mexendo_e_diz_quem() {
        let frase = frase_tela(&estado(true, Some("mexer"))).unwrap_or_default();
        assert!(frase.contains("Celular de teste"), "{frase}");
        assert!(frase.contains("mexendo") || frase.contains("using"));
    }

    #[test]
    fn ver_avisa_que_esta_vendo() {
        let frase = frase_tela(&estado(true, Some("ver"))).unwrap_or_default();
        assert!(frase.contains("vendo") || frase.contains("viewing"));
    }

    #[test]
    fn sem_modo_avisa_que_esta_vendo() {
        let frase = frase_tela(&estado(true, None)).unwrap_or_default();
        assert!(frase.contains("vendo") || frase.contains("viewing"));
    }
}
