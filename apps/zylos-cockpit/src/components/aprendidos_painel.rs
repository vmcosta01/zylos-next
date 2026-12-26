//! "Sites que o zylos aprendeu a consultar" (F34.6): o que os bots da pessoa ensinaram com
//! `web.aprender`, com botão para esquecer. Só aparece quando há algum.

use leptos::prelude::*;
use serde_json::{json, Value};

use crate::gateway_http::{delete_json, get_json};

const ROTA: &str = "/api/v1/crawl/aprendidos";

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// O que se pode perguntar: `cidade, data`.
fn perguntas(a: &Value) -> String {
    let nomes: Vec<&str> = a["parametros"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    nomes.join(", ")
}

#[component]
pub fn PainelAprendidos() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let falha = RwSignal::new(None::<String>);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            // Sem a lista a tela segue igual: ela é um extra do rastreamento.
            if let Ok(v) = get_json::<Value>(ROTA).await {
                lista.set(v["aprendidos"].as_array().cloned().unwrap_or_default());
            }
        });
    };
    carregar();
    let esquecer = move |nome: String| {
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let rota = format!("{ROTA}/{}", crate::auth::url_encode(&nome));
            match delete_json::<Value, Value>(&rota, &json!({})).await {
                Ok(_) => carregar(),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    move || {
        let itens = lista.get();
        (!itens.is_empty()).then(|| view! {
            <details>
                <summary>{crate::t!("Sites que o zylos aprendeu a consultar", "Sites zylos learned to query")}</summary>
                <p class="muted">{crate::t!(
                    "Um bot aprendeu a fazer estas consultas e pode repeti-las quando você pedir. Esquecer apaga só o que foi aprendido, nada no site.",
                    "A bot learned these lookups and can repeat them when you ask. Forgetting deletes only what was learned, nothing on the site."
                )}</p>
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                {itens.into_iter().map(|a| {
                    let nome = txt(&a["nome"]);
                    let rotulo = crate::tf!("Esquecer {}", "Forget {}", nome);
                    view! {
                        <div class="timeline-row">
                            <strong>{nome.clone()}</strong>
                            <span>{txt(&a["descricao"])}</span>
                            <span class="muted">{txt(&a["site"])}</span>
                            <span class="muted">{crate::tf!("pergunta por: {}", "asks for: {}", perguntas(&a))}</span>
                            {(a["sem_navegador"] == true).then(|| view! { <span class="muted">{crate::t!("rápido, sem navegador", "fast, no browser")}</span> })}
                            <button class="btn btn-sm" aria-label=rotulo on:click=move |_| esquecer(nome.clone())>{crate::t!("Esquecer", "Forget")}</button>
                        </div>
                    }
                }).collect_view()}
            </details>
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parametros_viram_texto() {
        assert_eq!(
            perguntas(&json!({"parametros": ["cidade", "data"]})),
            "cidade, data"
        );
        assert_eq!(perguntas(&json!({})), "");
    }
}
