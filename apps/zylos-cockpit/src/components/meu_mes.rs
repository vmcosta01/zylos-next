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

/// Sem resposta ainda: a linha fica marcada com "?" até a pessoa responder.
const SEM_RESPOSTA: u8 = 9;

/// Uma sugestão do uso real vira (nome, repete, digital, minutos com vírgula).
pub fn sugestao_da_linha(v: &Value) -> Option<(String, u8, u8, String)> {
    let nome = v["nome"].as_str()?.trim();
    if nome.is_empty() {
        return None;
    }
    let repete = v["repete"].as_u64().unwrap_or(0).min(2) as u8;
    let digital = v["digital"].as_u64().unwrap_or(0).min(2) as u8;
    let minutos = v["minutos_por_mes"].as_f64().unwrap_or(0.0);
    let minutos = if minutos.is_finite() && minutos >= 0.0 {
        minutos.to_string().replace('.', ",")
    } else {
        "0".to_string()
    };
    Some((nome.to_string(), repete, digital, minutos))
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

    // O que o botão "Preencher com o meu uso" trouxe: não é erro.
    let aviso = RwSignal::new(None::<String>);
    let preencher_uso = move |_| {
        aviso.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let v = match crate::gateway_http::get_json::<Value>("/api/v1/automatizar/uso?meses=1")
                .await
            {
                Ok(v) => v,
                Err(e) => {
                    falha.set(Some(e));
                    return;
                }
            };
            falha.set(None);
            let sugestoes = v["sugestoes"].as_array().cloned().unwrap_or_default();
            if sugestoes.is_empty() {
                aviso.set(Some(
                    crate::t!(
                        "Nada se repetiu no último mês.",
                        "Nothing repeated last month."
                    )
                    .to_string(),
                ));
                return;
            }
            let mut novas = Vec::new();
            let mut entraram = 0;
            linhas.update(|ls| {
                let existentes: Vec<String> = ls
                    .iter()
                    .map(|l| l.nome.get_untracked().trim().to_string())
                    .collect();
                for sug in &sugestoes {
                    if let Some((nome, repete, digital, minutos)) = sugestao_da_linha(sug) {
                        if existentes.iter().any(|n| n.eq_ignore_ascii_case(&nome)) {
                            continue;
                        }
                        if ls.len() + novas.len() >= 200 {
                            break;
                        }
                        let id = proximo.get_value();
                        proximo.set_value(id + 1);
                        let l = Linha::nova(id);
                        l.nome.set(nome);
                        l.notas[0].set(repete);
                        l.notas[1].set(SEM_RESPOSTA);
                        l.notas[2].set(digital);
                        l.notas[3].set(SEM_RESPOSTA);
                        l.minutos.set(minutos);
                        novas.push(l);
                    }
                }
                entraram = novas.len();
                if entraram > 0 {
                    ls.retain(|l| !l.nome.get_untracked().trim().is_empty());
                    ls.append(&mut novas);
                }
            });
            if entraram > 0 {
                aviso.set(Some(
                    crate::t!(
                        "{n} tarefa(s) entraram do seu uso. Os minutos são o tempo do zylos, não o tempo à mão.",
                        "{n} task(s) came from your usage. The minutes are the zylos time, not the by-hand time."
                    )
                    .replace("{n}", &entraram.to_string()),
                ));
            }
        });
    };

    let calcular = move |_| {
        if linhas.with_untracked(|ls| {
            ls.iter().any(|l| {
                !l.nome.get_untracked().trim().is_empty()
                    && l.notas.iter().any(|n| n.get_untracked() == SEM_RESPOSTA)
            })
        }) {
            falha.set(Some(
                crate::t!(
                    "Responda as perguntas marcadas com ? antes de montar o mapa.",
                    "Answer the questions marked with ? before building the map."
                )
                .to_string(),
            ));
            return;
        }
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
                                            {move || (n.get() == SEM_RESPOSTA).then(|| view! { <option value="9" prop:selected=true>"?"</option> })}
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
                <button class="btn btn-sm" on:click=preencher_uso>{crate::t!("Preencher com o meu uso", "Fill in from my usage")}</button>
                <button class="btn btn-sm btn-primary" on:click=calcular>{crate::t!("Montar o mapa", "Build the map")}</button>
            </div>
            {move || aviso.get().map(|a| view! { <p class="muted" role="status">{a}</p> })}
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
    fn sugestao_da_linha_traz_repete_e_digital() {
        let v = json!({"nome": "Relatório", "repete": 2, "digital": 1, "minutos_por_mes": 42.5});
        assert_eq!(
            sugestao_da_linha(&v),
            Some(("Relatório".to_string(), 2, 1, "42,5".to_string()))
        );
        assert_eq!(sugestao_da_linha(&json!({"nome": "  "})), None);
    }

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
