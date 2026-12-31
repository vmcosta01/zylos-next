//! Zylos Cockpit — Root App Component
//!
//! Top-level Leptos component rendered into #app.
//! Implements Dashboard with tabs (Agents, Tasks, Memory, Skills, Logs),
//! theme toggle, i18n, and all 6 mandatory states per APP_FLOW.md and DESIGN_SYSTEM.md.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

use crate::components::linha_do_tempo::PainelExecucoes;
use crate::components::projetos_panel::PainelProjetos;
use crate::components::{
    provide_chat, provide_theme, provide_toast_store, ActivityPanel, AgentsPanel, ChatPanel,
    CollapsibleSidebar, CommandPalette, ExtraHost, GatewayStatus, HitlApprovalPanel, InboxPanel,
    SpaceScopedHost, ToastContainer, TranslucentHeader,
};
use crate::i18n::{provide_i18n, use_i18n, Locale};
use crate::streaming::{provide_stream, LiveEventFeed, StreamConfig};

/// Health response from backend /health endpoint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub active_streams: usize,
    pub version: String,
}

/// Dashboard state machine (APP_FLOW.md mandatory states)
#[derive(Debug, Clone, PartialEq)]
#[allow(
    dead_code,
    reason = "estados do APP_FLOW.md; nem todos são exibidos hoje, mas todos são contrato"
)]
pub enum DashboardState {
    Loading,
    Empty,
    Success(HealthResponse),
    Error(String),
    Disabled(String),
}

pub use crate::tabs::Tab;

/// Remove o splash estático do `index.html`, se ainda estiver na página.
fn remove_splash() {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("app-splash"))
    {
        el.remove();
    }
}

/// Root application component
#[component]
pub fn App() -> impl IntoView {
    // O app montou: o splash estático (LCP provisório) sai do DOM.
    Effect::new(move |_| remove_splash());

    // Initialize global contexts
    let _theme_ctx = provide_theme();
    let _toast_ctx = provide_toast_store();
    let _i18n_ctx = provide_i18n(Locale::salvo());
    let stream_ctx = provide_stream(StreamConfig::default());
    stream_ctx.connect(); // abre o SSE em /api/v1/events
    #[cfg(target_arch = "wasm32")]
    zylos_cockpit::presenca::ligar(); // F56.10: segura o Telegram enquanto há gente aqui
    #[cfg(target_arch = "wasm32")]
    zylos_cockpit::anotar::ligar(); // F89.12: manda o que foi anotado sem conexão
    let _spaces_ctx = crate::spaces::provide_spaces();
    let chat_ctx = provide_chat();
    let _assistente = crate::components::assistente_inicial::provide_assistente();

    let (state, set_state) = signal(DashboardState::Loading);
    // O Chat é a casa do app (DESIGN_SYSTEM v2.1 §5.1); a visão geral dos agentes é uma vista.
    let (active_tab, set_active_tab) = signal(Tab::Chat);
    // Só muda quando a tela muda: escolher a tela que já está aberta não pode remontar o painel
    // (o chat perdia os sinais no meio da troca de agente e a página travava).
    let aba = Memo::new(move |_| active_tab.get());
    let palette_open = RwSignal::new(false);
    let atalhos_open = RwSignal::new(false);
    // Celular: a lateral é um popover do navegador, que o botão "Menu" da barra de baixo abre
    // (`popovertarget`). Escolher uma tela o fecha.
    let lateral = NodeRef::<leptos::html::Aside>::new();
    Effect::new(move |_| {
        active_tab.track();
        if let Some(l) = lateral.get() {
            // Falha só em navegador sem popover, onde não há o que fechar.
            let _ = l.hide_popover();
        }
    });

    // Derive gateway status from stream connection state
    let gateway_status = Signal::derive(move || match &*state.read() {
        DashboardState::Success(_) => GatewayStatus::Healthy,
        DashboardState::Error(_) => GatewayStatus::Disconnected,
        DashboardState::Loading => GatewayStatus::Degraded,
        _ => GatewayStatus::Disconnected,
    });

    // Derive version string
    let version = Signal::derive(move || match &*state.read() {
        DashboardState::Success(h) => format!("v{}", h.version),
        _ => "v0.1.0".to_string(),
    });

    // Atalhos por contexto (F62.5): os de fábrica e, por cima, os salvos pela pessoa.
    let atalhos_fabrica = crate::atalhos::de_fabrica();
    let atalhos_pessoa = crate::atalhos::salvos();
    let _shortcuts = window_event_listener(leptos::ev::keydown, move |ev| {
        use crate::tabs::Shortcut;
        let tecla = crate::atalhos::Tecla::do_evento(
            ev.ctrl_key() || ev.meta_key(),
            ev.alt_key(),
            ev.shift_key(),
            &ev.key(),
        );
        let pilha = crate::atalhos::pilha(focus_in_editable());
        let Some(sc) = crate::atalhos::resolver(pilha, &tecla, &atalhos_pessoa, &atalhos_fabrica)
        else {
            return;
        };
        // No navegador, Ctrl+N e F5 continuam com o navegador.
        let so_desktop = matches!(sc, Shortcut::NovaConversa | Shortcut::Recarregar);
        if so_desktop && !crate::nativo::no_desktop() {
            return;
        }
        ev.prevent_default();
        match sc {
            Shortcut::OpenPalette => palette_open.set(true),
            Shortcut::SwitchTab(i) => set_active_tab.set(Tab::ALL[i]),
            Shortcut::Aprovacoes => set_active_tab.set(Tab::HitlApproval),
            Shortcut::Preferencias => set_active_tab.set(Tab::Preferencias),
            Shortcut::Atalhos => atalhos_open.update(|a| *a = !*a),
            Shortcut::NovaConversa => {
                set_active_tab.set(Tab::Chat);
                focar_campo_do_chat();
            }
            Shortcut::Recarregar => {
                if let Some(w) = web_sys::window() {
                    let _ = w.location().reload();
                }
            }
        }
    });

    // Painéis (inclusive os do módulo `extras`) pedem para abrir outra tela por evento da janela.
    let _pedidos = window_event_listener_untyped(crate::nativo::EVENTO_ABRIR, move |ev| {
        use wasm_bindgen::JsCast;
        let Some(texto) = ev
            .dyn_ref::<web_sys::CustomEvent>()
            .and_then(|c| c.detail().as_string())
        else {
            return;
        };
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&texto) {
            let destino = v["destino"].as_str().unwrap_or_default().to_string();
            let id = v["execucao_id"].as_str().unwrap_or_default().to_string();
            if !destino.is_empty() {
                crate::nativo::pedido_abrir().set(Some((destino, id)));
            }
        }
    });

    // Desktop: notificação, menu da bandeja ou link `zylos://` abre a tela certa.
    Effect::new(move |_| {
        let pedido = crate::nativo::pedido_abrir();
        let Some((destino, id)) = pedido.get() else {
            return;
        };
        match destino.as_str() {
            "aprovacoes" => {
                set_active_tab.set(Tab::HitlApproval);
                pedido.set(None);
            }
            "chat" => {
                // Só um bot que existe; senão o chat abre sem escolher nenhum.
                if let Some(c) = crate::components::chat_panel::use_chat() {
                    if c.bots.get_untracked().iter().any(|b| b.name == id) {
                        c.selected_bot.set(Some(id));
                    }
                }
                set_active_tab.set(Tab::Chat);
                pedido.set(None);
            }
            // F37.21: a sessão vai para o topo e o chat abre no bot dela.
            "sessao" => {
                pedido.set(None);
                set_active_tab.set(Tab::Chat);
                let chat = crate::components::chat_panel::use_chat();
                // 79.9: `<sessão>/<milissegundos>` abre a sessão já naquela mensagem.
                let (id, mensagem) = match id.split_once('/') {
                    Some((sessao, ms)) => (sessao.to_string(), ms.parse().ok()),
                    None => (id, None),
                };
                if let Some(c) = chat {
                    c.ir_para.set(mensagem);
                }
                spawn_local(async move {
                    match crate::chat_store::abrir_sessao(&id).await {
                        Ok(Some(t)) if !t.bot_id.is_empty() => {
                            if let Some(c) = chat {
                                // Recarrega mesmo se o bot já estava escolhido.
                                c.selected_bot.set(None);
                                c.selected_bot.set(Some(t.bot_id));
                            }
                        }
                        Ok(_) => {
                            let _ = crate::ui_error::report("sessão", "sessão não encontrada");
                        }
                        Err(e) => {
                            let _ = crate::ui_error::report("sessão", &e);
                        }
                    }
                });
            }
            "instalar-persona" => {
                set_active_tab.set(Tab::Personalities);
                pedido.set(None);
            }
            // Menu da aplicação do macOS (19.B11): os mesmos atalhos do teclado.
            "preferencias" => {
                set_active_tab.set(Tab::Preferencias);
                pedido.set(None);
            }
            // Um painel pediu para abrir o chat com um texto pronto (ex.: "Testar no chat").
            "chat-texto" => {
                pedido.set(None);
                set_active_tab.set(Tab::Chat);
                preencher_campo_do_chat(id);
            }
            // Sem id, o pedido veio de fora do chat (barra lateral, Ctrl+N): ele cria a conversa.
            // `foco` é o próprio chat, que já a criou.
            "nova-conversa" => {
                pedido.set(None);
                if id.is_empty() {
                    if let Some(c) = crate::components::chat_panel::use_chat() {
                        c.pediu_nova.set(true);
                    }
                }
                set_active_tab.set(Tab::Chat);
                focar_campo_do_chat();
            }
            "paleta" => {
                pedido.set(None);
                palette_open.set(true);
            }
            "atalhos" => {
                pedido.set(None);
                atalhos_open.set(true);
            }
            // Comando com barra no chat (ex.: /projetos): a chave da aba vem no id.
            "tela" => {
                pedido.set(None);
                if let Some(tab) = Tab::por_chave(&id) {
                    set_active_tab.set(tab);
                }
            }
            "recarregar" => {
                pedido.set(None);
                if let Some(w) = web_sys::window() {
                    let _ = w.location().reload();
                }
            }
            // Os painéis consomem o pedido e mostram o item.
            "fluxo" => set_active_tab.set(Tab::Fluxos),
            "projeto" => set_active_tab.set(Tab::Empresas),
            _ => set_active_tab.set(Tab::Execucoes),
        }
    });

    if crate::nativo::no_celular() {
        crate::nativo::ouvir_celular();
    }

    // Fetch health on mount
    Effect::new(move |_| {
        zylos_cockpit::contrato::carregar();
        spawn_local(async move {
            match fetch_health().await {
                Ok(health) => set_state.set(DashboardState::Success(health)),
                Err(e) => set_state.set(DashboardState::Error(e)),
            }
        });
    });

    view! {
        <a href="#main-content" class="skip-link">{crate::t!("Pular para o conteúdo", "Skip to content")}</a>
        <div class="shell-layout">
            <TranslucentHeader
                version=version
                gateway_status=gateway_status
                active_tab=active_tab
                set_active_tab=set_active_tab
                open_palette=palette_open.write_only()
            />

            <div class="shell-body">
                <aside id="lateral" class="shell-sidebar-wrapper" popover="auto" node_ref=lateral>
                    <CollapsibleSidebar active_tab=active_tab set_active_tab=set_active_tab />
                </aside>

                <main id="main-content" class="shell-main" role="main" tabindex="0">
                    <crate::components::protocolos_aviso::HospedeDoAviso active_tab=active_tab />
                    {move || match &*state.read() {
                        DashboardState::Loading => view! {
                            <div class="skeleton-grid">
                                <div class="skeleton-card pulse"></div>
                                <div class="skeleton-card pulse"></div>
                                <div class="skeleton-card pulse"></div>
                            </div>
                        }.into_any(),
                        DashboardState::Empty => view! {
                            <div class="empty-state">
                                <p><EmptyAgentsText /></p>
                                <button class="cta-primary"><EmptyCtaText /></button>
                            </div>
                        }.into_any(),
                        DashboardState::Success(health) => {
                            let tab = aba.get();
                            view! {
                                <div class="dashboard-content">
                                    // Saúde do gateway só na visão geral; Chat, Inbox e Activity ficam limpos.
                                    {(tab == Tab::Agents).then(|| view! {
                                        <div class="metrics-bar">
                                            <div class="metric-card">
                                                <span class="metric-label"><HealthStatusLabel /></span>
                                                <span class="metric-value success">{health.status.clone()}</span>
                                            </div>
                                            <div class="metric-card">
                                                <span class="metric-label"><HealthStreamsLabel /></span>
                                                <span class="metric-value">{health.active_streams.to_string()}</span>
                                            </div>
                                            <div class="metric-card">
                                                <span class="metric-label"><HealthVersionLabel /></span>
                                                <span class="metric-value">{health.version.clone()}</span>
                                            </div>
                                        </div>
                                    })}
                                    <TabContent tab=tab />
                                </div>
                            }.into_any()
                        }
                        DashboardState::Error(msg) => {
                            let err_msg = msg.clone();
                            view! {
                                <div class="error-banner" role="alert">
                                    <p>{crate::tf!("Conexão perdida: {}", "Connection lost: {}", crate::ui_error::report("health", &err_msg))}</p>
                                    <button class="cta-retry" on:click=move |_| {
                                        spawn_local(async move {
                                            match fetch_health().await {
                                                Ok(h) => set_state.set(DashboardState::Success(h)),
                                                Err(e) => set_state.set(DashboardState::Error(e)),
                                            }
                                        });
                                    }><ErrorRetryText /></button>
                                </div>
                            }.into_any()
                        }
                        DashboardState::Disabled(reason) => {
                            let r = reason.clone();
                            view! {
                                <div class="disabled-overlay">
                                    <p>{crate::tf!("Manutenção do sistema: {}", "System maintenance: {}", r)}</p>
                                </div>
                            }.into_any()
                        }
                    }}
                </main>
            </div>

            <CommandPalette open=palette_open set_active_tab=set_active_tab />
            <crate::components::PainelAtalhos open=atalhos_open />
            <crate::components::assistente_inicial::AssistenteInicial ao_terminar=Callback::new(move |fim: Option<(String, String)>| {
                set_active_tab.set(Tab::Chat);
                let Some((bot, pergunta)) = fim else { return };
                spawn_local(async move {
                    // O bot acabou de nascer: relê a lista antes de escolher.
                    if let Ok(l) = crate::components::chat_panel::fetch_bots().await {
                        chat_ctx.bots.set(l);
                    }
                    chat_ctx.selected_bot.set(Some(bot));
                    preencher_campo_do_chat(pergunta);
                });
            }) />
            <ToastContainer />
        </div>
    }
}

/// `true` se o foco está num campo editável (input/textarea/select/contenteditable).
fn focus_in_editable() -> bool {
    let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
    else {
        return false;
    };
    let tag = el.tag_name().to_ascii_lowercase();
    matches!(tag.as_str(), "input" | "textarea" | "select")
        || el
            .get_attribute("contenteditable")
            .is_some_and(|v| v != "false")
}

/// Translated health labels
#[component]
fn HealthStatusLabel() -> impl IntoView {
    let i18n = use_i18n();
    move || i18n.t("health.status")
}

#[component]
fn HealthStreamsLabel() -> impl IntoView {
    let i18n = use_i18n();
    move || i18n.t("health.streams")
}

#[component]
fn HealthVersionLabel() -> impl IntoView {
    let i18n = use_i18n();
    move || i18n.t("health.version")
}

#[component]
fn ErrorRetryText() -> impl IntoView {
    let i18n = use_i18n();
    move || i18n.t("error.retry")
}

#[component]
fn EmptyAgentsText() -> impl IntoView {
    let i18n = use_i18n();
    move || i18n.t("empty.agents")
}

#[component]
fn EmptyCtaText() -> impl IntoView {
    let i18n = use_i18n();
    move || i18n.t("empty.cta")
}

/// Tab content panel — renders content based on active tab
#[component]
fn TabContent(tab: Tab) -> impl IntoView {
    match tab {
        Tab::Agents => view! {
            <div class="tab-panel tab-panel-agents">
                <AgentsPanel />
            </div>
        }
        .into_any(),
        Tab::Tasks => view! { <ExtraHost tab=Tab::Tasks /> }.into_any(),
        Tab::PainelDia => view! { <ExtraHost tab=Tab::PainelDia /> }.into_any(),
        Tab::Memory => view! { <SpaceScopedHost tab=Tab::Memory /> }.into_any(),
        Tab::Goals => view! { <ExtraHost tab=Tab::Goals /> }.into_any(),
        Tab::Personalities => view! { <ExtraHost tab=Tab::Personalities /> }.into_any(),
        Tab::SwarmDag => view! { <ExtraHost tab=Tab::SwarmDag /> }.into_any(),
        Tab::Sentinel => view! { <ExtraHost tab=Tab::Sentinel /> }.into_any(),
        Tab::EvidenceLedger => view! { <ExtraHost tab=Tab::EvidenceLedger /> }.into_any(),
        Tab::HitlApproval => view! {
            <div class="tab-panel tab-panel-hitl">
                <HitlApprovalPanel />
            </div>
        }
        .into_any(),
        Tab::Skills => view! { <ExtraHost tab=Tab::Skills /> }.into_any(),
        Tab::Logs => view! {
            <div class="tab-panel tab-panel-logs">
                // Os logs do desktop ficam no módulo extras (limite de 1 MB do principal).
                // No navegador não há logs do desktop: nada é carregado.
                {crate::nativo::no_desktop().then(|| view! { <crate::components::extra_host::ExtraPorChave chave="logs-do-app" /> })}
                <LiveEventFeed />
            </div>
        }
        .into_any(),
        Tab::Soar => view! { <ExtraHost tab=Tab::Soar /> }.into_any(),
        Tab::Security => view! { <ExtraHost tab=Tab::Security /> }.into_any(),
        Tab::Awareness => view! { <ExtraHost tab=Tab::Awareness /> }.into_any(),
        Tab::SkillEvolution => view! { <ExtraHost tab=Tab::SkillEvolution /> }.into_any(),
        Tab::Evolucao => view! { <ExtraHost tab=Tab::Evolucao /> }.into_any(),
        Tab::EmployeeGovernance => view! { <ExtraHost tab=Tab::EmployeeGovernance /> }.into_any(),
        Tab::TaskTriage => view! { <ExtraHost tab=Tab::TaskTriage /> }.into_any(),
        Tab::Threads => view! { <SpaceScopedHost tab=Tab::Threads /> }.into_any(),
        Tab::Subagents => view! { <ExtraHost tab=Tab::Subagents /> }.into_any(),
        Tab::Files => view! { <ExtraHost tab=Tab::Files /> }.into_any(),
        Tab::Voice => view! { <ExtraHost tab=Tab::Voice /> }.into_any(),
        Tab::Reactions => view! { <ExtraHost tab=Tab::Reactions /> }.into_any(),
        Tab::Avatars => view! { <ExtraHost tab=Tab::Avatars /> }.into_any(),
        Tab::Skins => view! { <ExtraHost tab=Tab::Skins /> }.into_any(),
        Tab::Fleet => view! { <ExtraHost tab=Tab::Fleet /> }.into_any(),
        Tab::Federation => view! { <ExtraHost tab=Tab::Federation /> }.into_any(),
        Tab::Inbox => view! {
            <div class="tab-panel tab-panel-inbox">
                <InboxPanel />
            </div>
        }
        .into_any(),
        Tab::Activity => view! {
            <div class="tab-panel tab-panel-activity">
                <ActivityPanel />
            </div>
        }
        .into_any(),
        Tab::Execucoes => view! {
            <div class="tab-panel tab-panel-execucoes">
                <PainelExecucoes />
            </div>
        }
        .into_any(),
        Tab::Avaliacoes => view! { <ExtraHost tab=Tab::Avaliacoes /> }.into_any(),
        Tab::Peticoes => view! { <ExtraHost tab=Tab::Peticoes /> }.into_any(),
        Tab::Rastreios => view! { <ExtraHost tab=Tab::Rastreios /> }.into_any(),
        Tab::Fluxos => view! { <ExtraHost tab=Tab::Fluxos /> }.into_any(),
        Tab::Grafos => view! { <ExtraHost tab=Tab::Grafos /> }.into_any(),
        Tab::Empresas => {
            let (empresas_aberto, set_empresas_aberto) = signal(false);
            view! {
            <div class="tab-panel tab-panel-empresas">
                <PainelProjetos />
                // Fica no módulo extras (limite de 1 MB do principal); só carrega ao abrir.
                <details class="projetos-empresas" on:toggle=move |_| set_empresas_aberto.set(true)>
                    <summary>{crate::t!("Empresas: organograma, quadro e orçamento", "Companies: org chart, board and budget")}</summary>
                    {move || empresas_aberto.get().then(|| view! { <crate::components::extra_host::ExtraPorChave chave="empresas" /> })}
                </details>
            </div>
            }
            .into_any()
        }
        Tab::Preferencias => view! {
            <div class="tab-panel tab-panel-preferencias">
                <crate::components::preferencias::PainelPreferencias />
            </div>
        }
        .into_any(),
        Tab::Tokens => view! { <ExtraHost tab=Tab::Tokens /> }.into_any(),
        Tab::Caderno => view! { <ExtraHost tab=Tab::Caderno /> }.into_any(),
        Tab::Documentos => view! { <ExtraHost tab=Tab::Documentos /> }.into_any(),
        Tab::Chat => view! {
        <div class="tab-panel tab-panel-chat h-full">
        <ChatPanel />
        </div>
        }
        .into_any(),
        Tab::Channels => view! { <ExtraHost tab=Tab::Channels /> }.into_any(),
        // No próprio celular, a aba mostra o controle dele, não a lista de aparelhos do PC.
        Tab::PhoneRelay if crate::nativo::no_celular() => view! {
            <crate::components::extra_host::ExtraPorChave chave="celular-controle" />
        }
        .into_any(),
        Tab::PhoneRelay => view! { <ExtraHost tab=Tab::PhoneRelay /> }.into_any(),
        Tab::Integrations => view! { <ExtraHost tab=Tab::Integrations /> }.into_any(),
        Tab::SwarmTopology => view! { <ExtraHost tab=Tab::SwarmTopology /> }.into_any(),
        Tab::SkillEditor => view! { <ExtraHost tab=Tab::SkillEditor /> }.into_any(),
        Tab::Analytics => view! { <ExtraHost tab=Tab::Analytics /> }.into_any(),
        Tab::Collab => view! { <ExtraHost tab=Tab::Collab /> }.into_any(),
    }
}

async fn fetch_health() -> Result<HealthResponse, String> {
    crate::gateway_http::get_json("/api/v1/health").await
}

/// Põe o foco no campo de mensagem do chat assim que ele aparecer.
fn focar_campo_do_chat() {
    leptos::task::spawn_local(async {
        use wasm_bindgen::JsCast;
        for _ in 0..20 {
            gloo_timers::future::sleep(std::time::Duration::from_millis(50)).await;
            let campo = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.query_selector(".chat-textarea").ok().flatten())
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
            if let Some(c) = campo {
                let _ = c.focus();
                return;
            }
        }
    });
}

/// Põe `texto` no campo do chat (e avisa o Leptos com um `input`), com o foco nele.
fn preencher_campo_do_chat(texto: String) {
    leptos::task::spawn_local(async move {
        use wasm_bindgen::JsCast;
        for _ in 0..40 {
            gloo_timers::future::sleep(std::time::Duration::from_millis(50)).await;
            let campo = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.query_selector(".chat-textarea").ok().flatten())
                .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok());
            if let Some(c) = campo {
                c.set_value(&texto);
                if let Ok(ev) = web_sys::Event::new_with_event_init_dict("input", &{
                    let i = web_sys::EventInit::new();
                    i.set_bubbles(true);
                    i
                }) {
                    let _ = c.dispatch_event(&ev);
                }
                let _ = c.focus();
                return;
            }
        }
    });
}
