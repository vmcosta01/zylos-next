//! Documentos para RAG (fase F10): coleções, envio de arquivos, busca híbrida e
//! importação das páginas de um rastreamento.
//!
//! Fala com `/api/v1/documentos`. [`como_veio`] é pura e testada fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Como um trecho foi achado: por palavras, por significado ou pelos dois.
pub fn como_veio(item: &Value) -> &'static str {
    match (
        item["por_palavras"].is_u64(),
        item["por_significado"].is_u64(),
    ) {
        (true, true) => crate::t!("palavras e significado", "words and meaning"),
        (true, false) => "palavras",
        (false, true) => "significado",
        _ => "",
    }
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn base(col: &str) -> String {
    format!(
        "/api/v1/documentos/colecoes/{}",
        crate::auth::url_encode(col)
    )
}

/// A coleção a abrir: a atual se ela existe, senão a primeira da lista, senão a padrão
/// (onde o primeiro documento colado vai cair).
pub fn escolher_colecao(lista: &[Value], atual: &str) -> String {
    if lista.iter().any(|c| txt(&c["nome"]) == atual) {
        return atual.to_string();
    }
    lista
        .first()
        .map(|c| txt(&c["nome"]))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| atual.to_string())
}

/// Onde o trecho está, para a citação: `manual.pdf › Garantia · p. 3`.
pub fn citacao(a: &Value) -> String {
    let mut s = txt(&a["documento"]);
    if !txt(&a["secao"]).is_empty() {
        s.push_str(&format!(" › {}", txt(&a["secao"])));
    }
    if let Some(p) = a["pagina"].as_u64() {
        s.push_str(&format!(" · p. {p}"));
    }
    s
}

#[component]
pub fn PainelDocumentos() -> impl IntoView {
    let colecoes = RwSignal::new(Vec::<Value>::new());
    let modelo = RwSignal::new(String::new());
    let aberta = RwSignal::new("documentos".to_string());
    let documentos = RwSignal::new(Vec::<Value>::new());
    let consulta = RwSignal::new(String::new());
    let achados = RwSignal::new(Vec::<Value>::new());
    let nome = RwSignal::new(String::new());
    let texto = RwSignal::new(String::new());
    let crawl = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let aviso = RwSignal::new(None::<String>);

    let msg = |e: String| crate::ui_error::user_message(&e);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            let lista =
                match crate::gateway_http::get_json::<Value>("/api/v1/documentos/colecoes").await {
                    Ok(v) => {
                        let l = v["colecoes"].as_array().cloned().unwrap_or_default();
                        colecoes.set(l.clone());
                        modelo.set(txt(&v["modelo"]));
                        l
                    }
                    Err(e) => {
                        falha.set(Some(msg(e)));
                        return;
                    }
                };
            // Só pede os documentos de uma coleção que existe (antes pedia
            // `/colecoes/documentos` num índice vazio e levava 404).
            let c = escolher_colecao(&lista, &aberta.get_untracked());
            aberta.set(c.clone());
            if !lista.iter().any(|x| txt(&x["nome"]) == c) {
                documentos.set(Vec::new());
                return;
            }
            match crate::gateway_http::get_json::<Value>(&base(&c)).await {
                Ok(v) => documentos.set(v["documentos"].as_array().cloned().unwrap_or_default()),
                Err(_) => documentos.set(Vec::new()),
            }
        });
    };
    carregar();

    let postar = move |caminho: String, corpo: Value, ok: &'static str| {
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>(&caminho, &corpo).await {
                Ok(v) => {
                    let extra = if v["indexadas"].is_u64() {
                        crate::tf!(
                            " {} páginas novas, {} sem mudança.",
                            " {} new pages, {} unchanged.",
                            v["indexadas"],
                            v["sem_mudanca"]
                        )
                    } else {
                        String::new()
                    };
                    aviso.set(Some(format!("{ok}{extra}")));
                }
                Err(e) => falha.set(Some(msg(e))),
            }
            carregar();
        });
    };

    let enviar = move |_| {
        let (n, t) = (nome.get_untracked(), texto.get_untracked());
        if n.trim().is_empty() || t.trim().is_empty() {
            falha.set(Some(
                crate::t!(
                    "Dê um nome (como manual.md) e cole o texto.",
                    "Give it a name (like manual.md) and paste the text."
                )
                .into(),
            ));
            return;
        }
        postar(
            format!("{}/documentos", base(&aberta.get_untracked())),
            json!({"nome": n.trim(), "texto": t}),
            "Documento indexado.",
        );
    };

    let buscar = move |_| {
        let q = consulta.get_untracked();
        if q.trim().is_empty() {
            return;
        }
        let c = aberta.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>(
                &format!("{}/buscar", base(&c)),
                &json!({"consulta": q, "limite": 8}),
            )
            .await
            {
                Ok(v) => {
                    falha.set(None);
                    achados.set(v["itens"].as_array().cloned().unwrap_or_default());
                }
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Documentos", "Documents")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                <p class="muted">{move || crate::tf!("Embeddings: {}", "Embeddings: {}", modelo.get())}</p>
                {move || colecoes.get().into_iter().map(|c| {
                    let n = txt(&c["nome"]);
                    let n2 = n.clone();
                    view! {
                        <button class="run-item" class:ativo=move || aberta.get() == n2
                            on:click=move |_| { aberta.set(n.clone()); achados.set(Vec::new()); carregar(); }>
                            <strong>{txt(&c["nome"])}</strong>
                            <span class="muted">{crate::tf!("{} documentos · {} pedaços", "{} documents · {} chunks", c["documentos"], c["pedacos"])}</span>
                        </button>
                    }
                }).collect_view()}
                <label class="muted">{crate::t!("Coleção", "Collection")}
                    <input class="input" aria-label={crate::t!("Coleção", "Collection")} prop:value=move || aberta.get()
                        on:change=move |ev| { aberta.set(event_target_value(&ev)); carregar(); } />
                </label>
                <details>
                    <summary>{crate::t!("Adicionar documento", "Add document")}</summary>
                    <input class="input" placeholder="manual.md" aria-label={crate::t!("Nome do documento", "Document name")}
                        prop:value=move || nome.get() on:input=move |ev| nome.set(event_target_value(&ev)) />
                    <textarea class="input" rows="8" aria-label={crate::t!("Texto do documento", "Document text")} placeholder={crate::t!("Markdown, texto ou HTML", "Markdown, text or HTML")}
                        prop:value=move || texto.get() on:input=move |ev| texto.set(event_target_value(&ev)) />
                    <button class="btn btn-sm btn-primary" on:click=enviar>{crate::t!("Indexar", "Index")}</button>
                </details>
                <details>
                    <summary>{crate::t!("Importar um rastreamento", "Import a crawl")}</summary>
                    <input class="input" placeholder={crate::t!("id do rastreamento", "crawl id")} aria-label={crate::t!("Id do rastreamento", "Crawl id")}
                        prop:value=move || crawl.get() on:input=move |ev| crawl.set(event_target_value(&ev)) />
                    <button class="btn btn-sm" on:click=move |_| postar(
                        format!("{}/importar-rastreio", base(&aberta.get_untracked())),
                        json!({"crawl_id": crawl.get_untracked().trim()}),
                        "Rastreamento importado.",
                    )>{crate::t!("Importar", "Import")}</button>
                </details>
                <button class="btn btn-sm" title={crate::t!("Refaz os vetores com o modelo de embeddings atual", "Rebuilds the vectors with the current embeddings model")}
                    on:click=move |_| postar(format!("{}/reindexar", base(&aberta.get_untracked())), json!({}), "Coleção reindexada.")>
                    {crate::t!("Reindexar", "Reindex")}
                </button>
            </div>
            <div class="runs-detail">
                {move || falha.get().map(|f| view! { <div class="alert alert-error" role="alert">{f}</div> })}
                {move || aviso.get().map(|a| view! { <div class="alert" role="status">{a}</div> })}
                <div class="timeline-row">
                    <input class="input" placeholder={crate::t!("Pergunte aos documentos", "Ask the documents")} aria-label={crate::t!("Busca", "Search")}
                        prop:value=move || consulta.get() on:input=move |ev| consulta.set(event_target_value(&ev))
                        on:keydown=move |ev| if ev.key() == "Enter" { buscar(()) } />
                    <button class="btn btn-primary" on:click=move |_| buscar(())>{crate::t!("Buscar", "Search")}</button>
                </div>
                <ol class="doc-achados">
                    {move || achados.get().into_iter().map(|a| {
                        let onde = citacao(&a);
                        view! {
                            <li>
                                <div><strong>{onde}</strong> " " <span class="muted">{como_veio(&a)}</span></div>
                                <p class="doc-trecho">{txt(&a["texto"])}</p>
                            </li>
                        }
                    }).collect_view()}
                </ol>
                <h3>{move || crate::tf!("Documentos em {}", "Documents in {}", aberta.get())}</h3>
                <ul>
                    {move || documentos.get().into_iter().map(|d| view! {
                        <li>{txt(&d["nome"])} " " <span class="muted">{crate::tf!("{} pedaços · {}", "{} chunks · {}", d["pedacos"], txt(&d["origem"]))}</span></li>
                    }).collect_view()}
                </ul>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diz_como_o_trecho_foi_achado() {
        assert_eq!(
            como_veio(&json!({"por_palavras": 1, "por_significado": 3})),
            "palavras e significado"
        );
        assert_eq!(como_veio(&json!({"por_significado": 2})), "significado");
        assert_eq!(como_veio(&json!({"por_palavras": 2})), "palavras");
        assert_eq!(como_veio(&json!({})), "");
    }

    #[test]
    fn colecao_que_nao_existe_cai_na_primeira() {
        let lista = vec![json!({"nome": "contratos"}), json!({"nome": "manuais"})];
        assert_eq!(escolher_colecao(&lista, "manuais"), "manuais");
        // A padrão ("documentos") ainda não existe: não pede os documentos dela (404).
        assert_eq!(escolher_colecao(&lista, "documentos"), "contratos");
        assert_eq!(escolher_colecao(&[], "documentos"), "documentos");
    }

    #[test]
    fn citacao_mostra_secao_e_pagina() {
        assert_eq!(
            citacao(&json!({"documento": "manual.pdf", "secao": "Garantia", "pagina": 3})),
            "manual.pdf › Garantia · p. 3"
        );
        assert_eq!(
            citacao(&json!({"documento": "notas.md", "secao": ""})),
            "notas.md"
        );
    }
}
