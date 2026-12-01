//! Metas (OKRs) com dados reais (F23.5).
//!
//! Fala com `/api/v1/goals`: lista as metas com estado e prioridade, abre uma com os
//! resultados-chave e o progresso, cria metas e resultados-chave, anota o valor atual e muda o
//! estado. [`rotulo_status`] e [`barra`] são puros e testados fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Estado da meta em português.
pub fn rotulo_status(s: &str) -> &'static str {
    match s {
        "draft" => crate::t!("Rascunho", "Draft"),
        "active" => crate::t!("Ativa", "Active"),
        "on_track" => crate::t!("No caminho", "On track"),
        "at_risk" => crate::t!("Em risco", "At risk"),
        "blocked" => crate::t!("Bloqueada", "Blocked"),
        "completed" => crate::t!("Concluída", "Completed"),
        "cancelled" => crate::t!("Cancelada", "Cancelled"),
        _ => crate::t!("Outro", "Other"),
    }
}

/// Prioridade em português.
pub fn rotulo_prioridade(p: &str) -> &'static str {
    match p {
        "low" => "baixa",
        "medium" => crate::t!("média", "medium"),
        "high" => "alta",
        "critical" => crate::t!("crítica", "critical"),
        _ => "?",
    }
}

/// Porcentagem de um resultado-chave (0 a 100).
pub fn barra(atual: f64, alvo: f64) -> f64 {
    if alvo <= 0.0 {
        0.0
    } else {
        (atual / alvo * 100.0).clamp(0.0, 100.0)
    }
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[derive(Clone, PartialEq)]
enum Lista {
    Carregando,
    Pronta(Vec<Value>),
    Erro(String),
}

#[component]
pub fn GoalsPanel() -> impl IntoView {
    let lista = RwSignal::new(Lista::Carregando);
    let aberta = RwSignal::new(None::<Value>);
    let titulo = RwSignal::new(String::new());
    let prioridade = RwSignal::new("medium".to_string());
    let prazo = RwSignal::new(String::new());
    let kr_titulo = RwSignal::new(String::new());
    let kr_alvo = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/goals").await {
                Ok(v) => lista.set(Lista::Pronta(
                    v["goals"].as_array().cloned().unwrap_or_default(),
                )),
                Err(e) => lista.set(Lista::Erro(crate::ui_error::report("metas", &e))),
            }
        });
    };
    carregar();

    let abrir = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let c = format!("/api/v1/goals/{}/detalhe", crate::auth::url_encode(&id));
            match crate::gateway_http::get_json::<Value>(&c).await {
                Ok(v) => aberta.set(Some(v)),
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    // Depois de escrever: relê a lista e a meta aberta.
    let enviar = move |caminho: String, corpo: Value| {
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) =
                crate::gateway_http::post_json_detalhado::<Value, Value>(&caminho, &corpo).await
            {
                falha.set(Some(e));
            }
            carregar();
            if let Some(id) = aberta
                .get_untracked()
                .and_then(|a| a["goal"]["id"].as_str().map(str::to_string))
            {
                abrir(id);
            }
        });
    };

    let criar = move |_| {
        let t = titulo.get_untracked();
        if t.trim().is_empty() {
            falha.set(Some(
                crate::t!("Dê um título à meta.", "Give the goal a title.").into(),
            ));
            return;
        }
        enviar(
            "/api/v1/goals".into(),
            json!({"titulo": t.trim(), "prioridade": prioridade.get_untracked(), "prazo": prazo.get_untracked()}),
        );
        titulo.set(String::new());
    };

    view! {
        <div class="runs-panel goals-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Metas", "Goals")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                <input class="input" placeholder={crate::t!("Nova meta (ex.: lançar a versão 2.0)", "New goal (e.g.: ship version 2.0)")} aria-label={crate::t!("Título da meta", "Goal title")}
                    prop:value=move || titulo.get() on:input=move |ev| titulo.set(event_target_value(&ev)) />
                <div class="timeline-row">
                    <select class="input input-sm" aria-label={crate::t!("Prioridade", "Priority")} on:change=move |ev| prioridade.set(event_target_value(&ev))>
                        <option value="low">{crate::t!("Prioridade baixa", "Low priority")}</option>
                        <option value="medium" selected=true>{crate::t!("Prioridade média", "Medium priority")}</option>
                        <option value="high">{crate::t!("Prioridade alta", "High priority")}</option>
                        <option value="critical">{crate::t!("Prioridade crítica", "Critical priority")}</option>
                    </select>
                    <input class="input input-sm" type="date" aria-label={crate::t!("Prazo", "Due date")}
                        prop:value=move || prazo.get() on:input=move |ev| prazo.set(event_target_value(&ev)) />
                    <button class="btn btn-sm btn-primary" on:click=criar>{crate::t!("Criar meta", "Create goal")}</button>
                </div>
                {move || falha.get().map(|f| view! { <p class="erro" role="alert">{f}</p> })}
                {move || match lista.get() {
                    Lista::Carregando => view! {
                        <div class="skeleton-grid" aria-busy="true"><div class="skeleton-card pulse"></div></div>
                    }.into_any(),
                    Lista::Erro(e) => view! {
                        <div class="error-banner" role="alert">
                            <p>{e}</p>
                            <button class="cta-retry" on:click=move |_| carregar()>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any(),
                    Lista::Pronta(l) if l.is_empty() => view! {
                        <div class="empty-state">
                            <p>{crate::t!("Nenhuma meta ainda.", "No goals yet.")}</p>
                            <p class="muted">{crate::t!("Crie a primeira acima e acompanhe com resultados-chave.", "Create the first one above and track it with key results.")}</p>
                        </div>
                    }.into_any(),
                    Lista::Pronta(l) => l.into_iter().map(|g| {
                        let id = txt(&g["id"]);
                        let prazo = g["due_date"].as_str().map(|d| crate::tf!(" · até {}", " · due {}", &d[..d.len().min(10)])).unwrap_or_default();
                        view! {
                            <button class="run-item" on:click=move |_| abrir(id.clone())>
                                <strong>{txt(&g["title"])}</strong>
                                <span class="muted">{crate::tf!("{} · prioridade {}{prazo}", "{} · priority {}{prazo}",
                                    rotulo_status(g["status"].as_str().unwrap_or("")),
                                    rotulo_prioridade(g["priority"].as_str().unwrap_or("")))}</span>
                            </button>
                        }
                    }).collect_view().into_any(),
                }}
            </div>
            <div class="runs-timeline">
                {move || match aberta.get() {
                    None => view! { <p class="muted">{crate::t!("Escolha uma meta para ver os resultados-chave.", "Choose a goal to see the key results.")}</p> }.into_any(),
                    Some(d) => {
                        let g = d["goal"].clone();
                        let id = txt(&g["id"]);
                        let (id_kr, id_st) = (id.clone(), id.clone());
                        let progresso = d["progresso"].as_f64().unwrap_or(0.0);
                        let krs = d["krs"].as_array().cloned().unwrap_or_default();
                        view! {
                            <h3>{txt(&g["title"])}</h3>
                            <p class="muted">{crate::tf!("{} · {progresso:.0}% dos resultados-chave", "{} · {progresso:.0}% of the key results", rotulo_status(g["status"].as_str().unwrap_or("")))}</p>
                            <div class="timeline-row">
                                <select class="input input-sm" aria-label={crate::t!("Estado da meta", "Goal status")} on:change=move |ev| {
                                    let st = event_target_value(&ev);
                                    enviar(format!("/api/v1/goals/{}/status", crate::auth::url_encode(&id_st)), json!({"status": st}));
                                }>
                                    {["active", "on_track", "at_risk", "blocked", "completed", "cancelled"].into_iter().map(|s| {
                                        let atual = g["status"].as_str() == Some(s);
                                        view! { <option value=s selected=atual>{rotulo_status(s)}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                            {krs.into_iter().map(|k| {
                                let kid = txt(&k["id"]);
                                let (atual, alvo) = (k["current_value"].as_f64().unwrap_or(0.0), k["target_value"].as_f64().unwrap_or(0.0));
                                let unidade = txt(&k["unit"]);
                                let pct = barra(atual, alvo);
                                view! {
                                    <div class="run-item">
                                        <strong>{txt(&k["title"])}</strong>
                                        <progress max="100" value=pct aria-label=format!("{pct:.0}%")></progress>
                                        <span class="muted">{crate::tf!("{atual} de {alvo} {unidade}", "{atual} of {alvo} {unidade}")}</span>
                                        <input class="input input-sm" type="number" min="0" aria-label={crate::t!("Valor atual", "Current value")}
                                            prop:value=atual.to_string()
                                            on:change=move |ev| {
                                                if let Ok(v) = event_target_value(&ev).trim().parse::<f64>() {
                                                    enviar(format!("/api/v1/goals/krs/{}", crate::auth::url_encode(&kid)), json!({"valor": v}));
                                                }
                                            } />
                                    </div>
                                }
                            }).collect_view()}
                            <h3>{crate::t!("Novo resultado-chave", "New key result")}</h3>
                            <div class="timeline-row">
                                <input class="input" placeholder={crate::t!("Título", "Title")} aria-label={crate::t!("Título do resultado-chave", "Key result title")}
                                    prop:value=move || kr_titulo.get() on:input=move |ev| kr_titulo.set(event_target_value(&ev)) />
                                <input class="input input-sm" type="number" min="1" placeholder={crate::t!("Alvo", "Target")} aria-label={crate::t!("Alvo", "Target")}
                                    prop:value=move || kr_alvo.get() on:input=move |ev| kr_alvo.set(event_target_value(&ev)) />
                                <button class="btn btn-sm" on:click=move |_| {
                                    let alvo: f64 = kr_alvo.get_untracked().trim().parse().unwrap_or(0.0);
                                    enviar(format!("/api/v1/goals/{}/krs", crate::auth::url_encode(&id_kr)),
                                        json!({"titulo": kr_titulo.get_untracked(), "alvo": alvo}));
                                    kr_titulo.set(String::new());
                                    kr_alvo.set(String::new());
                                }>{crate::t!("Adicionar", "Add")}</button>
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotulos() {
        assert_eq!(rotulo_status("at_risk"), "Em risco");
        assert_eq!(rotulo_prioridade("critical"), "crítica");
        assert_eq!(rotulo_status("xyz"), "Outro");
    }

    #[test]
    fn barra_limitada() {
        assert_eq!(barra(10.0, 40.0), 25.0);
        assert_eq!(barra(50.0, 40.0), 100.0);
        assert_eq!(barra(1.0, 0.0), 0.0);
    }
}
