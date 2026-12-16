//! Painel da F52 (economia de tokens): a economia líquida por bot em 7 dias (bloco
//! `f52_sombra` de `GET /api/v1/custos`) e os fatos aprendidos de um bot
//! (`GET /api/v1/fatos/:bot`), cada um com o botão Esquecer (`DELETE /api/v1/fatos/:bot/:id`).
//!
//! Fica na aba Tokens, no módulo extras (o principal está perto de 1 MB gzip). [`resumo`] e [`ler_fatos`]
//! são puras e testadas fora do navegador.

use leptos::prelude::*;
use serde_json::Value;

/// Um fato como o painel mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct FatoVista {
    pub id: String,
    pub texto: String,
    pub estado: String,
    pub alto_risco: bool,
    pub pertinentes: u64,
    pub evitou: u64,
}

/// A linha de economia líquida; `None` sem o bloco `f52_sombra`.
pub fn resumo(v: &Value) -> Option<String> {
    let f = v.get("f52_sombra")?;
    let liquida = f["economia_liquida"].as_i64()?;
    let poupou = f["economia_tokens"].as_i64().unwrap_or(0);
    let custou = f["custo_tokens"].as_i64().unwrap_or(0);
    let mut s = crate::tf!(
        "Economia líquida em 7 dias: {liquida} tokens (poupou {poupou}, custou {custou})",
        "Net savings over 7 days: {liquida} tokens (saved {poupou}, cost {custou})"
    );
    if liquida <= 0 {
        s.push_str(crate::t!(
            " — ainda não compensa ligar",
            " — not worth turning on yet"
        ));
    }
    Some(s)
}

/// Os fatos de `GET /api/v1/fatos/:bot`.
pub fn ler_fatos(v: &Value) -> Vec<FatoVista> {
    v["fatos"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            Some(FatoVista {
                id: f["id"].as_str()?.to_string(),
                texto: f["texto"].as_str()?.to_string(),
                estado: f["estado"].as_str().unwrap_or_default().to_string(),
                alto_risco: f["alto_risco"].as_bool().unwrap_or(false),
                pertinentes: f["pertinentes"].as_u64().unwrap_or(0),
                evitou: f["evitou"].as_u64().unwrap_or(0),
            })
        })
        .collect()
}

fn texto_modo(m: Option<&str>) -> &'static str {
    match m {
        Some("ligado") => crate::t!("ligado", "on"),
        Some("desligado") => crate::t!("desligado", "off"),
        _ => crate::t!("sombra: só anuncia", "shadow: announce only"),
    }
}

/// O painel da F52.
#[component]
pub fn PainelF52() -> impl IntoView {
    let custos = RwSignal::new(None::<Result<Value, String>>);
    let bot = RwSignal::new(None::<String>);
    let fatos = RwSignal::new(None::<Result<Value, String>>);
    let erro = RwSignal::new(None::<String>);

    // Atualiza sem apagar a tabela (o Esquecer chama de novo).
    let carregar_custos = move || {
        wasm_bindgen_futures::spawn_local(async move {
            let v = crate::gateway_http::get_json::<Value>("/api/v1/custos?dias=7").await;
            custos.set(Some(v));
        });
    };
    carregar_custos();
    let carregar_fatos = move |b: String| {
        bot.set(Some(b.clone()));
        fatos.set(None);
        erro.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let url = format!("/api/v1/fatos/{}", crate::auth::url_encode(&b));
            fatos.set(Some(crate::gateway_http::get_json::<Value>(&url).await));
        });
    };
    let esquecer = move |b: String, id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let url = format!(
                "/api/v1/fatos/{}/{}",
                crate::auth::url_encode(&b),
                crate::auth::url_encode(&id)
            );
            match crate::gateway_http::delete_http::<Value>(&url).await {
                Ok(_) => {
                    carregar_fatos(b);
                    carregar_custos();
                }
                Err(e) => erro.set(Some(e.texto)),
            }
        });
    };

    let tabela = move |v: Value| {
        let linhas = v["f52_sombra"]["por_bot"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|b| {
                let nome = b["bot"].as_str().unwrap_or_default().to_string();
                let n = |k: &str| b[k].as_i64().unwrap_or(0);
                let escolher = nome.clone();
                view! {
                    <tr>
                        <td>{nome}</td>
                        <td>{n("execucoes")}</td>
                        <td>{n("ativos")}</td>
                        <td>{n("candidatos")}</td>
                        <td>{n("espirais")}</td>
                        <td>{n("economia_liquida")}</td>
                        <td><button class="btn btn-sm" on:click=move |_| carregar_fatos(escolher.clone())>
                            {crate::t!("Ver fatos", "See facts")}
                        </button></td>
                    </tr>
                }
            })
            .collect_view();
        view! {
            <p>{resumo(&v)}</p>
            <table class="tabela-comparacao">
                <thead><tr>
                    <th scope="col">{crate::t!("Bot", "Bot")}</th>
                    <th scope="col">{crate::t!("Execuções", "Runs")}</th>
                    <th scope="col">{crate::t!("Fatos ativos", "Active facts")}</th>
                    <th scope="col">{crate::t!("Candidatos", "Candidates")}</th>
                    <th scope="col">{crate::t!("Espirais", "Spirals")}</th>
                    <th scope="col">{crate::t!("Economia líquida", "Net savings")}</th>
                    <th scope="col"></th>
                </tr></thead>
                <tbody>{linhas}</tbody>
            </table>
        }
    };

    let lista_fatos = move |b: String, v: Value| {
        let fs = ler_fatos(&v);
        let modo = texto_modo(v["modo"].as_str());
        let itens = if fs.is_empty() {
            view! { <p class="muted">{crate::t!("Nenhum fato aprendido ainda.", "No facts learned yet.")}</p> }.into_any()
        } else {
            let lis = fs
                .into_iter()
                .map(|f| {
                    let (b, id) = (b.clone(), f.id.clone());
                    let uso = crate::tf!(
                        "evitou {} de {}",
                        "avoided {} of {}",
                        f.evitou,
                        f.pertinentes
                    );
                    view! {
                        <li>
                            <span>{f.texto}" ["{f.estado}"] "{uso}</span>
                            <button class="btn btn-sm" on:click=move |_| esquecer(b.clone(), id.clone())>
                                {crate::t!("Esquecer", "Forget")}
                            </button>
                        </li>
                    }
                })
                .collect_view();
            view! { <ul>{lis}</ul> }.into_any()
        };
        view! {
            <h5>{format!("{b}: {modo}")}</h5>
            {itens}
        }
    };

    view! {
        <section class="painel-f52">
            <h4>{crate::t!("Economia de tokens (F52)", "Token savings (F52)")}</h4>
            {move || match custos.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo...", "Loading...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(v)) => tabela(v).into_any(),
            }}
            {move || erro.get().map(|e| view! { <p class="erro" role="alert">{e}</p> })}
            {move || bot.get().map(|b| match fatos.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo...", "Loading...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(v)) => lista_fatos(b, v).into_any(),
            })}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resumo_diz_quando_nao_compensa() {
        let v = json!({"f52_sombra": {"economia_tokens": 100, "custo_tokens": 50, "economia_liquida": 50}});
        let r = resumo(&v).unwrap();
        assert!(
            r.contains("50 tokens") && !r.contains("não compensa"),
            "{r}"
        );
        let v = json!({"f52_sombra": {"economia_tokens": 10, "custo_tokens": 50, "economia_liquida": -40}});
        assert!(resumo(&v).unwrap().contains("ainda não compensa"));
        assert!(resumo(&json!({})).is_none());
    }

    #[test]
    fn le_os_fatos() {
        let v = json!({"fatos": [
            {"id": "f1", "texto": "use python -m pytest", "estado": "ativo", "alto_risco": false, "pertinentes": 3, "evitou": 2},
            {"texto": "sem id: ignorado"}
        ]});
        assert_eq!(
            ler_fatos(&v),
            vec![FatoVista {
                id: "f1".into(),
                texto: "use python -m pytest".into(),
                estado: "ativo".into(),
                alto_risco: false,
                pertinentes: 3,
                evitou: 2,
            }]
        );
    }
}
