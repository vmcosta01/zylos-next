//! Personalidades (F23.2): o registro de personalidades dos agentes, com dados reais.
//!
//! Fala com `/api/v1/personalities`: lista com busca e filtro por divisão, cria (slug, nome,
//! divisão, descrição e trecho de prompt) e apaga. Estados: carregando, vazio honesto, erro
//! com "Tentar novamente" e a lista.
//!
//! [`rotulo_divisao`] e [`DIVISOES`] são puros e testados fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// As divisões aceitas pelo gateway, na ordem do seletor.
pub const DIVISOES: [&str; 8] = [
    "engineering",
    "research",
    "operations",
    "creative",
    "security",
    "management",
    "support",
    "custom",
];

/// Nome da divisão em português.
pub fn rotulo_divisao(d: &str) -> &'static str {
    match d {
        "engineering" => crate::t!("Engenharia", "Engineering"),
        "research" => crate::t!("Pesquisa", "Research"),
        "operations" => crate::t!("Operações", "Operations"),
        "creative" => crate::t!("Criação", "Creative"),
        "security" => crate::t!("Segurança", "Security"),
        "management" => crate::t!("Gestão", "Management"),
        "support" => crate::t!("Suporte", "Support"),
        "custom" => crate::t!("Personalizada", "Custom"),
        _ => crate::t!("Outra", "Other"),
    }
}

/// Query string da lista a partir do filtro (vazio = sem o parâmetro).
pub fn caminho_da_lista(busca: &str, divisao: &str) -> String {
    let mut q = Vec::new();
    if !busca.trim().is_empty() {
        q.push(format!("busca={}", crate::auth::url_encode(busca.trim())));
    }
    if !divisao.is_empty() {
        q.push(format!("divisao={}", crate::auth::url_encode(divisao)));
    }
    if q.is_empty() {
        "/api/v1/personalities".into()
    } else {
        format!("/api/v1/personalities?{}", q.join("&"))
    }
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[derive(Clone, PartialEq)]
enum Estado {
    Carregando,
    Pronto(Vec<Value>),
    Erro(String),
}

#[component]
pub fn PersonalitiesPanel() -> impl IntoView {
    let estado = RwSignal::new(Estado::Carregando);
    let busca = RwSignal::new(String::new());
    let divisao = RwSignal::new(String::new());
    let novo_slug = RwSignal::new(String::new());
    let novo_nome = RwSignal::new(String::new());
    let nova_divisao = RwSignal::new("custom".to_string());
    let nova_descricao = RwSignal::new(String::new());
    let novo_prompt = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let aviso = RwSignal::new(None::<String>);

    let carregar = move || {
        let caminho = caminho_da_lista(&busca.get_untracked(), &divisao.get_untracked());
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>(&caminho).await {
                Ok(v) => estado.set(Estado::Pronto(
                    v["personalidades"].as_array().cloned().unwrap_or_default(),
                )),
                Err(e) => estado.set(Estado::Erro(crate::ui_error::report(
                    "Erro ao carregar personalidades",
                    &e,
                ))),
            }
        });
    };
    carregar();

    let criar = move |_| {
        let (slug, nome) = (novo_slug.get_untracked(), novo_nome.get_untracked());
        if slug.trim().is_empty() || nome.trim().is_empty() {
            falha.set(Some(
                crate::t!(
                    "Preencha o identificador (ex.: revisora-de-contratos) e o nome.",
                    "Fill in the identifier (e.g.: contract-reviewer) and the name."
                )
                .into(),
            ));
            return;
        }
        let corpo = json!({
            "slug": slug.trim(),
            "nome": nome.trim(),
            "divisao": nova_divisao.get_untracked(),
            "descricao": nova_descricao.get_untracked(),
            "prompt": novo_prompt.get_untracked(),
        });
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json_detalhado::<Value, Value>(
                "/api/v1/personalities",
                &corpo,
            )
            .await
            {
                Ok(_) => {
                    aviso.set(Some(crate::tf!(
                        "Personalidade \"{}\" criada.",
                        "Personality \"{}\" created.",
                        nome.trim()
                    )));
                    novo_slug.set(String::new());
                    novo_nome.set(String::new());
                    nova_descricao.set(String::new());
                    novo_prompt.set(String::new());
                }
                Err(e) => falha.set(Some(e)),
            }
            carregar();
        });
    };

    let apagar = move |slug: String| {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::delete_json::<Value, Value>(
                &format!("/api/v1/personalities/{}", crate::auth::url_encode(&slug)),
                &json!({}),
            )
            .await
            {
                Ok(_) => aviso.set(Some(crate::tf!(
                    "Personalidade {slug} apagada.",
                    "Personality {slug} deleted."
                ))),
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
            carregar();
        });
    };

    view! {
        <div class="runs-panel personalities-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Personalidades", "Personalities")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                <p class="muted">{crate::t!("Perfis de comportamento que os agentes podem usar: estilo, especialidade e trecho de prompt.", "Behavior profiles the agents can use: style, specialty and prompt snippet.")}</p>
                <div class="timeline-row">
                    <input class="input" type="search" placeholder={crate::t!("Buscar por nome ou descrição", "Search by name or description")} aria-label={crate::t!("Buscar personalidade", "Search personality")}
                        prop:value=move || busca.get()
                        on:input=move |ev| busca.set(event_target_value(&ev))
                        on:change=move |_| carregar() />
                    <select class="input input-sm" aria-label={crate::t!("Filtrar por divisão", "Filter by division")}
                        on:change=move |ev| { divisao.set(event_target_value(&ev)); carregar(); }>
                        <option value="">{crate::t!("Todas as divisões", "All divisions")}</option>
                        {DIVISOES.iter().map(|d| view! { <option value=*d>{rotulo_divisao(d)}</option> }).collect_view()}
                    </select>
                </div>
                {move || match estado.get() {
                    Estado::Carregando => view! {
                        <div class="skeleton-grid" aria-busy="true">
                            <div class="skeleton-card pulse"></div>
                        </div>
                    }.into_any(),
                    Estado::Erro(e) => view! {
                        <div class="error-banner" role="alert">
                            <p>{e}</p>
                            <button class="cta-retry" on:click=move |_| carregar()>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any(),
                    Estado::Pronto(l) if l.is_empty() => view! {
                        <div class="empty-state">
                            <p>{crate::t!("Nenhuma personalidade com esse filtro.", "No personality matches this filter.")}</p>
                            <p class="muted">{crate::t!("Crie uma abaixo ou limpe a busca.", "Create one below or clear the search.")}</p>
                        </div>
                    }.into_any(),
                    Estado::Pronto(l) => {
                        let total = l.len();
                        view! {
                            <p class="muted" role="status">{crate::tf!("{total} personalidade(s)", "{total} personality(ies)")}</p>
                            {l.into_iter().map(|p| {
                                let slug = txt(&p["slug"]);
                                let s2 = slug.clone();
                                let tags = p["tags"].as_array()
                                    .map(|a| a.iter().map(txt).collect::<Vec<_>>().join(", "))
                                    .unwrap_or_default();
                                let prompt = txt(&p["system_prompt_fragment"]);
                                view! {
                                    <div class="run-item personalidade">
                                        <strong>{txt(&p["display_name"])}</strong>
                                        <span class="muted">{format!("{} · {}{}", rotulo_divisao(p["division"].as_str().unwrap_or("")), slug,
                                            if tags.is_empty() { String::new() } else { crate::tf!(" · {tags}", " · {tags}") })}</span>
                                        <span>{txt(&p["description"])}</span>
                                        {(!prompt.is_empty()).then(|| view! {
                                            <details><summary>{crate::t!("Trecho de prompt", "Prompt snippet")}</summary><pre class="tool-result">{prompt}</pre></details>
                                        })}
                                        <button class="btn btn-sm btn-danger" aria-label=crate::tf!("Apagar {s2}", "Delete {s2}")
                                            on:click=move |_| apagar(slug.clone())>{crate::t!("Apagar", "Delete")}</button>
                                    </div>
                                }
                            }).collect_view()}
                        }.into_any()
                    }
                }}
            </div>
            <div class="runs-timeline">
                <h3>{crate::t!("Nova personalidade", "New personality")}</h3>
                <input class="input" placeholder={crate::t!("identificador (revisora-de-contratos)", "identifier (contract-reviewer)")} aria-label={crate::t!("Identificador", "Identifier")}
                    prop:value=move || novo_slug.get() on:input=move |ev| novo_slug.set(event_target_value(&ev)) />
                <input class="input" placeholder={crate::t!("Nome", "Name")} aria-label={crate::t!("Nome", "Name")}
                    prop:value=move || novo_nome.get() on:input=move |ev| novo_nome.set(event_target_value(&ev)) />
                <select class="input" aria-label={crate::t!("Divisão", "Division")} on:change=move |ev| nova_divisao.set(event_target_value(&ev))>
                    {DIVISOES.iter().map(|d| view! {
                        <option value=*d selected=*d == "custom">{rotulo_divisao(d)}</option>
                    }).collect_view()}
                </select>
                <textarea class="input" rows="2" placeholder={crate::t!("Descrição", "Description")} aria-label={crate::t!("Descrição", "Description")}
                    prop:value=move || nova_descricao.get() on:input=move |ev| nova_descricao.set(event_target_value(&ev))></textarea>
                <textarea class="input" rows="4" placeholder={crate::t!("Trecho de prompt (como o agente deve agir)", "Prompt snippet (how the agent should act)")} aria-label={crate::t!("Trecho de prompt", "Prompt snippet")}
                    prop:value=move || novo_prompt.get() on:input=move |ev| novo_prompt.set(event_target_value(&ev))></textarea>
                <button class="btn btn-sm btn-primary" on:click=criar>{crate::t!("Criar", "Create")}</button>
                {move || falha.get().map(|f| view! { <p class="erro" role="alert">{f}</p> })}
                {move || aviso.get().map(|a| view! { <p class="muted" role="status">{a}</p> })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisoes_tem_rotulo() {
        for d in DIVISOES {
            assert_ne!(rotulo_divisao(d), "Outra", "{d}");
        }
        assert_eq!(rotulo_divisao("xyz"), "Outra");
    }

    #[test]
    fn caminho_com_filtros() {
        assert_eq!(caminho_da_lista("", ""), "/api/v1/personalities");
        assert_eq!(
            caminho_da_lista(" revisora ", "research"),
            "/api/v1/personalities?busca=revisora&divisao=research"
        );
        assert_eq!(
            caminho_da_lista("", "custom"),
            "/api/v1/personalities?divisao=custom"
        );
    }
}
