//! TranslucentHeader — Header translúcido com backdrop-filter (ADR-010).
//!
//! Especificação: DESIGN_SYSTEM.md §7 (Translucent Materials), §10.3 (TranslucentHeader).
//! Estados obrigatórios: APP_FLOW.md §2 (Layout Shell).
//!
//! - backdrop-filter: blur(20px) saturate(180%) via var(--blur-header)
//! - background: var(--color-bg-translucent)
//! - sticky top, z-index var(--z-header)
//! - fallback opaco quando prefers-reduced-transparency: reduce (CSS)
//! - feature detection JS: .no-backdrop → fundo opaco

use leptos::prelude::*;

#[allow(
    unused_imports,
    reason = "imports usados conforme o alvo (wasm ou nativo)"
)]
use crate::components::{pending_approvals_count_where, AuthHeaderButton, ThemeToggle};
use crate::tabs::Tab;

/// Status do gateway derivado do StreamContext.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayStatus {
    Healthy,
    Degraded,
    Disconnected,
}

impl GatewayStatus {
    pub fn css_class(self) -> &'static str {
        match self {
            Self::Healthy => "status-dot connected",
            Self::Degraded => "status-dot warning",
            Self::Disconnected => "status-dot error",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Healthy => "Online",
            Self::Degraded => crate::t!("Degradado", "Degraded"),
            Self::Disconnected => "Offline",
        }
    }
}

/// Header translúcido do Cockpit v2.0.
///
/// Props:
/// - `version`: versão do gateway (ex: "2.0.0")
/// - `gateway_status`: status atual da conexão SSE
#[component]
pub fn TranslucentHeader(
    version: Signal<String>,
    gateway_status: Signal<GatewayStatus>,
    active_tab: ReadSignal<Tab>,
    set_active_tab: WriteSignal<Tab>,
    open_palette: WriteSignal<bool>,
    /// Celular: abre a lateral por cima da tela.
    menu_celular: RwSignal<bool>,
) -> impl IntoView {
    let _ = open_palette;
    // Contador do Inbox: refeito a cada evento de aprovação do SSE. F61.3: no mesmo passo,
    // os resultados que a pessoa ainda não abriu (selo da Activity); trocar de aba refaz,
    // porque abrir uma execução marca como lida.
    let (pending, set_pending) = signal(0usize);
    let (nao_lidas, set_nao_lidas) = signal(0usize);
    let tick = crate::approvals_sync::use_approvals_tick();
    Effect::new(move |_| {
        if let Some(t) = tick {
            let _ = t.get();
        }
        let _ = active_tab.get();
        // Refaz o número também ao trocar de Space.
        let space = crate::spaces::use_spaces().and_then(|s| s.active());
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(n) = pending_approvals_count_where(|bot| {
                crate::spaces::space_allows(space.as_ref(), bot)
            })
            .await
            {
                set_pending.set(n);
            }
            if let Ok(v) =
                crate::gateway_http::get_json::<serde_json::Value>("/api/v1/nao_lidas").await
            {
                set_nao_lidas.set(v["nao_lidas"].as_array().map_or(0, Vec::len));
            }
        });
    });

    // Feature detection via CSS.supports() — evita problemas de tipo web-sys.
    Effect::new(move |_| {
        let supports = js_sys::eval(
            "typeof CSS !== 'undefined' && typeof CSS.supports === 'function' && (CSS.supports('backdrop-filter', 'blur(1px)') || CSS.supports('-webkit-backdrop-filter', 'blur(1px)'))"
        ).ok().and_then(|v| v.as_bool()).unwrap_or(false);

        if !supports {
            if let Some(window) = web_sys::window() {
                if let Some(doc) = window.document() {
                    if let Some(body) = doc.body() {
                        let _ = body.class_list().add_1("no-backdrop");
                    }
                }
            }
        }
    });

    view! {
        <header class="translucent-header material-translucent" role="banner">
            <div class="header-left">
                <h1 class="header-title">"Zylos Cockpit"</h1>
                <span class="header-status" aria-live="polite">
                    <span class=move || gateway_status.get().css_class()></span>
                    <span class="status-label">{move || gateway_status.get().label()}</span>
                </span>
            </div>
            <nav class="header-tabs" role="tablist" aria-label={crate::t!("Navegação principal", "Main navigation")}>
                <PrimaryTabs active_tab=active_tab set_active_tab=set_active_tab pending=pending nao_lidas=nao_lidas />
            </nav>
            <div class="header-right">
                <span class="version-badge">{move || version.get()}</span>
                <ThemeToggle />
                // No celular, sair é desparear, na aba Celular.
                {(!crate::nativo::no_celular()).then(|| view! { <AuthHeaderButton /> })}
            </div>
        </header>
        // O tablist só pode ter abas como filhos (ARIA): o botão "Áreas" fica fora dele.
        <nav class="bottom-tabs" class:com-celular=crate::nativo::no_celular() aria-label={crate::t!("Navegação principal (celular)", "Main navigation (phone)")}>
            <div class="bottom-tabs-list" role="tablist" aria-label={crate::t!("Abas principais", "Main tabs")}>
                <PrimaryTabs active_tab=active_tab set_active_tab=set_active_tab pending=pending nao_lidas=nao_lidas />
            </div>
            // No celular a lateral fica escondida: este botão a abre por cima da tela, com as
            // mesmas áreas, atalhos e busca da tela larga.
            <button class="primary-tab" type="button" data-teste="menu-celular"
                aria-expanded=move || menu_celular.get().to_string()
                on:click=move |_| menu_celular.update(|m| *m = !*m)>
                <i class="ph ph-list" aria-hidden="true"></i>
                <span>{crate::t!("Menu", "Menu")}</span>
            </button>
        </nav>
    }
}

/// Chat, Inbox e Activity: a navegação principal (DESIGN_SYSTEM v2.1 §5.1).
/// Aparece no cabeçalho em telas largas e numa barra inferior no celular.
#[component]
fn PrimaryTabs(
    active_tab: ReadSignal<Tab>,
    set_active_tab: WriteSignal<Tab>,
    pending: ReadSignal<usize>,
    /// F61.3: resultados não lidos, no selo da Activity.
    nao_lidas: ReadSignal<usize>,
) -> impl IntoView {
    const TODAS: [(Tab, &str); 4] = [
        (Tab::Chat, "chats-circle"),
        (Tab::Inbox, "tray"),
        (Tab::Activity, "pulse"),
        (Tab::PhoneRelay, "device-mobile"),
    ];
    // 29.E3: no app do celular, o controle do aparelho fica a um toque.
    let abas = if crate::nativo::no_celular() {
        &TODAS[..]
    } else {
        &TODAS[..3]
    };
    // F56.17: só a aba atual entra no Tab (a primeira, se a tela aberta não é uma destas);
    // as setas, Home e End trocam de aba e levam o foco junto.
    let atual = move || {
        let a = active_tab.get();
        abas.iter().position(|(t, _)| *t == a).unwrap_or(0)
    };
    let teclas = move |ev: leptos::ev::KeyboardEvent| {
        use wasm_bindgen::JsCast;
        let Some(n) = crate::teclado::proximo(
            &ev.key(),
            crate::teclado::Eixo::Horizontal,
            atual(),
            abas.len(),
        ) else {
            return;
        };
        ev.prevent_default();
        set_active_tab.set(abas[n].0);
        let irma = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.parent_element())
            .and_then(|pai| {
                pai.query_selector(&format!("button[role='tab']:nth-of-type({})", n + 1))
                    .ok()
                    .flatten()
            })
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(b) = irma {
            let _ = b.focus();
        }
    };
    abas.iter()
        .copied()
        .enumerate()
        .map(|(i, (tab, icon))| {
            view! {
                <button
                    class="primary-tab"
                    role="tab"
                    type="button"
                    aria-selected=move || (active_tab.get() == tab).to_string()
                    tabindex=move || crate::teclado::tabindex(i, atual())
                    on:click=move |_| set_active_tab.set(tab)
                    on:keydown=teclas
                >
                    <i class=format!("ph ph-{}", icon) aria-hidden="true"></i>
                    <span>{tab.nome()}</span>
                    {move || {
                        let n = match tab {
                            Tab::Inbox => pending.get(),
                            Tab::Activity => nao_lidas.get(),
                            _ => 0,
                        };
                        let rotulo = if tab == Tab::Inbox {
                            crate::t!("pendentes", "pending")
                        } else {
                            crate::t!("não lidos", "unread")
                        };
                        (n > 0).then(|| view! {
                            <span class="tab-badge" aria-label=format!("{n} {rotulo}")>{n.to_string()}</span>
                        })
                    }}
                </button>
            }
        })
        .collect_view()
}
