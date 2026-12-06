//! CollapsibleSidebar — Sidebar agrupada e colapsável (DESIGN_SYSTEM.md §10.4).
//!
//! As 7 áreas do F23.3 ([`Area`]): Conversar, Agentes, Trabalho, Conhecimento, Qualidade,
//! Governança e Sistema. As abas experimentais só aparecem com o "Modo avançado".
//! Persistência: localStorage `zylos-sidebar-collapsed` (sidebar inteira),
//! `zylos-sidebar-area-<area>` (cada área) e [`CHAVE_MODO_AVANCADO`].
//! Animação: Spring physics-based via `crate::spring` (ADR-007, Fase 3).

use leptos::prelude::*;

use crate::i18n::use_i18n;
use crate::spring::{create_spring, SpringConfig};
use crate::tabs::{Area, Tab, CHAVE_MODO_AVANCADO};

/// Lê um valor booleano do localStorage. Retorna `default` se ausente ou erro.
fn ls_get_bool(key: &str, default: bool) -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
        .map(|v| v == "true")
        .unwrap_or(default)
}

/// Escreve um valor booleano no localStorage.
fn ls_set_bool(key: &str, value: bool) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(key, if value { "true" } else { "false" });
    }
}

/// Sidebar colapsável com grupos de navegação.
#[component]
pub fn CollapsibleSidebar(
    active_tab: ReadSignal<Tab>,
    set_active_tab: WriteSignal<Tab>,
) -> impl IntoView {
    let i18n = use_i18n();

    // Estado global: sidebar colapsada (mostra só ícones).
    let collapsed = RwSignal::new(ls_get_bool("zylos-sidebar-collapsed", false));

    // Spring para animar width da sidebar (ADR-007, DESIGN_SYSTEM.md §8).
    let initial_width = if collapsed.get() { 64.0 } else { 248.0 };
    let (sidebar_width, width_spring) = create_spring(initial_width, SpringConfig::UI);

    // Estado por grupo: true = expandido, false = colapsado.
    // `RwSignal` (e não `StoredValue`): o clique no cabeçalho precisa redesenhar a lista.
    let group_states = RwSignal::new({
        let mut map = std::collections::HashMap::new();
        for g in Area::ALL {
            let key = format!("zylos-sidebar-area-{}", g.chave());
            map.insert(g, ls_get_bool(&key, true));
        }
        map
    });

    let toggle_sidebar = {
        let width_spring = width_spring.clone();
        move |_| {
            let new_val = !collapsed.get();
            collapsed.set(new_val);
            ls_set_bool("zylos-sidebar-collapsed", new_val);
            // Anima width via spring (interruptível, velocity handoff).
            width_spring.set_target(if new_val { 64.0 } else { 248.0 });
        }
    };

    let avancado = RwSignal::new(ls_get_bool(CHAVE_MODO_AVANCADO, false));
    // F39.76: abas cuja rota o gateway não tem somem da barra. Gateway antigo, sem a rota de
    // conferência, mostra todas, como antes.
    let faltam = RwSignal::new(Vec::<String>::new());
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(v) =
            crate::gateway_http::get_json::<serde_json::Value>("/api/v1/rotas/abas").await
        {
            let lista: Vec<String> = v["faltam"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            faltam.set(lista);
        }
    });

    let toggle_group = move |g: Area| {
        let current = group_states.with_untracked(|m| m.get(&g).copied().unwrap_or(true));
        let new_val = !current;
        group_states.update(|m| {
            m.insert(g, new_val);
        });
        let key = format!("zylos-sidebar-area-{}", g.chave());
        ls_set_bool(&key, new_val);
    };

    view! {
        <nav
            class="collapsible-sidebar material-translucent"
            style=move || format!("width: {:.1}px; min-width: {:.1}px;", sidebar_width.get(), sidebar_width.get())
            role="navigation"
            aria-label={crate::t!("Navegação principal", "Main navigation")}
        >
            <div class="sidebar-toggle">
                <button
                    class="sidebar-toggle-btn"
                    on:click=toggle_sidebar
                    aria-label=move || if collapsed.get() { {crate::t!("Expandir sidebar", "Expand sidebar")} } else { {crate::t!("Recolher sidebar", "Collapse sidebar")} }
                    title=move || if collapsed.get() { {crate::t!("Expandir", "Expand")} } else { {crate::t!("Recolher", "Collapse")} }
                >
                    {move || if collapsed.get() { view! { <i class="ph ph-list" aria-hidden="true"></i> } } else { view! { <i class="ph ph-caret-left" aria-hidden="true"></i> } }}
                </button>
            </div>

            <Show when=move || !collapsed.get()>
                <super::spaces_rail::SpacesRail />
                <AgentsRail set_active_tab=set_active_tab />
            </Show>

            <Show when=move || !collapsed.get()>
                <h2 class="rail-title rail-title-all">{crate::t!("Todas as áreas", "All areas")}</h2>
                <label class="modo-avancado">
                    <input type="checkbox" prop:checked=move || avancado.get()
                        on:change=move |ev| {
                            let v = event_target_checked(&ev);
                            avancado.set(v);
                            ls_set_bool(CHAVE_MODO_AVANCADO, v);
                        } />
                    " " {move || i18n.t("nav.modo_avancado")}
                </label>
            </Show>
            <div class="sidebar-groups">
                {Area::ALL.iter().map(|&group| {
                    let is_expanded = Signal::derive(move || {
                        group_states.with(|m| m.get(&group).copied().unwrap_or(true))
                    });

                    view! {
                        <div class="sidebar-group">
                            <button
                                class="sidebar-group-header"
                                on:click=move |_| toggle_group(group)
                                aria-expanded=move || is_expanded.get().to_string()
                            >
                                <span class="group-label">{move || i18n.t(group.i18n_key())}</span>
                                <span class=move || {
                                    if is_expanded.get() { "group-chevron expanded" } else { "group-chevron" }
                                }><i class="ph ph-caret-down" aria-hidden="true"></i></span>
                            </button>
                            <Show when=move || is_expanded.get() || collapsed.get()>
                                <ul class="sidebar-items" role="list">
                                    {move || Tab::visiveis_no_gateway(group, avancado.get(), &faltam.get()).into_iter().map(|tab| {
                                        let is_active = Signal::derive(move || active_tab.get() == tab);
                                        view! {
                                            <li>
                                                <button
                                                    class=move || {
                                                        if is_active.get() {
                                                            format!("sidebar-item active {}", tab.css_class())
                                                        } else {
                                                            format!("sidebar-item {}", tab.css_class())
                                                        }
                                                    }
                                                    on:click=move |_| set_active_tab.set(tab)
                                                    aria-current=move || is_active.get().then_some("page")
                                                    title=move || {
                                                        if collapsed.get() {
                                                            i18n.t(tab.i18n_key())
                                                        } else {
                                                            String::new()
                                                        }
                                                    }
                                                >
                                                    <span class="item-icon"><i class=format!("ph ph-{}", tab_icon(tab)) aria-hidden="true"></i></span>
                                                    <span class="item-label">{move || i18n.t(tab.i18n_key())}</span>
                                                </button>
                                            </li>
                                        }
                                    }).collect_view()}
                                </ul>
                            </Show>
                        </div>
                    }
                }).collect_view()}
            </div>
        </nav>
    }
}

/// Agentes do Space ativo (DESIGN_SYSTEM v2.1 §5.1). Escolher um abre o Chat com ele.
#[component]
fn AgentsRail(set_active_tab: WriteSignal<Tab>) -> impl IntoView {
    let Some(chat) = super::chat_panel::use_chat() else {
        return ().into_any();
    };
    let spaces = crate::spaces::use_spaces();
    // Estado ao vivo (SSE); sem ele (testes/preview) vale o da última leitura da lista.
    let live = crate::agent_state::use_agent_states();
    view! {
        <section class="rail-section" aria-label={crate::t!("Agentes", "Agents")}>
            <h2 class="rail-title">{crate::t!("Agentes", "Agents")}</h2>
            <ul class="rail-list" role="list">
                {move || chat.bots.get().into_iter()
                    .filter(|b| spaces.map(|s| s.allows(&b.name)).unwrap_or(true))
                    .map(|bot| {
                        let name = bot.name.clone();
                        let name_click = bot.name.clone();
                        let name_live = bot.name.clone();
                        let listed = bot.working;
                        let working = Signal::derive(move || {
                            live.and_then(|l| l.with(|m| m.get(&name_live).copied())).unwrap_or(listed)
                        });
                        let current = move || chat.selected_bot.get().as_deref() == Some(name.as_str());
                        view! {
                            <li>
                                <button
                                    class="rail-item"
                                    aria-current=move || current().then_some("true")
                                    on:click=move |_| {
                                        chat.selected_bot.set(Some(name_click.clone()));
                                        set_active_tab.set(Tab::Chat);
                                    }
                                >
                                    <span class="avatar" aria-hidden="true">{super::chat_panel::initials(&bot.display_name)}</span>
                                    <span class="item-label">{bot.display_name.clone()}</span>
                                    <span class="meta" class:meta-working=working>
                                        {
                                            let provider = bot.provider.clone();
                                            move || if working.get() { "trabalhando".to_string() } else { provider.clone() }
                                        }
                                    </span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
    .into_any()
}

/// Ícone Phosphor por aba (nome sem o prefixo `ph-`). Novos nomes entram em
/// `icones/lista.txt`; `cargo xtask icones` gera o subconjunto da fonte servido em `fonts/`.
fn tab_icon(tab: Tab) -> &'static str {
    match tab {
        Tab::Agents => "robot",
        Tab::Tasks => "check-square",
        Tab::Memory => "brain",
        Tab::Goals => "target",
        Tab::Personalities => "user-circle",
        Tab::SwarmDag => "graph",
        Tab::SwarmTopology => "share-network",
        Tab::Sentinel => "shield-check",
        Tab::Soar => "lightning",
        Tab::Subagents => "tree-structure",
        Tab::TaskTriage => "funnel",
        Tab::Security => "lock-key",
        Tab::HitlApproval => "hand-palm",
        Tab::EvidenceLedger => "books",
        Tab::Awareness => "eye",
        Tab::EmployeeGovernance => "scales",
        Tab::Channels => "megaphone",
        Tab::PhoneRelay => "device-mobile",
        Tab::Chat => "chats-circle",
        Tab::Threads => "chat-teardrop-text",
        Tab::Reactions => "smiley",
        Tab::Skills => "toolbox",
        Tab::SkillEditor => "pencil-simple",
        Tab::SkillEvolution => "git-branch",
        Tab::Evolucao => "brain",
        Tab::Files => "folder-simple",
        Tab::Analytics => "chart-line-up",
        Tab::Collab => "users-three",
        Tab::Logs => "scroll",
        Tab::Voice => "microphone",
        Tab::Avatars => "user-focus",
        Tab::Skins => "palette",
        Tab::Fleet => "buildings",
        Tab::Federation => "globe-hemisphere-west",
        Tab::Integrations => "plugs-connected",
        Tab::Inbox => "tray",
        Tab::Activity => "pulse",
        Tab::Execucoes => "git-branch",
        Tab::Avaliacoes => "chart-line-up",
        Tab::Rastreios => "file-text",
        Tab::Fluxos => "git-branch",
        Tab::Empresas => "users",
        Tab::Documentos => "books",
        Tab::Tokens => "lock-key",
        Tab::Preferencias => "gear-six",
    }
}
