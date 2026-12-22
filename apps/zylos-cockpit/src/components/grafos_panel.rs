//! Grafos explícitos (F25.1c) com time-travel: criar um grafo em JSON, rodar threads,
//! responder às interrupções e navegar pelos checkpoints (ver o estado de qualquer passo,
//! editar e seguir dali num ramo novo).
//!
//! Fala com `/api/v1/grafos`. [`ramos`], [`mudancas`] e [`entrada_da_thread`] são puras e
//! testadas fora do navegador.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::{json, Map, Value};

/// Os checkpoints em árvore: cada um com a profundidade do ramo (0 no ramo principal; um
/// filho que não é o primeiro do pai abre um ramo e ganha +1). Ordem: do mais antigo ao mais
/// novo, filhos logo depois do pai.
pub fn ramos(checkpoints: &[Value]) -> Vec<(usize, Value)> {
    let mut filhos: HashMap<String, Vec<&Value>> = HashMap::new();
    let ids: std::collections::HashSet<&str> = checkpoints
        .iter()
        .filter_map(|c| c["id"].as_str())
        .collect();
    let mut raizes = Vec::new();
    for c in checkpoints {
        match c["pai"].as_str().filter(|p| ids.contains(p)) {
            Some(p) => filhos.entry(p.to_string()).or_default().push(c),
            None => raizes.push(c),
        }
    }
    let mut saida = Vec::new();
    // Pilha: (checkpoint, profundidade). O primeiro filho continua o ramo.
    let mut pilha: Vec<(&Value, usize)> = raizes.into_iter().rev().map(|c| (c, 0)).collect();
    while let Some((c, d)) = pilha.pop() {
        saida.push((d, c.clone()));
        if let Some(fs) = c["id"].as_str().and_then(|id| filhos.get(id)) {
            // A continuação vem primeiro e os ramos depois dela (pilha: ordem inversa).
            for (i, f) in fs.iter().enumerate().rev() {
                pilha.push((f, if i == 0 { d } else { d + 1 }));
            }
        }
    }
    saida
}

/// Só os campos que mudaram entre o estado do checkpoint e o editado (o servidor junta pelos
/// redutores; mandar tudo duplicaria as listas de `acrescentar`). Campo apagado vira `null`.
pub fn mudancas(antes: &Value, editado: &str) -> Result<Value, String> {
    let depois: Value = serde_json::from_str(editado).map_err(|e| format!("JSON inválido: {e}"))?;
    let Value::Object(d) = &depois else {
        return Err("o estado é um objeto JSON".into());
    };
    let vazio = Map::new();
    let a = antes.as_object().unwrap_or(&vazio);
    let mut m = Map::new();
    for (k, v) in d {
        if a.get(k) != Some(v) {
            m.insert(k.clone(), v.clone());
        }
    }
    for k in a.keys() {
        if !d.contains_key(k) {
            m.insert(k.clone(), Value::Null);
        }
    }
    if m.is_empty() {
        return Err("nada mudou".into());
    }
    Ok(Value::Object(m))
}

/// O corpo do `POST .../threads` a partir do campo de entrada (JSON; vazio é `{}`).
pub fn entrada_da_thread(texto: &str, thread: &str) -> Result<Value, String> {
    let t = texto.trim();
    let entrada: Value = if t.is_empty() {
        json!({})
    } else {
        serde_json::from_str(t).map_err(|e| format!("entrada: JSON inválido: {e}"))?
    };
    if !entrada.is_object() {
        return Err("entrada: um objeto com os campos do estado".into());
    }
    let mut c = json!({ "entrada": entrada });
    let th = thread.trim();
    if !th.is_empty() {
        c["thread"] = json!(th);
    }
    Ok(c)
}

fn txt(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        outro => outro.to_string(),
    }
}

fn bonito(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

const EXEMPLO: &str = r#"{
  "nos": {
    "escrever": {"tipo": "modelo", "bot": "assistente", "prompt": "Escreva um parágrafo sobre {tema}.", "saida": "texto"},
    "aprovar": {"tipo": "humano", "pergunta": "Publicar este texto? {texto}", "campo": "ok"}
  },
  "entrada": "escrever",
  "arestas": [
    {"de": "escrever", "para": "aprovar"},
    {"de": "aprovar", "se": [{"campo": "ok", "igual": "não", "para": "escrever"}], "senao": "fim"}
  ]
}"#;

#[component]
pub fn PainelGrafos() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let grafo = RwSignal::new(None::<String>);
    let threads = RwSignal::new(Vec::<Value>::new());
    let thread = RwSignal::new(None::<String>);
    let atual = RwSignal::new(None::<Value>);
    let historico = RwSignal::new(Vec::<Value>::new());
    let escolhido = RwSignal::new(None::<Value>);
    let editado = RwSignal::new(String::new());
    let resposta = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let nome_novo = RwSignal::new(String::new());
    let json_novo = RwSignal::new(EXEMPLO.to_string());
    let entrada = RwSignal::new("{\"tema\": \"\"}".to_string());
    let nome_thread = RwSignal::new(String::new());

    let base = move || {
        grafo
            .get_untracked()
            .map(|g| format!("/api/v1/grafos/{}", crate::auth::url_encode(&g)))
    };

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/grafos").await {
                Ok(v) => lista.set(v["grafos"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    carregar();

    let carregar_threads = move || {
        let Some(b) = base() else { return };
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>(&format!("{b}/threads")).await {
                Ok(v) => threads.set(v["threads"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    // Lê a thread e o histórico; enquanto roda, volta a ler a cada segundo.
    let abrir_thread = move |t: String| {
        let Some(b) = base() else { return };
        thread.set(Some(t.clone()));
        wasm_bindgen_futures::spawn_local(async move {
            let tt = crate::auth::url_encode(&t);
            for _ in 0..600 {
                if thread.get_untracked().as_deref() != Some(t.as_str()) {
                    return;
                }
                let v = match crate::gateway_http::get_json::<Value>(&format!("{b}/threads/{tt}"))
                    .await
                {
                    Ok(v) => v,
                    Err(e) => {
                        falha.set(Some(e));
                        return;
                    }
                };
                let rodando = v["rodando"] == true;
                atual.set(Some(v));
                if let Ok(h) =
                    crate::gateway_http::get_json::<Value>(&format!("{b}/threads/{tt}/historico"))
                        .await
                {
                    historico.set(h["checkpoints"].as_array().cloned().unwrap_or_default());
                }
                if !rodando {
                    carregar_threads();
                    return;
                }
                gloo_timers::future::TimeoutFuture::new(1000).await;
            }
        });
    };

    let abrir_grafo = move |id: String| {
        grafo.set(Some(id));
        thread.set(None);
        atual.set(None);
        historico.set(Vec::new());
        escolhido.set(None);
        carregar_threads();
    };

    let criar = move |_| {
        let g: Value = match serde_json::from_str(&json_novo.get_untracked()) {
            Ok(g) => g,
            Err(e) => {
                falha.set(Some(format!("JSON do grafo inválido: {e}")));
                return;
            }
        };
        let corpo = json!({"nome": nome_novo.get_untracked(), "grafo": g});
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/grafos", &corpo).await {
                Ok(v) => {
                    carregar();
                    if let Some(id) = v["id"].as_str() {
                        abrir_grafo(id.to_string());
                    }
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let rodar = move |_| {
        let Some(b) = base() else { return };
        let corpo = match entrada_da_thread(&entrada.get_untracked(), &nome_thread.get_untracked())
        {
            Ok(c) => c,
            Err(e) => {
                falha.set(Some(e));
                return;
            }
        };
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>(&format!("{b}/threads"), &corpo)
                .await
            {
                Ok(v) => {
                    if let Some(t) = v["thread"].as_str() {
                        abrir_thread(t.to_string());
                    }
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    // Segue a thread: do mais recente (com a resposta, se houver) ou de um checkpoint.
    let seguir = move |checkpoint: Option<String>, com_resposta: bool| {
        let (Some(b), Some(t)) = (base(), thread.get_untracked()) else {
            return;
        };
        let mut corpo = json!({});
        if let Some(c) = checkpoint {
            corpo["checkpoint"] = json!(c);
        }
        if com_resposta {
            let r = resposta.get_untracked();
            // Texto simples vira string; JSON válido vai como está.
            corpo["resposta"] = serde_json::from_str(&r).unwrap_or(json!(r));
        }
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let u = format!("{b}/threads/{}/retomar", crate::auth::url_encode(&t));
            match crate::gateway_http::post_json::<Value, Value>(&u, &corpo).await {
                Ok(_) => {
                    resposta.set(String::new());
                    escolhido.set(None);
                    abrir_thread(t);
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    // Edita o estado no checkpoint escolhido e segue do checkpoint novo.
    let editar_e_seguir = move |_| {
        let (Some(b), Some(t), Some(c)) =
            (base(), thread.get_untracked(), escolhido.get_untracked())
        else {
            return;
        };
        let valores = match mudancas(&c["estado"], &editado.get_untracked()) {
            Ok(v) => v,
            Err(e) => {
                falha.set(Some(e));
                return;
            }
        };
        let corpo = json!({"checkpoint": c["id"], "valores": valores});
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let u = format!("{b}/threads/{}/estado", crate::auth::url_encode(&t));
            match crate::gateway_http::post_json::<Value, Value>(&u, &corpo).await {
                Ok(v) => match v["checkpoint"]["id"].as_str() {
                    Some(novo) => seguir(Some(novo.to_string()), false),
                    None => falha.set(Some("o servidor não devolveu o checkpoint".into())),
                },
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let cancelar = move |_| {
        let (Some(b), Some(t)) = (base(), thread.get_untracked()) else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let u = format!("{b}/threads/{}/cancelar", crate::auth::url_encode(&t));
            let _ = crate::gateway_http::post_json::<Value, Value>(&u, &json!({})).await;
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Grafos", "Graphs")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                {move || lista.get().into_iter().map(|g| {
                    let id = txt(&g["id"]);
                    view! {
                        <button class="run-item" on:click=move |_| abrir_grafo(id.clone())>
                            <strong>{txt(&g["nome"])}</strong>
                            <span class="muted">{format!("{} nós", g["nos"])}</span>
                        </button>
                    }
                }).collect_view()}
                <details>
                    <summary>{crate::t!("Novo grafo", "New graph")}</summary>
                    <input class="input" placeholder={crate::t!("Nome", "Name")} aria-label={crate::t!("Nome do grafo", "Graph name")}
                        prop:value=move || nome_novo.get() on:input=move |ev| nome_novo.set(event_target_value(&ev)) />
                    <textarea class="input" rows="14" aria-label={crate::t!("Grafo em JSON", "Graph as JSON")}
                        prop:value=move || json_novo.get() on:input=move |ev| json_novo.set(event_target_value(&ev)) />
                    <button class="btn btn-primary" on:click=criar>{crate::t!("Criar", "Create")}</button>
                </details>
            </div>
            <div class="runs-timeline">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                {move || grafo.get().map(|_| view! {
                    <div>
                        <h3>{crate::t!("Threads", "Threads")}</h3>
                        <div class="timeline-row">
                            {move || threads.get().into_iter().map(|t| {
                                let id = txt(&t["thread"]);
                                let id2 = id.clone();
                                let parada = !t["interrupcao"].is_null();
                                view! {
                                    <button class="btn btn-sm" on:click=move |_| abrir_thread(id.clone())>
                                        {id2}{parada.then_some(" ⏸")}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="timeline-row">
                            <input class="input" aria-label={crate::t!("Entrada (JSON)", "Input (JSON)")} title={crate::t!("Entrada (JSON com os campos do estado)", "Input (JSON with the state fields)")}
                                prop:value=move || entrada.get() on:input=move |ev| entrada.set(event_target_value(&ev)) />
                            <input class="input input-sm" placeholder={crate::t!("thread (opcional)", "thread (optional)")} aria-label={crate::t!("Nome da thread", "Thread name")}
                                prop:value=move || nome_thread.get() on:input=move |ev| nome_thread.set(event_target_value(&ev)) />
                            <button class="btn btn-primary" on:click=rodar>{crate::t!("Rodar", "Run")}</button>
                        </div>
                    </div>
                })}
                {move || atual.get().map(|a| {
                    let rodando = a["rodando"] == true;
                    let interrupcao = a["resumo"]["interrupcao"].clone();
                    view! {
                        <div>
                            <h3>{format!("Thread {}", txt(&a["resumo"]["thread"]))}</h3>
                            <p class="muted">{format!(
                                "{} · passo {} · próximos: {}",
                                if rodando { "rodando" } else if !interrupcao.is_null() { "esperando você" } else { "parada" },
                                a["resumo"]["passo"],
                                txt(&a["resumo"]["proximos"]),
                            )}</p>
                            {rodando.then(|| view! { <button class="btn btn-sm" on:click=cancelar>{crate::t!("Cancelar", "Cancel")}</button> })}
                            {(!interrupcao.is_null()).then(|| view! {
                                <div class="timeline-row">
                                    <strong>{txt(&interrupcao["pergunta"])}</strong>
                                    <input class="input" placeholder={crate::t!("Sua resposta", "Your answer")} aria-label={crate::t!("Resposta", "Answer")}
                                        prop:value=move || resposta.get() on:input=move |ev| resposta.set(event_target_value(&ev)) />
                                    <button class="btn btn-primary" on:click=move |_| seguir(None, true)>{crate::t!("Responder e seguir", "Answer and continue")}</button>
                                </div>
                            })}
                            <details><summary>{crate::t!("Estado atual", "Current state")}</summary><pre class="tool-result">{bonito(&a["estado"])}</pre></details>
                        </div>
                    }
                })}
                {move || (!historico.get().is_empty()).then(|| {
                    let h = historico.get();
                    let itens = ramos(&h).into_iter().map(|(d, c)| {
                        let c2 = c.clone();
                        let marcado = escolhido.get().is_some_and(|e| e["id"] == c["id"]);
                        let escritos: Vec<String> = c["escritas"].as_array().map(|v| v.iter().filter_map(|e| e[0].as_str().map(str::to_string)).collect()).unwrap_or_default();
                        view! {
                            <li class="timeline-step" style={format!("margin-left:{}rem", d * 2)}>
                                <button class={if marcado { "timeline-row link-like active" } else { "timeline-row link-like" }}
                                    on:click=move |_| {
                                        editado.set(bonito(&c2["estado"]));
                                        escolhido.set(Some(c2.clone()));
                                    }>
                                    <span class="timeline-n">{format!("#{}", c["passo"])}</span>
                                    <span>{txt(&c["fonte"])}</span>
                                    <strong>{escritos.join(", ")}</strong>
                                    <span class="muted">{format!("→ {}", txt(&c["proximos"]))}</span>
                                    {(d > 0).then_some(view! { <span class="muted">{crate::t!("ramo", "branch")}</span> })}
                                </button>
                            </li>
                        }
                    }).collect_view();
                    view! {
                        <div>
                            <h3>{crate::t!("Linha do tempo (checkpoints)", "Timeline (checkpoints)")}</h3>
                            <p class="muted">{crate::t!("Escolha um passo para ver o estado. Edite e siga dali: os passos novos formam outro ramo e o antigo continua aqui.", "Pick a step to see its state. Edit and continue from there: the new steps form another branch and the old one stays here.")}</p>
                            <ol class="timeline">{itens}</ol>
                        </div>
                    }
                })}
                {move || escolhido.get().map(|c| {
                    let id = txt(&c["id"]);
                    view! {
                        <div class="crawl-page">
                            <h4>{format!("Estado no passo {}", c["passo"])}</h4>
                            <textarea class="input" rows="14" aria-label={crate::t!("Estado do checkpoint", "Checkpoint state")}
                                prop:value=move || editado.get() on:input=move |ev| editado.set(event_target_value(&ev)) />
                            <div class="timeline-row">
                                <button class="btn btn-sm" on:click=move |_| seguir(Some(id.clone()), false)>{crate::t!("Seguir daqui sem mudar", "Continue from here unchanged")}</button>
                                <button class="btn btn-primary" on:click=editar_e_seguir>{crate::t!("Salvar a edição e seguir", "Save the edit and continue")}</button>
                            </div>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramos_poe_o_ramo_novo_recuado() {
        let cps = vec![
            json!({"id": "a", "pai": null}),
            json!({"id": "b", "pai": "a"}),
            json!({"id": "c", "pai": "b"}),
            json!({"id": "e", "pai": "a"}),
            json!({"id": "f", "pai": "e"}),
        ];
        let r: Vec<(usize, String)> = ramos(&cps)
            .into_iter()
            .map(|(d, c)| (d, txt(&c["id"])))
            .collect();
        assert_eq!(
            r,
            vec![
                (0, "a".into()),
                (0, "b".into()),
                (0, "c".into()),
                (1, "e".into()),
                (1, "f".into())
            ]
        );
    }

    #[test]
    fn mudancas_manda_so_o_que_mudou() {
        let antes = json!({"texto": "v1", "rascunhos": ["v1"], "n": 1});
        let m = mudancas(&antes, r#"{"texto": "v2", "rascunhos": ["v1"]}"#).unwrap();
        assert_eq!(m, json!({"texto": "v2", "n": null}));
        assert!(mudancas(&antes, &antes.to_string()).is_err());
        assert!(mudancas(&antes, "[1]").is_err());
        assert!(mudancas(&antes, "{").is_err());
    }

    #[test]
    fn entrada_da_thread_confere_o_json() {
        assert_eq!(
            entrada_da_thread("", "t1").unwrap(),
            json!({"entrada": {}, "thread": "t1"})
        );
        assert_eq!(
            entrada_da_thread(r#"{"tema": "x"}"#, " ").unwrap(),
            json!({"entrada": {"tema": "x"}})
        );
        assert!(entrada_da_thread("[1]", "").is_err());
    }
}
