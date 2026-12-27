//! Conselho de vários modelos (F34.11): a mesma pergunta a vários bots, e quem votou em quê.

use std::collections::BTreeSet;

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};

use super::chat_panel::{fetch_bots, BotEntry};
use crate::gateway_http::post_json_detalhado;
use crate::{t, tf};

#[derive(Clone, Deserialize)]
struct RespostaConselho {
    #[serde(default)]
    decisao: Option<String>,
    #[serde(default)]
    apuracao: Option<Apuracao>,
    #[serde(default)]
    desempate: Option<Value>,
    #[serde(default)]
    ausentes: Vec<Value>,
    #[serde(default)]
    custo_usd: f64,
}

#[derive(Clone, Deserialize)]
struct Apuracao {
    #[serde(default)]
    grupos: Vec<Grupo>,
}

#[derive(Clone, Deserialize)]
struct Grupo {
    #[serde(default)]
    resposta: String,
    #[serde(default)]
    assentos: Vec<Assento>,
}

#[derive(Clone, Deserialize)]
struct Assento {
    #[serde(default)]
    bot: String,
}

fn motivo_da_prontidao(prontidao: &Value) -> String {
    let campo = |chave: &str| prontidao.get(chave).and_then(Value::as_str).unwrap_or("");
    match prontidao.get("estado").and_then(Value::as_str) {
        Some("pronto") => t!("pronto", "ready").to_string(),
        Some("sem_chave") => t!("sem chave", "no key").to_string(),
        Some("sem_cota") => {
            let volta = campo("volta_em");
            if volta.is_empty() {
                t!("sem cota", "no quota").to_string()
            } else {
                tf!(
                    "sem cota, volta em {volta}",
                    "no quota, back at {volta}",
                    volta = volta
                )
            }
        }
        Some("fora") => {
            let motivo = campo("motivo");
            if motivo.is_empty() {
                t!("fora", "out").to_string()
            } else {
                tf!("fora: {motivo}", "out: {motivo}", motivo = motivo)
            }
        }
        _ => t!("fora", "out").to_string(),
    }
}

fn texto_do_ausente(a: &Value) -> String {
    let bot = a.get("bot").and_then(Value::as_str).unwrap_or("");
    let prontidao = a.get("prontidao").cloned().unwrap_or(Value::Null);
    if bot.is_empty() {
        motivo_da_prontidao(&prontidao)
    } else {
        tf!(
            "{bot} — {motivo}",
            "{bot} — {motivo}",
            bot = bot,
            motivo = motivo_da_prontidao(&prontidao)
        )
    }
}

fn texto_do_desempate(d: &Value) -> Option<String> {
    let juiz = d.get("juiz").and_then(Value::as_str)?;
    if let Some(motivo) = d.get("motivo").and_then(Value::as_str) {
        return Some(tf!(
            "{juiz} desempatou: {motivo}",
            "{juiz} broke the tie: {motivo}",
            juiz = juiz,
            motivo = motivo
        ));
    }
    let erro = d.get("erro").and_then(Value::as_str).unwrap_or("");
    Some(if erro.is_empty() {
        tf!(
            "{juiz} não conseguiu desempatar",
            "{juiz} could not break the tie"
        )
    } else {
        tf!(
            "{juiz} não conseguiu desempatar: {erro}",
            "{juiz} could not break the tie: {erro}"
        )
    })
}

fn texto_do_custo(custo: f64) -> String {
    if custo <= 0.0 {
        return t!("sem custo registrado", "no cost recorded").to_string();
    }
    tf!(
        "custo: US$ {custo:.4}",
        "cost: US$ {custo:.4}",
        custo = custo
    )
}

fn pode_enviar(pergunta: &str, marcados: usize) -> bool {
    !pergunta.trim().is_empty() && marcados >= 2
}

#[component]
pub fn Conselho() -> impl IntoView {
    let bots = RwSignal::new(Vec::<BotEntry>::new());
    let marcados = RwSignal::new(BTreeSet::<String>::new());
    let pergunta = RwSignal::new(String::new());
    let juiz = RwSignal::new(String::new());
    let ocupado = RwSignal::new(false);
    let erro = RwSignal::new(None::<String>);
    let resultado = RwSignal::new(None::<RespostaConselho>);

    // Fechar a tela no meio do pedido derruba os sinais: depois do `await`, só `try_`.
    leptos::task::spawn_local(async move {
        match fetch_bots().await {
            Ok(lista) => {
                bots.try_set(lista);
            }
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    });

    let pronto =
        move || !ocupado.get() && pergunta.with(|p| marcados.with(|m| pode_enviar(p, m.len())));
    let enviar = move |_| {
        let juiz = juiz.get_untracked();
        let corpo = json!({
            "pergunta": pergunta.get_untracked().trim(),
            "bots": marcados.get_untracked(),
            "juiz": (!juiz.is_empty()).then_some(juiz),
        });
        ocupado.set(true);
        erro.set(None);
        resultado.set(None);
        leptos::task::spawn_local(async move {
            match post_json_detalhado::<_, RespostaConselho>("/api/v1/enxame/conselho", &corpo)
                .await
            {
                Ok(r) => {
                    resultado.try_set(Some(r));
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    view! {
        <section class="pref-secao pref-corpo" data-teste="conselho">
            <h2>{t!("Conselho de modelos", "Model council")}</h2>
            <p class="muted">
                {t!(
                    "Pergunte a vários bots ao mesmo tempo e veja em que eles concordam. Marque ao menos dois, de provedores diferentes. Cada bot marcado gasta uma resposta de modelo.",
                    "Ask several bots at once and see where they agree. Pick at least two, from different providers. Each selected bot spends one model response."
                )}
            </p>
            <label>
                {t!("Pergunta", "Question")}
                <input class="input" data-teste="conselho-pergunta"
                    prop:value=move || pergunta.get()
                    on:input=move |ev| pergunta.set(event_target_value(&ev)) />
            </label>
            <fieldset>
                <legend>{t!("Bots", "Bots")}</legend>
                {move || bots.get().into_iter().map(|b| {
                    let (id, id2) = (b.name.clone(), b.name);
                    view! {
                        <label data-teste="conselho-bot" style="display:flex;gap:6px;align-items:center">
                            <input type="checkbox"
                                prop:checked=move || marcados.with(|m| m.contains(&id))
                                on:change=move |ev| {
                                    let marcado = event_target_checked(&ev);
                                    marcados.update(|m| {
                                        if marcado { m.insert(id2.clone()); } else { m.remove(&id2); }
                                    });
                                } />
                            <span>{b.display_name}</span>
                            <span class="muted">{b.provider}</span>
                        </label>
                    }
                }).collect_view()}
            </fieldset>
            <label>
                {t!("Bot que desempata (opcional)", "Tie-breaker bot (optional)")}
                <select class="input" data-teste="conselho-juiz"
                    prop:value=move || juiz.get()
                    on:change=move |ev| juiz.set(event_target_value(&ev))>
                    <option value="">{t!("Nenhum", "None")}</option>
                    {move || bots.get().into_iter().map(|b| {
                        view! { <option value=b.name>{b.display_name}</option> }
                    }).collect_view()}
                </select>
            </label>
            <button class="btn" data-teste="conselho-enviar" on:click=enviar
                disabled=move || !pronto()>
                {move || if ocupado.get() {
                    t!("Perguntando…", "Asking…")
                } else {
                    t!("Perguntar ao conselho", "Ask the council")
                }}
            </button>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || resultado.get().map(|r| {
                let RespostaConselho { decisao, apuracao, desempate, ausentes, custo_usd } = r;
                let sem_decisao = decisao.is_none();
                view! {
                    <div data-teste="conselho-resultado">
                        {decisao.map(|d| view! {
                            <h3>{t!("Decisão", "Decision")}</h3>
                            <p data-teste="conselho-decisao">{d}</p>
                        })}
                        {sem_decisao.then(|| view! {
                            <p data-teste="conselho-sem-decisao">
                                {t!("Sem decisão: os bots não chegaram a um consenso.", "No decision: the bots did not reach a consensus.")}
                            </p>
                        })}
                        {apuracao.map(|a| view! {
                            <h3>{t!("Quem votou em quê", "Who voted for what")}</h3>
                            {a.grupos.into_iter().map(|g| {
                                let resposta = g.resposta;
                                let quem = g.assentos.into_iter().map(|s| s.bot).collect::<Vec<_>>().join(", ");
                                view! {
                                    <div data-teste="conselho-grupo">
                                        <p>{resposta}</p>
                                        <p class="muted">
                                            {t!("Votaram: ", "Voted: ")} {quem}
                                        </p>
                                    </div>
                                }
                            }).collect_view()}
                        })}
                        {desempate.and_then(|d| texto_do_desempate(&d)).map(|texto| view! {
                            <p data-teste="conselho-desempate">{texto}</p>
                        })}
                        {(!ausentes.is_empty()).then(|| view! {
                            <h3>{t!("Quem ficou de fora", "Who was left out")}</h3>
                            {ausentes.into_iter().map(|a| {
                                view! { <p data-teste="conselho-ausente">{texto_do_ausente(&a)}</p> }
                            }).collect_view()}
                        })}
                        <p class="muted" data-teste="conselho-custo">{texto_do_custo(custo_usd)}</p>
                    </div>
                }
            })}
        </section>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pronto_e_sem_chave() {
        assert_eq!(
            motivo_da_prontidao(&serde_json::json!({"estado": "pronto"})),
            t!("pronto", "ready")
        );
        assert_eq!(
            motivo_da_prontidao(&serde_json::json!({"estado": "sem_chave"})),
            t!("sem chave", "no key")
        );
    }

    #[test]
    fn sem_cota_com_volta() {
        let texto =
            motivo_da_prontidao(&serde_json::json!({"estado": "sem_cota", "volta_em": "14:30"}));
        assert!(texto.contains("14:30"), "{texto}");
    }

    #[test]
    fn fora_com_motivo() {
        let texto =
            motivo_da_prontidao(&serde_json::json!({"estado": "fora", "motivo": "desligado"}));
        assert!(texto.contains("desligado"), "{texto}");
    }

    #[test]
    fn desempate_com_motivo() {
        let texto =
            texto_do_desempate(&serde_json::json!({"juiz": "ana", "motivo": "maioria clara"}));
        assert!(texto.is_some_and(|t| t.contains("ana") && t.contains("maioria clara")));
    }

    #[test]
    fn desempate_sem_motivo() {
        let texto = texto_do_desempate(&serde_json::json!({"juiz": "ana", "erro": "sem resposta"}));
        assert!(texto.is_some_and(|t| t.contains("ana") && t.contains("sem resposta")));
    }

    #[test]
    fn custo_zero() {
        assert_eq!(
            texto_do_custo(0.0),
            t!("sem custo registrado", "no cost recorded")
        );
    }

    #[test]
    fn pode_enviar_exige_pergunta_e_dois() {
        assert!(!pode_enviar(" ", 2));
        assert!(!pode_enviar("pergunta", 1));
        assert!(pode_enviar("pergunta", 2));
    }
}
