//! Peças de configuração usadas pelo assistente inicial (F19.C1) e pelas preferências (F19.C2):
//! provedores (testar, guardar a chave, achar servidores locais), busca na web e executores de
//! código. Tudo fala com o gateway; no desktop as chaves vão para o cofre do sistema pelos
//! comandos do Tauri, no navegador a tela explica onde pôr a chave.

use leptos::prelude::*;
use serde::Deserialize;

use crate::gateway_http::{get_json_detalhado, post_json_detalhado, put_json_detalhado};

/// Provedores mostrados primeiro, nesta ordem (o resto vem em "mostrar todos").
pub const PRINCIPAIS: [&str; 6] = [
    "anthropic",
    "openai-api",
    "openrouter",
    "nvidia",
    "ollama",
    "lmstudio",
];

/// Um provedor como o `GET /api/v1/provedores` devolve (só o que a tela usa).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Provedor {
    pub nome: String,
    pub endereco: String,
    #[serde(default)]
    pub nome_chave: Option<String>,
    #[serde(default)]
    pub modelo_padrao: Option<String>,
    #[serde(default)]
    pub chave_pronta: bool,
    #[serde(default)]
    pub problema_da_chave: Option<String>,
    #[serde(default)]
    pub aviso: Option<String>,
}

#[derive(Deserialize)]
struct RespProvedores {
    provedores: Vec<Provedor>,
}

#[derive(Deserialize)]
struct RespModelos {
    modelos: Vec<String>,
}

/// Servidor local achado por `GET /api/v1/provedores/descobrir`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Achado {
    pub tipo: String,
    pub endereco: String,
    #[serde(default)]
    pub modelos: Vec<String>,
    pub ficha: serde_json::Value,
    #[serde(default)]
    pub ja_cadastrado: bool,
}

#[derive(Deserialize)]
struct RespDescobrir {
    achados: Vec<Achado>,
}

/// Principais primeiro (na ordem de [`PRINCIPAIS`]), depois o resto por nome.
pub fn ordenar(mut l: Vec<Provedor>) -> Vec<Provedor> {
    let pos = |n: &str| {
        PRINCIPAIS
            .iter()
            .position(|p| *p == n)
            .unwrap_or(usize::MAX)
    };
    l.sort_by(|a, b| pos(&a.nome).cmp(&pos(&b.nome)).then(a.nome.cmp(&b.nome)));
    l
}

pub fn principal(nome: &str) -> bool {
    PRINCIPAIS.contains(&nome)
}

/// Nome para gente.
pub fn rotulo(nome: &str) -> String {
    match nome {
        "anthropic" => "Anthropic (Claude)".into(),
        "openai-api" => "OpenAI".into(),
        "openrouter" => "OpenRouter".into(),
        "nvidia" => "NVIDIA".into(),
        "ollama" => crate::t!("Ollama (neste computador)", "Ollama (on this computer)").into(),
        "lmstudio" => crate::t!(
            "LM Studio (neste computador)",
            "LM Studio (on this computer)"
        )
        .into(),
        outro => outro.into(),
    }
}

/// Em que pé está o provedor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Situacao {
    /// Tem chave (ou não precisa de uma).
    Pronto,
    /// Servidor local, sem chave.
    Local,
    /// Falta a chave com este nome.
    FaltaChave(String),
}

pub fn situacao(p: &Provedor) -> Situacao {
    match &p.nome_chave {
        None => Situacao::Local,
        Some(_) if p.chave_pronta => Situacao::Pronto,
        Some(n) => Situacao::FaltaChave(n.clone()),
    }
}

/// Um modelo mais barato da mesma lista para os resumos de contexto, se houver um com cara
/// de barato (haiku, mini, flash, nano, small, lite) diferente do principal.
pub fn barato_sugerido(modelos: &[String], principal: &str) -> Option<String> {
    const MARCAS: [&str; 6] = ["haiku", "mini", "flash", "nano", "small", "lite"];
    modelos
        .iter()
        .filter(|m| m.as_str() != principal)
        .find(|m| {
            let m = m.to_ascii_lowercase();
            MARCAS.iter().any(|x| m.contains(x))
        })
        .cloned()
}

/// O modelo que a tela já deixa escolhido: o padrão do provedor se ele está na lista, senão
/// o primeiro.
pub fn modelo_inicial(modelos: &[String], padrao: Option<&str>) -> Option<String> {
    padrao
        .filter(|p| modelos.iter().any(|m| m == p))
        .map(str::to_string)
        .or_else(|| modelos.first().cloned())
}

/// "Iniciar com o Windows" no Windows, "Iniciar com o sistema" no resto (como a bandeja).
pub fn rotulo_inicio() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    {
        let windows = web_sys::window()
            .and_then(|w| w.navigator().user_agent().ok())
            .is_some_and(|ua| ua.contains("Windows"));
        if windows {
            return "Iniciar com o Windows";
        }
    }
    "Iniciar com o sistema"
}

/// O que o assistente e as preferências compartilham: o provedor testado e os modelos dele.
#[derive(Clone, Copy)]
pub struct Escolha {
    pub provedor: RwSignal<Option<String>>,
    pub modelos: RwSignal<Vec<String>>,
}

impl Escolha {
    pub fn nova() -> Self {
        Self {
            provedor: RwSignal::new(None),
            modelos: RwSignal::new(Vec::new()),
        }
    }
}

/// Guarda uma chave no cofre do sistema (só no desktop) e espera o gateway voltar com ela.
pub async fn guardar_chave(nome: &str, valor: &str) -> Result<(), String> {
    let r: Result<(), String> = crate::nativo::invocar(
        "guardar_chave",
        serde_json::json!({ "nome": nome, "valor": valor }),
    )
    .await;
    r?;
    crate::nativo::esperar_gateway_voltar().await;
    Ok(())
}

/// O modelo padrão global como o gateway devolve: `padrao` é o texto inteiro
/// (`"provedor/modelo"`), `provedor` e `modelo` já separados (`modelo` vazio = o da ficha).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct ModeloPadrao {
    pub padrao: Option<String>,
    #[serde(default)]
    pub provedor: Option<String>,
    #[serde(default)]
    pub modelo: Option<String>,
    /// F47.4: depois de uma troca, a carta de despedida sugerida (`de`, `para`, `tarefa`).
    #[serde(default)]
    pub despedida: Option<Despedida>,
}

/// A carta de despedida que a troca do modelo padrão sugere (F47.4).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Despedida {
    pub de: String,
    pub para: String,
    pub tarefa: String,
}

/// O corpo do `executar` que pede a carta ao modelo antigo: o atalho `/despedida` rodando
/// com `modelo` = o antigo, que é quem sabe como trabalhava aqui.
pub fn corpo_da_carta(d: &Despedida) -> serde_json::Value {
    serde_json::json!({ "tarefa": d.tarefa, "modelo": d.de })
}

/// O modelo padrão global que o gateway guarda.
pub async fn ler_modelo_padrao() -> Result<ModeloPadrao, String> {
    get_json_detalhado::<ModeloPadrao>("/api/v1/provedores/padrao").await
}

/// Troca o modelo padrão global; `provedor` vazio tira o padrão, `modelo` vazio usa o da ficha.
pub async fn gravar_modelo_padrao(provedor: &str, modelo: &str) -> Result<ModeloPadrao, String> {
    put_json_detalhado::<_, ModeloPadrao>(
        "/api/v1/provedores/padrao",
        &corpo_padrao(provedor, modelo),
    )
    .await
}

/// O corpo do `PUT /api/v1/provedores/padrao` (campos vazios viram `null`).
pub fn corpo_padrao(provedor: &str, modelo: &str) -> serde_json::Value {
    let campo = |x: &str| Some(x.trim().to_string()).filter(|x| !x.is_empty());
    let provedor = campo(provedor);
    // Modelo sem provedor não vale nada: o gateway recusaria.
    let modelo = if provedor.is_some() {
        campo(modelo)
    } else {
        None
    };
    serde_json::json!({ "provedor": provedor, "modelo": modelo })
}

/// Lista digitada (vírgula ou linha) → itens sem espaços, vazios e repetidos.
pub fn separar_lista(texto: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for item in texto.split([',', '\n', ';']).map(str::trim) {
        if !item.is_empty() && !v.iter().any(|x| x.eq_ignore_ascii_case(item)) {
            v.push(item.to_string());
        }
    }
    v
}

/// Preferências → Modelo padrão: o modelo que os bots que "seguem o padrão"
/// (`provedor = "padrao"` no `bot.toml`) usam. Trocar aqui muda todos eles de uma vez.
#[component]
pub fn ModeloPadrao() -> impl IntoView {
    let provedores = RwSignal::new(Vec::<Provedor>::new());
    let provedor = RwSignal::new(String::new());
    let modelo = RwSignal::new(String::new());
    let modelos = RwSignal::new(Vec::<String>::new());
    let atual = RwSignal::new(None::<String>);
    let msg = RwSignal::new(None::<(bool, String)>);
    let carta = RwSignal::new(None::<Despedida>);
    let bot_da_carta = RwSignal::new("assistente".to_string());

    leptos::task::spawn_local(async move {
        if let Ok(r) = get_json_detalhado::<RespProvedores>("/api/v1/provedores").await {
            provedores.set(ordenar(r.provedores));
        }
        match ler_modelo_padrao().await {
            Ok(a) => {
                provedor.set(a.provedor.unwrap_or_default());
                modelo.set(a.modelo.unwrap_or_default());
                atual.set(a.padrao);
            }
            Err(e) => msg.set(Some((
                false,
                crate::tf!(
                    "não deu para ler o modelo padrão: {e}",
                    "could not read the default model: {e}"
                ),
            ))),
        }
    });
    // Modelos do provedor escolhido, para sugerir no campo (servidor fora do ar só tira a lista).
    Effect::new(move |_| {
        let p = provedor.get();
        modelos.set(Vec::new());
        if p.is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            let url = format!("/api/v1/provedores/{p}/modelos");
            if let Ok(r) = get_json_detalhado::<RespModelos>(&url).await {
                if provedor.get_untracked() == p {
                    modelos.set(r.modelos);
                }
            }
        });
    });

    let salvar = move |p: String, m: String| {
        msg.set(None);
        leptos::task::spawn_local(async move {
            match gravar_modelo_padrao(&p, &m).await.map(|r| {
                carta.set(r.despedida);
                r.padrao
            }) {
                Ok(a) => {
                    msg.set(Some((
                        true,
                        match &a {
                            Some(a) => crate::tf!("modelo padrão: {a}", "default model: {a}"),
                            None => crate::t!("sem modelo padrão", "no default model").into(),
                        },
                    )));
                    atual.set(a);
                }
                Err(e) => msg.set(Some((false, e))),
            }
        });
    };

    view! {
        <div data-teste="modelo-padrao" style="display:flex;flex-direction:column;gap:8px">
            <p style="margin:0">{crate::t!("Os bots que seguem o padrão (", "Bots that follow the default (")} <code>"provedor = \"padrao\""</code>
                {crate::t!(", como o criado pelo assistente inicial) usam este modelo. Trocar aqui muda todos eles.", ", like the one created by the setup assistant) use this model. Changing it here changes all of them.")}</p>
            <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
                <select class="input" data-teste="padrao-provedor" aria-label={crate::t!("Provedor padrão", "Default provider")} style="max-width:220px"
                    prop:value=move || provedor.get()
                    on:change=move |ev| { provedor.set(event_target_value(&ev)); modelo.set(String::new()); }>
                    <option value="">{crate::t!("(escolha o provedor)", "(choose the provider)")}</option>
                    {move || provedores.get().into_iter().map(|p| {
                        let n = p.nome.clone();
                        view! { <option value=n.clone()>{rotulo(&n)}</option> }
                    }).collect_view()}
                </select>
                <input class="input" data-teste="padrao-modelo" list="modelos-do-padrao"
                    placeholder={crate::t!("modelo (vazio = o da ficha)", "model (empty = the card's)")} style="min-width:240px;flex:1"
                    prop:value=move || modelo.get()
                    on:input=move |ev| modelo.set(event_target_value(&ev)) />
                <datalist id="modelos-do-padrao">
                    {move || modelos.get().into_iter().map(|m| view! { <option value=m /> }).collect_view()}
                </datalist>
                <button class="btn btn-sm btn-primary" data-teste="salvar-padrao"
                    disabled=move || provedor.get().is_empty()
                    on:click=move |_| salvar(provedor.get_untracked(), modelo.get_untracked())>
                    {crate::t!("Salvar", "Save")}</button>
                <button class="btn btn-sm" data-teste="tirar-padrao"
                    disabled=move || atual.get().is_none()
                    on:click=move |_| salvar(String::new(), String::new())>{crate::t!("Tirar", "Remove")}</button>
            </div>
            {move || msg.get().map(|(ok, t)| view! {
                <small role="status" style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</small>
            })}
            {move || carta.get().map(|d| {
                let pedir = {
                    let d = d.clone();
                    move |_| {
                        let d = d.clone();
                        let bot = bot_da_carta.get_untracked().trim().to_string();
                        carta.set(None);
                        leptos::task::spawn_local(async move {
                            let url = format!("/api/v1/bots/{}/executar", crate::auth::url_encode(&bot));
                            let corpo = corpo_da_carta(&d);
                            match post_json_detalhado::<_, serde_json::Value>(&url, &corpo).await {
                                Ok(_) => msg.set(Some((true, crate::t!(
                                    "Carta pedida. As skills chegam em rascunho em Skills, para você aprovar.",
                                    "Letter requested. The skills arrive as drafts in Skills, for you to approve."
                                ).into()))),
                                Err(e) => {
                                    // O aviso volta para tentar com outro bot.
                                    carta.set(Some(d));
                                    msg.set(Some((false, e)));
                                }
                            }
                        });
                    }
                };
                view! {
                    <div class="success-banner" role="status" data-teste="carta-de-despedida">
                        <p style="margin:0">{crate::tf!(
                            "O modelo antigo ({}) pode deixar uma carta de despedida: um guia de como trabalhava aqui, que vira skills em rascunho para o {} usar depois que você aprovar. Custa uma execução do modelo antigo.",
                            "The old model ({}) can leave a farewell letter: a guide to how it worked here, turned into draft skills for {} to use once you approve. It costs one run of the old model.",
                            d.de, d.para
                        )}</p>
                        <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
                            <input class="input" style="max-width:200px" aria-label={crate::t!("Bot que escreve a carta", "Bot that writes the letter")}
                                prop:value=move || bot_da_carta.get()
                                on:input=move |ev| bot_da_carta.set(event_target_value(&ev)) />
                            <button class="btn btn-sm btn-primary" prop:disabled=move || bot_da_carta.get().trim().is_empty()
                                on:click=pedir>{crate::t!("Pedir a carta", "Request the letter")}</button>
                            <button class="btn btn-sm" on:click=move |_| carta.set(None)>{crate::t!("Agora não", "Not now")}</button>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}

/// Lista de provedores com "testar", campo da chave e "procurar servidores locais".
#[component]
pub fn ListaProvedores(escolha: Escolha) -> impl IntoView {
    let lista = RwSignal::new(Vec::<Provedor>::new());
    let erro = RwSignal::new(None::<String>);
    let todos = RwSignal::new(false);
    let versao = RwSignal::new(0u32);

    Effect::new(move |_| {
        versao.track();
        leptos::task::spawn_local(async move {
            match get_json_detalhado::<RespProvedores>("/api/v1/provedores").await {
                Ok(r) => {
                    lista.set(ordenar(r.provedores));
                    erro.set(None);
                }
                Err(e) => erro.set(Some(crate::tf!(
                    "não deu para ler os provedores: {e}",
                    "could not read the providers: {e}"
                ))),
            }
        });
    });
    let recarregar = Callback::new(move |()| versao.update(|v| *v += 1));

    let visiveis = move || {
        let t = todos.get();
        lista
            .get()
            .into_iter()
            .filter(|p| t || principal(&p.nome))
            .map(|p| view! { <LinhaProvedor p=p escolha=escolha recarregar=recarregar /> })
            .collect_view()
    };

    view! {
        <div class="config-provedores" data-teste="provedores" style="display:flex;flex-direction:column;gap:8px">
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {visiveis}
            <div style="display:flex;gap:8px;flex-wrap:wrap">
                <button class="btn btn-sm" on:click=move |_| todos.update(|t| *t = !*t)>
                    {move || if todos.get() { {crate::t!("Mostrar só os principais", "Show only the main ones")} } else { {crate::t!("Mostrar todos", "Show all")} }}
                </button>
            </div>
            <ServidoresLocais recarregar=recarregar />
        </div>
    }
}

#[component]
fn LinhaProvedor(p: Provedor, escolha: Escolha, recarregar: Callback<()>) -> impl IntoView {
    let nome = p.nome.clone();
    let sit = situacao(&p);
    let valor = RwSignal::new(String::new());
    let msg = RwSignal::new(None::<(bool, String)>);
    let ocupado = RwSignal::new(false);
    let escolhido = {
        let n = nome.clone();
        move || escolha.provedor.get().as_deref() == Some(n.as_str())
    };

    let testar = {
        let nome = nome.clone();
        move |_| {
            let nome = nome.clone();
            ocupado.set(true);
            msg.set(None);
            leptos::task::spawn_local(async move {
                let url = format!("/api/v1/provedores/{nome}/modelos");
                match get_json_detalhado::<RespModelos>(&url).await {
                    Ok(r) if r.modelos.is_empty() => msg.set(Some((
                        false,
                        crate::t!(
                            "respondeu, mas sem nenhum modelo; baixe ou carregue um modelo",
                            "answered, but with no model; download or load a model"
                        )
                        .into(),
                    ))),
                    Ok(r) => {
                        msg.set(Some((
                            true,
                            crate::tf!("funciona: {} modelos", "works: {} models", r.modelos.len()),
                        )));
                        escolha.modelos.set(r.modelos);
                        escolha.provedor.set(Some(nome));
                    }
                    Err(e) => msg.set(Some((false, e))),
                }
                ocupado.set(false);
            });
        }
    };

    let campo_chave = match sit.clone() {
        Situacao::FaltaChave(n) if crate::nativo::no_desktop() => {
            let n2 = n.clone();
            let guardar = move |_| {
                let v = valor.get_untracked().trim().to_string();
                if v.is_empty() {
                    return;
                }
                let n = n2.clone();
                ocupado.set(true);
                msg.set(Some((
                    true,
                    crate::t!("guardando no cofre e reiniciando o gateway…", "saving in the vault and restarting the gateway…").into(),
                )));
                leptos::task::spawn_local(async move {
                    match guardar_chave(&n, &v).await {
                        Ok(()) => {
                            valor.set(String::new());
                            msg.set(Some((true, crate::t!("chave guardada; agora teste", "key saved; now test it").into())));
                            recarregar.run(());
                        }
                        Err(e) => msg.set(Some((false, e))),
                    }
                    ocupado.set(false);
                });
            };
            Some(
                view! {
                    <div style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                        <input class="input" type="password" autocomplete="off" data-teste="chave"
                            placeholder=crate::tf!("cole a {n}", "paste {n}")
                            prop:value=move || valor.get()
                            on:input=move |ev| valor.set(event_target_value(&ev))
                            style="min-width:260px;flex:1" />
                        <button class="btn btn-sm" data-teste="guardar-chave" on:click=guardar
                            disabled=move || ocupado.get()>{crate::t!("Guardar no cofre", "Save in the vault")}</button>
                    </div>
                    <small style="color:var(--ink-2)">{crate::t!("A chave fica no cofre do sistema, não em arquivo.", "The key stays in the system vault, not in a file.")}</small>
                }
                .into_any(),
            )
        }
        Situacao::FaltaChave(n) => Some(
            view! {
                <small style="color:var(--ink-2)">
                    {crate::t!("Ponha ", "Put ")} <code>{format!("{n}=...")}</code>
                    {crate::t!(" no arquivo de chaves do gateway (o ", " in the gateway keys file (Hermes' ")} <code>".env"</code> {crate::t!(" do Hermes, em ", ", in ")}
                    <code>"~/.hermes"</code> {crate::t!(" ou ", " or ")} <code>"HERMES_HOME"</code>
                    {crate::t!(") ou numa variável de ambiente do gateway.", ") or in a gateway environment variable.")}
                </small>
            }
            .into_any(),
        ),
        _ => None,
    };

    let selo = match &sit {
        Situacao::Pronto => crate::t!("chave pronta", "key ready").to_string(),
        Situacao::Local => crate::t!("sem chave (local)", "no key (local)").to_string(),
        Situacao::FaltaChave(n) => crate::tf!("falta {n}", "missing {n}"),
    };
    // O motivo detalhado só quando não é a falta da chave (essa a linha acima já explica).
    let problema = p
        .problema_da_chave
        .clone()
        .filter(|_| !matches!(sit, Situacao::FaltaChave(_)));
    let aviso = p.aviso.clone();

    view! {
        <div class="card" data-provedor=nome.clone()
            style=move || format!("padding:10px 12px;border:1px solid var(--border);border-radius:8px;display:flex;flex-direction:column;gap:6px;{}",
                if escolhido() { "outline:2px solid var(--accent-blue)" } else { "" })>
            <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                <strong>{rotulo(&nome)}</strong>
                <span class="badge">{selo}</span>
                <code style="color:var(--ink-2);font-size:12px">{p.endereco.clone()}</code>
                <span style="flex:1"></span>
                <button class="btn btn-sm" data-teste="testar" on:click=testar
                    disabled=move || ocupado.get()>{crate::t!("Testar", "Test")}</button>
            </div>
            {campo_chave}
            {problema.map(|t| view! { <small style="color:var(--ink-2)">{t}</small> })}
            {aviso.map(|t| view! { <small style="color:var(--err)">{t}</small> })}
            {move || msg.get().map(|(ok, t)| view! {
                <small role="status" data-teste="resultado"
                    style=if ok { "color:var(--ok)" } else { "color:var(--err)" }>{t}</small>
            })}
        </div>
    }
}

/// "Procurar servidores locais": Ollama, LM Studio, vLLM, llama.cpp... nesta máquina.
#[component]
fn ServidoresLocais(recarregar: Callback<()>) -> impl IntoView {
    let achados = RwSignal::new(None::<Vec<Achado>>);
    let msg = RwSignal::new(None::<String>);
    let procurando = RwSignal::new(false);

    let procurar = move |_| {
        procurando.set(true);
        msg.set(None);
        leptos::task::spawn_local(async move {
            match get_json_detalhado::<RespDescobrir>("/api/v1/provedores/descobrir").await {
                Ok(r) => achados.set(Some(r.achados)),
                Err(e) => msg.set(Some(e)),
            }
            procurando.set(false);
        });
    };

    let linhas = move || {
        achados.get().map(|l| {
            if l.is_empty() {
                return view! {
                    <p style="color:var(--ink-2)">{crate::t!("Nenhum servidor local respondeu (Ollama em 11434, LM Studio em 1234...).", "No local server answered (Ollama on 11434, LM Studio on 1234...).")}</p>
                }
                .into_any();
            }
            l.into_iter()
                .map(|a| {
                    let ficha = a.ficha.clone();
                    let adicionado = RwSignal::new(a.ja_cadastrado);
                    let adicionar = move |_| {
                        let ficha = ficha.clone();
                        leptos::task::spawn_local(async move {
                            match post_json_detalhado::<_, serde_json::Value>(
                                "/api/v1/provedores",
                                &ficha,
                            )
                            .await
                            {
                                Ok(_) => {
                                    adicionado.set(true);
                                    recarregar.run(());
                                }
                                Err(e) => msg.set(Some(e)),
                            }
                        });
                    };
                    view! {
                        <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                            <strong>{a.tipo.clone()}</strong>
                            <code style="font-size:12px">{a.endereco.clone()}</code>
                            <span style="color:var(--ink-2)">{crate::tf!("{} modelos", "{} models", a.modelos.len())}</span>
                            {move || if adicionado.get() {
                                view! { <span class="badge">{crate::t!("já na lista", "already in the list")}</span> }.into_any()
                            } else {
                                view! { <button class="btn btn-sm" on:click=adicionar.clone()>{crate::t!("Adicionar", "Add")}</button> }.into_any()
                            }}
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        })
    };

    view! {
        <div style="display:flex;flex-direction:column;gap:6px">
            <button class="btn btn-sm" data-teste="descobrir" style="align-self:flex-start"
                on:click=procurar disabled=move || procurando.get()>
                {move || if procurando.get() { {crate::t!("Procurando…", "Searching…")} } else { {crate::t!("Procurar servidores locais", "Find local servers")} }}
            </button>
            {linhas}
            {move || msg.get().map(|e| view! { <small style="color:var(--err)">{e}</small> })}
        </div>
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EstadoBusca {
    #[serde(default)]
    pub provedores: Vec<String>,
    #[serde(default)]
    pub searxng_url: Option<String>,
    #[serde(default)]
    pub searxng_ok: Option<bool>,
    #[serde(default)]
    pub searxng_erro: Option<String>,
}

/// Busca na web: o que o gateway vai usar, se o SearXNG responde e, no desktop, onde ele está
/// e a chave do Brave.
#[component]
pub fn ConfigBusca() -> impl IntoView {
    let estado = RwSignal::new(None::<EstadoBusca>);
    let erro = RwSignal::new(None::<String>);
    let url = RwSignal::new(String::new());
    let brave = RwSignal::new(String::new());
    let ocupado = RwSignal::new(false);
    let versao = RwSignal::new(0u32);
    let desktop = crate::nativo::no_desktop();

    Effect::new(move |_| {
        versao.track();
        leptos::task::spawn_local(async move {
            match get_json_detalhado::<EstadoBusca>("/api/v1/sistema/busca").await {
                Ok(e) => {
                    // `try_`: a pessoa pode ter saído da tela no meio do pedido.
                    if url.try_get_untracked().is_some_and(|u| u.is_empty()) {
                        url.set(e.searxng_url.clone().unwrap_or_default());
                    }
                    estado.set(Some(e));
                    erro.set(None);
                }
                Err(e) => erro.set(Some(e)),
            }
        });
    });

    let salvar_url = move |_| {
        ocupado.set(true);
        let u = url.get_untracked();
        leptos::task::spawn_local(async move {
            let r: Result<(), String> =
                crate::nativo::invocar("definir_busca", serde_json::json!({ "searxngUrl": u }))
                    .await;
            match r {
                Ok(()) => {
                    crate::nativo::esperar_gateway_voltar().await;
                    versao.update(|v| *v += 1);
                }
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };
    let salvar_brave = move |_| {
        let v = brave.get_untracked().trim().to_string();
        if v.is_empty() {
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match guardar_chave("BRAVE_API_KEY", &v).await {
                Ok(()) => {
                    brave.set(String::new());
                    versao.update(|n| *n += 1);
                }
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    view! {
        <div class="config-busca" data-teste="busca" style="display:flex;flex-direction:column;gap:8px">
            {move || estado.get().map(|e| {
                let st = match (e.searxng_ok, e.searxng_erro.clone()) {
                    (Some(true), _) => view! { <span style="color:var(--ok)" data-teste="searxng-ok">{crate::t!("SearXNG respondeu", "SearXNG answered")}</span> }.into_any(),
                    (Some(false), Some(m)) => view! { <span style="color:var(--err)" data-teste="searxng-erro">{m}</span> }.into_any(),
                    _ => view! { <span></span> }.into_any(),
                };
                view! {
                    <p>{crate::t!("Em uso: ", "In use: ")} <strong>{e.provedores.join(", ")}</strong></p>
                    {e.searxng_url.map(|u| view! { <p>{crate::t!("SearXNG em ", "SearXNG at ")} <code>{u}</code> ": " {st}</p> })}
                }
            })}
            {desktop.then(|| view! {
                <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                    {crate::t!("Endereço do SearXNG", "SearXNG address")}
                    <input class="input" data-teste="searxng-url" placeholder="http://127.0.0.1:8888"
                        prop:value=move || url.get()
                        on:input=move |ev| url.set(event_target_value(&ev)) style="min-width:260px;flex:1" />
                    <button class="btn btn-sm" on:click=salvar_url disabled=move || ocupado.get()>{crate::t!("Salvar", "Save")}</button>
                </label>
                <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                    {crate::t!("Chave do Brave (opcional)", "Brave key (optional)")}
                    <input class="input" type="password" autocomplete="off" placeholder="BRAVE_API_KEY"
                        prop:value=move || brave.get()
                        on:input=move |ev| brave.set(event_target_value(&ev)) style="min-width:220px;flex:1" />
                    <button class="btn btn-sm" on:click=salvar_brave disabled=move || ocupado.get()>{crate::t!("Guardar no cofre", "Save in the vault")}</button>
                </label>
            })}
            {(!desktop).then(|| view! {
                <small style="color:var(--ink-2)">
                    {crate::t!("No gateway, defina ", "On the gateway, set ")} <code>"ZYLOS_SEARXNG_URL"</code> {crate::t!(" (padrão ", " (default ")} <code>"http://127.0.0.1:8888"</code>
                    {crate::t!(", com ", ", with ")} <code>"json"</code> {crate::t!(" em ", " in ")} <code>"search.formats"</code> {crate::t!(") e, se quiser, ", ") and, if you want, ")}
                    <code>"BRAVE_API_KEY"</code> "."
                </small>
            })}
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
        </div>
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ItemExecutor {
    nome: String,
    ordem: Option<usize>,
    #[serde(default)]
    disponivel: bool,
    #[serde(default)]
    detalhe: String,
    #[serde(default)]
    como_resolver: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct RespExecutores {
    executores: Vec<ItemExecutor>,
    #[serde(default)]
    recomendacao: String,
}

/// Onde o código dos bots roda (`GET /api/v1/sistema/executores`).
#[component]
pub fn ConfigExecutores() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<RespExecutores, String>>);
    leptos::task::spawn_local(async move {
        estado.set(Some(
            get_json_detalhado::<RespExecutores>("/api/v1/sistema/executores").await,
        ));
    });
    view! {
        <div data-teste="executores" style="display:flex;flex-direction:column;gap:6px">
            {move || match estado.get() {
                None => view! { <p>{crate::t!("Verificando…", "Checking…")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => view! {
                    <p data-teste="recomendacao">{r.recomendacao.clone()}</p>
                    <ul style="margin:0;padding-left:18px">
                        {r.executores.into_iter().map(|e| view! {
                            <li>
                                <strong>{e.nome.clone()}</strong>": "
                                {if e.disponivel { {crate::t!("disponível", "available")} } else { {crate::t!("indisponível", "unavailable")} }}
                                {e.ordem.is_none().then_some(" (fora da escada)")}
                                {(!e.detalhe.is_empty()).then(|| format!(" · {}", e.detalhe))}
                                {e.como_resolver.filter(|_| !e.disponivel).map(|c| crate::tf!(" · para ligar: {c}", " · to enable: {c}"))}
                            </li>
                        }).collect_view()}
                    </ul>
                    <small style="color:var(--ink-2)">
                        {crate::t!("Para pacotes nativos (numpy, pandas) e Bash: instale o Docker Desktop ou prepare o WSL; sem eles, o modo leve (WASM) roda Python e JavaScript.", "For native packages (numpy, pandas) and Bash: install Docker Desktop or set up WSL; without them, the light mode (WASM) runs Python and JavaScript.")}
                    </small>
                }.into_any(),
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn listas_digitadas_viram_itens_limpos() {
        assert_eq!(
            separar_lista(" notepad, Excel\nnotepad ;; firefox "),
            vec!["notepad", "Excel", "firefox"]
        );
        assert!(separar_lista(" , \n").is_empty());
    }

    use super::*;

    #[test]
    fn carta_de_despedida_roda_com_o_modelo_antigo() {
        let r: ModeloPadrao = serde_json::from_value(serde_json::json!({
            "padrao": "b/novo", "provedor": "b", "modelo": "novo",
            "despedida": {"de": "a/velho", "para": "b/novo", "tarefa": "/despedida b/novo"}
        }))
        .unwrap();
        let d = r.despedida.unwrap();
        assert_eq!(
            corpo_da_carta(&d),
            serde_json::json!({"tarefa": "/despedida b/novo", "modelo": "a/velho"})
        );
        let sem: ModeloPadrao =
            serde_json::from_value(serde_json::json!({"padrao": null})).unwrap();
        assert!(sem.despedida.is_none());
    }

    #[test]
    fn corpo_do_modelo_padrao() {
        assert_eq!(
            corpo_padrao(" lmstudio ", "qwen"),
            serde_json::json!({"provedor": "lmstudio", "modelo": "qwen"})
        );
        assert_eq!(
            corpo_padrao("ollama", " "),
            serde_json::json!({"provedor": "ollama", "modelo": null})
        );
        assert_eq!(
            corpo_padrao("", "qwen"),
            serde_json::json!({"provedor": null, "modelo": null})
        );
        let r: ModeloPadrao = serde_json::from_value(serde_json::json!({
            "padrao": "openrouter/meta/llama-3", "provedor": "openrouter", "modelo": "meta/llama-3"
        }))
        .unwrap();
        assert_eq!(r.modelo.as_deref(), Some("meta/llama-3"));
    }

    fn p(nome: &str, chave: Option<&str>, pronta: bool) -> Provedor {
        Provedor {
            nome: nome.into(),
            endereco: "x".into(),
            nome_chave: chave.map(str::to_string),
            modelo_padrao: None,
            chave_pronta: pronta,
            problema_da_chave: None,
            aviso: None,
        }
    }

    #[test]
    fn principais_primeiro_na_ordem() {
        let l = ordenar(vec![
            p("groq", Some("G"), false),
            p("ollama", None, false),
            p("anthropic", Some("A"), true),
            p("gemini", Some("M"), false),
        ]);
        let n: Vec<&str> = l.iter().map(|p| p.nome.as_str()).collect();
        assert_eq!(n, ["anthropic", "ollama", "gemini", "groq"]);
        assert!(principal("nvidia") && !principal("groq"));
        assert_eq!(rotulo("openai-api"), "OpenAI");
        assert_eq!(rotulo("meu"), "meu");
    }

    #[test]
    fn situacao_do_provedor() {
        assert_eq!(situacao(&p("ollama", None, false)), Situacao::Local);
        assert_eq!(situacao(&p("a", Some("K"), true)), Situacao::Pronto);
        assert_eq!(
            situacao(&p("a", Some("K"), false)),
            Situacao::FaltaChave("K".into())
        );
    }

    #[test]
    fn modelo_barato_e_inicial() {
        let m: Vec<String> = ["claude-sonnet-4", "claude-haiku-4", "gpt-4o-mini"]
            .map(String::from)
            .to_vec();
        assert_eq!(
            barato_sugerido(&m, "claude-sonnet-4").as_deref(),
            Some("claude-haiku-4")
        );
        assert_eq!(
            barato_sugerido(&m, "claude-haiku-4").as_deref(),
            Some("gpt-4o-mini")
        );
        assert_eq!(barato_sugerido(&m[..1], "x"), None);
        assert_eq!(
            modelo_inicial(&m, Some("gpt-4o-mini")).as_deref(),
            Some("gpt-4o-mini")
        );
        assert_eq!(
            modelo_inicial(&m, Some("sumiu")).as_deref(),
            Some("claude-sonnet-4")
        );
        assert_eq!(modelo_inicial(&[], None), None);
    }
}
