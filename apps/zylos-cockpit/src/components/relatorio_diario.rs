//! 101.4: o último relatório diário do zylos, no alto do painel do Sentinel.

use leptos::prelude::*;
use serde::Deserialize;

const CAMINHO: &str = "/api/v1/relatorio-diario";

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Relatorio {
    /// RFC 3339, na hora do servidor.
    quando: String,
    texto: String,
}

fn dia(rfc3339: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(rfc3339).map_or_else(
        |_| rfc3339.to_string(),
        |d| d.format("%d/%m/%Y %H:%M").to_string(),
    )
}

#[component]
pub fn RelatorioDiario() -> impl IntoView {
    // `None` enquanto carrega.
    let relatorio = RwSignal::new(None::<Result<Option<Relatorio>, String>>);
    leptos::task::spawn_local(async move {
        let r = crate::gateway_http::get_json_detalhado(CAMINHO).await;
        relatorio.try_set(Some(r));
    });
    view! {
        <section data-teste="relatorio-diario" aria-live="polite">
            <h3>{crate::t!("Relatório diário", "Daily report")}</h3>
            {move || relatorio.get().map(|r| match r {
                Ok(Some(r)) => view! {
                    <p class="muted">{dia(&r.quando)}</p>
                    <p style="white-space:pre-line">{r.texto}</p>
                }.into_any(),
                Ok(None) => view! {
                    <p class="muted">{crate::t!(
                        "O primeiro sai na próxima manhã em que o zylos estiver ligado.",
                        "The first one comes out on the next morning zylos is on."
                    )}</p>
                }.into_any(),
                Err(e) => view! { <p class="error-banner" role="alert">{e}</p> }.into_any(),
            })}
        </section>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_resposta_do_gateway() {
        let r: Option<Relatorio> = serde_json::from_str(
            r#"{"quando":"2027-01-02T08:00:00-03:00","texto":"Relatório do zylos"}"#,
        )
        .unwrap();
        assert_eq!(dia(&r.unwrap().quando), "02/01/2027 08:00");
        assert_eq!(
            serde_json::from_str::<Option<Relatorio>>("null").unwrap(),
            None
        );
    }
}
