//! Avaliações (fase F5): datasets, experimentos A/B e comparação lado a lado.
//!
//! Fala com `/api/v1/datasets` e `/api/v1/experimentos`. [`linhas_do_resumo`] e
//! [`casos_do_texto`] são puras e testadas fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Uma linha da comparação: rótulo, nota (0 a 100), custo, tempo médio e falhas.
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaResumo {
    pub rotulo: String,
    /// De 0 a 100; `None` quando nada foi medido.
    pub nota: Option<f64>,
    pub custo_usd: f64,
    pub segundos: f64,
    pub falhas: u64,
    /// Vitórias fora do placar porque o bot colou ou mexeu no teste (F70.8).
    pub sujas: u64,
    /// "8/10": tarefas medidas das declaradas (F70.1).
    pub medidas: Option<String>,
    /// A melhor nota do experimento.
    pub melhor: bool,
}

pub fn linhas_do_resumo(x: &Value) -> Vec<LinhaResumo> {
    let mut v: Vec<LinhaResumo> = x["resumo"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|l| LinhaResumo {
            rotulo: l["rotulo"].as_str().unwrap_or_default().to_string(),
            nota: l["nota_media"].as_f64().map(|n| n * 100.0),
            custo_usd: l["custo_usd"].as_f64().unwrap_or(0.0),
            segundos: l["segundos_medio"].as_f64().unwrap_or(0.0),
            falhas: l["falhas"].as_u64().unwrap_or(0),
            sujas: l["sujas"].as_u64().unwrap_or(0),
            medidas: l["cobertura"]["declaradas"]
                .as_u64()
                .map(|d| format!("{}/{d}", l["cobertura"]["medidas"].as_u64().unwrap_or(0))),
            melhor: false,
        })
        .collect();
    let max = v.iter().filter_map(|l| l.nota).fold(f64::MIN, f64::max);
    if v.len() > 1 {
        for l in &mut v {
            l.melhor = l.nota.is_some_and(|n| (n - max).abs() < 1e-9);
        }
    }
    v
}

/// Uma linha por caso: `pergunta => esperado` (o `=> esperado` é opcional).
pub fn casos_do_texto(t: &str) -> Vec<Value> {
    t.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| match l.split_once("=>") {
            Some((e, r)) if !r.trim().is_empty() => {
                json!({"entrada": e.trim(), "esperado": r.trim()})
            }
            Some((e, _)) => json!({"entrada": e.trim()}),
            None => json!({"entrada": l}),
        })
        .collect()
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// A nota de uma rodada, em %. A que não terminou não foi medida e mostra "—".
fn nota_da_rodada(r: &Value) -> String {
    match r["nota"].as_f64() {
        Some(nota) if r["estado"] == "concluida" => format!("{:.0}%", nota * 100.0),
        _ => "—".to_string(),
    }
}

#[component]
pub fn PainelAvaliacoes() -> impl IntoView {
    let datasets = RwSignal::new(Vec::<Value>::new());
    let experimentos = RwSignal::new(Vec::<Value>::new());
    let aberto = RwSignal::new(None::<Value>);
    let falha = RwSignal::new(None::<String>);
    let nome = RwSignal::new(String::new());
    let casos = RwSignal::new(String::new());
    let dataset = RwSignal::new(String::new());
    let bots = RwSignal::new(String::new());
    let juiz = RwSignal::new(String::new());

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/datasets").await {
                Ok(v) => datasets.set(v["datasets"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(e)),
            }
            if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/experimentos").await {
                experimentos.set(v["experimentos"].as_array().cloned().unwrap_or_default());
            }
        });
    };
    carregar();

    let abrir = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let c = format!("/api/v1/experimentos/{}", crate::auth::url_encode(&id));
            match crate::gateway_http::get_json::<Value>(&c).await {
                Ok(v) => aberto.set(Some(v)),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let criar = move |_| {
        let n = nome.get_untracked();
        let c = casos_do_texto(&casos.get_untracked());
        if n.trim().is_empty() || c.is_empty() {
            falha.set(Some(
                crate::t!(
                    "Dê um nome e pelo menos um caso.",
                    "Give it a name and at least one case."
                )
                .into(),
            ));
            return;
        }
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let corpo = json!({"nome": n, "casos": c});
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/datasets", &corpo).await {
                Ok(_) => {
                    nome.set(String::new());
                    casos.set(String::new());
                    carregar();
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let rodar = move |_| {
        let ds = dataset.get_untracked();
        let lados: Vec<Value> = bots
            .get_untracked()
            .split(',')
            .map(str::trim)
            .filter(|b| !b.is_empty())
            .map(|b| json!({"bot": b}))
            .collect();
        if ds.is_empty() || lados.is_empty() {
            falha.set(Some(
                crate::t!(
                    "Escolha o dataset e pelo menos um bot.",
                    "Choose the dataset and at least one bot."
                )
                .into(),
            ));
            return;
        }
        let mut corpo = json!({"dataset": ds, "lados": lados});
        let j = juiz.get_untracked();
        if !j.trim().is_empty() {
            corpo["juiz"] = json!(j.trim());
        }
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/experimentos", &corpo)
                .await
            {
                Ok(v) => {
                    carregar();
                    if let Some(id) = v["experimento_id"].as_str() {
                        abrir(id.to_string());
                    }
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Avaliações", "Evaluations")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                <h3>{crate::t!("Datasets", "Datasets")}</h3>
                {move || datasets.get().into_iter().map(|d| view! {
                    <div class="run-item">
                        <strong>{txt(&d["nome"])}</strong>
                        <span class="muted">{crate::tf!("{} casos", "{} cases", d["casos"])}</span>
                        <code class="run-task">{txt(&d["id"])}</code>
                    </div>
                }).collect_view()}
                <details>
                    <summary>{crate::t!("Novo dataset", "New dataset")}</summary>
                    <input class="input" placeholder={crate::t!("Nome", "Name")} aria-label={crate::t!("Nome do dataset", "Dataset name")}
                        prop:value=move || nome.get() on:input=move |ev| nome.set(event_target_value(&ev)) />
                    <textarea class="input" rows="5" aria-label={crate::t!("Casos", "Cases")}
                        placeholder={crate::t!("Um caso por linha: pergunta => resposta esperada", "One case per line: question => expected answer")}
                        prop:value=move || casos.get() on:input=move |ev| casos.set(event_target_value(&ev))></textarea>
                    <button class="btn btn-primary" on:click=criar>{crate::t!("Criar", "Create")}</button>
                </details>
                <h3>{crate::t!("Experimentos", "Experiments")}</h3>
                {move || experimentos.get().into_iter().map(|x| {
                    let id = txt(&x["id"]);
                    view! {
                        <button class="run-item" on:click=move |_| abrir(id.clone())>
                            <span class={format!("run-state run-{}", txt(&x["estado"]))}>{txt(&x["estado"])}</span>
                            " " <strong>{txt(&x["dataset_nome"])}</strong>
                            <span class="muted">{format!("{}/{}", x["feitos"], x["total"])}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="runs-timeline">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                <h3>{crate::t!("Rodar experimento", "Run experiment")}</h3>
                <div class="timeline-row">
                    <select class="input" aria-label={crate::t!("Dataset", "Dataset")} on:change=move |ev| dataset.set(event_target_value(&ev))>
                        <option value="">{crate::t!("Dataset...", "Dataset...")}</option>
                        {move || datasets.get().into_iter().map(|d| view! {
                            <option value={txt(&d["id"])}>{txt(&d["nome"])}</option>
                        }).collect_view()}
                    </select>
                    <input class="input" placeholder={crate::t!("Bots, separados por vírgula", "Bots, comma-separated")} aria-label={crate::t!("Bots", "Bots")}
                        prop:value=move || bots.get() on:input=move |ev| bots.set(event_target_value(&ev)) />
                    <input class="input" placeholder={crate::t!("Bot juiz (opcional)", "Judge bot (optional)")} aria-label={crate::t!("Bot juiz", "Judge bot")}
                        prop:value=move || juiz.get() on:input=move |ev| juiz.set(event_target_value(&ev)) />
                    <button class="btn btn-primary" on:click=rodar>{crate::t!("Rodar", "Run")}</button>
                </div>
                {move || aberto.get().map(|x| {
                    let id = txt(&x["id"]);
                    let rodando = x["estado"] == "rodando";
                    let linhas = linhas_do_resumo(&x).into_iter().map(|l| view! {
                        <tr class:best=l.melhor>
                            <td>{l.rotulo}</td>
                            <td>{l.nota.map_or_else(|| "—".to_string(), |n| format!("{n:.0}%"))}</td>
                            <td>{format!("US$ {:.4}", l.custo_usd)}</td>
                            <td>{format!("{:.1}s", l.segundos)}</td>
                            <td>{l.falhas}</td>
                            <td>{l.sujas}</td>
                            <td>{l.medidas.unwrap_or_else(|| "—".into())}</td>
                        </tr>
                    }).collect_view();
                    let rodadas = x["rodadas"].as_array().cloned().unwrap_or_default().into_iter().map(|r| view! {
                        <li class="timeline-step">
                            <div class="timeline-row">
                                <span class="timeline-n">{crate::tf!("lado {}", "side {}", r["lado"].as_u64().unwrap_or(0) + 1)}</span>
                                <span>{nota_da_rodada(&r)}</span>
                                <code>{txt(&r["caso_id"])}</code>
                                <span class="muted">{txt(&r["estado"])}</span>
                            </div>
                            {r["resposta"].as_str().map(|t| view! { <pre class="tool-result">{t.to_string()}</pre> })}
                            {r["erro"].as_str().map(|t| view! { <p class="muted">{t.to_string()}</p> })}
                        </li>
                    }).collect_view();
                    view! {
                        <div>
                            <h3>{txt(&x["dataset_nome"])}</h3>
                            <p class="muted">{crate::tf!("{} · {}/{} casos", "{} · {}/{} cases", txt(&x["estado"]), x["rodadas"].as_array().map(|a| a.len()).unwrap_or(0), x["total"])}</p>
                            {rodando.then(|| view! { <button class="btn btn-sm" on:click=move |_| abrir(id.clone())>{crate::t!("Atualizar", "Refresh")}</button> })}
                            <table class="eval-table">
                                <thead><tr><th>{crate::t!("Lado", "Side")}</th><th>{crate::t!("Nota", "Score")}</th><th>{crate::t!("Custo", "Cost")}</th><th>{crate::t!("Tempo médio", "Average time")}</th><th>{crate::t!("Falhas", "Failures")}</th><th>{crate::t!("Sujas", "Dirty")}</th><th>{crate::t!("Medidas", "Measured")}</th></tr></thead>
                                <tbody>{linhas}</tbody>
                            </table>
                            <ol class="timeline">{rodadas}</ol>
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
    fn resumo_marca_o_melhor() {
        let x = json!({"resumo": [
            {"rotulo": "A", "nota_media": 0.5, "custo_usd": 0.1, "segundos_medio": 1.0, "falhas": 0},
            {"rotulo": "B", "nota_media": 0.9, "custo_usd": 0.3, "segundos_medio": 2.0, "falhas": 1, "sujas": 2, "cobertura": {"declaradas": 10, "medidas": 8}},
        ]});
        let l = linhas_do_resumo(&x);
        assert!(!l[0].melhor);
        assert!(l[1].melhor);
        assert_eq!((l[1].sujas, l[1].medidas.as_deref()), (2, Some("8/10")));
        assert_eq!((l[0].sujas, l[0].medidas.as_deref()), (0, None));
        assert!((l[1].nota.unwrap() - 90.0).abs() < 1e-9);
        assert!(linhas_do_resumo(&json!({})).is_empty());
    }

    #[test]
    fn rodada_que_nao_terminou_fica_sem_nota() {
        let rodada = |estado: &str| nota_da_rodada(&json!({"estado": estado, "nota": 0.0}));
        assert_eq!(rodada("concluida"), "0%");
        assert_eq!(rodada("falhou"), "—");
    }

    #[test]
    fn casos_por_linha() {
        let c = casos_do_texto("quanto é 2+2? => 4\n\n  capital da França  \nsó pergunta =>  ");
        assert_eq!(c.len(), 3);
        assert_eq!(c[0]["esperado"], "4");
        assert_eq!(c[1]["entrada"], "capital da França");
        assert!(c[2].get("esperado").is_none());
    }
}
