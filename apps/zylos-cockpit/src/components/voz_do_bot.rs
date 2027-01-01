//! F49.21: escolher a voz de um bot, ouvir uma amostra e baixar a voz que ainda não está aqui.
//!
//! A escolha grava na hora (`PUT /api/v1/bots/:nome/voz`); vale no painel de voz e na sala.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_contrato::voz::{timbre, PADRAO, TIMBRES};

use crate::gateway_http::{get_json_detalhado, post_json_detalhado, put_json_detalhado};

/// O estado de uma voz em `GET /api/v1/voz/vozes`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct EstadoVoz {
    id: String,
    megabytes: u32,
    pronta: bool,
    /// MB que já chegaram, enquanto baixa.
    baixando: Option<u32>,
    erro: Option<String>,
}

#[derive(Deserialize)]
struct Vozes {
    vozes: Vec<EstadoVoz>,
}

/// `1 GB = 1000 MB`, com uma casa.
fn tamanho(megabytes: u32) -> String {
    if megabytes < 1_000 {
        return format!("{megabytes} MB");
    }
    let gb = format!("{:.1} GB", f64::from(megabytes) / 1_000.0);
    if crate::i18n::ingles() {
        gb
    } else {
        gb.replace('.', ",")
    }
}

/// As vozes para um bot. `trocou` recebe o id gravado.
#[component]
pub fn VozDoBot(
    nome: String,
    /// O nome que a pessoa vê, dito na amostra.
    mostrado: String,
    voz: String,
    trocou: Callback<String>,
) -> impl IntoView {
    let escolhida = RwSignal::new(timbre(&voz).unwrap_or(PADRAO));
    let vozes = RwSignal::new(Vec::<EstadoVoz>::new());
    let ocupado = RwSignal::new(false);
    let erro = RwSignal::new(None::<String>);

    // Lê o estado das vozes e, enquanto alguma baixa, volta a ler. O `try_` para tudo quando a
    // pessoa sai da tela.
    let acompanhar = move || {
        spawn_local(async move {
            loop {
                let lida = get_json_detalhado::<Vozes>("/api/v1/voz/vozes").await;
                let baixando = match lida {
                    Ok(v) => {
                        let baixando = v.vozes.iter().any(|v| v.baixando.is_some());
                        if vozes.try_set(v.vozes).is_some() {
                            return;
                        }
                        baixando
                    }
                    Err(e) => {
                        let _ = erro.try_set(Some(e));
                        false
                    }
                };
                if !baixando {
                    return;
                }
                gloo_timers::future::sleep(Duration::from_secs(2)).await;
            }
        });
    };
    acompanhar();

    let nome = StoredValue::new(nome);
    let escolher = move |id: &'static str| {
        ocupado.set(true);
        erro.set(None);
        spawn_local(async move {
            let nome = crate::auth::url_encode(&nome.get_value());
            let url = format!("/api/v1/bots/{nome}/voz");
            match put_json_detalhado::<_, Value>(&url, &json!({ "voz": id })).await {
                Ok(_) => {
                    if let Some(t) = timbre(id) {
                        let _ = escolhida.try_set(t);
                    }
                    trocou.run(id.to_string());
                }
                Err(e) => {
                    let _ = erro.try_set(Some(e));
                }
            }
            let _ = ocupado.try_set(false);
        });
    };
    let ouvir = move |_| {
        let id = escolhida.get_untracked().id;
        let frase = format!("Oi, eu sou {}. É assim que eu falo.", mostrado);
        ocupado.set(true);
        erro.set(None);
        spawn_local(async move {
            if let Err(e) = super::voice_panel::tocar_amostra(id, &frase).await {
                let _ = erro.try_set(Some(e));
            }
            let _ = ocupado.try_set(false);
        });
    };
    let ouvir = StoredValue::new(ouvir);
    let baixar = move |_| {
        let id = escolhida.get_untracked().id;
        ocupado.set(true);
        erro.set(None);
        spawn_local(async move {
            let url = format!("/api/v1/voz/vozes/{id}/baixar");
            match post_json_detalhado::<_, Value>(&url, &json!({})).await {
                Ok(_) => acompanhar(),
                Err(e) => {
                    let _ = erro.try_set(Some(e));
                }
            }
            let _ = ocupado.try_set(false);
        });
    };

    // O que dá para fazer com a voz escolhida: ouvir, esperar ou baixar.
    let acao = move || {
        let v = vozes
            .get()
            .into_iter()
            .find(|v| v.id == escolhida.get().id)?;
        let total = tamanho(v.megabytes);
        Some(if v.pronta {
            view! {
                <button type="button" class="btn btn-sm" disabled=move || ocupado.get()
                    on:click=move |ev| ouvir.with_value(|f| f(ev))>
                    {crate::t!("Ouvir", "Listen")}
                </button>
            }
            .into_any()
        } else if let Some(mb) = v.baixando {
            let chegou = tamanho(mb);
            view! {
                <p role="status">{crate::tf!(
                    "Baixando a voz: {chegou} de {total}.",
                    "Downloading the voice: {chegou} of {total}."
                )}</p>
            }
            .into_any()
        } else {
            view! {
                <p>{crate::t!(
                    "Esta voz ainda não foi baixada. Até lá, o bot fala com uma voz que já está no computador.",
                    "This voice has not been downloaded yet. Until then, the bot uses a voice already on the computer."
                )}</p>
                {v.erro.map(|e| view! {
                    <p class="error-banner" role="alert">
                        {crate::t!("O download falhou: ", "The download failed: ")}{e}
                    </p>
                })}
                <button type="button" class="btn btn-sm" disabled=move || ocupado.get() on:click=baixar>
                    {crate::tf!("Baixar ({total})", "Download ({total})")}
                </button>
            }
            .into_any()
        })
    };

    let ingles = crate::i18n::ingles();
    view! {
        <div class="robos-fila" role="group" aria-label=crate::t!("Voz", "Voice")>
            {TIMBRES.map(|t| view! {
                <button type="button" aria-pressed=move || (escolhida.get() == t).to_string()
                    disabled=move || ocupado.get()
                    on:click=move |_| escolher(t.id)>
                    <span>{t.nome}</span>
                    <small>{if ingles { t.descricao_en } else { t.descricao }}</small>
                </button>
            }).collect_view()}
        </div>
        {acao}
        {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn tamanho_em_mb_e_em_gb() {
        assert_eq!(super::tamanho(98), "98 MB");
        assert!(["2,4 GB", "2.4 GB"].contains(&super::tamanho(2_438).as_str()));
    }
}
