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

/// Porcentagem de um valor entre 0 e 1, sem casas decimais.
fn porcentagem(v: f64) -> String {
    format!("{}%", (v * 100.0).round() as i64)
}

/// Linha de uma nota de qualidade: alvo, cobertura e especificidade.
pub fn linha_nota(n: &Value) -> String {
    let alvo = txt(&n["alvo"]);
    let cobertura = n["cobertura"].as_f64().unwrap_or(0.0);
    let especificidade = n["especificidade"].as_f64().unwrap_or(0.0);
    crate::tf!(
        "{} · cobertura {} · especificidade {}",
        "{} · coverage {} · specificity {}",
        alvo,
        porcentagem(cobertura),
        porcentagem(especificidade)
    )
}

/// Linhas das notas de qualidade, na ordem do JSON; vazio sem notas.
pub fn linhas_notas(resumo: &Value) -> Vec<String> {
    resumo["notas"]
        .as_array()
        .map(|notas| notas.iter().map(linha_nota).collect())
        .unwrap_or_default()
}

/// As quatro medidas de "edição sem estragar o resto", em porcentagem.
pub fn medidas_estado_mantido(estado: &Value) -> Vec<String> {
    let media = &estado["media"];
    let mut medidas = Vec::new();
    if let Some(v) = media["preserva"].as_f64() {
        medidas.push(crate::tf!("preservou {}", "preserved {}", porcentagem(v)));
    }
    if let Some(v) = media["churn"].as_f64() {
        medidas.push(crate::tf!(
            "mexeu à toa {}",
            "changed needlessly {}",
            porcentagem(v)
        ));
    }
    if let Some(v) = media["contaminacao"].as_f64() {
        medidas.push(crate::tf!("vazou {}", "leaked {}", porcentagem(v)));
    }
    if let Some(v) = media["consistencia"].as_f64() {
        medidas.push(crate::tf!("coerente {}", "consistent {}", porcentagem(v)));
    }
    medidas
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

    let vetos = RwSignal::new(Vec::<Value>::new());
    let novo_veto = RwSignal::new(String::new());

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
            if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/evolucao/vetos").await {
                vetos.set(v["vetos"].as_array().cloned().unwrap_or_default());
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

    let retirar_veto = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/evolucao/vetos/{}", crate::auth::url_encode(&id));
            match crate::gateway_http::delete_json::<Value, Value>(&caminho, &json!({})).await {
                Ok(_) => aviso.set(None),
                Err(e) => aviso.set(Some(crate::ui_error::report("veto", &e))),
            }
            carregar();
        });
    };

    let recusar_ideia = move |_| {
        let texto = novo_veto.get_untracked().trim().to_string();
        if texto.is_empty() {
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            let resultado = crate::gateway_http::post_json::<Value, Value>(
                "/api/v1/evolucao/vetos",
                &json!({"texto": texto}),
            )
            .await;
            match resultado {
                Ok(_) => {
                    novo_veto.set(String::new());
                    aviso.set(None);
                }
                Err(e) => aviso.set(Some(crate::ui_error::report("veto", &e))),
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
                        let notas = linhas_notas(r);
                        let estado = v["estado_mantido"].clone();
                        let medidas = medidas_estado_mantido(&estado);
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
                            {(!notas.is_empty()).then(|| view! {
                                <div class="runs-head"><h2>{crate::t!("Qualidade das mudanças", "Change quality")}</h2></div>
                                {notas.into_iter().map(|linha| view! {
                                    <p class="muted">{linha}</p>
                                }).collect_view()}
                            })}
                            {(!medidas.is_empty()).then(|| view! {
                                <div class="runs-head"><h2>{crate::t!("Edição sem estragar o resto", "Editing without breaking the rest")}</h2></div>
                                {medidas.into_iter().map(|medida| view! {
                                    <p class="muted">{medida}</p>
                                }).collect_view()}
                                <p class="muted">{crate::t!("Mede o harness, não o acerto do modelo.", "Measures the harness, not the model's accuracy.")}</p>
                            })}
                        }.into_any()
                    }
                }}

                <div class="runs-head"><h2>{crate::t!("Ideias recusadas", "Rejected ideas")}</h2></div>
                {move || {
                    let lista = vetos.get();
                    if lista.is_empty() {
                        return view! { <p class="muted">{crate::t!("Nenhuma ideia recusada.", "No rejected ideas.")}</p> }.into_any();
                    }
                    lista.into_iter().map(|v| {
                        let id = txt(&v["id"]);
                        view! {
                            <div class="run-item">
                                <strong>{txt(&v["texto"])}</strong>
                                <span class="muted">{format!("{} · {}", txt(&v["quem"]), txt(&v["quando"]))}</span>
                                <button class="btn btn-sm" on:click=move |_| retirar_veto(id.clone())>
                                    {crate::t!("Pode propor de novo", "Can propose again")}
                                </button>
                            </div>
                        }
                    }).collect_view().into_any()
                }}
                <div class="timeline-row">
                    <input type="text" placeholder={crate::t!("Descreva a ideia que não quer mais", "Describe the idea you no longer want")}
                        prop:value=move || novo_veto.get()
                        on:input=move |ev| novo_veto.set(event_target_value(&ev)) />
                    <button class="btn btn-sm btn-primary" on:click=recusar_ideia>
                        {crate::t!("Recusar uma ideia", "Reject an idea")}
                    </button>
                </div>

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

                <super::correcoes_lista::CorrecoesLista />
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
    fn nota_mostra_alvo_cobertura_e_especificidade() {
        let linha = linha_nota(&json!({
            "quando": "2026-01-01T00:00:00Z",
            "alvo": "memoria",
            "cobertura": 0.8,
            "especificidade": 0.6,
            "caracteres": 42
        }));
        assert!(linha.contains("memoria"));
        assert!(linha.contains("cobertura 80%") || linha.contains("coverage 80%"));
        assert!(linha.contains("especificidade 60%") || linha.contains("specificity 60%"));
    }

    #[test]
    fn notas_sem_lista_ficam_vazias() {
        assert!(linhas_notas(&json!({"notas": []})).is_empty());
        assert!(linhas_notas(&json!({})).is_empty());
    }

    #[test]
    fn estado_mantido_mostra_as_quatro_medidas() {
        let medidas = medidas_estado_mantido(&json!({
            "casos": 3,
            "media": {"preserva": 0.9, "churn": 0.1, "contaminacao": 0.2, "consistencia": 0.75}
        }));
        assert_eq!(medidas.len(), 4);
        assert!(medidas[0].contains("90%"));
        assert!(medidas[1].contains("10%"));
        assert!(medidas[2].contains("20%"));
        assert!(medidas[3].contains("75%"));
    }

    #[test]
    fn estado_mantido_sem_media_fica_vazio() {
        assert!(medidas_estado_mantido(&json!({"casos": 0, "media": null})).is_empty());
        assert!(medidas_estado_mantido(&Value::Null).is_empty());
    }

    #[test]
    fn gasto_mostra_teto_e_parada() {
        let s = gasto(&json!({"gasto_usd": 0.042, "teto_usd": 0.30, "esgotado": false}));
        assert!(s.contains("0.0420") && s.contains("0.30"));
        let s = gasto(&json!({"gasto_usd": 0.30, "teto_usd": 0.30, "esgotado": true}));
        assert!(s.contains("parado") || s.contains("paused"));
    }
}
