//! Evolução (F33 33.7): o que o zylos aprendeu sozinho, o que espera aprovação e o botão de
//! voltar atrás.
//!
//! - `GET  /api/v1/evolucao/resumo`: resumo do dia (o que mudou sozinho, gasto e teto).
//! - `GET  /api/v1/evolucao/propostas`: aprovar ou rejeitar cada proposta pendente.
//! - `GET  /api/v1/evolucao/historico`: últimos commits do conhecimento, com "Desfazer".
//! - `POST /api/v1/evolucao/desfazer`: um commit, ou tudo que mudou sozinho hoje.
//!
//! [`rotulo_origem`] e [`gasto`] são puros e testados fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Quem fez a mudança, em palavras.
pub fn rotulo_origem(meta: &Value) -> String {
    let o = &meta["origem"];
    match o["tipo"].as_str().unwrap_or_default() {
        "automatica" => crate::tf!("sozinho ({})", "on its own ({})", txt(&o["componente"])),
        "aprovada" => crate::tf!("aprovado por {}", "approved by {}", txt(&o["aprovado_por"])),
        "desfazer" => crate::t!("desfeito", "undone").to_string(),
        "pessoa" => crate::t!("você", "you").to_string(),
        _ => crate::t!("fora do zylos", "outside zylos").to_string(),
    }
}

/// "US$ 0,0420 de US$ 0,30" a partir do `orcamento` do resumo.
pub fn gasto(o: &Value) -> String {
    let g = o["gasto_usd"].as_f64().unwrap_or(0.0);
    let t = o["teto_usd"].as_f64().unwrap_or(0.0);
    let s = crate::tf!(
        "US$ {:.4} de US$ {:.2} hoje",
        "US$ {:.4} of US$ {:.2} today",
        g,
        t
    );
    if o["esgotado"].as_bool().unwrap_or(false) {
        format!(
            "{s} · {}",
            crate::t!(
                "teto atingido, parado até amanhã",
                "cap reached, paused until tomorrow"
            )
        )
    } else {
        s
    }
}

#[derive(Clone, PartialEq)]
enum Carga {
    Carregando,
    Pronta(Value),
    Erro(String),
}

#[component]
pub fn PainelEvolucao() -> impl IntoView {
    let resumo = RwSignal::new(Carga::Carregando);
    let propostas = RwSignal::new(Vec::<Value>::new());
    let historico = RwSignal::new(Vec::<Value>::new());
    let aviso = RwSignal::new(None::<String>);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/evolucao/resumo").await {
                Ok(v) => resumo.set(Carga::Pronta(v)),
                Err(e) => {
                    resumo.set(Carga::Erro(crate::ui_error::report("evolucao", &e)));
                    return;
                }
            }
            if let Ok(v) =
                crate::gateway_http::get_json::<Value>("/api/v1/evolucao/propostas").await
            {
                propostas.set(v["propostas"].as_array().cloned().unwrap_or_default());
            }
            if let Ok(v) =
                crate::gateway_http::get_json::<Value>("/api/v1/evolucao/historico?limite=30").await
            {
                historico.set(v["commits"].as_array().cloned().unwrap_or_default());
            }
        });
    };
    carregar();

    let decidir = move |id: String, aprovar: bool| {
        wasm_bindgen_futures::spawn_local(async move {
            let acao = if aprovar { "aprovar" } else { "rejeitar" };
            let caminho = format!(
                "/api/v1/evolucao/propostas/{}/{acao}",
                crate::auth::url_encode(&id)
            );
            match crate::gateway_http::post_json::<Value, Value>(&caminho, &json!({})).await {
                Ok(_) => aviso.set(None),
                Err(e) => aviso.set(Some(crate::ui_error::report("proposta", &e))),
            }
            carregar();
        });
    };

    let desfazer = move |corpo: Value| {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>(
                "/api/v1/evolucao/desfazer",
                &corpo,
            )
            .await
            {
                Ok(v) => {
                    let n = v["desfeitos"].as_array().map_or(0, Vec::len);
                    aviso.set(Some(crate::tf!(
                        "{n} mudança(s) desfeita(s).",
                        "{n} change(s) undone."
                    )));
                }
                Err(e) => aviso.set(Some(crate::ui_error::report("desfazer", &e))),
            }
            carregar();
        });
    };

    view! {
        <div class="runs-panel evolucao-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("O que o zylos aprendeu", "What zylos learned")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                {move || aviso.get().map(|a| view! { <p class="muted" role="status">{a}</p> })}
                {move || match resumo.get() {
                    Carga::Carregando => view! {
                        <div class="skeleton-grid" aria-busy="true"><div class="skeleton-card pulse"></div></div>
                    }.into_any(),
                    Carga::Erro(e) => view! {
                        <div class="error-banner" role="alert">
                            <p>{e}</p>
                            <button class="cta-retry" on:click=move |_| carregar()>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any(),
                    Carga::Pronta(v) => {
                        let r = &v["resumo"];
                        let sozinhas = r["sozinhas"].as_array().map_or(0, Vec::len);
                        view! {
                            <p><strong>{gasto(&r["orcamento"])}</strong></p>
                            <p class="muted">{crate::tf!(
                                "{sozinhas} mudança(s) feitas sozinho hoje. Memórias e skills próprias entram sozinhas; prompt, permissões e código sempre pedem sua aprovação.",
                                "{sozinhas} change(s) made on its own today. Memories and its own skills go in alone; prompt, permissions and code always ask for your approval."
                            )}</p>
                            <button class="btn btn-sm" disabled=move || sozinhas == 0
                                on:click=move |_| desfazer(json!({}))>
                                {crate::t!("Desfazer tudo que mudou sozinho hoje", "Undo everything changed on its own today")}
                            </button>
                        }.into_any()
                    }
                }}

                <div class="runs-head"><h2>{crate::t!("Esperando sua aprovação", "Waiting for your approval")}</h2></div>
                {move || {
                    let pendentes: Vec<Value> = propostas.get().into_iter()
                        .filter(|p| p["estado"] == "pendente").collect();
                    if pendentes.is_empty() {
                        return view! { <p class="muted">{crate::t!("Nenhuma proposta pendente.", "No pending proposals.")}</p> }.into_any();
                    }
                    pendentes.into_iter().map(|p| {
                        let id = txt(&p["id"]);
                        let (a, b) = (id.clone(), id);
                        let arquivos: Vec<String> = p["mudanca"]["escritas"].as_array()
                            .map(|l| l.iter().map(|e| txt(&e["caminho"])).collect())
                            .unwrap_or_default();
                        view! {
                            <div class="run-item">
                                <strong>{txt(&p["mudanca"]["motivo"])}</strong>
                                <span class="muted">{format!("{} · {}", txt(&p["acao"]), arquivos.join(", "))}</span>
                                <div class="timeline-row">
                                    <button class="btn btn-sm btn-primary" on:click=move |_| decidir(a.clone(), true)>{crate::t!("Aprovar", "Approve")}</button>
                                    <button class="btn btn-sm" on:click=move |_| decidir(b.clone(), false)>{crate::t!("Rejeitar", "Reject")}</button>
                                </div>
                            </div>
                        }
                    }).collect_view().into_any()
                }}
            </div>
            <div class="runs-timeline">
                <h3>{crate::t!("Histórico do conhecimento", "Knowledge history")}</h3>
                {move || {
                    let h = historico.get();
                    if h.is_empty() {
                        return view! { <p class="muted">{crate::t!("Nada ainda.", "Nothing yet.")}</p> }.into_any();
                    }
                    h.into_iter().map(|c| {
                        let id = txt(&c["id"]);
                        let curto: String = id.chars().take(8).collect();
                        let pode = c["meta"]["origem"]["tipo"] == "automatica"
                            && c["meta"]["origem"]["componente"] != "inicio";
                        let alvo = id.clone();
                        view! {
                            <div class="run-item">
                                <strong>{txt(&c["motivo"])}</strong>
                                <span class="muted">{format!("{curto} · {} · {}", rotulo_origem(&c["meta"]), txt(&c["quando"]))}</span>
                                {pode.then(|| view! {
                                    <button class="btn btn-sm" on:click=move |_| desfazer(json!({"commit": alvo.clone()}))>
                                        {crate::t!("Desfazer", "Undo")}
                                    </button>
                                })}
                            </div>
                        }
                    }).collect_view().into_any()
                }}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origem_em_palavras() {
        assert!(rotulo_origem(
            &json!({"origem": {"tipo": "automatica", "componente": "revisor-memoria"}})
        )
        .contains("revisor-memoria"));
        assert!(rotulo_origem(
            &json!({"origem": {"tipo": "aprovada", "componente": "x", "aprovado_por": "victor"}})
        )
        .contains("victor"));
        assert!(!rotulo_origem(&Value::Null).is_empty());
    }

    #[test]
    fn gasto_mostra_teto_e_parada() {
        let s = gasto(&json!({"gasto_usd": 0.042, "teto_usd": 0.30, "esgotado": false}));
        assert!(s.contains("0.0420") && s.contains("0.30"));
        let s = gasto(&json!({"gasto_usd": 0.30, "teto_usd": 0.30, "esgotado": true}));
        assert!(s.contains("parado") || s.contains("paused"));
    }
}
