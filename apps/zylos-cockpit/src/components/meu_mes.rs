//! "Meu mês" (F47.7) e o mapa do que automatizar (F47.2) na tela de Análises.
//!
//! O resumo vem de `GET /api/v1/resumo?meses=N`; o mapa é calculado pelo gateway em
//! `POST /api/v1/automatizar/mapa` a partir das tarefas que a pessoa preenche aqui (nada é
//! gravado). As funções puras ([`porcentagem`], [`dinheiro`], [`tarefa_json`]) são testadas
//! fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Os períodos aceitos pelo gateway, em meses.
pub const PERIODOS: [u32; 4] = [1, 3, 6, 12];

/// `12.5` → "12,5%".
pub fn porcentagem(v: f64) -> String {
    format!("{:.1}%", v).replace('.', ",")
}

/// `3.2` → "US$ 3,20".
pub fn dinheiro(v: f64) -> String {
    format!("US$ {:.2}", v).replace('.', ",")
}

/// Uma linha do formulário do mapa, como o gateway espera. Notas fora de 0..=2 viram 0;
/// minutos inválidos ou negativos viram 0.
pub fn tarefa_json(nome: &str, notas: [u8; 4], minutos: &str) -> Value {
    let n = |v: u8| if v > 2 { 0 } else { v };
    let min = minutos
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|m| m.is_finite() && *m >= 0.0)
        .unwrap_or(0.0);
    json!({
        "nome": nome.trim(),
        "repete": n(notas[0]),
        "regra": n(notas[1]),
        "digital": n(notas[2]),
        "erro_barato": n(notas[3]),
        "minutos_por_mes": min,
    })
}

fn pares(v: &Value) -> Vec<(String, f64)> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    (
                        p[0].as_str().unwrap_or_default().to_string(),
                        p[1].as_f64().unwrap_or(0.0),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// O resumo do período escolhido.
#[component]
pub fn MeuMes() -> impl IntoView {
    let meses = RwSignal::new(1u32);
    let resumo = RwSignal::new(None::<Value>);
    let falha = RwSignal::new(None::<String>);

    Effect::new(move |_| {
        let m = meses.get();
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>(&format!("/api/v1/resumo?meses={m}")).await
            {
                Ok(v) if meses.get_untracked() == m => {
                    resumo.set(Some(v));
                    falha.set(None);
                }
                Ok(_) => {}
                Err(e) => falha.set(Some(e)),
            }
        });
    });

    let corpo = move || {
        let v = resumo.get()?;
        let execucoes = v["execucoes"].as_u64().unwrap_or(0);
        if execucoes == 0 {
            return Some(
                view! { <p class="an-state">{crate::t!("Nenhuma execução no período.", "No runs in the period.")}</p> }
                    .into_any(),
            );
        }
        let pico = match (v["dia_de_pico"].as_str(), v["hora_de_pico"].as_u64()) {
            (Some(d), Some(h)) => crate::tf!("{} às {}h", "{} at {}h", d, h),
            _ => "—".to_string(),
        };
        let temas = pares(&v["temas"]);
        let bots = pares(&v["custo_por_bot"]);
        let sugestoes: Vec<String> = v["sugestoes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        Some(
            view! {
                <dl class="meu-mes-numeros">
                    <div><dt>{crate::t!("Execuções", "Runs")}</dt><dd>{execucoes}</dd></div>
                    <div><dt>{crate::t!("Conversas", "Conversations")}</dt><dd>{v["conversas"].as_u64().unwrap_or(0)}</dd></div>
                    <div><dt>{crate::t!("Pico", "Peak")}</dt><dd>{pico}</dd></div>
                    <div><dt>{crate::t!("Custo", "Cost")}</dt><dd>{dinheiro(v["custo_total_usd"].as_f64().unwrap_or(0.0))}</dd></div>
                </dl>
                <h4>{crate::t!("Temas", "Topics")}</h4>
                <ul class="meu-mes-barras">
                    {temas.into_iter().map(|(t, p)| view! {
                        <li>
                            <span>{t}</span>
                            <span class="meu-mes-barra" style=format!("width:{:.1}%", p.clamp(0.0, 100.0))></span>
                            <span>{porcentagem(p)}</span>
                        </li>
                    }).collect_view()}
                </ul>
                <h4>{crate::t!("Custo por bot", "Cost per bot")}</h4>
                <ul>
                    {bots.into_iter().map(|(b, c)| view! { <li>{b}": "{dinheiro(c)}</li> }).collect_view()}
                </ul>
                <h4>{crate::t!("Sugestões", "Suggestions")}</h4>
                <ul>
                    {sugestoes.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}
                </ul>
            }
            .into_any(),
        )
    };

    view! {
        <details class="meu-mes" open>
            <summary>{crate::t!("Meu mês", "My month")}</summary>
            <div class="timeline-row">
                {PERIODOS.into_iter().map(|m| view! {
                    <button class="btn btn-sm" aria-pressed=move || (meses.get() == m).to_string()
                        on:click=move |_| meses.set(m)>
                        {if m == 1 { crate::t!("1 mês", "1 month").to_string() } else { crate::tf!("{} meses", "{} months", m) }}
                    </button>
                }).collect_view()}
            </div>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            {corpo}
        </details>
    }
}

/// Uma tarefa sendo preenchida no formulário do mapa.
#[derive(Clone)]
struct Linha {
    id: u32,
    nome: RwSignal<String>,
    notas: [RwSignal<u8>; 4],
    minutos: RwSignal<String>,
}

impl Linha {
    fn nova(id: u32) -> Self {
        Linha {
            id,
            nome: RwSignal::new(String::new()),
            notas: [
                RwSignal::new(1),
                RwSignal::new(1),
                RwSignal::new(1),
                RwSignal::new(1),
            ],
            minutos: RwSignal::new(String::new()),
        }
    }
}

/// O formulário das 4 perguntas por tarefa e o mapa ordenado por ganho.
#[component]
pub fn MapaAutomacao() -> impl IntoView {
    let perguntas = RwSignal::new(Vec::<String>::new());
    let linhas = RwSignal::new(vec![Linha::nova(0)]);
    let proximo = StoredValue::new(1u32);
    let mapa = RwSignal::new(Vec::<Value>::new());
    let falha = RwSignal::new(None::<String>);

    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/automatizar/mapa").await {
            perguntas.set(
                v["perguntas"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|p| p.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
            );
        }
    });

    let calcular = move |_| {
        let tarefas: Vec<Value> = linhas.with_untracked(|ls| {
            ls.iter()
                .filter(|l| !l.nome.get_untracked().trim().is_empty())
                .map(|l| {
                    tarefa_json(
                        &l.nome.get_untracked(),
                        l.notas.map(|n| n.get_untracked()),
                        &l.minutos.get_untracked(),
                    )
                })
                .collect()
        });
        if tarefas.is_empty() {
            falha.set(Some(
                crate::t!(
                    "Dê nome a pelo menos uma tarefa.",
                    "Name at least one task."
                )
                .to_string(),
            ));
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json_detalhado::<_, Value>(
                "/api/v1/automatizar/mapa",
                &json!({"tarefas": tarefas}),
            )
            .await
            {
                Ok(v) => {
                    mapa.set(v["linhas"].as_array().cloned().unwrap_or_default());
                    falha.set(None);
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    let rotulo = move |i: usize| {
        perguntas.with(|p| p.get(i).cloned()).unwrap_or_else(|| {
            ["Repete?", "Regra clara?", "Digital?", "Errar é barato?"][i].to_string()
        })
    };

    view! {
        <details class="mapa-automacao">
            <summary>{crate::t!("O que automatizar", "What to automate")}</summary>
            <p class="muted">{crate::t!(
                "Para cada tarefa, responda as 4 perguntas (0, 1 ou 2) e quantos minutos ela toma por mês.",
                "For each task, answer the 4 questions (0, 1 or 2) and how many minutes it takes per month."
            )}</p>
            <ol class="mapa-perguntas">
                {move || (0..4).map(|i| view! { <li>{rotulo(i)}</li> }).collect_view()}
            </ol>
            <table class="mapa-form">
                <thead><tr>
                    <th>{crate::t!("Tarefa", "Task")}</th><th>"1"</th><th>"2"</th><th>"3"</th><th>"4"</th>
                    <th>{crate::t!("Min/mês", "Min/month")}</th><th></th>
                </tr></thead>
                <tbody>
                    <For each=move || linhas.get() key=|l| l.id let:l>
                        {
                            let id = l.id;
                            view! {
                                <tr>
                                    <td><input class="input" maxlength="200" aria-label={crate::t!("Tarefa", "Task")}
                                        prop:value=move || l.nome.get()
                                        on:input=move |ev| l.nome.set(event_target_value(&ev)) /></td>
                                    {l.notas.into_iter().enumerate().map(|(i, n)| view! {
                                        <td><select class="input" aria-label=move || rotulo(i)
                                            on:change=move |ev| n.set(event_target_value(&ev).parse().unwrap_or(0))>
                                            {(0u8..=2).map(|v| view! { <option value=v.to_string() prop:selected=move || n.get() == v>{v}</option> }).collect_view()}
                                        </select></td>
                                    }).collect_view()}
                                    <td><input class="input" inputmode="decimal" size="6" aria-label={crate::t!("Minutos por mês", "Minutes per month")}
                                        prop:value=move || l.minutos.get()
                                        on:input=move |ev| l.minutos.set(event_target_value(&ev)) /></td>
                                    <td><button class="btn btn-sm" aria-label={crate::t!("Tirar tarefa", "Remove task")}
                                        on:click=move |_| linhas.update(|ls| ls.retain(|x| x.id != id))>"×"</button></td>
                                </tr>
                            }
                        }
                    </For>
                </tbody>
            </table>
            <div class="timeline-row">
                <button class="btn btn-sm" prop:disabled=move || linhas.with(Vec::len) >= 200
                    on:click=move |_| {
                        let id = proximo.get_value();
                        proximo.set_value(id + 1);
                        linhas.update(|ls| ls.push(Linha::nova(id)));
                    }>
                    {crate::t!("Mais uma tarefa", "Add a task")}
                </button>
                <button class="btn btn-sm btn-primary" on:click=calcular>{crate::t!("Montar o mapa", "Build the map")}</button>
            </div>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            {move || {
                let m = mapa.get();
                (!m.is_empty()).then(|| view! {
                    <table class="mapa-resultado">
                        <thead><tr>
                            <th>{crate::t!("Tarefa", "Task")}</th><th>{crate::t!("Nota", "Score")}</th>
                            <th>{crate::t!("Ganho (min/mês)", "Gain (min/month)")}</th><th>{crate::t!("Aviso", "Warning")}</th>
                            <th>{crate::t!("Próxima skill", "Next skill")}</th>
                        </tr></thead>
                        <tbody>
                            {m.into_iter().map(|l| view! {
                                <tr>
                                    <td>{l["nome"].as_str().unwrap_or_default().to_string()}</td>
                                    <td>{l["nota"].as_u64().unwrap_or(0)}"/8"</td>
                                    <td>{format!("{:.1}", l["ganho"].as_f64().unwrap_or(0.0)).replace('.', ",")}</td>
                                    <td>{l["aviso"].as_str().unwrap_or("").to_string()}</td>
                                    <td><code>{l["proxima_skill"].as_str().unwrap_or_default().to_string()}</code></td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                })
            }}
        </details>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numeros_em_portugues() {
        assert_eq!(porcentagem(12.46), "12,5%");
        assert_eq!(dinheiro(3.2), "US$ 3,20");
    }

    #[test]
    fn tarefa_do_formulario() {
        let t = tarefa_json("  Conciliar ", [2, 3, 1, 0], "90,5");
        assert_eq!(t["nome"], "Conciliar");
        assert_eq!(t["regra"], 0);
        assert_eq!(t["minutos_por_mes"], 90.5);
        assert_eq!(tarefa_json("x", [0; 4], "-3")["minutos_por_mes"], 0.0);
        assert_eq!(tarefa_json("x", [0; 4], "abc")["minutos_por_mes"], 0.0);
    }
}
