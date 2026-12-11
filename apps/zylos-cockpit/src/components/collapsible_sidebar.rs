//! CollapsibleSidebar — Sidebar agrupada e colapsável (DESIGN_SYSTEM.md §10.4).
//!
//! As 7 áreas do F23.3 ([`Area`]): Conversar, Agentes, Trabalho, Conhecimento, Qualidade,
//! Governança e Sistema.
//! Persistência: localStorage `zylos-sidebar-collapsed` (sidebar inteira),
//! `zylos-sidebar-area-<area>` (cada área aberta à mão). Todas as telas aparecem, inclusive
//! as experimentais (com a marca "beta"); o "Modo avançado" só vale para a paleta.
//! Animação: Spring physics-based via `crate::spring` (ADR-007, Fase 3).

use leptos::prelude::*;

use crate::i18n::use_i18n;
use crate::spring::{create_spring, SpringConfig};
use crate::tabs::{Area, Tab};

/// Lê um valor booleano do localStorage. Retorna `default` se ausente ou erro.
fn ls_get_bool(key: &str, default: bool) -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
        .map(|v| v == "true")
        .unwrap_or(default)
}

/// Escreve um valor booleano no localStorage.
/// Chave do localStorage que guarda se a área foi aberta à mão (`"true"`/`"false"`).
pub fn chave_area_aberta(area: Area) -> String {
    format!("zylos-sidebar-area-{}", area.chave())
}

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
    let initial_width = if collapsed.get() { 60.0 } else { 264.0 };
    let (sidebar_width, width_spring) = create_spring(initial_width, SpringConfig::UI);

    // Estado por grupo: true = expandido, false = colapsado.
    // `RwSignal` (e não `StoredValue`): o clique no cabeçalho precisa redesenhar a lista.
    let group_states = RwSignal::new({
        let mut map = std::collections::HashMap::new();
        for g in Area::ALL {
            let key = chave_area_aberta(g);
            map.insert(g, ls_get_bool(&key, false));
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
            width_spring.set_target(if new_val { 60.0 } else { 264.0 });
        }
    };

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
        let key = chave_area_aberta(g);
        ls_set_bool(&key, new_val);
    };

    // As telas do dia a dia ficam à vista; as outras ~40 moram em "Todas as ferramentas".
    let principais: [(Tab, &'static str, &'static str); 5] = [
        (Tab::Chat, "chats-circle", crate::t!("Chat", "Chat")),
        (Tab::Inbox, "tray", crate::t!("Caixa de entrada", "Inbox")),
        (Tab::Empresas, "folder", crate::t!("Projetos", "Projects")),
        (Tab::Agents, "robot", crate::t!("Agentes", "Agents")),
        (
            Tab::SkillEvolution,
            "sparkle",
            crate::t!("Evolução", "Evolution"),
        ),
    ];
    let theme = super::theme_toggle::use_theme();

    // Aprovações pendentes no Space ativo: o número aparece na "Caixa de entrada" e em
    // "Aprovações HITL" (era o selo da aba Inbox do cabeçalho antigo).
    let (pendentes, set_pendentes) = signal(0usize);
    let tick = crate::approvals_sync::use_approvals_tick();
    Effect::new(move |_| {
        if let Some(t) = tick {
            let _ = t.get();
        }
        let space = crate::spaces::use_spaces().and_then(|s| s.active());
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(n) = crate::components::pending_approvals_count_where(|bot| {
                crate::spaces::space_allows(space.as_ref(), bot)
            })
            .await
            {
                set_pendentes.set(n);
            }
        });
    });
    let selo = move |tab: Tab| {
        move || {
            let n = pendentes.get();
            (n > 0 && matches!(tab, Tab::Inbox | Tab::HitlApproval)).then(|| {
                view! { <span class="lat-selo" aria-label=crate::tf!("{} pendentes", "{} pending", n)>{n.to_string()}</span> }
            })
        }
    };
    let tema_atual = theme.theme();

    view! {
        <nav
            class="lat collapsible-sidebar"
            class:lat-recolhida=move || collapsed.get()
            style=move || format!("width: {:.1}px; min-width: {:.1}px;", sidebar_width.get(), sidebar_width.get())
            role="navigation"
            aria-label={crate::t!("Navegação principal", "Main navigation")}
        >
            <div class="lat-topo">
                <span class="lat-marca">"Zylos"</span>
                <button
                    class="lat-icone sidebar-toggle-btn"
                    on:click=toggle_sidebar
                    aria-label=move || if collapsed.get() { crate::t!("Abrir a barra lateral", "Open sidebar") } else { crate::t!("Fechar a barra lateral", "Close sidebar") }
                    title=move || if collapsed.get() { crate::t!("Abrir a barra lateral", "Open sidebar") } else { crate::t!("Fechar a barra lateral", "Close sidebar") }
                ><i class="ph ph-sidebar-simple" aria-hidden="true"></i></button>
            </div>

            <button class="lat-nova" title={crate::t!("Nova conversa (Ctrl+N)", "New chat (Ctrl+N)")}
                on:click=move |_| crate::nativo::pedido_abrir().set(Some(("nova-conversa".to_string(), String::new())))>
                <i class="ph ph-plus" aria-hidden="true"></i>
                <span class="item-label">{crate::t!("Nova conversa", "New chat")}</span>
            </button>

            <button class="lat-item lat-busca" title={crate::t!("Buscar telas e ações (Ctrl+K)", "Search screens and actions (Ctrl+K)")}
                on:click=move |_| crate::nativo::pedido_abrir().set(Some(("paleta".to_string(), String::new())))>
                <i class="ph ph-magnifying-glass" aria-hidden="true"></i>
                <span class="item-label">{crate::t!("Buscar", "Search")}</span>
                <span class="item-label lat-atalho">{format!("{} K", super::painel_atalhos::modificador())}</span>
            </button>

            <ul class="lat-lista" role="list">
                {principais.into_iter().map(|(tab, icone, rotulo)| {
                    let ativo = Signal::derive(move || active_tab.get() == tab);
                    view! {
                        <li>
                            <button
                                class=move || format!("lat-item {}{}", tab.css_class(), if ativo.get() { " ativo" } else { "" })
                                aria-current=move || ativo.get().then_some("page")
                                title=move || if collapsed.get() { rotulo.to_string() } else { String::new() }
                                on:click=move |_| set_active_tab.set(tab)
                            >
                                <i class=format!("ph ph-{icone}") aria-hidden="true"></i>
                                <span class="item-label">{rotulo}</span>
                                {selo(tab)}
                            </button>
                        </li>
                    }
                }).collect_view()}
            </ul>

            <div class="lat-rolagem">
                <Show when=move || !collapsed.get()>
                    <AgentsRail set_active_tab=set_active_tab />
                </Show>

                // Todas as telas, por área. Cada área abre as subtelas ali mesmo; a área da tela
                // aberta fica aberta. Nada some: as experimentais aparecem com a marca "beta".
                <section class="lat-secao lat-areas sidebar-groups" aria-label={crate::t!("Todas as áreas", "All areas")}>
                    <Show when=move || !collapsed.get()>
                        <h2 class="lat-secao-titulo">{crate::t!("Todas as áreas", "All areas")}</h2>
                    </Show>
                    {Area::ALL.iter().map(|&group| {
                        let aberta = Signal::derive(move || {
                            group_states.with(|m| m.get(&group).copied().unwrap_or(false))
                                || active_tab.get().area() == group
                        });
                        let tem_ativa = Signal::derive(move || active_tab.get().area() == group);
                        let ws = width_spring.clone();
                        view! {
                            <div class="lat-area" class:lat-area-aberta=move || aberta.get() && !collapsed.get()>
                                <button
                                    class="lat-item lat-area-cabeca sidebar-group-header"
                                    class:lat-area-ativa=move || tem_ativa.get()
                                    aria-expanded=move || aberta.get().to_string()
                                    title=move || if collapsed.get() { i18n.t(group.i18n_key()) } else { Default::default() }
                                    on:click=move |_| {
                                        if collapsed.get_untracked() {
                                            collapsed.set(false);
                                            ls_set_bool("zylos-sidebar-collapsed", false);
                                            ws.set_target(264.0);
                                            if !group_states.with_untracked(|m| m.get(&group).copied().unwrap_or(false)) {
                                                toggle_group(group);
                                            }
                                        } else {
                                            toggle_group(group);
                                        }
                                    }
                                >
                                    <i class=format!("ph ph-{}", area_icone(group)) aria-hidden="true"></i>
                                    <span class="item-label group-label">{move || i18n.t(group.i18n_key())}</span>
                                    <span class="item-label lat-contagem">{move || Tab::visiveis_no_gateway(group, true, &faltam.get()).len()}</span>
                                    <i class=move || if aberta.get() { "ph ph-caret-down lat-seta" } else { "ph ph-caret-right lat-seta" } aria-hidden="true"></i>
                                </button>
                                // Fica no DOM mesmo fechada (só escondida): a busca do navegador e
                                // os testes acham qualquer tela sem abrir a área antes.
                                <ul class="sidebar-items lat-subtelas" role="list"
                                    hidden=move || !(aberta.get() && !collapsed.get())>
                                        {move || Tab::visiveis_no_gateway(group, true, &faltam.get()).into_iter().map(|tab| {
                                            let is_active = Signal::derive(move || active_tab.get() == tab);
                                            view! {
                                                <li>
                                                    <button
                                                        class=move || format!("sidebar-item {}{}", tab.css_class(), if is_active.get() { " active" } else { "" })
                                                        on:click=move |_| set_active_tab.set(tab)
                                                        aria-current=move || is_active.get().then_some("page")
                                                    >
                                                        <span class="item-icon"><i class=format!("ph ph-{}", tab_icon(tab)) aria-hidden="true"></i></span>
                                                        <span class="item-label">{move || i18n.t(tab.i18n_key())}</span>
                                                        {tab.experimental().then(|| view! { <span class="lat-beta">"beta"</span> })}
                                                        {selo(tab)}
                                                    </button>
                                                </li>
                                            }
                                        }).collect_view()}
                                </ul>
                            </div>
                        }
                    }).collect_view()}
                </section>

                <Show when=move || !collapsed.get()>
                    <super::spaces_rail::SpacesRail />
                </Show>
            </div>

            <div class="lat-rodape">
                <button
                    class=move || format!("lat-item tab-preferencias{}", if active_tab.get() == Tab::Preferencias { " ativo" } else { "" })
                    title=move || if collapsed.get() { crate::t!("Preferências", "Settings").to_string() } else { String::new() }
                    on:click=move |_| set_active_tab.set(Tab::Preferencias)
                >
                    <i class="ph ph-gear-six" aria-hidden="true"></i>
                    <span class="item-label">{crate::t!("Preferências", "Settings")}</span>
                </button>
                <button class="lat-icone" on:click=move |_| theme.toggle()
                    aria-label={crate::t!("Trocar tema", "Toggle theme")} title={crate::t!("Trocar tema", "Toggle theme")}>
                    <i class=move || format!("ph ph-{}", tema_atual.get().icon()) aria-hidden="true"></i>
                </button>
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
        <section class="rail-section lat-secao" aria-label={crate::t!("Conversas", "Chats")}>
            <h2 class="rail-title lat-secao-titulo">{crate::t!("Conversas", "Chats")}</h2>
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
                                        // Já no Chat, regravar a aba recriava o painel inteiro no
                                        // mesmo instante em que o bot trocava: o seletor de modelo
                                        // antigo lia sinais já descartados, o wasm entrava em pânico
                                        // e o chat parava de responder (aceite com modelo real).
                                        set_active_tab.maybe_update(|t| {
                                            let muda = *t != Tab::Chat;
                                            *t = Tab::Chat;
                                            muda
                                        });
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

/// Ícone de cada área na barra lateral.
fn area_icone(area: Area) -> &'static str {
    match area {
        Area::Conversar => "chats-circle",
        Area::Agentes => "robot",
        Area::Trabalho => "lightning",
        Area::Conhecimento => "books",
        Area::Qualidade => "chart-line-up",
        Area::Governanca => "scales",
        Area::Sistema => "gear",
    }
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
        Tab::Grafos => "tree-structure",
        Tab::Empresas => "users",
        Tab::Documentos => "books",
        Tab::Tokens => "lock-key",
        Tab::Preferencias => "gear-six",
    }
}
