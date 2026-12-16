//! F51.6: a fila de revisão medida, lida de `GET /api/v1/prs/metricas`.
//!
//! Mostra as medianas (até o 1º comentário, tempo na fila, rodadas) de todos os PRs e por
//! risco, e a lista curta dos que precisam de você: risco alto ou fila acima do histórico.
//! Fila desligada ou sem permissão: a seção não aparece.

use leptos::prelude::*;
use serde_json::Value;

/// Uma linha da tabela: horas ou rodadas com uma casa, "—" quando não há dado.
pub fn celula(v: &Value, horas: bool) -> String {
    match v.as_f64() {
        Some(x) if horas => format!("{x:.1} h"),
        Some(x) => format!("{x:.1}"),
        None => "—".into(),
    }
}

fn linha(rotulo: String, n: &Value) -> impl IntoView {
    view! {
        <tr>
            <td>{rotulo}</td>
            <td>{n["prs"].as_u64().unwrap_or(0)}</td>
            <td>{celula(&n["horas_ate_comentario"], true)}</td>
            <td>{celula(&n["horas_na_fila"], true)}</td>
            <td>{celula(&n["rodadas"], false)}</td>
        </tr>
    }
}

#[component]
pub fn FilaRevisao() -> impl IntoView {
    let dados = RwSignal::new(None::<Value>);
    leptos::task::spawn_local(async move {
        if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/prs/metricas").await {
            if v["ligada"] == true {
                dados.set(Some(v));
            }
        }
    });
    move || {
        dados.get().map(|v| {
            let avisos: Vec<String> = v["avisos"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let por_risco: Vec<(String, Value)> = v["por_risco"]
                .as_object()
                .map(|o| o.iter().map(|(k, n)| (k.clone(), n.clone())).collect())
                .unwrap_or_default();
            view! {
                <section class="fila-revisao">
                    <h3>{crate::t!("Fila de revisão dos PRs", "PR review queue")}</h3>
                    {(!avisos.is_empty()).then(|| view! {
                        <div class="error-banner" role="alert">
                            <strong>{crate::t!("Precisa de você", "Needs you")}</strong>
                            <ul>{avisos.into_iter().map(|a| view! { <li>{a}</li> }).collect_view()}</ul>
                        </div>
                    })}
                    <table class="tabela">
                        <thead><tr>
                            <th>{crate::t!("Grupo", "Group")}</th>
                            <th>"PRs"</th>
                            <th>{crate::t!("Até o 1º comentário", "To first comment")}</th>
                            <th>{crate::t!("Na fila", "In queue")}</th>
                            <th>{crate::t!("Rodadas", "Rounds")}</th>
                        </tr></thead>
                        <tbody>
                            {linha(crate::t!("Todos", "All").to_string(), &v["todos"])}
                            {por_risco.into_iter().map(|(r, n)| linha(crate::tf!("Risco {}", "Risk {}", r), &n)).collect_view()}
                        </tbody>
                    </table>
                    <p class="muted">{crate::t!("Medianas. O aviso só sai para risco alto ou fila acima do maior tempo já visto.", "Medians. Alerts only for high risk or a queue above the longest time seen.")}</p>
                </section>
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celulas() {
        assert_eq!(celula(&serde_json::json!(2.25), true), "2.2 h");
        assert_eq!(celula(&serde_json::json!(3), false), "3.0");
        assert_eq!(celula(&Value::Null, true), "—");
    }
}
