//! Link de visitante de uma execução (F61.14): cria um link só de leitura, mostra os que
//! estão valendo e revoga.
//!
//! Usa `POST /api/v1/execucoes/:id/visitante`, `GET /api/v1/execucoes/:id/visitantes` e
//! `DELETE /api/v1/visitantes/:id`. Fica no módulo extras (o principal está no limite de 1 MB),
//! montado junto com a economia da execução.

use leptos::prelude::*;
use serde_json::{json, Value};

/// Segundos Unix → "2026-12-17 10:00" em UTC (dias civis pelo algoritmo de Howard Hinnant).
pub fn quando(s: i64) -> String {
    let (dias, resto) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{a:04}-{m:02}-{d:02} {:02}:{:02}",
        resto / 3600,
        resto % 3600 / 60
    )
}

/// Os links valendo: (id, expira_em).
pub fn links(v: &Value) -> Vec<(String, i64)> {
    v["visitantes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            Some((
                l["id"].as_str()?.to_string(),
                l["expira_em"].as_i64().unwrap_or(0),
            ))
        })
        .collect()
}

/// Criar, ver e revogar links de visitante da execução `execucao_id`.
#[component]
pub fn Visitante(execucao_id: String) -> impl IntoView {
    let id = crate::auth::url_encode(&execucao_id);
    let lista = RwSignal::new(Vec::<(String, i64)>::new());
    let novo = RwSignal::new(None::<String>);
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let recarregar = {
        let id = id.clone();
        move || {
            let url = format!("/api/v1/execucoes/{id}/visitantes");
            wasm_bindgen_futures::spawn_local(async move {
                match crate::gateway_http::get_json::<Value>(&url).await {
                    Ok(v) => lista.set(links(&v)),
                    Err(e) => erro.set(Some(e)),
                }
            });
        }
    };
    recarregar();
    let criar = {
        let recarregar = recarregar.clone();
        move |_| {
            if ocupado.get_untracked() {
                return;
            }
            ocupado.set(true);
            erro.set(None);
            let url = format!("/api/v1/execucoes/{id}/visitante");
            let recarregar = recarregar.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match crate::gateway_http::post_json::<_, Value>(&url, &json!({})).await {
                    Ok(v) => {
                        novo.set(v["link"].as_str().map(str::to_string));
                        recarregar();
                    }
                    Err(e) => erro.set(Some(e)),
                }
                ocupado.set(false);
            });
        }
    };
    let revogar = move |vid: String| {
        let recarregar = recarregar.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let url = format!("/api/v1/visitantes/{}", crate::auth::url_encode(&vid));
            match crate::gateway_http::delete_http::<Value>(&url).await {
                Ok(_) => {
                    novo.set(None);
                    erro.set(None);
                }
                Err(e) => erro.set(Some(e.to_string())),
            }
            // Também no erro: o link pode já ter sido revogado ou vencido.
            recarregar();
        });
    };
    view! {
        <section class="visitante">
            <h4>{crate::t!("Link de visitante", "Guest link")}</h4>
            <p class="muted">{crate::t!(
                "Quem tiver o link vê a tarefa, o estado, a resposta e os passos (sem argumentos nem saídas), sem entrar, por 24 h.",
                "Anyone with the link sees the task, state, answer and steps (no arguments or outputs), without signing in, for 24 h."
            )}</p>
            <button class="btn btn-sm" type="button" on:click=criar disabled=move || ocupado.get()>
                {crate::t!("Criar link", "Create link")}
            </button>
            {move || novo.get().map(|l| view! {
                <input class="input" type="text" readonly value=l
                    aria-label=crate::t!("Link criado", "Created link")
                    on:focus=|ev| {
                        use wasm_bindgen::JsCast;
                        if let Some(i) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
                            i.select();
                        }
                    } />
            })}
            {move || erro.get().map(|e| view! { <p class="erro" role="alert">{e}</p> })}
            <ul>
                {move || {
                    let revogar = revogar.clone();
                    lista.get().into_iter().map(move |(vid, expira)| {
                        let revogar = revogar.clone();
                        let alvo = vid.clone();
                        view! {
                            <li>
                                {crate::tf!("Vale até {} (UTC)", "Valid until {} (UTC)", quando(expira))}
                                " "
                                <button class="btn btn-sm" type="button" on:click=move |_| revogar(alvo.clone())>
                                    {crate::t!("Revogar", "Revoke")}
                                </button>
                            </li>
                        }
                    }).collect_view()
                }}
            </ul>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_os_links_e_a_hora() {
        let v = json!({"visitantes": [
            {"id": "a1", "expira_em": 1_797_501_600},
            {"expira_em": 1}
        ]});
        assert_eq!(links(&v), vec![("a1".to_string(), 1_797_501_600)]);
        assert_eq!(links(&json!({})), vec![]);
        assert_eq!(quando(1_797_501_600), "2026-12-17 10:00");
        assert_eq!(quando(0), "1970-01-01 00:00");
        assert_eq!(quando(951_782_400), "2000-02-29 00:00");
    }
}
