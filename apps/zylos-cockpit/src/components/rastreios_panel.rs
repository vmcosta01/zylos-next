//! Rastreamento de sites (fase F7): começar um rastreamento, acompanhar e ler as páginas.
//!
//! Fala com `/api/v1/crawl`. [`pedido_do_formulario`] é pura e testada fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// O corpo do `POST /api/v1/crawl` a partir dos campos do formulário.
pub fn pedido_do_formulario(
    url: &str,
    profundidade: &str,
    max_paginas: &str,
    consulta: &str,
    excluir: &str,
) -> Result<Value, String> {
    let url = url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(crate::t!(
            "Digite uma URL que comece com http:// ou https://",
            "Type a URL that starts with http:// or https://"
        )
        .into());
    }
    let mut p = json!({"url": url});
    if let Ok(n) = profundidade.trim().parse::<u32>() {
        p["profundidade"] = json!(n);
    }
    if let Ok(n) = max_paginas.trim().parse::<u32>() {
        p["max_paginas"] = json!(n);
    }
    let c = consulta.trim();
    if !c.is_empty() {
        p["consulta"] = json!(c);
        p["modo"] = json!("melhor");
    }
    let ex: Vec<&str> = excluir
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if !ex.is_empty() {
        p["excluir"] = json!(ex);
    }
    Ok(p)
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Uma linha por seletor que o site quebrou e o zylos reencontrou.
fn trocas_da_pagina(p: &Value) -> Vec<String> {
    p["trocas"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| {
            format!(
                "{}: {} → {}",
                crate::t!(
                    "O site mudou e o campo foi reencontrado",
                    "The site changed and the field was found again"
                ),
                txt(&t["seletor"]),
                txt(&t["novo"])
            )
        })
        .collect()
}

#[component]
pub fn PainelRastreios() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let aberto = RwSignal::new(None::<Value>);
    let pagina = RwSignal::new(None::<Value>);
    let falha = RwSignal::new(None::<String>);
    let url = RwSignal::new(String::new());
    let profundidade = RwSignal::new("2".to_string());
    let max_paginas = RwSignal::new("30".to_string());
    let consulta = RwSignal::new(String::new());
    let excluir = RwSignal::new(String::new());

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/crawl").await {
                Ok(v) => lista.set(v["rastreamentos"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    carregar();

    let abrir = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let c = format!("/api/v1/crawl/{}?limite=200", crate::auth::url_encode(&id));
            match crate::gateway_http::get_json::<Value>(&c).await {
                Ok(v) => {
                    pagina.set(None);
                    aberto.set(Some(v));
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let comecar = move |_| {
        let corpo = match pedido_do_formulario(
            &url.get_untracked(),
            &profundidade.get_untracked(),
            &max_paginas.get_untracked(),
            &consulta.get_untracked(),
            &excluir.get_untracked(),
        ) {
            Ok(c) => c,
            Err(e) => {
                falha.set(Some(e));
                return;
            }
        };
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/crawl", &corpo).await {
                Ok(v) => {
                    carregar();
                    if let Some(id) = v["crawl_id"].as_str() {
                        abrir(id.to_string());
                    }
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let cancelar = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let c = format!("/api/v1/crawl/{}/cancelar", crate::auth::url_encode(&id));
            let _ = crate::gateway_http::post_json::<Value, Value>(&c, &json!({})).await;
            carregar();
            abrir(id);
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Rastreamentos", "Crawls")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                {move || lista.get().into_iter().map(|r| {
                    let id = txt(&r["id"]);
                    view! {
                        <button class="run-item" on:click=move |_| abrir(id.clone())>
                            <span class={format!("run-state run-{}", txt(&r["situacao"]))}>{txt(&r["situacao"])}</span>
                            " " <strong>{txt(&r["url"])}</strong>
                            <span class="muted">{crate::tf!("{} páginas", "{} pages", r["paginas"])}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="runs-timeline">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                <h3>{crate::t!("Novo rastreamento", "New crawl")}</h3>
                <div class="timeline-row">
                    <input class="input" placeholder="https://site.com/docs" aria-label={crate::t!("URL inicial", "Start URL")}
                        prop:value=move || url.get() on:input=move |ev| url.set(event_target_value(&ev)) />
                    <input class="input input-sm" aria-label={crate::t!("Profundidade", "Depth")} title={crate::t!("Profundidade", "Depth")}
                        prop:value=move || profundidade.get() on:input=move |ev| profundidade.set(event_target_value(&ev)) />
                    <input class="input input-sm" aria-label={crate::t!("Máximo de páginas", "Maximum pages")} title={crate::t!("Máximo de páginas", "Maximum pages")}
                        prop:value=move || max_paginas.get() on:input=move |ev| max_paginas.set(event_target_value(&ev)) />
                </div>
                <div class="timeline-row">
                    <input class="input" placeholder={crate::t!("Assunto (opcional): prioriza as páginas sobre ele", "Topic (optional): prioritizes the pages about it")} aria-label={crate::t!("Consulta", "Query")}
                        prop:value=move || consulta.get() on:input=move |ev| consulta.set(event_target_value(&ev)) />
                    <input class="input" placeholder={crate::t!("Excluir (globs, separados por vírgula)", "Exclude (globs, comma-separated)")} aria-label={crate::t!("Excluir", "Exclude")}
                        prop:value=move || excluir.get() on:input=move |ev| excluir.set(event_target_value(&ev)) />
                    <button class="btn btn-primary" on:click=comecar>{crate::t!("Rastrear", "Crawl")}</button>
                </div>
                <super::furtivo_painel::PainelFurtivo />
                <super::aprendidos_painel::PainelAprendidos />
                {move || aberto.get().map(|x| {
                    let id = txt(&x["id"]);
                    let id2 = id.clone();
                    let rodando = x["situacao"] == "rodando";
                    let itens = x["resultados"].as_array().cloned().unwrap_or_default().into_iter().map(|p| {
                        let p2 = p.clone();
                        view! {
                            <li class="timeline-step">
                                <button class="timeline-row link-like" on:click=move |_| pagina.set(Some(p2.clone()))>
                                    <span class="timeline-n">{format!("#{}", p["n"])}</span>
                                    <strong>{txt(&p["documento"]["titulo"])}</strong>
                                    <code>{txt(&p["url"])}</code>
                                    {(p["do_cache"] == true).then(|| view! { <span class="muted">"cache"</span> })}
                                    {(p["renderizada"] == true).then(|| view! { <span class="muted">{crate::t!("navegador", "browser")}</span> })}
                                </button>
                            </li>
                        }
                    }).collect_view();
                    view! {
                        <div>
                            <h3>{txt(&x["url"])}</h3>
                            <p class="muted">{format!(
                                "{} · {} páginas · {} na fila · {} erros{}",
                                txt(&x["situacao"]), x["paginas"], x["na_fila"], x["erros"],
                                x["motivo"].as_str().map(|m| format!(" · {m}")).unwrap_or_default()
                            )}</p>
                            {rodando.then(|| view! {
                                <div class="timeline-row">
                                    <button class="btn btn-sm" on:click=move |_| abrir(id.clone())>{crate::t!("Atualizar", "Refresh")}</button>
                                    <button class="btn btn-sm" on:click=move |_| cancelar(id2.clone())>{crate::t!("Cancelar", "Cancel")}</button>
                                </div>
                            })}
                            <ol class="timeline">{itens}</ol>
                        </div>
                    }
                })}
                {move || pagina.get().map(|p| view! {
                    <div class="crawl-page">
                        <h3>{txt(&p["documento"]["titulo"])}</h3>
                        <a href={txt(&p["url"])} target="_blank" rel="noopener noreferrer">{txt(&p["url"])}</a>
                        {p["ajustado"].as_str().filter(|t| !t.is_empty()).map(|t| view! {
                            <details open=true><summary>{crate::t!("Trecho sobre o assunto", "Excerpt about the topic")}</summary><pre class="tool-result">{t.to_string()}</pre></details>
                        })}
                        {trocas_da_pagina(&p).into_iter().map(|t| view! { <p class="muted">{t}</p> }).collect_view()}
                        <pre class="tool-result">{txt(&p["documento"]["markdown"])}</pre>
                    </div>
                })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trocas_viram_aviso() {
        let p = json!({"trocas": [{"campo": "preco", "seletor": ".p", "novo": "span.valor"}]});
        let t = trocas_da_pagina(&p);
        assert_eq!(t.len(), 1);
        assert!(t[0].ends_with(".p → span.valor"), "{}", t[0]);
        assert!(trocas_da_pagina(&json!({})).is_empty());
    }

    #[test]
    fn formulario_vira_pedido() {
        let p = pedido_do_formulario(" https://x.com/docs ", "3", "40", "preços", "**/blog/**, ")
            .unwrap();
        assert_eq!(p["url"], "https://x.com/docs");
        assert_eq!(p["profundidade"], 3);
        assert_eq!(p["max_paginas"], 40);
        assert_eq!(p["modo"], "melhor");
        assert_eq!(p["excluir"], json!(["**/blog/**"]));
        let p = pedido_do_formulario("https://x.com", "", "", "", "").unwrap();
        assert!(p.get("modo").is_none());
        assert!(pedido_do_formulario("x.com", "1", "1", "", "").is_err());
    }
}
