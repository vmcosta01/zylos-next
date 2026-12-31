//! "Sites que bloqueiam robôs": a pessoa liga o modo furtivo (F69.3) num domínio. Fica dentro
//! da tela de rastreamentos e fala com `/api/v1/crawl/furtivo`.

use leptos::prelude::*;
use serde_json::{json, Value};

use crate::gateway_http::{delete_json, get_json, post_json};

const ROTA: &str = "/api/v1/crawl/furtivo";

/// O corpo do `POST` a partir dos campos do formulário.
pub fn corpo_do_pedido(dominio: &str, motivo: &str, proxies: &str) -> Result<Value, String> {
    let (dominio, motivo) = (dominio.trim(), motivo.trim());
    if dominio.is_empty() {
        return Err(crate::t!("Digite o domínio do site", "Type the site domain").into());
    }
    if motivo.chars().count() < 10 {
        return Err(crate::t!(
            "Escreva o motivo com pelo menos 10 letras",
            "Write a reason with at least 10 characters"
        )
        .into());
    }
    let proxies: Vec<&str> = proxies
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    Ok(json!({"dominio": dominio, "motivo": motivo, "proxies": proxies}))
}

/// `2026-03-15T10:00:00Z` vira `15/03/2026`.
pub(super) fn data_curta(rfc3339: &str) -> String {
    let dia = rfc3339.split('T').next().unwrap_or_default();
    match dia.split('-').collect::<Vec<_>>()[..] {
        [a, m, d] => format!("{d}/{m}/{a}"),
        _ => dia.to_string(),
    }
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[component]
pub fn PainelFurtivo() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let falha = RwSignal::new(None::<String>);
    let dominio = RwSignal::new(String::new());
    let motivo = RwSignal::new(String::new());
    let proxies = RwSignal::new(String::new());

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match get_json::<Value>(ROTA).await {
                Ok(v) => lista.set(v["dominios"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    let ligar = move |_| {
        let corpo = match corpo_do_pedido(
            &dominio.get_untracked(),
            &motivo.get_untracked(),
            &proxies.get_untracked(),
        ) {
            Ok(c) => c,
            Err(e) => {
                falha.set(Some(e));
                return;
            }
        };
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match post_json::<Value, Value>(ROTA, &corpo).await {
                Ok(_) => {
                    for campo in [dominio, motivo, proxies] {
                        campo.set(String::new());
                    }
                    carregar();
                }
                Err(e) => falha.set(Some(e)),
            }
        });
    };
    let desligar = move |nome: String| {
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let rota = format!("{ROTA}/{}", crate::auth::url_encode(&nome));
            match delete_json::<Value, Value>(&rota, &json!({})).await {
                Ok(_) => carregar(),
                Err(e) => falha.set(Some(e)),
            }
        });
    };

    view! {
        <details>
            // O clique que abre também recarrega: a lista só é buscada quando alguém olha.
            <summary on:click=move |_| carregar()>{crate::t!("Sites que bloqueiam robôs", "Sites that block bots")}</summary>
            <p class="muted">{crate::t!(
                "Nos sites desta lista, e só neles, o zylos se apresenta como um navegador comum. Ele continua respeitando o robots.txt do site e não usa isso em página com login nem para passar por cima de site pago.",
                "On the sites in this list, and only there, zylos presents itself as a regular browser. It still respects the site's robots.txt and never does this on logged-in pages or to get past a paywall."
            )}</p>
            <p class="muted">{crate::t!(
                "Vale por 90 dias; depois é preciso ligar de novo.",
                "Valid for 90 days; after that it must be turned on again."
            )}</p>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            {move || lista.get().into_iter().map(|d| {
                let nome = txt(&d["dominio"]);
                let rotulo = crate::tf!("Desligar {}", "Turn off {}", nome);
                view! {
                    <div class="timeline-row">
                        <strong>{nome.clone()}</strong>
                        <span>{txt(&d["motivo"])}</span>
                        <span class="muted">{crate::tf!("revisar até {}", "review by {}", data_curta(&txt(&d["rever_em"])))}</span>
                        {(d["vencido"] == true).then(|| view! { <span class="muted">{crate::t!("vencido: não vale mais", "expired: no longer valid")}</span> })}
                        <button class="btn btn-sm" aria-label=rotulo on:click=move |_| desligar(nome.clone())>{crate::t!("Desligar", "Turn off")}</button>
                    </div>
                }
            }).collect_view()}
            <div class="timeline-row">
                <input class="input" placeholder="exemplo.com.br" aria-label={crate::t!("Domínio", "Domain")}
                    prop:value=move || dominio.get() on:input=move |ev| dominio.set(event_target_value(&ev)) />
                <input class="input" placeholder={crate::t!("Motivo", "Reason")} aria-label={crate::t!("Motivo", "Reason")}
                    prop:value=move || motivo.get() on:input=move |ev| motivo.set(event_target_value(&ev)) />
                <input class="input" placeholder={crate::t!("Proxies (opcional): nomes das variáveis", "Proxies (optional): variable names")} aria-label={crate::t!("Variáveis dos proxies", "Proxy variables")}
                    prop:value=move || proxies.get() on:input=move |ev| proxies.set(event_target_value(&ev)) />
                <button class="btn btn-primary" on:click=ligar>{crate::t!("Ligar", "Turn on")}</button>
            </div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulario_vira_pedido() {
        let p = corpo_do_pedido(" exemplo.com ", "preços públicos", "PROXY_A, PROXY_B,").unwrap();
        assert_eq!(p["dominio"], "exemplo.com");
        assert_eq!(p["proxies"], json!(["PROXY_A", "PROXY_B"]));
        assert!(corpo_do_pedido(" ", "preços públicos", "").is_err());
        assert!(corpo_do_pedido("exemplo.com", "curto", "").is_err());
    }

    #[test]
    fn data_fica_curta() {
        assert_eq!(data_curta("2026-03-15T10:00:00Z"), "15/03/2026");
        assert_eq!(data_curta(""), "");
    }
}
