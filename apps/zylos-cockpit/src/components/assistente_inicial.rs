//! Assistente inicial (F19.C1): aparece na primeira vez (nenhum bot e o assistente nunca
//! concluído) e pode ser aberto de novo pelas preferências. Serve o desktop e o navegador.
//!
//! Passos: boas-vindas e idioma → provedor (testar, chave no cofre, servidores locais) →
//! modelo padrão e modelo barato → execução de código → busca na web → primeiro bot (três
//! modelos ou a biblioteca de personas) → só no desktop: iniciar com o sistema, notificações
//! e importar configuração antiga → "faça sua primeira pergunta", com um exemplo que usa
//! ferramenta.

use leptos::prelude::*;
use serde::Deserialize;

use super::configuracao::{self, Escolha, ListaProvedores};
use crate::gateway_http::{get_json_detalhado, post_json_detalhado};
use crate::i18n::{use_i18n, Locale};

/// Chave do `localStorage`: o assistente já foi concluído (ou pulado) neste navegador/app.
pub const CHAVE_FEITO: &str = "zylos.assistente.feito";

/// Os passos, na ordem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passo {
    BoasVindas,
    Provedor,
    Modelo,
    Execucao,
    Busca,
    PrimeiroBot,
    Desktop,
    PrimeiraPergunta,
}

impl Passo {
    pub fn titulo(self) -> &'static str {
        match self {
            Passo::BoasVindas => crate::t!("Boas-vindas", "Welcome"),
            Passo::Provedor => crate::t!("Provedor de modelos", "Model provider"),
            Passo::Modelo => crate::t!("Modelo padrão", "Default model"),
            Passo::Execucao => crate::t!("Execução de código", "Code execution"),
            Passo::Busca => crate::t!("Busca na web", "Web search"),
            Passo::PrimeiroBot => crate::t!("Primeiro bot", "First bot"),
            Passo::Desktop => crate::t!("Neste computador", "On this computer"),
            Passo::PrimeiraPergunta => crate::t!("Primeira pergunta", "First question"),
        }
    }
}

/// Os passos que valem aqui: "Neste computador" só no desktop.
pub fn passos(no_desktop: bool) -> Vec<Passo> {
    use Passo::*;
    [
        BoasVindas,
        Provedor,
        Modelo,
        Execucao,
        Busca,
        PrimeiroBot,
        Desktop,
        PrimeiraPergunta,
    ]
    .into_iter()
    .filter(|p| no_desktop || *p != Desktop)
    .collect()
}

/// Abre sozinho? Só se nunca foi concluído e não há nenhum bot (quem já usa o Zylos não vê).
pub fn abre_sozinho(feito: bool, bots: usize) -> bool {
    !feito && bots == 0
}

/// Pode avançar deste passo?
pub fn pode_avancar(passo: Passo, provedor_ok: bool, modelo: bool, bot_criado: bool) -> bool {
    match passo {
        Passo::Provedor => provedor_ok,
        Passo::Modelo => modelo,
        Passo::PrimeiroBot => bot_criado,
        _ => true,
    }
}

/// Os três modelos de bot do primeiro passo: (persona, título, descrição, pergunta de exemplo).
pub const MODELOS_DE_BOT: [(&str, &str, &str, &str); 3] = [
    (
        "assistente-executivo",
        "Assistente geral",
        "Organiza tarefas, planos e lembra do que importa.",
        "Monte um plano de 3 passos para eu organizar a semana e guarde na memória que prefiro reuniões de manhã.",
    ),
    (
        "pesquisador",
        "Pesquisador web",
        "Busca na web, compara fontes e resume com os links.",
        "Busque na web as novidades mais recentes da linguagem Rust e resuma em 3 tópicos, com os links.",
    ),
    (
        "analista-dados",
        "Analista de planilhas",
        "Lê planilhas e CSV, calcula e roda código.",
        "Rode um código em Python que calcule a média e o desvio padrão de 12, 18, 25 e 31.",
    ),
];

/// Pergunta de exemplo para a persona (uma genérica para as da biblioteca).
pub fn pergunta_exemplo(persona: &str) -> &'static str {
    MODELOS_DE_BOT
        .iter()
        .find(|m| m.0 == persona)
        .map(|m| m.3)
        .unwrap_or(
            "Apresente-se em duas frases e diga o que você sabe fazer com as suas ferramentas.",
        )
}

/// Nome do bot: só a-z, 0-9, `-` e `_` (o gateway recusa o resto).
pub fn nome_de_bot_ok(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Contexto para abrir o assistente de novo (preferências, paleta).
#[derive(Clone, Copy)]
pub struct AbrirAssistente(pub RwSignal<bool>);

pub fn provide_assistente() -> AbrirAssistente {
    let a = AbrirAssistente(RwSignal::new(false));
    provide_context(a);
    a
}

pub fn use_assistente() -> Option<AbrirAssistente> {
    use_context::<AbrirAssistente>()
}

pub fn ja_feito() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(CHAVE_FEITO).ok().flatten())
            .is_some()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

fn marcar_feito() {
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(CHAVE_FEITO, "1");
    }
}

#[derive(Deserialize, Clone)]
struct PersonaResumo {
    id: String,
    titulo: String,
    #[serde(default)]
    resumo: String,
}

#[derive(Deserialize)]
struct RespPersonas {
    personas: Vec<PersonaResumo>,
}

#[derive(Deserialize)]
struct RespInstalar {
    bot: String,
}

/// O assistente inteiro, por cima do cockpit. `ao_terminar` recebe `(bot, pergunta)` quando a
/// pessoa escolhe fazer a primeira pergunta.
#[component]
pub fn AssistenteInicial(ao_terminar: Callback<Option<(String, String)>>) -> impl IntoView {
    let aberto = use_assistente()
        .map(|a| a.0)
        .unwrap_or_else(|| RwSignal::new(false));
    let desktop = crate::nativo::no_desktop();
    let lista = passos(desktop);
    let n_passos = lista.len();
    let indice = RwSignal::new(0usize);
    let escolha = Escolha::nova();
    let modelo = RwSignal::new(None::<String>);
    let barato = RwSignal::new(None::<String>);
    let persona = RwSignal::new(MODELOS_DE_BOT[0].0.to_string());
    let nome_bot = RwSignal::new("assistente".to_string());
    let bot_criado = RwSignal::new(None::<String>);
    let erro = RwSignal::new(None::<String>);

    // Primeira vez: abre sozinho se não há nenhum bot. No celular, o PC é que se configura.
    if !ja_feito() && !crate::nativo::no_celular() {
        leptos::task::spawn_local(async move {
            if let Ok(b) = super::chat_panel::fetch_bots().await {
                if abre_sozinho(false, b.len()) {
                    aberto.set(true);
                }
            }
        });
    }

    // Provedor testado: deixa o modelo e o barato já escolhidos.
    Effect::new(move |_| {
        let m = escolha.modelos.get();
        if m.is_empty() {
            return;
        }
        let atual = modelo.get_untracked();
        if atual.as_ref().is_none_or(|a| !m.contains(a)) {
            let inicial = configuracao::modelo_inicial(&m, None);
            barato.set(
                inicial
                    .as_deref()
                    .and_then(|i| configuracao::barato_sugerido(&m, i)),
            );
            modelo.set(inicial);
        }
    });

    let passo = {
        let lista = lista.clone();
        move || lista[indice.get().min(n_passos - 1)]
    };
    let fechar = move || {
        marcar_feito();
        aberto.set(false);
        indice.set(0);
        // Aberto de novo pelas preferências, o assistente cria outro bot.
        bot_criado.set(None);
        erro.set(None);
    };

    let avancar = {
        let passo = passo.clone();
        move |_| {
            if pode_avancar(
                passo(),
                escolha.provedor.get_untracked().is_some(),
                modelo.get_untracked().is_some(),
                bot_criado.get_untracked().is_some(),
            ) {
                erro.set(None);
                indice.update(|i| *i = (*i + 1).min(n_passos - 1));
            }
        }
    };
    let voltar = move |_| indice.update(|i| *i = i.saturating_sub(1));

    let instalar = move |_| {
        let (Some(prov), Some(m)) = (escolha.provedor.get_untracked(), modelo.get_untracked())
        else {
            erro.set(Some(
                crate::t!(
                    "teste um provedor e escolha o modelo antes",
                    "test a provider and choose the model first"
                )
                .into(),
            ));
            return;
        };
        let nome = nome_bot.get_untracked().trim().to_string();
        if !nome_de_bot_ok(&nome) {
            erro.set(Some(
                crate::t!(
                    "nome do bot: use a-z, 0-9, - e _",
                    "bot name: use a-z, 0-9, - and _"
                )
                .into(),
            ));
            return;
        }
        let id = persona.get_untracked();
        // O modelo escolhido vira o modelo padrão global e o bot segue o padrão
        // (`provedor = "padrao"`): trocar o padrão nas preferências muda o bot junto.
        let corpo = serde_json::json!({
            "nome": nome,
            "provedor": "padrao",
            "modelo": "",
            "modelo_barato": barato.get_untracked().map(|b| format!("{prov}/{b}")),
        });
        erro.set(None);
        leptos::task::spawn_local(async move {
            if let Err(e) = super::configuracao::gravar_modelo_padrao(&prov, &m).await {
                erro.set(Some(crate::tf!(
                    "não deu para gravar o modelo padrão: {e}",
                    "could not save the default model: {e}"
                )));
                return;
            }
            let url = format!("/api/v1/personas/{id}/instalar");
            match post_json_detalhado::<_, RespInstalar>(&url, &corpo).await {
                Ok(r) => bot_criado.set(Some(r.bot)),
                Err(e) => erro.set(Some(e)),
            }
        });
    };

    let terminar_perguntando = move |_| {
        let bot = bot_criado.get_untracked();
        let p = pergunta_exemplo(&persona.get_untracked()).to_string();
        fechar();
        ao_terminar.run(bot.map(|b| (b, p)));
    };

    let corpo = {
        let passo = passo.clone();
        move || {
            match passo() {
            Passo::BoasVindas => view! { <BoasVindas /> }.into_any(),
            Passo::Provedor => view! {
                <p>{crate::t!("Escolha onde o Zylos vai pensar. Aperte ", "Choose where Zylos will think. Press ")} <strong>{crate::t!("Testar", "Test")}</strong>
                   {crate::t!(" no provedor que você usa; com chave, guarde-a primeiro.", " on the provider you use; with a key, save it first.")}</p>
                <ListaProvedores escolha=escolha />
            }
            .into_any(),
            Passo::Modelo => view! { <EscolherModelo escolha=escolha modelo=modelo barato=barato /> }.into_any(),
            Passo::Execucao => view! {
                <p>{crate::t!("Onde o código que os bots escrevem vai rodar:", "Where the code the bots write will run:")}</p>
                <super::extra_host::ExtraPorChave chave="config-executores" />
            }
            .into_any(),
            Passo::Busca => view! {
                <p>{crate::t!("A busca na web usa o SearXNG (sem chave, roda na sua máquina). O Brave é opcional.", "Web search uses SearXNG (no key, runs on your machine). Brave is optional.")}</p>
                <super::extra_host::ExtraPorChave chave="config-busca" />
            }
            .into_any(),
            Passo::PrimeiroBot => view! {
                <PrimeiroBot persona=persona nome_bot=nome_bot bot_criado=bot_criado />
                <button class="btn btn-primary" data-teste="criar-bot" style="align-self:flex-start"
                    on:click=instalar disabled=move || bot_criado.get().is_some()>
                    {move || match bot_criado.get() {
                        Some(b) => crate::tf!("Bot {b} criado", "Bot {b} created"),
                        None => "Criar o bot".to_string(),
                    }}
                </button>
            }
            .into_any(),
            Passo::Desktop => view! { <NesteComputador /> }.into_any(),
            Passo::PrimeiraPergunta => {
                let exemplo = pergunta_exemplo(&persona.get_untracked());
                view! {
                    <p>{crate::t!("Tudo pronto. Comece com uma pergunta que usa as ferramentas do bot:", "All set. Start with a question that uses the bot's tools:")}</p>
                    <blockquote data-teste="exemplo" style="margin:0;padding:10px 12px;border-left:3px solid var(--accent-blue);background:var(--paper)">{exemplo}</blockquote>
                    <button class="btn btn-primary" data-teste="perguntar" style="align-self:flex-start"
                        on:click=terminar_perguntando>{crate::t!("Fazer a primeira pergunta", "Ask the first question")}</button>
                }
                .into_any()
            }
        }
        }
    };

    let pode = {
        let passo = passo.clone();
        move || {
            pode_avancar(
                passo(),
                escolha.provedor.get().is_some(),
                modelo.get().is_some(),
                bot_criado.get().is_some(),
            )
        }
    };
    let ultimo = move || indice.get() + 1 >= n_passos;
    let titulo = passo.clone();

    view! {
        <Show when=move || aberto.get()>
            <div class="assistente-fundo" role="dialog" aria-modal="true" aria-labelledby="assistente-titulo" data-teste="assistente"
                style="position:fixed;inset:0;z-index:1200;background:rgba(0,0,0,.45);display:flex;align-items:center;justify-content:center;padding:16px">
                <section style="background:var(--paper);color:var(--ink);border:1px solid var(--border);border-radius:12px;width:min(760px,100%);max-height:calc(100vh - 32px);display:flex;flex-direction:column">
                    <header style="padding:16px 20px;border-bottom:1px solid var(--border);display:flex;align-items:center;gap:12px">
                        <h2 id="assistente-titulo" style="margin:0;font-size:18px;flex:1">{
                            let titulo = titulo.clone();
                            move || titulo().titulo()
                        }</h2>
                        <span style="color:var(--ink-2);font-size:13px" data-teste="passo">
                            {move || crate::tf!("{} de {}", "{} of {}", indice.get() + 1, n_passos)}
                        </span>
                        <button class="btn btn-sm" data-teste="pular" on:click=move |_| fechar()>{crate::t!("Pular", "Skip")}</button>
                    </header>
                    <div style="padding:16px 20px;overflow:auto;display:flex;flex-direction:column;gap:10px;flex:1">
                        {corpo.clone()}
                        {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
                    </div>
                    <footer style="padding:12px 20px;border-top:1px solid var(--border);display:flex;gap:8px;justify-content:space-between">
                        <button class="btn" on:click=voltar disabled=move || indice.get() == 0>{crate::t!("Voltar", "Back")}</button>
                        <button class="btn btn-primary" data-teste="avancar" on:click=avancar.clone()
                            style=move || if ultimo() { "visibility:hidden" } else { "" }
                            disabled={let pode = pode.clone(); move || !pode()}>{crate::t!("Continuar", "Continue")}</button>
                    </footer>
                </section>
            </div>
        </Show>
    }
}

#[component]
fn BoasVindas() -> impl IntoView {
    let i18n = use_i18n();
    let idioma = i18n.locale();
    view! {
        <p>{crate::t!("O Zylos roda agentes de IA que usam ferramentas de verdade: buscam na web, leem arquivos, rodam código e pedem sua aprovação antes de fazer algo sensível.", "Zylos runs AI agents that use real tools: they search the web, read files, run code and ask for your approval before doing anything sensitive.")}</p>
        <p>{crate::t!("Em poucos passos você liga um provedor de modelos, cria o primeiro bot e faz a primeira pergunta.", "In a few steps you connect a model provider, create the first bot and ask the first question.")}</p>
        <label style="display:flex;gap:8px;align-items:center">
            {crate::t!("Idioma da interface", "Interface language")}
            <select class="input" data-teste="idioma" style="max-width:200px"
                on:change=move |ev| i18n.set_locale(if event_target_value(&ev) == "en-US" { Locale::EnUs } else { Locale::PtBr })>
                <option value="pt-BR" selected=move || idioma.get() == Locale::PtBr>"Português (Brasil)"</option>
                <option value="en-US" selected=move || idioma.get() == Locale::EnUs>"English"</option>
            </select>
        </label>
    }
}

#[component]
fn EscolherModelo(
    escolha: Escolha,
    modelo: RwSignal<Option<String>>,
    barato: RwSignal<Option<String>>,
) -> impl IntoView {
    let opcoes = move |atual: RwSignal<Option<String>>, com_nenhum: bool| {
        let mut v: Vec<AnyView> = Vec::new();
        if com_nenhum {
            v.push(view! { <option value="" selected=move || atual.get().is_none()>{crate::t!("(o mesmo do bot)", "(same as the bot)")}</option> }.into_any());
        }
        for m in escolha.modelos.get() {
            let m2 = m.clone();
            v.push(
                view! { <option value=m.clone() selected=move || atual.get().as_deref() == Some(m2.as_str())>{m.clone()}</option> }
                    .into_any(),
            );
        }
        v
    };
    view! {
        <p>{move || crate::tf!("Provedor: {}", "Provider: {}", escolha.provedor.get().map(|p| configuracao::rotulo(&p)).unwrap_or_default())}</p>
        <label style="display:flex;flex-direction:column;gap:4px">
            {crate::t!("Modelo padrão do bot", "Bot's default model")}
            <select class="input" data-teste="modelo" on:change=move |ev| modelo.set(Some(event_target_value(&ev)))>
                {move || opcoes(modelo, false)}
            </select>
        </label>
        <label style="display:flex;flex-direction:column;gap:4px">
            {crate::t!("Modelo barato para resumir o contexto (opcional)", "Cheap model to summarize the context (optional)")}
            <select class="input" data-teste="barato" on:change=move |ev| {
                let v = event_target_value(&ev);
                barato.set((!v.is_empty()).then_some(v));
            }>
                {move || opcoes(barato, true)}
            </select>
        </label>
        <small style="color:var(--ink-2)">{crate::t!("Conversas longas são resumidas com o modelo barato, que custa menos.", "Long conversations are summarized with the cheap model, which costs less.")}</small>
    }
}

#[component]
fn PrimeiroBot(
    persona: RwSignal<String>,
    nome_bot: RwSignal<String>,
    bot_criado: RwSignal<Option<String>>,
) -> impl IntoView {
    let biblioteca = RwSignal::new(Vec::<PersonaResumo>::new());
    let ver_todas = RwSignal::new(false);
    leptos::task::spawn_local(async move {
        if let Ok(r) = get_json_detalhado::<RespPersonas>("/api/v1/personas").await {
            biblioteca.set(r.personas);
        }
    });
    let escolher = move |id: String, nome: &str| {
        if bot_criado.get_untracked().is_none() {
            persona.set(id);
            nome_bot.set(nome.to_string());
        }
    };
    view! {
        <p>{crate::t!("Escolha um modelo para o primeiro bot:", "Choose a model for the first bot:")}</p>
        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:8px">
            {MODELOS_DE_BOT.iter().map(|(id, titulo, desc, _)| {
                let id = *id;
                let nome = match id { "assistente-executivo" => "assistente", "pesquisador" => "pesquisador", _ => "analista" };
                view! {
                    <button class="card" data-persona=id
                        style=move || format!("text-align:left;padding:10px 12px;cursor:pointer;{}",
                            if persona.get() == id { "outline:2px solid var(--accent-blue)" } else { "" })
                        on:click=move |_| escolher(id.to_string(), nome)>
                        <strong>{*titulo}</strong><br/>
                        <small style="color:var(--ink-2)">{*desc}</small>
                    </button>
                }
            }).collect_view()}
        </div>
        <button class="btn btn-sm" style="align-self:flex-start" on:click=move |_| ver_todas.update(|v| *v = !*v)>
            {move || if ver_todas.get() { {crate::t!("Esconder a biblioteca", "Hide the library")} } else { {crate::t!("Ver a biblioteca de personas", "See the persona library")} }}
        </button>
        <Show when=move || ver_todas.get()>
            <select class="input" data-teste="biblioteca" on:change=move |ev| {
                let id = event_target_value(&ev);
                let nome = id.clone();
                escolher(id, &nome);
            }>
                {move || biblioteca.get().into_iter().map(|p| {
                    let id = p.id.clone();
                    view! { <option value=p.id.clone() selected=move || persona.get() == id>{format!("{}: {}", p.titulo, p.resumo)}</option> }
                }).collect_view()}
            </select>
        </Show>
        <label style="display:flex;gap:8px;align-items:center">
            {crate::t!("Nome do bot", "Bot name")}
            <input class="input" data-teste="nome-bot" style="max-width:240px"
                prop:value=move || nome_bot.get()
                on:input=move |ev| nome_bot.set(event_target_value(&ev))
                disabled=move || bot_criado.get().is_some() />
        </label>
    }
}

#[derive(Deserialize, Default, Clone)]
struct Encontrado {
    #[serde(default)]
    chaves_hermes: Vec<String>,
    #[serde(default)]
    gateway_antigo: Option<String>,
    #[serde(default)]
    bots_para_importar: Vec<String>,
}

#[derive(Deserialize, Default, Clone)]
struct PrefNotificacoes {
    aprovacoes: bool,
    perguntas: bool,
    concluidas: bool,
    falhas: bool,
}

/// Só no desktop: iniciar com o sistema, notificações e importar o que já existe na máquina.
#[component]
fn NesteComputador() -> impl IntoView {
    let inicio = RwSignal::new(false);
    let notif = RwSignal::new(true);
    let achado = RwSignal::new(None::<Encontrado>);
    let msg = RwSignal::new(None::<(bool, String)>);
    let ocupado = RwSignal::new(false);
    use crate::nativo::invocar;

    leptos::task::spawn_local(async move {
        if let Ok(v) = invocar::<bool>("inicio_com_sistema", serde_json::json!({})).await {
            inicio.set(v);
        }
        if let Ok(c) = invocar::<serde_json::Value>("config_desktop", serde_json::json!({})).await {
            if let Ok(n) = serde_json::from_value::<PrefNotificacoes>(c["notificacoes"].clone()) {
                notif.set(n.aprovacoes || n.perguntas || n.concluidas || n.falhas);
            }
        }
        if let Ok(e) = invocar::<Encontrado>("detectar_configuracao", serde_json::json!({})).await {
            achado.set(Some(e));
        }
    });

    let trocar_inicio = move |ev: leptos::ev::Event| {
        let ligar = event_target_checked(&ev);
        leptos::task::spawn_local(async move {
            match invocar::<bool>(
                "definir_inicio_com_sistema",
                serde_json::json!({ "ligar": ligar }),
            )
            .await
            {
                Ok(v) => inicio.set(v),
                Err(e) => msg.set(Some((false, e))),
            }
        });
    };
    let trocar_notif = move |ev: leptos::ev::Event| {
        let ligar = event_target_checked(&ev);
        leptos::task::spawn_local(async move {
            let Ok(mut c) =
                invocar::<serde_json::Value>("config_desktop", serde_json::json!({})).await
            else {
                return;
            };
            for k in ["aprovacoes", "perguntas", "concluidas", "falhas"] {
                c["notificacoes"][k] = serde_json::json!(ligar);
            }
            match invocar::<bool>("salvar_config_desktop", serde_json::json!({ "nova": c })).await {
                Ok(_) => notif.set(ligar),
                Err(e) => msg.set(Some((false, e))),
            }
        });
    };
    let importar = move |_| {
        let Some(e) = achado.get_untracked() else {
            return;
        };
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let mut feito = Vec::new();
            if !e.chaves_hermes.is_empty() {
                match invocar::<serde_json::Value>(
                    "importar_chaves_hermes",
                    serde_json::json!({ "apagar": false }),
                )
                .await
                {
                    Ok(_) => {
                        crate::nativo::esperar_gateway_voltar().await;
                        feito.push(plural(
                            e.chaves_hermes.len(),
                            "chave foi para o cofre",
                            "chaves foram para o cofre",
                        ));
                    }
                    Err(x) => msg.set(Some((false, x))),
                }
            }
            if !e.bots_para_importar.is_empty() {
                match invocar::<serde_json::Value>(
                    "importar_bots_antigos",
                    serde_json::json!({ "nomes": e.bots_para_importar }),
                )
                .await
                {
                    Ok(_) => feito.push(plural(
                        e.bots_para_importar.len(),
                        "bot copiado",
                        "bots copiados",
                    )),
                    Err(x) => msg.set(Some((false, x))),
                }
            }
            if !feito.is_empty() {
                msg.set(Some((true, feito.join("; "))));
                achado.set(None);
            }
            ocupado.set(false);
        });
    };

    view! {
        <label style="display:flex;gap:8px;align-items:center">
            <input type="checkbox" data-teste="inicio" prop:checked=move || inicio.get() on:change=trocar_inicio />
            {configuracao::rotulo_inicio()}
        </label>
        <label style="display:flex;gap:8px;align-items:center">
            <input type="checkbox" data-teste="notificacoes" prop:checked=move || notif.get() on:change=trocar_notif />
            {crate::t!("Avisar quando um bot pedir aprovação, fizer uma pergunta, terminar ou falhar", "Notify when a bot asks for approval, asks a question, finishes or fails")}
        </label>
        {move || achado.get().filter(|e| !e.chaves_hermes.is_empty() || !e.bots_para_importar.is_empty() || e.gateway_antigo.is_some()).map(|e| view! {
            <div class="card" data-teste="importar" style="padding:10px 12px;display:flex;flex-direction:column;gap:6px">
                <strong>{crate::t!("Achei uma configuração antiga", "I found an old configuration")}</strong>
                {(!e.chaves_hermes.is_empty()).then(|| view! { <span>{crate::tf!("Chaves do Hermes: {}", "Hermes keys: {}", e.chaves_hermes.join(", "))}</span> })}
                {(!e.bots_para_importar.is_empty()).then(|| view! { <span>{crate::tf!("Bots do desktop antigo: {}", "Bots from the old desktop: {}", e.bots_para_importar.join(", "))}</span> })}
                {e.gateway_antigo.clone().map(|g| view! { <span>{crate::t!("Gateway antigo: ", "Old gateway: ")} <code>{g}</code> {crate::t!(" (dá para ligar nas preferências)", " (can be enabled in preferences)")}</span> })}
                <button class="btn btn-sm" style="align-self:flex-start" on:click=importar disabled=move || ocupado.get()>{crate::t!("Importar", "Import")}</button>
                <small style="color:var(--ink-2)">{crate::t!("O .env do Hermes fica onde está; as chaves passam a valer do cofre do sistema.", "Hermes' .env stays where it is; the keys now come from the system vault.")}</small>
            </div>
        })}
        {move || msg.get().map(|(ok, t)| view! { <p role="status" style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</p> })}
    }
}

/// "1 chave foi", "2 chaves foram".
pub fn plural(n: usize, um: &str, varios: &str) -> String {
    if n == 1 {
        format!("1 {um}")
    } else {
        format!("{n} {varios}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plural_de_chaves_e_bots() {
        assert_eq!(plural(1, "bot copiado", "bots copiados"), "1 bot copiado");
        assert_eq!(plural(3, "bot copiado", "bots copiados"), "3 bots copiados");
    }

    #[test]
    fn passos_do_desktop_e_do_navegador() {
        let d = passos(true);
        assert_eq!(d.len(), 8);
        assert_eq!(d[0], Passo::BoasVindas);
        assert_eq!(*d.last().unwrap(), Passo::PrimeiraPergunta);
        let n = passos(false);
        assert_eq!(n.len(), 7);
        assert!(!n.contains(&Passo::Desktop));
    }

    #[test]
    fn so_abre_sozinho_na_primeira_vez_sem_bots() {
        assert!(abre_sozinho(false, 0));
        assert!(!abre_sozinho(true, 0));
        assert!(!abre_sozinho(false, 2));
    }

    #[test]
    fn so_avanca_com_o_passo_resolvido() {
        assert!(!pode_avancar(Passo::Provedor, false, false, false));
        assert!(pode_avancar(Passo::Provedor, true, false, false));
        assert!(!pode_avancar(Passo::Modelo, true, false, false));
        assert!(!pode_avancar(Passo::PrimeiroBot, true, true, false));
        assert!(pode_avancar(Passo::PrimeiroBot, true, true, true));
        assert!(pode_avancar(Passo::Busca, false, false, false));
    }

    #[test]
    fn modelos_de_bot_tem_pergunta_que_usa_ferramenta() {
        assert_eq!(MODELOS_DE_BOT.len(), 3);
        assert!(pergunta_exemplo("pesquisador").contains("web"));
        assert!(pergunta_exemplo("analista-dados").contains("Python"));
        assert!(pergunta_exemplo("redator").contains("ferramentas"));
        assert!(nome_de_bot_ok("assistente") && nome_de_bot_ok("bot_2"));
        assert!(!nome_de_bot_ok("") && !nome_de_bot_ok("Bot") && !nome_de_bot_ok("../x"));
    }
}
