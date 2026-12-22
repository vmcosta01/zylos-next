//! 63.6: quanto cada gancho custou até o fim de uma execução (vezes, média, pior, falhas
//! seguidas e se foi calado). Lê o campo `medidas_ganchos` de `GET /api/v1/execucoes/:id`.
//! [`ler`] é pura e testada fora do navegador.

use leptos::prelude::*;
use serde_json::Value;

/// Uma linha da tabela: um gancho.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub nome: String,
    pub vezes: u64,
    pub media_ms: u64,
    pub pior_ms: u64,
    pub falhas_seguidas: u64,
    pub calado: bool,
}

/// As linhas, do gancho de pior tempo para o de menor.
pub fn ler(execucao: &Value) -> Vec<Linha> {
    let mut v: Vec<Linha> = execucao["medidas_ganchos"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|par| {
            let nome = par.get(0)?.as_str()?.to_string();
            let m = par.get(1)?;
            let vezes = m["vezes"].as_u64().unwrap_or(0);
            let total = m["total_ms"].as_u64().unwrap_or(0);
            Some(Linha {
                nome,
                vezes,
                media_ms: total.checked_div(vezes).unwrap_or(0),
                pior_ms: m["pior_ms"].as_u64().unwrap_or(0),
                falhas_seguidas: m["falhas_seguidas"].as_u64().unwrap_or(0),
                calado: m["calado"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    v.sort_by(|a, b| b.pior_ms.cmp(&a.pior_ms).then(a.nome.cmp(&b.nome)));
    v
}

/// A tabela de tempo dos ganchos da execução `execucao_id`.
#[component]
pub fn MedidasGanchos(execucao_id: String) -> impl IntoView {
    let dados = RwSignal::new(None::<Result<Value, String>>);
    wasm_bindgen_futures::spawn_local(async move {
        let url = format!(
            "/api/v1/execucoes/{}",
            crate::auth::url_encode(&execucao_id)
        );
        dados.set(Some(crate::gateway_http::get_json::<Value>(&url).await));
    });
    view! {
        <section class="medidas-ganchos">
            <h4>{crate::t!("Tempo dos ganchos", "Hook timings")}</h4>
            {move || match dados.get() {
                None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo...", "Loading...")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Some(Ok(v)) => {
                    let linhas = ler(&v);
                    if linhas.is_empty() {
                        view! { <p class="muted">{crate::t!("Nenhum gancho rodou.", "No hook ran.")}</p> }.into_any()
                    } else {
                        view! {
                            <table class="tabela-comparacao">
                                <thead><tr>
                                    <th scope="col">{crate::t!("Gancho", "Hook")}</th>
                                    <th scope="col">{crate::t!("Vezes", "Runs")}</th>
                                    <th scope="col">{crate::t!("Média (ms)", "Average (ms)")}</th>
                                    <th scope="col">{crate::t!("Pior (ms)", "Worst (ms)")}</th>
                                    <th scope="col">{crate::t!("Falhas seguidas", "Failures in a row")}</th>
                                    <th scope="col">{crate::t!("Calado", "Muted")}</th>
                                </tr></thead>
                                <tbody>
                                    {linhas.into_iter().map(|l| view! {
                                        <tr>
                                            <td>{l.nome}</td>
                                            <td>{l.vezes}</td>
                                            <td>{l.media_ms}</td>
                                            <td>{l.pior_ms}</td>
                                            <td>{l.falhas_seguidas}</td>
                                            <td>{if l.calado { crate::t!("sim", "yes") } else { "—" }}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                }
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn le_e_ordena_pelo_pior_tempo() {
        let v = json!({"medidas_ganchos": [
            ["rapido", {"vezes": 4, "total_ms": 40, "pior_ms": 15, "falhas_seguidas": 0, "calado": false}],
            ["lento", {"vezes": 2, "total_ms": 3000, "pior_ms": 2500, "falhas_seguidas": 3, "calado": true}]
        ]});
        let l = ler(&v);
        assert_eq!(l[0].nome, "lento");
        assert_eq!(l[0].media_ms, 1500);
        assert!(l[0].calado);
        assert_eq!(l[1].media_ms, 10);
        assert!(ler(&json!({})).is_empty());
    }
}
