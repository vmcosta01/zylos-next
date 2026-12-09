//! Prévia do app (F37.22): quando o agente abre o servidor de desenvolvimento com
//! `previa.abrir`, aparece aqui um cartão com o endereço, o resultado da última conferência
//! (a página respondeu bem ou o erro que mostrou), a página embutida e os botões Conferir
//! agora e Fechar. Sem prévia aberta, não mostra nada.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Conferencia {
    #[serde(default)]
    pub status: Option<u16>,
    #[serde(default)]
    pub erros: Vec<String>,
    #[serde(default)]
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Previa {
    pub chave: String,
    pub url: String,
    #[serde(default)]
    pub pasta: Option<String>,
    #[serde(default)]
    pub ultima: Option<Conferencia>,
}

/// Só endereço local vai para o `iframe` (o gateway já só guarda local; isto é a segunda
/// trava, do lado da tela).
pub fn url_embutivel(url: &str) -> bool {
    let resto = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"));
    let Some(resto) = resto else {
        return false;
    };
    let host = resto.split(['/', '?', '#']).next().unwrap_or("");
    if host.contains('@') {
        return false;
    }
    let sem_porta = match host.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => h,
        Some((_, "")) => return false,
        _ => host,
    };
    matches!(sem_porta, "localhost" | "127.0.0.1")
}

/// Frase curta da conferência.
pub fn situacao(c: Option<&Conferencia>) -> (bool, String) {
    match c {
        None => (
            true,
            crate::t!("ainda não conferida", "not checked yet").to_string(),
        ),
        Some(c) if c.ok => (
            true,
            crate::tf!(
                "a página respondeu bem (HTTP {})",
                "the page answered fine (HTTP {})",
                c.status.unwrap_or(0)
            ),
        ),
        Some(_) => (
            false,
            crate::t!("a página tem problema", "the page has a problem").to_string(),
        ),
    }
}

async fn carregar() -> Option<Vec<Previa>> {
    let v: Value = crate::gateway_http::get_json("/api/v1/previas")
        .await
        .ok()?;
    serde_json::from_value(v["previas"].clone()).ok()
}

async fn agir(chave: &str, acao: &str) -> Result<(), String> {
    let _: Value = crate::gateway_http::post_json_detalhado(
        "/api/v1/previas",
        &json!({"chave": chave, "acao": acao}),
    )
    .await?;
    Ok(())
}

/// Cartões das prévias abertas. Atualiza a cada 4 s.
#[component]
pub fn PreviaApp() -> impl IntoView {
    let previas = RwSignal::new(Vec::<Previa>::new());
    let mostrando = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let ocupadas = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let erro = RwSignal::new(None::<String>);
    let recarregar = move || {
        spawn_local(async move {
            if let Some(v) = carregar().await {
                previas.set(v);
            }
        });
    };
    recarregar();
    super::vivo::repetir(std::time::Duration::from_secs(4), move || async move {
        recarregar()
    });
    let fazer = move |chave: String, acao: &'static str| {
        if ocupadas.with_untracked(|o| o.contains(&chave)) {
            return;
        }
        ocupadas.update(|o| {
            o.insert(chave.clone());
        });
        spawn_local(async move {
            let r = agir(&chave, acao).await;
            ocupadas.update(|o| {
                o.remove(&chave);
            });
            match r {
                Ok(()) => {
                    erro.set(None);
                    if acao == "fechar" {
                        previas.update(|v| v.retain(|p| p.chave != chave));
                    }
                    recarregar();
                }
                Err(e) => erro.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    view! {
        <div class="chat-previas" aria-live="polite">
            <For
                each=move || previas.get()
                key=|p| (p.chave.clone(), p.ultima.clone().map(|c| (c.ok, c.status, c.erros)))
                let:p
            >
                {
                    let chave = p.chave.clone();
                    let (k1, k2, k3, k4, k5) =
                        (chave.clone(), chave.clone(), chave.clone(), chave.clone(), chave.clone());
                    let ocupado = Signal::derive(move || ocupadas.with(|o| o.contains(&k1)));
                    let (bom, frase) = situacao(p.ultima.as_ref());
                    let erros = p.ultima.clone().map(|c| c.erros).unwrap_or_default();
                    let url = p.url.clone();
                    let url_frame = p.url.clone();
                    let embutivel = url_embutivel(&p.url);
                    let titulo = match &p.pasta {
                        Some(n) => crate::tf!("Prévia do app ({})", "App preview ({})", n),
                        None => crate::t!("Prévia do app", "App preview").to_string(),
                    };
                    let rotulo = titulo.clone();
                    view! {
                        <div class="card previa-app" role="region" aria-label=rotulo>
                            <header class="computer-mini-head">
                                <i class="ph ph-eye" aria-hidden="true"></i>
                                <strong>{titulo}</strong>
                                <a href=url.clone() target="_blank" rel="noopener noreferrer">{url.clone()}</a>
                            </header>
                            <p class=if bom { "previa-ok" } else { "error-banner" }>{frase}</p>
                            {(!erros.is_empty()).then(|| view! {
                                <ul class="previa-erros">
                                    {erros.into_iter().map(|e| view! { <li>{e}</li> }).collect_view()}
                                </ul>
                            })}
                            <div class="pergunta-mcp-acoes">
                                <button class="cta-secondary" disabled=ocupado on:click=move |_| fazer(k2.clone(), "conferir")>
                                    <i class="ph ph-arrows-clockwise" aria-hidden="true"></i>
                                    {crate::t!("Conferir agora", "Check now")}
                                </button>
                                {embutivel.then(|| view! {
                                    <button class="cta-secondary" on:click=move |_| mostrando.update(|m| {
                                        if !m.remove(&k3) {
                                            m.insert(k3.clone());
                                        }
                                    })>
                                        {move || if mostrando.with(|m| m.contains(&k4)) {
                                            crate::t!("Esconder página", "Hide page")
                                        } else {
                                            crate::t!("Mostrar página", "Show page")
                                        }}
                                    </button>
                                })}
                                <button class="cta-secondary" disabled=ocupado on:click=move |_| fazer(k5.clone(), "fechar")>
                                    {crate::t!("Fechar prévia", "Close preview")}
                                </button>
                            </div>
                            {move || (embutivel && mostrando.with(|m| m.contains(&chave))).then(|| view! {
                                <iframe
                                    class="previa-frame"
                                    src=url_frame.clone()
                                    title=crate::t!("Página do app em desenvolvimento", "App page under development")
                                    sandbox="allow-scripts allow-forms allow-same-origin"
                                    referrerpolicy="no-referrer"
                                ></iframe>
                            })}
                        </div>
                    }
                }
            </For>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_endereco_local_vai_para_a_moldura() {
        assert!(url_embutivel("http://localhost:5173/"));
        assert!(url_embutivel("http://127.0.0.1:8080"));
        assert!(url_embutivel("http://localhost"));
        assert!(!url_embutivel("http://exemplo.com:5173/"));
        assert!(!url_embutivel("http://localhost@exemplo.com/"));
        assert!(!url_embutivel("http://localhost.exemplo.com/"));
        assert!(!url_embutivel("javascript:alert(1)"));
        assert!(!url_embutivel("http://localhost:/"));
    }

    #[test]
    fn situacao_da_conferencia() {
        assert!(situacao(None).0);
        let ruim = Conferencia {
            status: Some(500),
            erros: vec!["a página respondeu HTTP 500".into()],
            ok: false,
        };
        assert!(!situacao(Some(&ruim)).0);
        let boa = Conferencia {
            status: Some(200),
            erros: vec![],
            ok: true,
        };
        assert!(situacao(Some(&boa)).1.contains("200"));
    }
}
