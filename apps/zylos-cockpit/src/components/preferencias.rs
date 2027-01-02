//! Preferências (F19.C2): aba do cockpit, `Ctrl+,` no desktop.
//!
//! Para todos: assistente inicial, aparência e idioma, provedores, busca e executores. Só no
//! desktop (comandos do Tauri): atalho da pergunta rápida, notificações, iniciar com o sistema,
//! chaves no cofre, pastas ligadas aos bots, gateway (o embutido, um já rodando ou um remoto)
//! e a pasta de dados. O Zylos não manda telemetria.

use super::janela::Janela;
use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};

use super::configuracao::{self, Escolha, ListaProvedores};
use crate::i18n::{use_i18n, Locale};
use crate::nativo::invocar;

/// Valida o texto do atalho antes de mandar ao desktop (o desktop confere de novo):
/// vazio desliga; senão teclas separadas por `+`, sem pedaço vazio, com uma tecla de verdade
/// no fim (não só modificadores).
pub fn atalho_parece_valido(t: &str) -> bool {
    let t = t.trim();
    if t.is_empty() {
        return true;
    }
    const MODS: [&str; 9] = [
        "ctrl",
        "control",
        "shift",
        "alt",
        "option",
        "cmd",
        "command",
        "super",
        "cmdorctrl",
    ];
    let partes: Vec<&str> = t.split('+').map(str::trim).collect();
    if partes.iter().any(|p| p.is_empty()) {
        return false;
    }
    let ultima = partes
        .last()
        .map(|p| p.to_ascii_lowercase())
        .unwrap_or_default();
    !MODS.contains(&ultima.as_str()) && ultima != "commandorcontrol"
}

/// Nome de chave aceito pelo cofre: começa com letra maiúscula, só A-Z, 0-9 e `_`.
pub fn nome_de_chave_ok(n: &str) -> bool {
    (1..=64).contains(&n.len())
        && n.starts_with(|c: char| c.is_ascii_uppercase())
        && n.chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

#[component]
pub fn PainelPreferencias() -> impl IntoView {
    let desktop = crate::nativo::no_desktop();
    let escolha = Escolha::nova();
    // O contexto é lido aqui: dentro do clique não há dono reativo para achá-lo.
    let assistente = super::assistente_inicial::use_assistente();
    view! {
        <div class="preferencias pagina" data-teste="preferencias">
            <header class="pagina-cabeca">
                <div>
                    <h1>{crate::t!("Preferências", "Preferences")}</h1>
                    <p>{crate::t!("Provedores, modelo padrão, busca, execução de código e aparência.", "Providers, default model, search, code execution and appearance.")}</p>
                </div>
            </header>
            <Secao titulo={crate::t!("Assistente inicial", "Setup wizard")}>
                <p>{crate::t!("Passa de novo por provedor, modelo, busca e primeiro bot.", "Goes through provider, model, search and first bot again.")}</p>
                <button class="btn btn-sm" data-teste="abrir-assistente" style="align-self:flex-start"
                    on:click=move |_| {
                        if let Some(a) = assistente { a.0.set(true) }
                    }>{crate::t!("Abrir o assistente", "Open the wizard")}</button>
            </Secao>
            <Secao titulo={crate::t!("Supervisão humana", "Human supervision")}><super::extra_host::ExtraPorChave chave="config-supervisao" /></Secao>
            <Secao titulo={crate::t!("Aparência e idioma", "Appearance and language")}><Aparencia /></Secao>
            <Secao titulo={crate::t!("Robôs e vozes dos bots", "Bots' robots and voices")}><super::extra_host::ExtraPorChave chave="config-robos" /></Secao>
            <Secao titulo={crate::t!("Provedores e chaves", "Providers and keys")}><ListaProvedores escolha=escolha /></Secao>
            <Secao titulo={crate::t!("Modelo padrão", "Default model")}><super::extra_host::ExtraPorChave chave="modelo-padrao" /></Secao>
            <Secao titulo={crate::t!("Busca na web", "Web search")}><super::extra_host::ExtraPorChave chave="config-busca" /></Secao>
            <Secao titulo={crate::t!("Execução de código", "Code execution")}><super::extra_host::ExtraPorChave chave="config-executores" /></Secao>
            <Secao titulo={crate::t!("Regras automáticas (ganchos)", "Automatic rules (hooks)")}><super::extra_host::ExtraPorChave chave="config-ganchos" /></Secao>
            <Secao titulo={crate::t!("Cópia de segurança e resumo da manhã", "Backup and morning summary")}><super::extra_host::ExtraPorChave chave="config-ajustes" /></Secao>
            <Secao titulo={crate::t!("O que vem desligado", "Off by default")}><super::extra_host::ExtraPorChave chave="config-recursos" /></Secao>
            <Secao titulo={crate::t!("Limites de uso", "Usage limits")}><super::extra_host::ExtraPorChave chave="config-cotas" /></Secao>
            <Secao titulo={crate::t!("Extensão do navegador", "Browser extension")}><super::extra_host::ExtraPorChave chave="config-extensao" /></Secao>
            <Secao titulo={crate::t!("Logins dos bots", "Bots' logins")}><super::extra_host::ExtraPorChave chave="config-logins" /></Secao>
            <Secao titulo={crate::t!("Gatilhos", "Triggers")}><super::extra_host::ExtraPorChave chave="config-gatilhos" /></Secao>
            <Secao titulo={crate::t!("Memória e velocidade", "Memory and speed")}><super::extra_host::ExtraPorChave chave="config-desempenho" /></Secao>
            <Secao titulo={crate::t!("Mods", "Mods")}><super::extra_host::ExtraPorChave chave="config-mods" /></Secao>
            {desktop.then(|| view! { <super::extra_host::ExtraPorChave chave="config-desktop" /> })}
            {desktop.then(|| view! {
                <Secao titulo={crate::t!("Celular", "Phone")}>
                    // No módulo extras, pelo limite de 1 MB do principal.
                    <super::extra_host::ExtraPorChave chave="config-celular" />
                    <super::extra_host::ExtraHost tab=crate::tabs::Tab::PhoneRelay />
                </Secao>
            })}
            <Secao titulo={crate::t!("Privacidade", "Privacy")}>
                <p>{crate::t!("O Zylos não envia telemetria. Os dados ficam neste computador (ou no seu gateway).", "Zylos sends no telemetry. The data stays on this computer (or on your gateway).")}</p>
            </Secao>
            <Secao titulo={crate::t!("Sobre", "About")}><super::extra_host::ExtraPorChave chave="config-sobre" /></Secao>
        </div>
    }
}

/// Versão do Zylos (a do gateway, que é a que importa) e o atalho do painel de atalhos.
/// Antes ficava no cabeçalho; no layout novo o cabeçalho só tem o status e o login.
#[component]
pub fn Sobre() -> impl IntoView {
    // None = ainda lendo; Some(None) = o gateway não respondeu.
    let versao = RwSignal::new(None::<Option<String>>);
    leptos::task::spawn_local(async move {
        let v = crate::gateway_http::get_json::<Value>("/api/v1/health")
            .await
            .ok()
            .and_then(|v| v["version"].as_str().map(str::to_string));
        versao.set(Some(v));
    });
    view! {
        <div class="lista-ajustes" data-teste="sobre">
            <div class="ajuste">
                <span>{crate::t!("Versão", "Version")}</span>
                <span data-teste="versao">{move || match versao.get() {
                    Some(Some(v)) => format!("v{v}"),
                    Some(None) => crate::t!("desconhecida", "unknown").to_string(),
                    None => "…".to_string(),
                }}</span>
            </div>
            <div class="ajuste">
                <span>{crate::t!("Como usar cada tela", "How to use each screen")}</span>
                <a class="btn btn-sm" data-teste="tutorial" href=crate::comandos::TUTORIAL
                    target="_blank" rel="noopener noreferrer">
                    {crate::t!("Abrir o tutorial", "Open the tutorial")}
                </a>
            </div>
            <div class="ajuste">
                <span>{crate::t!("Atalhos e comandos", "Shortcuts and commands")}</span>
                <button class="btn btn-sm" type="button"
                    on:click=|_| crate::nativo::pedir_abertura("atalhos", "")>
                    {crate::t!("Ver atalhos", "See shortcuts")}
                </button>
            </div>
        </div>
    }
}

#[component]
fn Secao(titulo: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="pref-secao">
            <h2>{titulo}</h2>
            <div class="pref-corpo">{children()}</div>
        </section>
    }
}

#[component]
fn Aparencia() -> impl IntoView {
    let i18n = use_i18n();
    let idioma = i18n.locale();
    let tema = super::theme_toggle::use_theme();
    let tema2 = tema.clone();
    view! {
        <div style="display:flex;gap:16px;align-items:center;flex-wrap:wrap">
            <label style="display:flex;gap:8px;align-items:center">
                {crate::t!("Idioma", "Language")}
                <select class="input" style="max-width:200px"
                    on:change=move |ev| i18n.set_locale(if event_target_value(&ev) == "en-US" { Locale::EnUs } else { Locale::PtBr })>
                    <option value="pt-BR" selected=move || idioma.get() == Locale::PtBr>"Português (Brasil)"</option>
                    <option value="en-US" selected=move || idioma.get() == Locale::EnUs>"English"</option>
                </select>
            </label>
            <button class="btn btn-sm" on:click=move |_| tema2.toggle()>
                {move || crate::tf!("Tema: {} (trocar)", "Theme: {} (change)", tema.theme().get().label())}
            </button>
        </div>
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
struct PastaLigada {
    bot: String,
    caminho: String,
    escrita: bool,
}

/// O modo "computador inteiro" e as pastas do computador de um bot (F88).
#[component]
fn AlcanceDoBot(
    bot: String,
    inteiros: RwSignal<Vec<String>>,
    pastas: RwSignal<Vec<PastaLigada>>,
    salvar: Callback<()>,
) -> impl IntoView {
    let bot = StoredValue::new(bot);
    let confirmando = RwSignal::new(false);
    let ligado = move || inteiros.with(|l| bot.with_value(|b| l.contains(b)));
    let desligar = move || {
        inteiros.update(|l| l.retain(|b| *b != bot.get_value()));
        salvar.run(());
    };
    let ligar = move |_| {
        confirmando.set(false);
        inteiros.update(|l| l.push(bot.get_value()));
        salvar.run(());
    };
    let liberar = move |_| {
        leptos::task::spawn_local(async move {
            let Ok(Some(caminho)) = invocar::<Option<String>>("escolher_pasta", json!({})).await
            else {
                return;
            };
            let nova = PastaLigada {
                bot: bot.get_value(),
                caminho,
                escrita: false,
            };
            let repetida = pastas.with_untracked(|l| {
                l.iter()
                    .any(|p| p.bot == nova.bot && p.caminho == nova.caminho)
            });
            if repetida {
                return;
            }
            pastas.update(|l| l.push(nova));
            salvar.run(());
        });
    };
    view! {
        <div style="display:flex;flex-direction:column;gap:4px;margin:0 0 8px 16px">
            <label style="display:flex;gap:8px;align-items:center">
                <input type="checkbox" data-teste=format!("inteiro-{}", bot.get_value())
                    prop:checked=ligado
                    on:change=move |ev| {
                        if event_target_checked(&ev) {
                            // Só liga depois do segundo botão.
                            event_target::<web_sys::HtmlInputElement>(&ev).set_checked(false);
                            confirmando.set(true);
                        } else {
                            desligar();
                        }
                    } />
                {crate::t!("Computador inteiro", "Whole computer")}
            </label>
            <small style="color:var(--ink-2)">
                {crate::t!("Pode usar qualquer programa e as pastas dos discos, menos senhas, bancos, terminais e pastas do Windows. O Esc para tudo, e apagar pede seu sim.", "Can use any program and the folders on the disks, except passwords, banks, terminals and Windows folders. Esc stops everything, and deleting asks for your yes.")}
            </small>
            {move || confirmando.get().then(|| view! {
                <div role="alert" style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                    <span>{crate::t!("As fotos da tela que o bot tira mostram ao modelo de IA o que estiver à vista, até nomes de pastas que ele não pode abrir. Ligar para este bot?", "The screenshots the bot takes show the AI model whatever is in view, even names of folders it cannot open. Turn it on for this bot?")}</span>
                    <button class="btn btn-sm" data-teste=format!("inteiro-ligar-{}", bot.get_value()) on:click=ligar>
                        {crate::t!("Ligar mesmo assim", "Turn on anyway")}
                    </button>
                    <button class="btn btn-sm" on:click=move |_| confirmando.set(false)>{crate::t!("Cancelar", "Cancel")}</button>
                </div>
            })}
            {move || pastas.get().into_iter().enumerate().filter(|(_, p)| p.bot == bot.get_value()).map(|(i, p)| view! {
                <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                    <code style="word-break:break-all">{p.caminho}</code>
                    <label style="display:flex;gap:4px;align-items:center">
                        <input type="checkbox" prop:checked=p.escrita
                            on:change=move |ev| {
                                let escrita = event_target_checked(&ev);
                                pastas.update(|l| {
                                    if let Some(p) = l.get_mut(i) {
                                        p.escrita = escrita;
                                    }
                                });
                                salvar.run(());
                            } />
                        {crate::t!("pode escrever", "can write")}
                    </label>
                    <button class="btn btn-sm" on:click=move |_| {
                        pastas.update(|l| {
                            l.remove(i);
                        });
                        salvar.run(());
                    }>{crate::t!("Tirar", "Remove")}</button>
                </div>
            }).collect_view()}
            <div>
                <button class="btn btn-sm" data-teste=format!("pasta-{}", bot.get_value()) on:click=liberar>
                    {crate::t!("Liberar pasta", "Allow folder")}
                </button>
            </div>
        </div>
    }
}

/// Controle do computador pelo agente (19.G): ligar, apps por bot e títulos bloqueados.
/// Ligar ou desligar reinicia o gateway; o resto vale na hora.
#[component]
fn ControleDoComputador(inicial: Signal<Value>) -> impl IntoView {
    let ligado = RwSignal::new(false);
    let apps = RwSignal::new(Vec::<(String, String)>::new());
    let bloqueados = RwSignal::new(String::new());
    let prazo_min = RwSignal::new(30u64);
    let imagens_dias = RwSignal::new("0".to_string());
    let imagens_escolhidas = RwSignal::new(false);
    let inteiros = RwSignal::new(Vec::<String>::new());
    let pastas = RwSignal::new(Vec::<PastaLigada>::new());
    let bots = RwSignal::new(Vec::<String>::new());
    let novo_bot = RwSignal::new(String::new());
    let msg = RwSignal::new(None::<(bool, String)>);
    let ocupado = RwSignal::new(false);
    let carregado = RwSignal::new(false);
    Effect::new(move |_| {
        let v = inicial.get();
        if v.is_null() || carregado.get_untracked() {
            return;
        }
        carregado.set(true);
        ligado.set(v["ligado"].as_bool().unwrap_or(false));
        let mut lista: Vec<(String, String)> = v["apps_por_bot"]
            .as_object()
            .map(|m| {
                m.iter()
                    .map(|(b, a)| {
                        let nomes: Vec<&str> = a
                            .as_array()
                            .map(|x| x.iter().filter_map(Value::as_str).collect())
                            .unwrap_or_default();
                        (b.clone(), nomes.join(", "))
                    })
                    .collect()
            })
            .unwrap_or_default();
        inteiros.set(serde_json::from_value(v["computador_inteiro"].clone()).unwrap_or_default());
        pastas.set(
            v["pastas_por_bot"]
                .as_object()
                .into_iter()
                .flatten()
                .flat_map(|(bot, l)| {
                    l.as_array().into_iter().flatten().map(|p| PastaLigada {
                        bot: bot.clone(),
                        caminho: p["caminho"].as_str().unwrap_or_default().to_string(),
                        escrita: p["escrita"].as_bool().unwrap_or(false),
                    })
                })
                .collect(),
        );
        // O bot que só tem pasta ou o modo inteiro também aparece.
        let bots_sem_apps = inteiros
            .get_untracked()
            .into_iter()
            .chain(pastas.get_untracked().into_iter().map(|p| p.bot));
        for b in bots_sem_apps {
            if !lista.iter().any(|(x, _)| *x == b) {
                lista.push((b, String::new()));
            }
        }
        lista.sort();
        apps.set(lista);
        prazo_min.set(v["prazo_min"].as_u64().unwrap_or(30));
        imagens_dias.set(match &v["guardar_imagens_dias"] {
            Value::Null => "sempre".to_string(),
            d => d.to_string(),
        });
        imagens_escolhidas.set(v["imagens_escolhidas"].as_bool().unwrap_or(false));
        let t: Vec<&str> = v["titulos_bloqueados"]
            .as_array()
            .map(|x| x.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        bloqueados.set(t.join(", "));
    });
    leptos::task::spawn_local(async move {
        if let Ok(l) = super::chat_panel::fetch_bots().await {
            let nomes: Vec<String> = l.into_iter().map(|b| b.name).collect();
            if let Some(p) = nomes.first() {
                novo_bot.set(p.clone());
            }
            bots.set(nomes);
        }
    });
    let salvar = move || {
        let por_bot: serde_json::Map<String, Value> = apps
            .get_untracked()
            .into_iter()
            .map(|(b, a)| (b, json!(configuracao::separar_lista(&a))))
            .collect();
        let mut pastas_por_bot = std::collections::BTreeMap::<String, Vec<Value>>::new();
        for p in pastas.get_untracked() {
            pastas_por_bot
                .entry(p.bot)
                .or_default()
                .push(json!({ "caminho": p.caminho, "escrita": p.escrita }));
        }
        let corpo = json!({ "controle": {
            "ligado": ligado.get_untracked(),
            "apps_por_bot": por_bot,
            "prazo_min": prazo_min.get_untracked(),
            // "sempre" não é número: vai como nulo.
            "guardar_imagens_dias": imagens_dias.get_untracked().parse::<u32>().ok(),
            "imagens_escolhidas": imagens_escolhidas.get_untracked(),
            "computador_inteiro": inteiros.get_untracked(),
            "pastas_por_bot": pastas_por_bot,
            "titulos_bloqueados": configuracao::separar_lista(&bloqueados.get_untracked()),
        }});
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match invocar::<()>("definir_controle_computador", corpo).await {
                Ok(()) => msg.set(Some((true, "salvo".into()))),
                Err(e) => msg.set(Some((false, e))),
            }
            ocupado.set(false);
        });
    };
    let adicionar = move |_| {
        let b = novo_bot.get_untracked();
        if b.is_empty() || apps.with_untracked(|l| l.iter().any(|(x, _)| *x == b)) {
            return;
        }
        apps.update(|l| l.push((b, String::new())));
    };
    view! {
        <p style="margin:4px 0 8px;color:var(--ink-2)">
            {crate::t!("Deixa um bot usar mouse, teclado e tela deste computador (ferramentas computador.*), só nos aplicativos e nas pastas liberados para ele. ", "Lets a bot use this computer's mouse, keyboard and screen (computador.* tools), only in the apps and folders allowed for it. ")}
            {crate::t!("Cada ferramenta pede sua aprovação na primeira vez em cada execução, uma barra vermelha fica à vista enquanto o agente controla e ", "Each tool asks for your approval the first time in each run, a red bar stays visible while the agent is in control and ")}
            <kbd>"Esc"</kbd>{crate::t!(" para tudo. Janelas de senha e banco nunca são tocadas.", " stops everything. Password and banking windows are never touched.")}
        </p>
        <label style="display:flex;gap:8px;align-items:center">
            <input type="checkbox" data-teste="controle-ligado" prop:checked=move || ligado.get()
                on:change=move |ev| { ligado.set(event_target_checked(&ev)); salvar(); } />
            {crate::t!("Ligar o controle do computador (reinicia o gateway)", "Turn on computer control (restarts the gateway)")}
        </label>
        <div style="display:flex;flex-direction:column;gap:6px;margin-top:8px">
            <For each=move || apps.get() key=|(b, _)| b.clone() let:item>
                {
                    let bot = item.0.clone();
                    let bot_tirar = bot.clone();
                    let bot_campo = bot.clone();
                    let do_bot = bot.clone();
                    view! {
                        <label style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                            <strong style="min-width:120px">{bot.clone()}</strong>
                            <input class="input" style="flex:1;min-width:220px" data-teste=format!("apps-{bot}")
                                placeholder={crate::t!("aplicativos: notepad, excel, firefox", "apps: notepad, excel, firefox")}
                                prop:value=item.1.clone()
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    apps.update(|l| if let Some(x) = l.iter_mut().find(|(b, _)| *b == bot_campo) { x.1 = v; });
                                    salvar();
                                } />
                            <button class="btn btn-sm" on:click=move |_| {
                                apps.update(|l| l.retain(|(b, _)| *b != bot_tirar));
                                inteiros.update(|l| l.retain(|b| *b != bot_tirar));
                                pastas.update(|l| l.retain(|p| p.bot != bot_tirar));
                                salvar();
                            }>{crate::t!("Tirar", "Remove")}</button>
                        </label>
                        <AlcanceDoBot bot=do_bot inteiros pastas salvar=Callback::new(move |()| salvar()) />
                    }
                }
            </For>
            <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                <select class="input" style="max-width:220px" data-teste="controle-bot"
                    prop:value=move || novo_bot.get() on:change=move |ev| novo_bot.set(event_target_value(&ev))>
                    {move || bots.get().into_iter().map(|b| view! { <option value=b.clone()>{b.clone()}</option> }).collect_view()}
                </select>
                <button class="btn btn-sm" data-teste="controle-adicionar" on:click=adicionar>{crate::t!("Liberar o computador para este bot", "Allow the computer for this bot")}</button>
            </div>
        </div>
        <label style="display:flex;flex-direction:column;gap:4px;margin-top:8px">
            {crate::t!("Títulos bloqueados (palavra inteira, sem diferença de maiúsculas e acentos)", "Blocked titles (whole word, ignoring case and accents)")}
            <textarea class="input" rows="3" data-teste="controle-bloqueados"
                prop:value=move || bloqueados.get()
                on:change=move |ev| { bloqueados.set(event_target_value(&ev)); salvar(); }></textarea>
        </label>
        <label style="display:flex;flex-direction:column;gap:4px;margin-top:8px">
            {crate::t!("Guardar as imagens de tela dos bots por", "Keep the bots' screenshots for")}
            <select class="input" style="max-width:260px" data-teste="controle-imagens"
                prop:value=move || imagens_dias.get()
                on:change=move |ev| { imagens_dias.set(event_target_value(&ev)); imagens_escolhidas.set(true); salvar(); }>
                <option value="0">{crate::t!("Só durante a tarefa", "Only during the task")}</option>
                <option value="1">{crate::t!("1 dia", "1 day")}</option>
                <option value="7">{crate::t!("7 dias", "7 days")}</option>
                <option value="30">{crate::t!("30 dias", "30 days")}</option>
                <option value="sempre">{crate::t!("Para sempre", "Forever")}</option>
            </select>
        </label>
        <small style="color:var(--ink-2)">{crate::t!("Vale para as imagens do computador, do navegador e do celular. Depois do prazo elas são apagadas sozinhas, e não há como trazer de volta. Mudar o prazo reinicia o gateway.", "Applies to images from the computer, browser and phone. After that they are deleted automatically and cannot be recovered. Changing it restarts the gateway.")}</small>
        {move || (!imagens_escolhidas.get()).then(|| view! {
            <div style="display:flex;flex-direction:column;gap:4px;align-items:flex-start">
                <small>{crate::t!("As imagens de antes desta versão continuam guardadas até você escolher.", "Images from before this version stay stored until you choose.")}</small>
                <button class="btn btn-sm" data-teste="controle-imagens-antigas"
                    on:click=move |_| { imagens_escolhidas.set(true); salvar(); }>{crate::t!("Apagar também as antigas", "Delete the old ones too")}</button>
            </div>
        })}
        {move || ocupado.get().then(|| view! { <small>{crate::t!(" salvando…", " saving…")}</small> })}
        {move || msg.get().map(|(ok, t)| view! {
            <p role="status" data-teste="msg-controle" style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</p>
        })}
    }
}

/// "Mover dados" (19.C2): escolhe a pasta nova, confirma e pede ao desktop para copiar,
/// conferir e reabrir. A pasta antiga é apagada na partida seguinte.
#[component]
fn MoverDados(pasta: Signal<String>) -> impl IntoView {
    let destino = RwSignal::new(None::<String>);
    let msg = RwSignal::new(None::<(bool, String)>);
    let movendo = RwSignal::new(false);
    let escolher = move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(Some(p)) = invocar::<Option<String>>("escolher_pasta_dados", json!({})).await
            {
                msg.set(None);
                destino.set(Some(p));
            }
        });
    };
    let mover = move |_| {
        let Some(d) = destino.get_untracked() else {
            return;
        };
        movendo.set(true);
        msg.set(Some((
            true,
            crate::t!(
                "copiando e conferindo; o Zylos reabre sozinho no fim",
                "copying and checking; Zylos reopens by itself at the end"
            )
            .into(),
        )));
        leptos::task::spawn_local(async move {
            // Dando certo, o app reabre e esta tela some; só volta aqui com erro.
            if let Err(e) = invocar::<()>("mover_dados", json!({ "destino": d })).await {
                movendo.set(false);
                msg.set(Some((false, e)));
            }
        });
    };
    view! {
        <p style="margin:8px 0 4px">{crate::t!("Os dados estão em ", "The data is in ")}<code data-teste="pasta-dados">{move || pasta.get()}</code></p>
        <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
            <button class="btn btn-sm" data-teste="escolher-pasta-dados" on:click=escolher
                disabled=move || movendo.get()>{crate::t!("Mover dados…", "Move data…")}</button>
            {move || destino.get().map(|d| view! {
                <span>{crate::t!("Para ", "To ")}<code data-teste="destino-dados">{d}</code></span>
                <button class="btn btn-sm btn-primary" data-teste="mover-dados" on:click=mover
                    disabled=move || movendo.get()>{crate::t!("Mover e reabrir", "Move and reopen")}</button>
                <button class="btn btn-sm" on:click=move |_| destino.set(None)
                    disabled=move || movendo.get()>{crate::t!("Cancelar", "Cancel")}</button>
            })}
        </div>
        <small style="color:var(--ink-2)">
            {crate::t!("A pasta nova precisa estar vazia (ou ainda não existir). O gateway para, tudo é copiado ", "The new folder must be empty (or not exist yet). The gateway stops, everything is copied ")}
            {crate::t!("e conferido, e o Zylos reabre usando a pasta nova; a antiga é apagada depois.", "and checked, and Zylos reopens using the new folder; the old one is deleted afterwards.")}
        </small>
        {move || msg.get().map(|(ok, t)| view! {
            <p role="status" data-teste="msg-mover" style=if ok { "color:var(--ink-2)" } else { "color:var(--err)" }>{t}</p>
        })}
    }
}

/// Seções que só existem no desktop. A configuração é lida como JSON e gravada inteira pelo
/// `salvar_config_desktop` (que mantém chaves, pastas e busca, que têm comandos próprios).
/// Montada pelo módulo `extras` (fora do principal pelo limite de 1 MB).
#[component]
pub fn PreferenciasDoDesktop() -> impl IntoView {
    let cfg = RwSignal::new(None::<Value>);
    let msg = RwSignal::new(None::<(bool, String)>);
    let inicio = RwSignal::new(false);

    let carregar = move || {
        leptos::task::spawn_local(async move {
            match invocar::<Value>("config_desktop", json!({})).await {
                Ok(c) => cfg.set(Some(c)),
                Err(e) => msg.set(Some((false, e))),
            }
            if let Ok(v) = invocar::<bool>("inicio_com_sistema", json!({})).await {
                inicio.set(v);
            }
        });
    };
    carregar();

    let salvar = move || {
        let Some(c) = cfg.get_untracked() else { return };
        leptos::task::spawn_local(async move {
            match invocar::<bool>("salvar_config_desktop", json!({ "nova": c })).await {
                Ok(true) => msg.set(Some((
                    true,
                    crate::t!(
                        "salvo; feche e abra o Zylos para trocar de gateway",
                        "saved; close and open Zylos to switch gateways"
                    )
                    .into(),
                ))),
                Ok(false) => msg.set(Some((true, "salvo".into()))),
                Err(e) => msg.set(Some((false, e))),
            }
        });
    };
    let campo = move |a: &'static str, b: Option<&'static str>| -> Value {
        cfg.with(|c| {
            let v = c
                .as_ref()
                .and_then(|c| c.get(a))
                .cloned()
                .unwrap_or(Value::Null);
            match b {
                Some(b) => v.get(b).cloned().unwrap_or(Value::Null),
                None => v,
            }
        })
    };
    let mudar = move |a: &'static str, b: Option<&'static str>, valor: Value| {
        cfg.update(|c| {
            if let Some(c) = c.as_mut() {
                match b {
                    Some(b) => c[a][b] = valor,
                    None => c[a] = valor,
                }
            }
        });
    };

    let atalho = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(a) = campo("atalho_pergunta", None).as_str() {
            if atalho.get_untracked().is_empty() {
                atalho.set(a.to_string());
            }
        }
    });
    let salvar_atalho = move |_| {
        let t = atalho.get_untracked();
        if !atalho_parece_valido(&t) {
            msg.set(Some((
                false,
                crate::tf!("atalho inválido: {t}", "invalid shortcut: {t}"),
            )));
            return;
        }
        mudar("atalho_pergunta", None, json!(t.trim()));
        salvar();
    };

    let caixa = move |rotulo: &'static str, k: &'static str| {
        view! {
            <label style="display:flex;gap:8px;align-items:center">
                <input type="checkbox" data-notif=k
                    prop:checked=move || campo("notificacoes", Some(k)).as_bool().unwrap_or(false)
                    on:change=move |ev| { mudar("notificacoes", Some(k), json!(event_target_checked(&ev))); salvar(); } />
                {rotulo}
            </label>
        }
    };

    let trocar_inicio = move |ev: leptos::ev::Event| {
        let ligar = event_target_checked(&ev);
        leptos::task::spawn_local(async move {
            match invocar::<bool>("definir_inicio_com_sistema", json!({ "ligar": ligar })).await {
                Ok(v) => inicio.set(v),
                Err(e) => msg.set(Some((false, e))),
            }
        });
    };

    let remoto_url = RwSignal::new(String::new());
    let remoto_token = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(u) = campo("gateway_remoto", Some("url")).as_str() {
            if remoto_url.get_untracked().is_empty() {
                remoto_url.set(u.to_string());
            }
        }
    });
    let salvar_gateway = move |_| {
        let u = remoto_url.get_untracked().trim().to_string();
        let t = remoto_token.get_untracked().trim().to_string();
        if u.is_empty() {
            mudar("gateway_remoto", None, Value::Null);
        } else {
            mudar(
                "gateway_remoto",
                None,
                json!({ "url": u, "token": (!t.is_empty()).then_some(t) }),
            );
        }
        remoto_token.set(String::new());
        salvar();
    };

    view! {
        <Secao titulo={crate::t!("Pergunta rápida", "Quick question")}>
            <label style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                {crate::t!("Atalho global", "Global shortcut")}
                <input class="input" data-teste="atalho" style="max-width:260px"
                    prop:value=move || atalho.get() on:input=move |ev| atalho.set(event_target_value(&ev)) />
                <button class="btn btn-sm" data-teste="salvar-atalho" on:click=salvar_atalho>{crate::t!("Salvar", "Save")}</button>
            </label>
            <small style="color:var(--ink-2)">{crate::t!("Exemplos: CmdOrCtrl+Shift+Space, Alt+Space. Vazio desliga.", "Examples: CmdOrCtrl+Shift+Space, Alt+Space. Empty turns it off.")}</small>
        </Secao>
        <Secao titulo={crate::t!("Notificações", "Notifications")}>
            {caixa(crate::t!("Aprovações pendentes", "Pending approvals"), "aprovacoes")}
            {caixa(crate::t!("Perguntas do agente", "Questions from the agent"), "perguntas")}
            {caixa(crate::t!("Execuções concluídas (com a janela fora de foco)", "Finished runs (when the window is not in focus)"), "concluidas")}
            {caixa(crate::t!("Falhas", "Failures"), "falhas")}
            {caixa(crate::t!("Não perturbe (nenhuma notificação)", "Do not disturb (no notifications)"), "nao_perturbe")}
        </Secao>
        <Secao titulo={crate::t!("Inicialização", "Startup")}>
            <label style="display:flex;gap:8px;align-items:center">
                <input type="checkbox" data-teste="inicio" prop:checked=move || inicio.get() on:change=trocar_inicio />
                {configuracao::rotulo_inicio()} {crate::t!(" (abre minimizado na bandeja)", " (opens minimized to the tray)")}
            </label>
            <label style="display:flex;gap:8px;align-items:center">
                <input type="checkbox"
                    prop:checked=move || campo("fechar_esconde", None).as_bool().unwrap_or(true)
                    on:change=move |ev| { mudar("fechar_esconde", None, json!(event_target_checked(&ev))); salvar(); } />
                {crate::t!("Fechar a janela deixa o Zylos na bandeja", "Closing the window keeps Zylos in the tray")}
            </label>
        </Secao>
        <Secao titulo={crate::t!("Chaves no cofre do sistema", "Keys in the system vault")}><ChavesNoCofre /></Secao>
        <Secao titulo={crate::t!("Pastas de trabalho dos bots", "Bot work folders")}><PastasLigadas /></Secao>
        <Secao titulo={crate::t!("Controle do computador", "Computer control")}>
            <ControleDoComputador inicial=Signal::derive(move || campo("controle_computador", None)) />
        </Secao>
        <Secao titulo={crate::t!("Gateway", "Gateway")}>
            <label style="display:flex;gap:8px;align-items:center">
                <input type="checkbox"
                    prop:checked=move || campo("usar_gateway_existente", None).as_bool().unwrap_or(true)
                    on:change=move |ev| { mudar("usar_gateway_existente", None, json!(event_target_checked(&ev))); salvar(); } />
                {crate::t!("Usar um gateway do Zylos que já esteja rodando neste computador", "Use a Zylos gateway already running on this computer")}
            </label>
            <label style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                {crate::t!("Gateway remoto", "Remote gateway")}
                <input class="input" data-teste="remoto-url" placeholder={crate::t!("https://gw.exemplo.com (vazio = o deste computador)", "https://gw.example.com (empty = this computer's)")}
                    style="min-width:280px;flex:1"
                    prop:value=move || remoto_url.get() on:input=move |ev| remoto_url.set(event_target_value(&ev)) />
            </label>
            <label style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                {crate::t!("Token", "Token")}
                <input class="input" type="password" autocomplete="off" style="min-width:220px;flex:1"
                    placeholder=move || if campo("tem_token_remoto", None).as_bool().unwrap_or(false) { {crate::t!("(guardado; deixe vazio para manter)", "(saved; leave empty to keep it)")} } else { {crate::t!("token pessoal (opcional)", "personal token (optional)")} }
                    prop:value=move || remoto_token.get() on:input=move |ev| remoto_token.set(event_target_value(&ev)) />
                <button class="btn btn-sm" on:click=salvar_gateway>{crate::t!("Salvar", "Save")}</button>
            </label>
        </Secao>
        <Secao titulo={crate::t!("Pasta de dados", "Data folder")}>
            <div style="display:flex;gap:8px;flex-wrap:wrap">
                <button class="btn btn-sm" on:click=move |_| leptos::task::spawn_local(async {
                    let _: Result<(), String> = invocar("abrir_pasta_dados", json!({})).await;
                })>{crate::t!("Abrir a pasta de dados", "Open the data folder")}</button>
                <button class="btn btn-sm" on:click=move |_| leptos::task::spawn_local(async {
                    let _: Result<(), String> = invocar("abrir_pasta_logs", json!({})).await;
                })>{crate::t!("Abrir os logs", "Open the logs")}</button>
            </div>
            <MoverDados pasta=Signal::derive(move || campo("pasta_dados", None).as_str().unwrap_or("").to_string()) />
        </Secao>
        <Secao titulo={crate::t!("Atualizações", "Updates")}>
            <label style="display:flex;gap:8px;align-items:center">
                <input type="checkbox" data-teste="procurar-atualizacoes"
                    prop:checked=move || campo("procurar_atualizacoes", None).as_bool().unwrap_or(true)
                    on:change=move |ev| { mudar("procurar_atualizacoes", None, json!(event_target_checked(&ev))); salvar(); } />
                {crate::t!("Procurar versões novas sozinho (ao abrir e a cada 6 horas)", "Check for new versions automatically (on open and every 6 hours)")}
            </label>
            <label style="display:flex;gap:8px;align-items:center">
                {crate::t!("Canal", "Channel")}
                <select class="input" data-teste="canal-atualizacao" style="max-width:260px"
                    prop:value=move || campo("canal_atualizacao", None).as_str().unwrap_or("estavel").to_string()
                    on:change=move |ev| { mudar("canal_atualizacao", None, json!(event_target_value(&ev))); salvar(); }>
                    <option value="estavel">{crate::t!("Estável", "Stable")}</option>
                    <option value="beta">{crate::t!("Beta (versões de teste)", "Beta (test versions)")}</option>
                </select>
            </label>
            <Atualizacoes />
        </Secao>
        <Secao titulo={crate::t!("Ajuda", "Help")}><GerarDiagnostico /></Secao>
        {move || msg.get().map(|(ok, t)| view! {
            <p role="status" data-teste="msg-prefs" style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</p>
        })}
    }
}

#[component]
fn ChavesNoCofre() -> impl IntoView {
    let nomes = RwSignal::new(Vec::<String>::new());
    let novo_nome = RwSignal::new(String::new());
    let novo_valor = RwSignal::new(String::new());
    let msg = RwSignal::new(None::<(bool, String)>);
    let ocupado = RwSignal::new(false);
    let ler = move || {
        leptos::task::spawn_local(async move {
            if let Ok(l) = invocar::<Vec<String>>("chaves_no_cofre", json!({})).await {
                nomes.set(l);
            }
        });
    };
    ler();
    let guardar = move |_| {
        let n = novo_nome.get_untracked().trim().to_string();
        let v = novo_valor.get_untracked().trim().to_string();
        if !nome_de_chave_ok(&n) || v.is_empty() {
            msg.set(Some((
                false,
                crate::t!(
                    "nome em MAIÚSCULAS (A-Z, 0-9, _) e um valor",
                    "name in CAPITALS (A-Z, 0-9, _) and a value"
                )
                .into(),
            )));
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match configuracao::guardar_chave(&n, &v).await {
                Ok(()) => {
                    novo_nome.set(String::new());
                    novo_valor.set(String::new());
                    msg.set(Some((true, crate::tf!("{n} guardada", "{n} saved"))));
                    ler();
                }
                Err(e) => msg.set(Some((false, e))),
            }
            ocupado.set(false);
        });
    };
    let apagar = move |n: String| {
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match invocar::<()>("apagar_chave", json!({ "nome": n })).await {
                Ok(()) => {
                    crate::nativo::esperar_gateway_voltar().await;
                    ler();
                }
                Err(e) => msg.set(Some((false, e))),
            }
            ocupado.set(false);
        });
    };
    view! {
        <p style="color:var(--ink-2)">{crate::t!("Os valores ficam no cofre do sistema (Credential Manager, Keychain ou Secret Service). Aqui só aparecem os nomes.", "The values stay in the system vault (Credential Manager, Keychain or Secret Service). Only the names show here.")}</p>
        <ul data-teste="chaves" style="margin:0;padding-left:18px">
            {move || nomes.get().into_iter().map(|n| {
                let n2 = n.clone();
                view! {
                    <li><code>{n.clone()}</code>" "
                        <button class="btn btn-sm" on:click=move |_| apagar(n2.clone()) disabled=move || ocupado.get()>{crate::t!("Apagar", "Delete")}</button>
                    </li>
                }
            }).collect_view()}
        </ul>
        <div style="display:flex;gap:6px;flex-wrap:wrap">
            <input class="input" placeholder="NOME_DA_CHAVE" style="max-width:220px"
                prop:value=move || novo_nome.get() on:input=move |ev| novo_nome.set(event_target_value(&ev)) />
            <input class="input" type="password" autocomplete="off" placeholder={crate::t!("valor", "value")} style="flex:1;min-width:200px"
                prop:value=move || novo_valor.get() on:input=move |ev| novo_valor.set(event_target_value(&ev)) />
            <button class="btn btn-sm" on:click=guardar disabled=move || ocupado.get()>{crate::t!("Guardar", "Save")}</button>
        </div>
        {move || msg.get().map(|(ok, t)| view! { <small style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</small> })}
    }
}

#[component]
fn PastasLigadas() -> impl IntoView {
    let ligadas = RwSignal::new(Vec::<PastaLigada>::new());
    let bots = RwSignal::new(Vec::<String>::new());
    let bot = RwSignal::new(String::new());
    let caminho = RwSignal::new(String::new());
    let escrita = RwSignal::new(false);
    let msg = RwSignal::new(None::<(bool, String)>);
    let ocupado = RwSignal::new(false);
    let ler = move || {
        leptos::task::spawn_local(async move {
            if let Ok(l) = invocar::<Vec<PastaLigada>>("pastas_ligadas", json!({})).await {
                ligadas.set(l);
            }
        });
    };
    ler();
    leptos::task::spawn_local(async move {
        if let Ok(l) = super::chat_panel::fetch_bots().await {
            let nomes: Vec<String> = l.into_iter().map(|b| b.name).collect();
            if let Some(p) = nomes.first() {
                bot.set(p.clone());
            }
            bots.set(nomes);
        }
    });
    let escolher = move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(Some(p)) = invocar::<Option<String>>("escolher_pasta", json!({})).await {
                caminho.set(p);
            }
        });
    };
    let ligar = move |_| {
        let (b, c, e) = (
            bot.get_untracked(),
            caminho.get_untracked(),
            escrita.get_untracked(),
        );
        if b.is_empty() || c.trim().is_empty() {
            msg.set(Some((
                false,
                crate::t!("escolha o bot e a pasta", "choose the bot and the folder").into(),
            )));
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match invocar::<Value>(
                "ligar_pasta",
                json!({ "bot": b, "caminho": c, "escrita": e }),
            )
            .await
            {
                Ok(_) => {
                    crate::nativo::esperar_gateway_voltar().await;
                    caminho.set(String::new());
                    msg.set(Some((
                        true,
                        crate::t!("pasta ligada", "folder linked").into(),
                    )));
                    ler();
                }
                Err(e) => msg.set(Some((false, e))),
            }
            ocupado.set(false);
        });
    };
    let desligar = move |b: String| {
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match invocar::<()>("desligar_pasta", json!({ "bot": b })).await {
                Ok(()) => {
                    crate::nativo::esperar_gateway_voltar().await;
                    ler();
                }
                Err(e) => msg.set(Some((false, e))),
            }
            ocupado.set(false);
        });
    };
    view! {
        <p style="color:var(--ink-2)">{crate::t!("O bot passa a trabalhar numa pasta real. Só leitura tira as ferramentas que escrevem; com escrita, cada escrita pede sua aprovação.", "The bot starts working in a real folder. Read-only removes the tools that write; with writing, each write asks for your approval.")}</p>
        <ul data-teste="pastas" style="margin:0;padding-left:18px">
            {move || ligadas.get().into_iter().map(|p| {
                let b = p.bot.clone();
                view! {
                    <li><strong>{p.bot.clone()}</strong>": " <code>{p.caminho.clone()}</code>
                        {if p.escrita { {crate::t!(" (com escrita)", " (with writing)")} } else { {crate::t!(" (só leitura)", " (read-only)")} }}" "
                        <button class="btn btn-sm" on:click=move |_| desligar(b.clone()) disabled=move || ocupado.get()>{crate::t!("Desligar", "Turn off")}</button>
                    </li>
                }
            }).collect_view()}
        </ul>
        <div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center">
            <select class="input" style="max-width:200px" on:change=move |ev| bot.set(event_target_value(&ev))>
                {move || bots.get().into_iter().map(|b| {
                    let b2 = b.clone();
                    view! { <option value=b.clone() selected=move || bot.get() == b2>{b.clone()}</option> }
                }).collect_view()}
            </select>
            <input class="input" placeholder={crate::t!("pasta do projeto", "project folder")} style="flex:1;min-width:220px" data-teste="caminho-pasta"
                prop:value=move || caminho.get() on:input=move |ev| caminho.set(event_target_value(&ev)) />
            <button class="btn btn-sm" data-teste="escolher-pasta" on:click=escolher>{crate::t!("Escolher…", "Choose…")}</button>
            <label style="display:flex;gap:4px;align-items:center">
                <input type="checkbox" prop:checked=move || escrita.get() on:change=move |ev| escrita.set(event_target_checked(&ev)) />
                {crate::t!("pode escrever", "can write")}
            </label>
            <button class="btn btn-sm" data-teste="ligar-pasta" on:click=ligar disabled=move || ocupado.get()>{crate::t!("Ligar", "Turn on")}</button>
        </div>
        {move || msg.get().map(|(ok, t)| view! { <small data-teste="msg-pasta" style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</small> })}
    }
}

/// "Ajuda → Gerar diagnóstico" (19.E3): o desktop monta um zip com versões, sistema, o que o
/// doutor olharia e os logs, tudo mascarado, e abre a pasta. Nada sai do computador sozinho.
#[component]
pub fn GerarDiagnostico() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<String, String>>);
    let gerando = RwSignal::new(false);
    let gerar = move |_| {
        gerando.set(true);
        leptos::task::spawn_local(async move {
            let r = invocar::<String>("gerar_diagnostico", json!({})).await;
            estado.set(Some(r));
            gerando.set(false);
        });
    };
    view! {
        <p style="margin:0 0 8px">
            {crate::t!("Cria um arquivo .zip com as versões, o sistema, a saúde do gateway e os últimos logs. ", "Creates a .zip file with the versions, the system, the gateway health and the latest logs. ")}
            {crate::t!("Chaves, tokens e dados pessoais saem antes. O arquivo fica no seu computador.", "Keys, tokens and personal data are removed first. The file stays on your computer.")}
        </p>
        <div style="display:flex;gap:8px">
            <button class="btn btn-sm" data-teste="gerar-diagnostico" on:click=gerar prop:disabled=move || gerando.get()>
                {move || if gerando.get() { {crate::t!("Gerando…", "Generating…")} } else { {crate::t!("Gerar diagnóstico", "Generate diagnostics")} }}
            </button>
        </div>
        {move || estado.get().map(|r| match r {
            Ok(c) => view! { <p role="status" data-teste="diagnostico-ok" style="color:var(--ok)">{crate::t!("Pronto: ", "Done: ")} <code>{c}</code></p> }.into_any(),
            Err(e) => view! { <p role="alert" style="color:var(--err)">{e}</p> }.into_any(),
        })}
    }
}

/// Texto do estado do atualizador (o JSON de `estado_atualizacao`).
pub fn texto_atualizacao(estado: &Value) -> String {
    let versao = estado["versao"].as_str().unwrap_or("?");
    match estado["fase"].as_str().unwrap_or("") {
        "desligado" => crate::tf!(
            "Atualização automática desligada: {}",
            "Automatic update off: {}",
            estado["motivo"].as_str().unwrap_or("")
        ),
        "procurando" => crate::t!("Procurando…", "Searching…").into(),
        "em_dia" => crate::t!(
            "Você está na versão mais nova.",
            "You are on the newest version."
        )
        .into(),
        "baixando" => match (estado["baixado"].as_u64(), estado["total"].as_u64()) {
            (Some(b), Some(t)) if t > 0 => crate::tf!(
                "Baixando a versão {versao}… {}%",
                "Downloading version {versao}… {}%",
                b * 100 / t
            ),
            _ => crate::tf!(
                "Baixando a versão {versao}…",
                "Downloading version {versao}…"
            ),
        },
        "pronta" => crate::tf!(
            "A versão {versao} está pronta. Ela entra quando você fechar o Zylos, ou agora:",
            "Version {versao} is ready. It takes effect when you close Zylos, or now:"
        ),
        "esperando" => {
            let n = estado["trabalhos"].as_u64().unwrap_or(0);
            crate::tf!(
                "A versão {versao} entra quando os trabalhos terminarem (agora: {n}).",
                "Version {versao} takes effect when the running work finishes (now: {n})."
            )
        }
        "erro" => estado["mensagem"].as_str().unwrap_or("erro").to_string(),
        _ => String::new(),
    }
}

/// Versão atual, "Procurar agora" e "Reiniciar agora" (19.E1).
#[component]
fn Atualizacoes() -> impl IntoView {
    let info = RwSignal::new(None::<Value>);
    let erro = RwSignal::new(None::<String>);
    let pergunta = RwSignal::new(None::<String>);
    let ler = move || {
        leptos::task::spawn_local(async move {
            if let Ok(v) = invocar::<Value>("estado_atualizacao", json!({})).await {
                let _ = info.try_set(Some(v));
            }
        });
    };
    ler();
    // A procura e o download andam no desktop; a tela só lê o estado.
    if let Ok(h) = set_interval_with_handle(ler, std::time::Duration::from_millis(1500)) {
        on_cleanup(move || h.clear());
    }
    let procurar = move |_| {
        erro.set(None);
        leptos::task::spawn_local(async move {
            if let Err(e) = invocar::<Value>("procurar_atualizacao", json!({})).await {
                let _ = erro.try_set(Some(e));
            }
            ler();
        });
    };
    let aplicar = move |escolha: &'static str| {
        leptos::task::spawn_local(async move {
            match invocar::<Option<String>>("aplicar_atualizacao", json!({ "escolha": escolha }))
                .await
            {
                Ok(frase) => {
                    let _ = pergunta.try_set(frase);
                }
                Err(e) => {
                    let _ = erro.try_set(Some(e));
                }
            }
        });
    };
    let cancelar_espera = move |_| {
        leptos::task::spawn_local(async move {
            if let Err(e) = invocar::<()>("cancelar_espera_atualizacao", json!({})).await {
                let _ = erro.try_set(Some(e));
            }
        });
    };
    let fase = move || {
        info.with(|i| {
            i.as_ref()
                .and_then(|i| i["estado"]["fase"].as_str())
                .unwrap_or("")
                .to_string()
        })
    };
    view! {
        <p style="margin:8px 0" data-teste="versao-atual">
            {crate::t!("Versão instalada: ", "Installed version: ")}
            <code>{move || info.with(|i| i.as_ref().and_then(|i| i["versao_atual"].as_str()).unwrap_or("?").to_string())}</code>
        </p>
        <p role="status" data-teste="estado-atualizacao" style="margin:0 0 8px">
            {move || info.with(|i| i.as_ref().map(|i| texto_atualizacao(&i["estado"])).unwrap_or_default())}
        </p>
        {move || info.with(|i| i.as_ref().and_then(|i| i["estado"]["notas"].as_str()).map(|n| n.to_string()))
            .filter(|n| !n.trim().is_empty())
            .map(|n| view! { <pre data-teste="notas-versao" style="white-space:pre-wrap;max-height:160px;overflow:auto;background:var(--bg-2);padding:8px;border-radius:8px">{n}</pre> })}
        <div style="display:flex;gap:8px">
            <button class="btn btn-sm" data-teste="procurar-agora" on:click=procurar
                prop:disabled=move || matches!(fase().as_str(), "desligado" | "procurando" | "baixando" | "pronta" | "esperando")>
                {crate::t!("Procurar agora", "Check now")}
            </button>
            {move || (fase() == "pronta").then(|| view! {
                <button class="btn btn-sm btn-primary" data-teste="reiniciar-agora" on:click=move |_| aplicar("perguntar")>{crate::t!("Reiniciar agora", "Restart now")}</button>
            })}
            {move || (fase() == "esperando").then(|| view! {
                <button class="btn btn-sm" data-teste="cancelar-espera" on:click=cancelar_espera>{crate::t!("Cancelar a espera", "Cancel the wait")}</button>
            })}
        </div>
        <Janela
            aberta=Signal::derive(move || pergunta.with(Option::is_some))
            ao_fechar=move || pergunta.set(None)
            rotulo=crate::t!("Atualizar com trabalho em andamento", "Update with work in progress")
            papel="alertdialog"
            clique_fora=false
            teste="atualizar-com-trabalho"
        >
                <p>{move || pergunta.get()}</p>
                <div style="display:flex;gap:8px">
                    <button class="btn btn-sm btn-primary" on:click=move |_| aplicar("esperar")>{crate::t!("Esperar terminar", "Wait for it to finish")}</button>
                    <button class="btn btn-sm" on:click=move |_| aplicar("mesmo_assim")>{crate::t!("Reiniciar assim mesmo", "Restart anyway")}</button>
                    <button class="btn btn-sm" autofocus on:click=move |_| pergunta.set(None)>{crate::t!("Agora não", "Not now")}</button>
                </div>
        </Janela>
        {move || erro.get().map(|e| view! { <p role="alert" style="color:var(--err)">{e}</p> })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_do_atualizador() {
        let t = |v: Value| texto_atualizacao(&v);
        assert_eq!(
            t(json!({"fase": "em_dia"})),
            "Você está na versão mais nova."
        );
        assert_eq!(
            t(json!({"fase": "baixando", "versao": "1.1.0", "baixado": 50, "total": 200})),
            "Baixando a versão 1.1.0… 25%"
        );
        assert!(t(json!({"fase": "pronta", "versao": "1.1.0"})).contains("1.1.0 está pronta"));
        assert!(t(json!({"fase": "desligado", "motivo": "pacote .deb"})).ends_with("pacote .deb"));
        assert_eq!(
            t(json!({"fase": "esperando", "versao": "1.1.0", "trabalhos": 2})),
            "A versão 1.1.0 entra quando os trabalhos terminarem (agora: 2)."
        );
    }

    #[test]
    fn atalho_e_nome_de_chave() {
        assert!(atalho_parece_valido(""));
        assert!(atalho_parece_valido("CmdOrCtrl+Shift+Space"));
        assert!(atalho_parece_valido("Alt+K"));
        assert!(!atalho_parece_valido("Ctrl+"));
        assert!(!atalho_parece_valido("Ctrl+Shift"));
        assert!(!atalho_parece_valido("+K"));
        assert!(nome_de_chave_ok("OPENAI_API_KEY"));
        assert!(!nome_de_chave_ok("openai") && !nome_de_chave_ok("1KEY") && !nome_de_chave_ok(""));
    }
}
