//! Janela escondida gasta menos memória (105.7). O WebView2 tem um nível de memória "baixo" que
//! devolve ao Windows o que pode e deixa o JavaScript rodando: avisos, voz e sala continuam.

use tauri::{Runtime, WebviewWindow};

/// Esconde a janela e pede a memória baixa.
pub fn esconder<R: Runtime>(j: &WebviewWindow<R>) {
    let _ = j.hide();
    baixa(j, true);
}

/// Volta ao nível normal e mostra a janela.
pub fn mostrar<R: Runtime>(j: &WebviewWindow<R>) {
    baixa(j, false);
    let _ = j.show();
}

/// Um WebView2 antigo, sem esse recurso, fica como estava.
pub fn baixa<R: Runtime>(j: &WebviewWindow<R>, baixa: bool) {
    #[cfg(windows)]
    {
        let pediu = j.with_webview(move |w| {
            if let Err(e) = nivel(&w.controller(), baixa) {
                tracing::debug!("nível de memória do WebView2 não mudou: {e}");
            }
        });
        if let Err(e) = pediu {
            tracing::debug!("nível de memória do WebView2 não mudou: {e}");
        }
    }
    #[cfg(not(windows))]
    let _ = (j, baixa);
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "o nível de memória do WebView2 é COM; o bloco tem SAFETY"
)]
fn nivel(
    controle: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    baixa: bool,
) -> windows_core::Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;
    // SAFETY: `with_webview` chama na thread da janela, com o controlador vivo.
    unsafe {
        controle
            .CoreWebView2()?
            .cast::<ICoreWebView2_19>()?
            .SetMemoryUsageTargetLevel(if baixa {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            })
    }
}
