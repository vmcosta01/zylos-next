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

/// `resumo (a versão antiga segue no ar), desde 26/12/2026: falta a autoconferência`.
fn linha_aguardando(a: &Value) -> String {
    let mut s = txt(&a["item"]);
    if a["segue_no_ar"] == true {
        s.push_str(crate::t!(
            " (a versão antiga segue no ar)",
            " (the old version is still live)"
        ));
    }
    let motivos: Vec<String> = a["motivos"]
        .as_array()
        .into_iter()
        .flatten()
        .map(txt)
        .collect();
    let desde = super::furtivo_painel::data_curta(a["desde"].as_str().unwrap_or_default());
    s.push_str(&crate::tf!(
        ", desde {}: {}",
        ", since {}: {}",
        desde,
        motivos.join("; ")
    ));
    s
}

/// O que está publicado e o que espera correção (F39.107 e F39.108). Nada publicado = nada na tela.
#[component]
fn Publicacao() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<Value, String>>);
    wasm_bindgen_futures::spawn_local(async move {
        estado.set(Some(
            crate::gateway_http::get_json("/api/v1/manifesto/publicacao").await,
        ));
    });
    move || {
        let v = match estado.get()? {
            Ok(v) => v,
            Err(e) => {
                let e = crate::ui_error::user_message(&e);
                return Some(
                    view! { <div class="alert alert-error" role="alert">{e}</div> }.into_any(),
                );
            }
        };
        let aguardando = v["aguardando"].as_array().cloned().unwrap_or_default();
        if v["versao"] == 0 && aguardando.is_empty() {
            return None;
        }
        let versao = if v["versao"] == 0 {
            crate::t!(
                "Publicação: nada no ar ainda",
                "Published: nothing is live yet"
            )
            .to_string()
        } else {
            crate::tf!(
                "Publicação: versão {} no ar",
                "Published: version {} is live",
                v["versao"]
            )
        };
        Some(view! {
            <p class="muted">{versao}</p>
            {(!aguardando.is_empty()).then(|| view! {
                <h3>{crate::t!("Aguardando publicação", "Waiting to be published")}</h3>
                <ul>{aguardando.iter().map(|a| view! { <li>{linha_aguardando(a)}</li> }).collect_view()}</ul>
            })}
        }.into_any())
    }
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
    s + &modalidade(a)
}

/// ` · Tabela`, para o trecho que não é texto comum (34.7).
fn modalidade(v: &Value) -> String {
    let nome = match v["modalidade"].as_str() {
        Some("figura") => crate::t!("Figura", "Figure"),
        Some("tabela") => crate::t!("Tabela", "Table"),
        Some("equacao") => crate::t!("Equação", "Equation"),
        _ => return String::new(),
    };
    format!(" · {nome}")
}

/// O aviso da coleção com documentos cortados pela receita antiga (F74.12).
pub fn aviso_corte(c: &Value) -> Option<String> {
    let velhos = c["desatualizados"].as_u64().unwrap_or(0);
    let sem = c["sem_texto"].as_u64().unwrap_or(0);
    if velhos == 0 {
        return None;
    }
    let mut s = crate::tf!(
        "{} documentos com o corte antigo: clique em Reindexar.",
        "{} documents with the old chunking: click Reindex.",
        velhos
    );
    if sem > 0 {
        s.push(' ');
        s.push_str(&crate::tf!(
            "{} precisam ser enviados de novo.",
            "{} must be uploaded again.",
            sem
        ));
    }
    Some(s)
}

/// O começo que repete o pedaço anterior e o resto (`repete` vem em caracteres).
pub fn separar_repetido(p: &Value) -> (String, String) {
    let texto = txt(&p["texto"]);
    let n = p["repete"].as_u64().unwrap_or(0) as usize;
    let corte = texto.char_indices().nth(n).map_or(texto.len(), |(i, _)| i);
    let (a, b) = texto.split_at(corte);
    (a.to_string(), b.to_string())
}

/// `#2 · Garantia · p. 3 · 180 tokens`.
fn titulo_pedaco(p: &Value) -> String {
    let mut s = format!("#{}", p["posicao"].as_u64().unwrap_or(0) + 1);
    if !txt(&p["secao"]).is_empty() {
        s.push_str(&format!(" · {}", txt(&p["secao"])));
    }
    if let Some(n) = p["pagina"].as_u64() {
        s.push_str(&format!(" · p. {n}"));
    }
    s.push_str(&modalidade(p));
    s.push_str(&format!(" · {} tokens", p["tokens"]));
    s
}

#[component]
pub fn PainelDocumentos() -> impl IntoView {
    let colecoes = RwSignal::new(Vec::<Value>::new());
    let modelo = RwSignal::new(String::new());
    let aberta = RwSignal::new("documentos".to_string());
    let documentos = RwSignal::new(Vec::<Value>::new());
    // O documento aberto e os pedaços dele.
    let visto = RwSignal::new(String::new());
    let pedacos = RwSignal::new(Vec::<Value>::new());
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

    let ver_pedacos = move |nome: String| {
        pedacos.set(Vec::new());
        if visto.get_untracked() == nome {
            visto.set(String::new());
            return;
        }
        visto.set(nome.clone());
        let caminho = format!(
            "{}/pedacos?nome={}",
            base(&aberta.get_untracked()),
            crate::auth::url_encode(&nome)
        );
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>(&caminho).await {
                // A pessoa pode ter aberto outro enquanto este carregava.
                Ok(v) if visto.get_untracked() == nome => {
                    pedacos.set(v["pedacos"].as_array().cloned().unwrap_or_default())
                }
                Ok(_) => {}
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
                            on:click=move |_| { aberta.set(n.clone()); achados.set(Vec::new()); visto.set(String::new()); carregar(); }>
                            <strong>{txt(&c["nome"])}</strong>
                            <span class="muted">{crate::tf!("{} documentos · {} pedaços", "{} documents · {} chunks", c["documentos"], c["pedacos"])}</span>
                            {aviso_corte(&c).map(|a| view! { <small class="muted">{a}</small> })}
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
                <button class="btn btn-sm" title={crate::t!("Refaz os documentos com o corte e o modelo de embeddings atuais", "Rebuilds the documents with the current chunking and embeddings model")}
                    on:click=move |_| postar(format!("{}/reindexar", base(&aberta.get_untracked())), json!({}), "Coleção reindexada.")>
                    {crate::t!("Reindexar", "Reindex")}
                </button>
                <Publicacao />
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
                    {move || documentos.get().into_iter().map(|d| {
                        let n = txt(&d["nome"]);
                        let (n2, n3) = (n.clone(), n.clone());
                        view! {
                            <li>
                                <button class="btn btn-sm" title={crate::t!("Ver como o documento foi cortado", "See how the document was split")}
                                    aria-expanded=move || (visto.get() == n2).to_string()
                                    on:click=move |_| ver_pedacos(n.clone())>{txt(&d["nome"])}</button>
                                " " <span class="muted">{crate::tf!("{} pedaços · {}", "{} chunks · {}", d["pedacos"], txt(&d["origem"]))}</span>
                                {move || (visto.get() == n3).then(|| pedacos.get().into_iter().map(|p| {
                                    let (repetido, novo) = separar_repetido(&p);
                                    let contexto = txt(&p["contexto"]);
                                    view! {
                                        <div class=format!("doc-pedaco cor-{}", p["posicao"].as_u64().unwrap_or(0) % 6)>
                                            <strong>{titulo_pedaco(&p)}</strong>
                                            <p class="doc-trecho">
                                                {(!repetido.is_empty()).then(|| view! {
                                                    <mark title={crate::t!("Repete o fim do pedaço anterior", "Repeats the end of the previous chunk")}>{repetido}</mark>
                                                })}
                                                {novo}
                                            </p>
                                            {(!contexto.is_empty()).then(|| view! {
                                                <small class="muted">{crate::tf!("Contexto dos vizinhos: {}", "Context from neighbours: {}", contexto)}</small>
                                            })}
                                        </div>
                                    }
                                }).collect_view())}
                            </li>
                        }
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
    fn pedaco_separa_o_repetido_e_avisa_corte_antigo() {
        let p = json!({"posicao": 1, "secao": "Ação", "pagina": 2, "tokens": 9,
                       "texto": "às três e pronto", "repete": 7});
        assert_eq!(separar_repetido(&p), ("às três".into(), " e pronto".into()));
        assert_eq!(titulo_pedaco(&p), "#2 · Ação · p. 2 · 9 tokens");
        assert_eq!(aviso_corte(&json!({"desatualizados": 0})), None);
        let a = aviso_corte(&json!({"desatualizados": 3, "sem_texto": 1})).unwrap();
        assert!(a.starts_with('3') && a.contains("1 precisam"));
    }

    #[test]
    fn item_aguardando_diz_motivo_data_e_se_segue_no_ar() {
        let a = json!({"item": "resumo", "motivos": ["um", "dois"],
                       "desde": "2026-12-26T05:00:00Z", "segue_no_ar": true});
        let texto = "resumo (a versão antiga segue no ar), desde 26/12/2026: um; dois";
        assert_eq!(linha_aguardando(&a), texto);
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
        assert_eq!(
            citacao(&json!({"documento": "a.pdf", "pagina": 2, "modalidade": "tabela"})),
            "a.pdf · p. 2 · Tabela"
        );
    }
}
