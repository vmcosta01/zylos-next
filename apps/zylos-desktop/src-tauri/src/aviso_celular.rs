//! F95: barra sempre à frente enquanto um celular está com a tela deste PC aberta.
//!
//! O cockpit também avisa, mas pode estar fechado ou atrás de outro programa.

use std::time::Duration;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::estado::AppState;
use crate::gateway::Fase;

const JANELA: &str = "aviso-celular";
/// O título da janela, que o controle do computador tira da lista de janelas.
pub const TITULO: &str = "Zylos: um celular está com a tela deste PC";
const ROTA: &str = "/api/v1/hermes/desktop/relay/tela";

/// Pergunta ao gateway a cada 2 s, enquanto o app viver.
pub fn vigiar(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut na_tela = false;
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            // Sem resposta, a barra fica como está: sumir com a sessão aberta seria pior.
            let Some(aberta) = aberta(&app).await else {
                continue;
            };
            if aberta != na_tela {
                na_tela = aberta;
                let janela = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if aberta {
                        mostrar(&janela);
                    } else {
                        fechar(&janela);
                    }
                });
            }
        }
    });
}

async fn aberta(app: &AppHandle) -> Option<bool> {
    let st = app.try_state::<AppState>()?;
    if st.gateway.situacao().fase != Fase::Pronto {
        return Some(false);
    }
    let resposta = pedido(&st, reqwest::Method::GET, ROTA).send().await.ok()?;
    let corpo: serde_json::Value = resposta.error_for_status().ok()?.json().await.ok()?;
    corpo["aberta"].as_bool()
}

fn pedido(st: &AppState, metodo: reqwest::Method, rota: &str) -> reqwest::RequestBuilder {
    let url = format!("{}{rota}", st.gateway.url().trim_end_matches('/'));
    let req = st.http.request(metodo, url).timeout(Duration::from_secs(5));
    match st.gateway.token() {
        Some(t) => req.bearer_auth(t),
        None => req,
    }
}

fn parar(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(st) = app.try_state::<AppState>() {
            let rota = format!("{ROTA}/parar");
            if let Err(e) = pedido(&st, reqwest::Method::POST, &rota).send().await {
                tracing::warn!("a tela aberta no celular não parou: {e}");
            }
        }
    });
}

fn mostrar(app: &AppHandle) {
    let ao_parar = app.clone();
    let largura = 460.0;
    let mut b =
        WebviewWindowBuilder::new(app, JANELA, WebviewUrl::App("barra-celular.html".into()))
            .title(TITULO)
            .inner_size(largura, 46.0)
            .resizable(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(false)
            .content_protected(true)
            .visible_on_all_workspaces(true)
            .on_navigation(move |url| {
                if url.as_str().starts_with(crate::computador::URL_PARAR) {
                    parar(&ao_parar);
                    return false;
                }
                url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost")
            });
    // As janelas dividem a pasta da WebView2, que recusa argumentos diferentes.
    if let Some(args) = crate::depuracao::do_ambiente() {
        b = b.additional_browser_args(&args);
    }
    if let Ok(Some(m)) = app.primary_monitor() {
        let escala = m.scale_factor();
        let l = m.size().width as f64 / escala;
        // Abaixo da barra do agente, que pode estar aberta ao mesmo tempo.
        b = b.position(
            m.position().x as f64 / escala + (l - largura) / 2.0,
            m.position().y as f64 / escala + 62.0,
        );
    }
    if let Err(e) = b.build() {
        tracing::warn!("aviso da tela aberta no celular: {e}");
    }
}

fn fechar(app: &AppHandle) {
    if let Some(j) = app.get_webview_window(JANELA) {
        let _ = j.destroy();
    }
}
