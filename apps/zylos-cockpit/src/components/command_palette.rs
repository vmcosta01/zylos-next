//! Command Palette (ADR-009) — Omnibar Cmd+K para navegação rápida.
//!
//! Indexa telas (tabs), comandos e histórico recente. Busca fuzzy pura em Rust
//! sem dependências externas. Abre e fecha sem animação (uso muito frequente).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::components::theme_toggle::ThemeContext;
use crate::components::toast_container::ToastStore;
use crate::tabs::Tab;

// ─── Tipos ───────────────────────────────────────────────────────────────────

/// Categoria de um item na paleta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Recent,
    Page,
    Agent,
    Command,
    /// Mensagem achada em qualquer conversa (79.9).
    Mensagem,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Recent => "RECENT",
            Category::Page => "PAGES",
            Category::Agent => "AGENTS",
            Category::Command => "COMMANDS",
            Category::Mensagem => crate::t!("MENSAGENS", "MESSAGES"),
        }
    }
}

/// Um item indexado na paleta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteItem {
    pub id: String,
    pub label: String,
    pub category: Category,
    /// Para páginas: i18n key da tab. Para comandos: descrição curta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab: Option<Tab>,
    /// Ação de comando (identificador string).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

/// Entrada do histórico persistido em localStorage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct HistoryEntry {
    id: String,
    label: String,
    category: Category,
    #[serde(skip_serializing_if = "Option::is_none")]
    tab: Option<Tab>,
    #[serde(skip_serializing_if = "Option::is_none")]
    command: Option<String>,
}

#[allow(
    dead_code,
    reason = "chave de localStorage reservada para o histórico da paleta de comandos"
)]
const HISTORY_KEY: &str = "zylos_command_history";
const MAX_HISTORY: usize = 10;
const MAX_VISIBLE: usize = 20;

// ─── Fuzzy Search ────────────────────────────────────────────────────────────

/// Score de matching fuzzy. Maior = melhor match. 0 = sem match.
fn fuzzy_score(query: &str, target: &str) -> u32 {
    if query.is_empty() {
        return 1; // empty query matches everything
    }
    let q: Vec<char> = query.to_lowercase().chars().collect();
    let t: Vec<char> = target.to_lowercase().chars().collect();

    let mut qi = 0;
    let mut score: u32 = 0;
    let mut last_match_idx: Option<usize> = None;

    for (ti, tc) in t.iter().enumerate() {
        if qi < q.len() && *tc == q[qi] {
            // Bonus por match consecutivo (adjacente ao anterior)
            if let Some(last) = last_match_idx {
                if ti == last + 1 {
                    score += 5;
                }
            }
            // Bonus por match no início
            if ti == 0 {
                score += 10;
            }
            // Score base
            score += 1;
            last_match_idx = Some(ti);
            qi += 1;
        }
    }

    // Só considera match se todos os chars do query foram encontrados
    if qi == q.len() {
        score
    } else {
        0
    }
}

/// Filtra e ordena itens por score fuzzy.
fn search_items(items: &[PaletteItem], query: &str) -> Vec<(PaletteItem, u32)> {
    if query.is_empty() {
        return items.iter().map(|i| (i.clone(), 1)).collect();
    }
    let mut results: Vec<(PaletteItem, u32)> = items
        .iter()
        .filter_map(|item| {
            let s = fuzzy_score(query, &item.label);
            if s > 0 {
                Some((item.clone(), s))
            } else {
                None
            }
        })
        .collect();
    results.sort_by_key(|a| std::cmp::Reverse(a.1));
    results.truncate(MAX_VISIBLE);
    results
}

// ─── Histórico ───────────────────────────────────────────────────────────────

fn load_history() -> Vec<HistoryEntry> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(HISTORY_KEY).ok().flatten())
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Vec::new()
    }
}

fn save_history(entries: &[HistoryEntry]) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            if let Ok(json) = serde_json::to_string(entries) {
                let _ = s.set_item(HISTORY_KEY, &json);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = entries;
    }
}

fn add_to_history(item: &PaletteItem) {
    let mut history = load_history();
    // Dedup: remove entrada existente com mesmo id
    history.retain(|e| e.id != item.id);
    // Insere no topo
    history.insert(
        0,
        HistoryEntry {
            id: item.id.clone(),
            label: item.label.clone(),
            category: item.category,
            tab: item.tab,
            command: item.command.clone(),
        },
    );
    // Limita tamanho
    history.truncate(MAX_HISTORY);
    save_history(&history);
}

/// A barra lateral mostra todas as telas (as experimentais com "beta"), então a paleta também.
fn modo_avancado() -> bool {
    true
}

// ─── Index Builder ───────────────────────────────────────────────────────────

/// Páginas e comandos fixos; as abas experimentais só entram com o Modo avançado (F23.3).
fn build_static_index(avancado: bool) -> Vec<PaletteItem> {
    let mut items = Vec::with_capacity(Tab::ALL.len() + 5);

    // Páginas (todas as tabs)
    for tab in Tab::ALL
        .iter()
        .copied()
        .filter(|t| (avancado || !t.experimental()) && t.cabe_aqui())
    {
        let label = tab.descricao();
        items.push(PaletteItem {
            id: format!("page-{}", tab.css_class()),
            label: label.to_string(),
            category: Category::Page,
            tab: Some(tab),
            command: None,
        });
    }

    // Comandos estáticos
    let commands = [
        ("cmd-toggle-theme", "Alternar Tema Claro/Escuro"),
        ("cmd-refresh", "Atualizar Dados"),
        ("cmd-clear-notifications", "Limpar Notificações"),
        ("cmd-approve-all", "Aprovar todas as pendentes (uma vez)"),
        ("cmd-open-settings", "Abrir Configurações"),
    ];
    for (id, label) in commands {
        items.push(PaletteItem {
            id: id.to_string(),
            label: label.to_string(),
            category: Category::Command,
            tab: None,
            command: Some(id.to_string()),
        });
    }

    items
}

// ─── Agentes dinâmicos e execução de comandos ────────────────────────────────

/// Agente como devolvido por `GET /api/v1/agents` (só o que o palette precisa).
#[derive(Debug, Clone, Deserialize)]
struct PaletteAgent {
    id: String,
    name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct PaletteAgentsResponse {
    agents: Vec<PaletteAgent>,
}

/// Converte a lista de agentes em itens do palette; selecionar leva à aba Agentes.
fn agent_items(agents: Vec<PaletteAgent>) -> Vec<PaletteItem> {
    agents
        .into_iter()
        .map(|a| PaletteItem {
            id: format!("agent-{}", a.id),
            label: a.name,
            category: Category::Agent,
            tab: Some(Tab::Agents),
            command: None,
        })
        .collect()
}

/// Uma mensagem achada por `GET /api/v1/conversas/buscar`.
#[derive(Debug, Clone, Deserialize)]
struct Achado {
    projeto: Option<String>,
    titulo: String,
    conversa: Option<u64>,
    thread: Option<String>,
    mensagem: String,
    em: String,
    trecho: String,
}

#[derive(Deserialize)]
struct Achados {
    achados: Vec<Achado>,
}

/// O item da paleta que abre a conversa já na mensagem.
fn item_do_achado(a: Achado) -> PaletteItem {
    let em = chrono::DateTime::parse_from_rfc3339(&a.em).ok();
    let destino = match (&a.projeto, &a.thread) {
        (Some(p), _) => {
            let conversa = a.conversa.map(|c| c.to_string()).unwrap_or_default();
            format!("projeto:{p}/{conversa}/{}", a.mensagem)
        }
        (None, t) => format!(
            "sessao:{}/{}",
            t.as_deref().unwrap_or_default(),
            em.map(|e| e.timestamp_millis()).unwrap_or_default()
        ),
    };
    let dia = em
        .map(|e| e.format("%d/%m/%Y").to_string())
        .unwrap_or_default();
    PaletteItem {
        id: format!("mensagem-{destino}-{}", a.mensagem),
        label: format!("{} · {dia}: {}", a.titulo, a.trecho),
        category: Category::Mensagem,
        tab: None,
        command: Some(format!("abrir:{destino}")),
    }
}

async fn fetch_mensagens(q: &str) -> Result<Vec<PaletteItem>, String> {
    let q = crate::auth::url_encode(q);
    let caminho = format!("/api/v1/conversas/buscar?q={q}&limite=8");
    let r = crate::gateway_http::get_json::<Achados>(&caminho).await?;
    Ok(r.achados.into_iter().map(item_do_achado).collect())
}

async fn fetch_palette_agents() -> Result<Vec<PaletteItem>, String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(&base, "/api/v1/agents");
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let data: PaletteAgentsResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(agent_items(data.agents))
}

/// Contextos capturados na montagem (callbacks do palette rodam fora do dono reativo).
#[derive(Clone)]
struct CommandEnv {
    theme: Option<ThemeContext>,
    toasts: Option<ToastStore>,
    approvals_tick: Option<RwSignal<u32>>,
}

fn notify(
    env: &CommandEnv,
    variant: crate::components::toast_container::ToastVariant,
    msg: String,
) {
    if let Some(t) = &env.toasts {
        t.dispatch(variant, msg);
    }
}

/// Executa um comando do palette. Comandos sem efeito real não existem no índice.
fn run_command(cmd: &str, env: &CommandEnv, set_active_tab: WriteSignal<Tab>) {
    use crate::components::toast_container::ToastVariant;
    if let Some((destino, id)) = cmd.strip_prefix("abrir:").and_then(|r| r.split_once(':')) {
        crate::nativo::pedir_abertura(destino, id);
        return;
    }
    match cmd {
        "cmd-toggle-theme" => {
            if let Some(t) = &env.theme {
                t.toggle();
            }
        }
        "cmd-refresh" => {
            if let Some(w) = web_sys::window() {
                let _ = w.location().reload();
            }
        }
        "cmd-clear-notifications" => {
            if let Some(t) = &env.toasts {
                t.toasts().set(Vec::new());
            }
        }
        "cmd-open-settings" => set_active_tab.set(Tab::Skins),
        "cmd-approve-all" => {
            let env = env.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let n = match crate::components::pending_approvals_count().await {
                    Ok(n) => n,
                    Err(e) => {
                        notify(
                            &env,
                            ToastVariant::Error,
                            crate::tf!(
                                "Não foi possível listar aprovações: {e}",
                                "Could not list approvals: {e}"
                            ),
                        );
                        return;
                    }
                };
                if n == 0 {
                    notify(
                        &env,
                        ToastVariant::Info,
                        crate::t!("Nenhuma aprovação pendente", "No pending approvals").to_string(),
                    );
                    return;
                }
                // Confirmação explícita: aprovar em lote é uma ação de risco.
                let confirmed = web_sys::window()
                    .and_then(|w| {
                        w.confirm_with_message(&crate::tf!(
                            "Aprovar {n} ação(ões) pendente(s), uma vez cada?",
                            "Approve {n} pending action(s), once each?"
                        ))
                        .ok()
                    })
                    .unwrap_or(false);
                if !confirmed {
                    return;
                }
                match crate::components::approve_all_pending().await {
                    Ok((ok, 0)) => notify(
                        &env,
                        ToastVariant::Success,
                        crate::tf!(
                            "{ok} aprovação(ões) concedida(s)",
                            "{ok} approval(s) granted"
                        ),
                    ),
                    Ok((ok, failed)) => notify(
                        &env,
                        ToastVariant::Warning,
                        crate::tf!(
                            "{ok} aprovada(s), {failed} falharam; tente de novo",
                            "{ok} approved, {failed} failed; try again"
                        ),
                    ),
                    Err(e) => notify(
                        &env,
                        ToastVariant::Error,
                        crate::tf!("Falha ao aprovar: {e}", "Failed to approve: {e}"),
                    ),
                }
                if let Some(t) = env.approvals_tick {
                    crate::approvals_sync::bump(t);
                }
            });
        }
        _ => {}
    }
}

// ─── Componente ──────────────────────────────────────────────────────────────

/// Command Palette overlay (ADR-009).
///
/// Montado no layout shell. Abre com Ctrl/Cmd+K, fecha com Esc ou click fora.
#[component]
pub fn CommandPalette(open: RwSignal<bool>, set_active_tab: WriteSignal<Tab>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let selected_idx = RwSignal::new(0usize);
    let input_ref = NodeRef::<leptos::html::Input>::new();

    // Sem animação: o palette abre e fecha dezenas de vezes por dia (DESIGN_SYSTEM v2.1 §6.7).
    let opacity_val = RwSignal::new(0.0_f64);
    let scale_val = RwSignal::new(1.0_f64);

    // Index estático (construído uma vez) + agentes dinâmicos (carregados ao abrir)
    let static_items = StoredValue::new_local(build_static_index(modo_avancado()));
    let agents = RwSignal::new(Vec::<PaletteItem>::new());
    let env = StoredValue::new_local(CommandEnv {
        theme: use_context::<ThemeContext>(),
        toasts: use_context::<ToastStore>(),
        approvals_tick: crate::approvals_sync::use_approvals_tick(),
    });

    // Resultados filtrados
    let filtered = Memo::new(move |_| {
        let q = query.get();
        let mut items = static_items.with_value(|items| items.clone());
        items.extend(agents.get());
        search_items(&items, &q)
    });

    // 79.9: mensagens antigas, achadas pelo gateway, depois dos outros resultados.
    let achados = RwSignal::new(Vec::<PaletteItem>::new());
    Effect::new(move |_| {
        let q = query.get();
        achados.set(Vec::new());
        if q.trim().chars().count() < 3 {
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            // Espera a pessoa parar de digitar; resposta de uma busca velha não aparece.
            gloo_timers::future::sleep(std::time::Duration::from_millis(250)).await;
            if query.get_untracked() != q {
                return;
            }
            if let Ok(itens) = fetch_mensagens(&q).await {
                if query.get_untracked() == q {
                    achados.set(itens);
                }
            }
        });
    });

    // Histórico (recarregado quando a paleta abre)
    let history = RwSignal::new(Vec::<HistoryEntry>::new());

    // Itens recentes como PaletteItems
    let recent_items = Memo::new(move |_| {
        let h = history.get();
        h.into_iter()
            .take(5)
            .map(|e| PaletteItem {
                id: e.id,
                label: e.label,
                category: Category::Recent,
                tab: e.tab,
                command: e.command,
            })
            .collect::<Vec<_>>()
    });

    // Lista combinada: recent (se query vazia) + filtered
    let combined = Memo::new(move |_| {
        let q = query.get();
        let recents = recent_items.get();
        let filt = filtered.get();

        if q.is_empty() && !recents.is_empty() {
            // Mostra recentes primeiro, depois páginas
            let mut all: Vec<(PaletteItem, u32)> = recents.into_iter().map(|r| (r, 1)).collect();
            // Adiciona páginas que não estão nos recentes
            let recent_ids: std::collections::HashSet<String> =
                all.iter().map(|(item, _)| item.id.clone()).collect();
            for (item, score) in filt {
                if !recent_ids.contains(&item.id) {
                    all.push((item, score));
                }
            }
            all.truncate(MAX_VISIBLE);
            all
        } else {
            let mut all = filt;
            all.extend(achados.get().into_iter().map(|item| (item, 0)));
            all
        }
    });

    // Animação de entrada/saída
    Effect::new(move |_| {
        if open.get() {
            opacity_val.set(1.0);
            // Recarrega histórico e agentes (erro de rede mantém a lista anterior)
            history.set(load_history());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(list) = fetch_palette_agents().await {
                    agents.set(list);
                }
            });
            query.set(String::new());
            selected_idx.set(0);
        } else {
            opacity_val.set(0.0);
        }
    });

    // Focus no input quando abre
    Effect::new(move |_| {
        if open.get() {
            // Pequeno delay para garantir que o DOM existe
            let input = input_ref.get();
            if let Some(el) = input {
                let _ = el.focus();
            }
        }
    });

    // Reset selection quando resultados mudam
    Effect::new(move |_| {
        let _ = combined.get();
        selected_idx.set(0);
    });

    let execute_item = move |item: &PaletteItem| {
        // Trecho de conversa não fica guardado no navegador.
        if item.category != Category::Mensagem {
            add_to_history(item);
        }
        if let Some(tab) = item.tab {
            set_active_tab.set(tab);
        }
        if let Some(cmd) = &item.command {
            run_command(cmd, &env.get_value(), set_active_tab);
        }
        open.set(false);
        query.set(String::new());
    };

    let item_count = Memo::new(move |_| combined.get().len());

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| match ev.key().as_str() {
        "Escape" => {
            ev.prevent_default();
            open.set(false);
        }
        // F56.17: ↓ ↑ dão a volta; Home/End vão às pontas (o mesmo padrão de toda lista).
        t @ ("ArrowDown" | "ArrowUp" | "Home" | "End") => {
            if let Some(n) = crate::teclado::proximo(
                t,
                crate::teclado::Eixo::Vertical,
                selected_idx.get(),
                item_count.get(),
            ) {
                ev.prevent_default();
                selected_idx.set(n);
            }
        }
        "Enter" => {
            ev.prevent_default();
            let idx = selected_idx.get();
            let items = combined.get();
            if let Some((item, _)) = items.get(idx) {
                execute_item(item);
            }
        }
        _ => {}
    };

    // Debounce 50ms: cancela timeout anterior e agenda novo a cada keystroke.
    let debounce_handle: StoredValue<Option<i32>> = StoredValue::new(None);

    let on_input = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        // Cancela debounce anterior
        if let Some(handle) = debounce_handle.get_value() {
            if let Some(window) = web_sys::window() {
                window.clear_timeout_with_handle(handle);
            }
        }
        // Agenda novo debounce de 50ms
        let q = query;
        let v = value.clone();
        let cb = Closure::wrap(Box::new(move || {
            q.set(v.clone());
        }) as Box<dyn FnMut()>);
        if let Some(window) = web_sys::window() {
            if let Ok(handle) = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                50,
            ) {
                debounce_handle.set_value(Some(handle));
            }
        }
        cb.forget();
    };

    // Agrupamento dos resultados por categoria
    let grouped = Memo::new(move |_| {
        let items = combined.get();
        let mut groups: Vec<(Category, Vec<(PaletteItem, u32)>)> = Vec::new();
        let mut current_cat: Option<Category> = None;

        for (item, score) in items {
            let cat = item.category;
            if current_cat != Some(cat) {
                groups.push((cat, Vec::new()));
                current_cat = Some(cat);
            }
            if let Some(last) = groups.last_mut() {
                last.1.push((item, score));
            }
        }
        groups
    });

    // Flat index mapping: dado um flat index, retorna (group_idx, item_in_group_idx)
    let _flat_to_grouped = move |flat_idx: usize| -> Option<(usize, usize)> {
        let groups = grouped.get();
        let mut offset = 0;
        for (gi, (_, items)) in groups.iter().enumerate() {
            if flat_idx < offset + items.len() {
                return Some((gi, flat_idx - offset));
            }
            offset += items.len();
        }
        None
    };

    // Track flat index for highlight
    let is_selected = move |flat_idx: usize| -> bool { selected_idx.get() == flat_idx };

    view! {
        <Show when=move || { open.get() || opacity_val.get() > 0.01 }>
            <div
                class="cmd-palette-backdrop"
                style:opacity=move || format!("{:.3}", opacity_val.get())
                style:pointer-events=move || if open.get() { "auto" } else { "none" }
                on:click=move |_| open.set(false)
            >
                <div
                    class="cmd-palette-overlay"
                    role="dialog"
                    aria-modal="true"
                    aria-label={crate::t!("Paleta de comandos", "Command Palette")}
                    style:transform=move || format!("scale({:.4})", scale_val.get())
                    style:opacity=move || format!("{:.3}", opacity_val.get())
                    on:click=|ev| ev.stop_propagation()
                >
                    <div class="cmd-palette-input-wrap">
                        <span class="cmd-palette-icon">"⌘"</span>
                        <input
                            node_ref=input_ref
                            type="search"
                            class="cmd-palette-input"
                            role="combobox"
                            aria-expanded="true"
                            aria-controls="cmd-palette-lista"
                            aria-autocomplete="list"
                            aria-label={crate::t!("Buscar na paleta", "Search the palette")}
                            aria-activedescendant=move || (item_count.get() > 0).then(|| format!("cmd-op-{}", selected_idx.get()))
                            placeholder={crate::t!("Buscar telas, agentes, comandos...", "Search screens, agents, commands...")}
                            prop:value=move || query.get()
                            on:input=on_input
                            on:keydown=on_keydown
                            autocomplete="off"
                        />
                        <kbd class="cmd-palette-kbd">"ESC"</kbd>
                    </div>

                    <div class="cmd-palette-results" id="cmd-palette-lista" role="listbox" aria-label={crate::t!("Resultados", "Results")}>
                        {move || {
                            let groups = grouped.get();
                            if groups.is_empty() {
                                view! {
                                    <div class="cmd-palette-empty">
                                        <p>{crate::t!("Nenhum resultado encontrado", "No results found")}</p>
                                        <span class="cmd-palette-hint">{crate::t!("Tente: agentes, tarefas, dag...", "Try: agents, tasks, dag...")}</span>
                                    </div>
                                }.into_any()
                            } else {
                                let mut flat_idx = 0usize;
                                groups
                                    .into_iter()
                                    .map(|(cat, items)| {
                                        let rotulo = cat.label();
                                        let header = view! {
                                            <div class="cmd-palette-group-header" aria-hidden="true">{rotulo}</div>
                                        };
                                        let list: Vec<_> = items
                                            .into_iter()
                                            .map(|(item, _score)| {
                                                let idx = flat_idx;
                                                flat_idx += 1;
                                                let _sel = is_selected(idx);
                                                let icon = match item.category {
                                                    Category::Recent => "clock-counter-clockwise",
                                                    Category::Page => "file-text",
                                                    Category::Agent => "robot",
                                                    Category::Command => "lightning",
                                                    Category::Mensagem => "chat-text",
                                                };
                                                view! {
                                                    <button
                                                        class=move || {
                                                            if is_selected(idx) {
                                                                "cmd-palette-item selected"
                                                            } else {
                                                                "cmd-palette-item"
                                                            }
                                                        }
                                                        on:click=move |_| execute_item(&item)
                                                        on:mouseenter=move |_| selected_idx.set(idx)
                                                        role="option"
                                                        id=format!("cmd-op-{idx}")
                                                        tabindex="-1"
                                                        aria-selected=move || is_selected(idx).to_string()
                                                    >
                                                        <span class="cmd-palette-item-icon"><i class=format!("ph ph-{}", icon) aria-hidden="true"></i></span>
                                                        <span class="cmd-palette-item-label">{item.label.clone()}</span>
                                                        {match item.category {
                                                            Category::Page | Category::Agent | Category::Mensagem => view! {
                                                                <kbd class="cmd-palette-item-hint">"↵"</kbd>
                                                            }.into_any(),
                                                            Category::Command => view! {
                                                                <kbd class="cmd-palette-item-hint">"⌘"</kbd>
                                                            }.into_any(),
                                                            Category::Recent => view! {
                                                                <span class="cmd-palette-item-hint">{crate::t!("recente", "recent")}</span>
                                                            }.into_any(),
                                                        }}
                                                    </button>
                                                }
                                            })
                                            .collect::<Vec<_>>();
                                        view! {
                                            <div class="cmd-palette-group" role="group" aria-label=rotulo>
                                                {header}
                                                {list}
                                            </div>
                                        }
                                    })
                                    .collect_view()
                                    .into_any()
                            }
                        }}
                    </div>

                    <div class="cmd-palette-footer">
                        <span class="cmd-palette-footer-hint">
                            {crate::t!("↑↓ navegar · ↵ selecionar · esc fechar", "↑↓ navigate · ↵ select · esc close")}
                        </span>
                    </div>
                </div>
            </div>
        </Show>
    }
}

// ─── Testes ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_exact_match_scores_highest() {
        let s1 = fuzzy_score("agentes", "Agentes");
        let s2 = fuzzy_score("ag", "Agentes");
        assert!(s1 > s2, "exact match deve ter score maior: {s1} vs {s2}");
    }

    #[test]
    fn fuzzy_partial_match_works() {
        let s = fuzzy_score("ag", "Agentes");
        assert!(s > 0, "partial match 'ag' em 'Agentes' deve pontuar");
    }

    #[test]
    fn achado_abre_a_conversa_na_mensagem() {
        let achado = |v: serde_json::Value| item_do_achado(serde_json::from_value(v).unwrap());
        let item = achado(serde_json::json!({
            "projeto": "site", "titulo": "site", "conversa": 3, "thread": null,
            "mensagem": "12", "em": "2026-01-02T03:04:05Z", "trecho": "a reunião"
        }));
        assert_eq!(item.command.as_deref(), Some("abrir:projeto:site/3/12"));
        assert_eq!(item.label, "site · 02/01/2026: a reunião");
        let item = achado(serde_json::json!({
            "projeto": null, "titulo": "compras", "conversa": null, "thread": "t-1",
            "mensagem": "m", "em": "2026-01-02T03:04:05Z", "trecho": "x"
        }));
        assert_eq!(
            item.command.as_deref(),
            Some("abrir:sessao:t-1/1767323045000")
        );
    }

    #[test]
    fn fuzzy_no_match_returns_zero() {
        let s = fuzzy_score("xyz", "Agentes");
        assert_eq!(s, 0, "'xyz' não deve match 'Agentes'");
    }

    #[test]
    fn fuzzy_empty_query_matches_all() {
        let s = fuzzy_score("", "Qualquer coisa");
        assert!(s > 0, "empty query deve match tudo");
    }

    #[test]
    fn fuzzy_consecutive_bonus() {
        let consecutive = fuzzy_score("age", "Agentes");
        let scattered = fuzzy_score("aes", "Agentes");
        assert!(
            consecutive > scattered,
            "chars consecutivos devem pontuar mais: {consecutive} vs {scattered}"
        );
    }

    #[test]
    fn search_sorts_by_score() {
        let items = vec![
            PaletteItem {
                id: "1".into(),
                label: "Agentes".into(),
                category: Category::Page,
                tab: None,
                command: None,
            },
            PaletteItem {
                id: "2".into(),
                label: "Analytics".into(),
                category: Category::Page,
                tab: None,
                command: None,
            },
            PaletteItem {
                id: "3".into(),
                label: "Sentinela".into(),
                category: Category::Page,
                tab: None,
                command: None,
            },
        ];
        let results = search_items(&items, "agen");
        assert!(!results.is_empty());
        // "Agentes" deve vir antes de "Analytics" para query "agen"
        assert_eq!(results[0].0.label, "Agentes");
    }

    #[test]
    fn search_limits_to_max_visible() {
        let items: Vec<PaletteItem> = (0..50)
            .map(|i| PaletteItem {
                id: format!("item-{i}"),
                label: format!("Item {i}"),
                category: Category::Page,
                tab: None,
                command: None,
            })
            .collect();
        let results = search_items(&items, "item");
        assert!(results.len() <= MAX_VISIBLE);
    }

    #[test]
    fn build_static_index_has_pages_and_commands() {
        let paginas = |avancado| {
            build_static_index(avancado)
                .iter()
                .filter(|i| i.category == Category::Page)
                .count()
        };
        let cmds = build_static_index(true)
            .iter()
            .filter(|i| i.category == Category::Command)
            .count();
        assert_eq!(paginas(true), Tab::ALL.len());
        let experimentais = Tab::ALL.iter().filter(|t| t.experimental()).count();
        assert!(experimentais > 0);
        assert_eq!(paginas(false), Tab::ALL.len() - experimentais);
        assert!(cmds >= 5, "deve ter pelo menos 5 comandos estáticos");
    }

    #[test]
    fn todo_comando_do_indice_tem_acao_real() {
        // Comandos sem ação em run_command não podem existir no índice.
        let conhecidos = [
            "cmd-toggle-theme",
            "cmd-refresh",
            "cmd-clear-notifications",
            "cmd-open-settings",
            "cmd-approve-all",
        ];
        for item in build_static_index(true)
            .into_iter()
            .filter(|i| i.category == Category::Command)
        {
            let cmd = item.command.expect("comando tem identificador");
            assert!(conhecidos.contains(&cmd.as_str()), "sem ação para {cmd}");
        }
    }

    #[test]
    fn agentes_viram_itens_que_levam_a_aba_agentes() {
        let itens = agent_items(vec![
            PaletteAgent {
                id: "a1".into(),
                name: "Backend Engineer".into(),
            },
            PaletteAgent {
                id: "a2".into(),
                name: "Chief of Staff".into(),
            },
        ]);
        assert_eq!(itens.len(), 2);
        assert!(itens.iter().all(|i| i.category == Category::Agent));
        assert!(itens.iter().all(|i| i.tab == Some(Tab::Agents)));
        assert_eq!(itens[0].id, "agent-a1");
        let achados = search_items(&itens, "chief");
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].0.label, "Chief of Staff");
    }
}
