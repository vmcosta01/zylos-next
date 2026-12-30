//! 46.5: fila de envio do rastro ao coletor OTLP. Lê `GET /api/v1/rastro/otlp/estado`.
//! `null` = sem exportador configurado, então não há fila para mostrar.

use leptos::prelude::*;
use serde::Deserialize;

/// Estado da fila de envio do rastro ao coletor OTLP.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fila {
    pub capacidade: u64,
    pub na_fila: u64,
    pub enviados: u64,
    pub falhas: u64,
    pub descartes: u64,
}

/// Cartão da fila de envio do rastro ao coletor OTLP.
#[component]
pub fn FilaRastro() -> impl IntoView {
    let dados = RwSignal::new(None::<Result<Option<Fila>, String>>);
    wasm_bindgen_futures::spawn_local(async move {
        let resultado =
            crate::gateway_http::get_json::<Option<Fila>>("/api/v1/rastro/otlp/estado").await;
        // A pessoa pode ter saído da tela antes da resposta.
        let _ = dados.try_set(Some(resultado));
    });
    view! {
        {move || match dados.get() {
            None => view! { <p class="muted" aria-busy="true">{crate::t!("Lendo...", "Loading...")}</p> }.into_any(),
            Some(resultado) => match resultado {
                Ok(None) => ().into_any(),
                Err(e) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                Ok(Some(fila)) => {
                    let na_fila = crate::tf!("{} de {}", "{} of {}", fila.na_fila, fila.capacidade);
                    let aviso = (fila.descartes > 0).then(|| view! {
                        <p class="muted">{crate::t!(
                            "Parte do rastro foi jogada fora porque o coletor não deu conta; as execuções não foram afetadas.",
                            "Some trace data was dropped because the collector could not keep up; runs were not affected."
                        )}</p>
                    });
                    view! {
                        <section class="fila-rastro">
                            <h4>{crate::t!("Fila do rastro (OTLP)", "Trace queue (OTLP)")}</h4>
                            <div class="metrics-bar">
                                <div class="metric-card">
                                    <span class="metric-label">{crate::t!("Na fila", "In queue")}</span>
                                    <span class="metric-value">{na_fila}</span>
                                </div>
                                <div class="metric-card">
                                    <span class="metric-label">{crate::t!("Enviados", "Sent")}</span>
                                    <span class="metric-value">{fila.enviados}</span>
                                </div>
                                <div class="metric-card">
                                    <span class="metric-label">{crate::t!("Falhas", "Failures")}</span>
                                    <span class="metric-value">{fila.falhas}</span>
                                </div>
                                <div class="metric-card">
                                    <span class="metric-label">{crate::t!("Descartes", "Dropped")}</span>
                                    <span class="metric-value">{fila.descartes}</span>
                                </div>
                            </div>
                            {aviso}
                        </section>
                    }.into_any()
                }
            },
        }}
    }
}
