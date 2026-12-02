//! Logs do app desktop na aba Logs (19.E4): o arquivo do dia do desktop ou do gateway
//! embutido, lidos pelo comando `ler_logs` (já mascarados). No navegador não aparece.

use leptos::prelude::*;
use serde_json::json;

use crate::nativo::{invocar, no_desktop};

/// Quantas linhas pedir.
const LINHAS: usize = 400;

#[component]
pub fn LogsDoApp() -> impl IntoView {
    if !no_desktop() {
        return ().into_any();
    }
    let fonte = RwSignal::new("gateway".to_string());
    let linhas = RwSignal::new(Vec::<String>::new());
    let erro = RwSignal::new(None::<String>);
    let carregar = move || {
        let f = fonte.get_untracked();
        leptos::task::spawn_local(async move {
            match invocar::<Vec<String>>("ler_logs", json!({ "fonte": f, "linhas": LINHAS })).await
            {
                Ok(mut l) => {
                    // Mais novas primeiro: é o que se procura ao abrir a aba.
                    l.reverse();
                    linhas.set(l);
                    erro.set(None);
                }
                Err(e) => erro.set(Some(e)),
            }
        });
    };
    carregar();
    view! {
        <section class="card" data-teste="logs-do-app" style="margin-bottom:16px">
            <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin-bottom:8px">
                <strong>{crate::t!("Logs do app", "App logs")}</strong>
                <select class="input" data-teste="fonte-log" aria-label={crate::t!("Qual log", "Which log")}
                    on:change=move |ev| { fonte.set(event_target_value(&ev)); carregar(); }>
                    <option value="gateway" selected>{crate::t!("Gateway", "Gateway")}</option>
                    <option value="desktop">{crate::t!("Desktop", "Desktop")}</option>
                </select>
                <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                <button class="btn btn-sm" on:click=move |_| leptos::task::spawn_local(async {
                    let _: Result<(), String> = invocar("abrir_pasta_logs", json!({})).await;
                })>{crate::t!("Abrir a pasta", "Open the folder")}</button>
                <span class="muted" style="font-size:12px">
                    {move || crate::tf!("últimas {} linhas, mais novas primeiro; chaves e tokens mascarados", "last {} lines, newest first; keys and tokens masked", linhas.get().len())}
                </span>
            </div>
            {move || erro.get().map(|e| view! { <p role="alert" style="color:var(--err)">{e}</p> })}
            <pre data-teste="linhas-log" style="max-height:360px;overflow:auto;font-size:12px;margin:0;white-space:pre-wrap">
                {move || linhas.get().join("\n")}
            </pre>
        </section>
    }
    .into_any()
}
