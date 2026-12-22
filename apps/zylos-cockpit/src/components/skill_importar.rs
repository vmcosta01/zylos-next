//! F51.5: importar uma skill de um repositório git, com prévia antes de instalar.
//!
//! `POST /api/v1/skills/importar` sem `impressao` só mostra a prévia (instruções, ferramentas,
//! licença, scripts, varredura anti-SkillJect). "Instalar" manda a impressão da prévia: se a
//! skill mudou no meio, o gateway recusa. Skill bloqueada pela varredura não tem botão; licença
//! copyleft pede a caixa marcada. A skill entra como "não verificada" (scripts só com
//! aprovação, a cada uso).

use leptos::prelude::*;
use serde_json::{json, Value};

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Lista de textos de um campo JSON.
pub fn lista(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().map(txt).collect())
        .unwrap_or_default()
}

/// O corpo do pedido: prévia sem impressão, instalação com ela.
pub fn corpo(fonte: &str, nome: &str, impressao: Option<&str>, copyleft: bool) -> Value {
    let nome = nome.trim();
    json!({
        "fonte": fonte.trim(),
        "nome": (!nome.is_empty()).then_some(nome),
        "impressao": impressao,
        "aceitar_copyleft": copyleft,
    })
}

/// Cartão "Importar skill de um repositório".
#[component]
pub fn ImportarSkill(#[prop(into)] ao_instalar: Callback<()>) -> impl IntoView {
    let fonte = RwSignal::new(String::new());
    let nome = RwSignal::new(String::new());
    let copyleft = RwSignal::new(false);
    let ocupado = RwSignal::new(false);
    let previa = RwSignal::new(None::<Value>);
    let erro = RwSignal::new(None::<String>);
    let feito = RwSignal::new(None::<String>);

    let enviar = move |instalar: bool| {
        let impressao = previa
            .get_untracked()
            .filter(|_| instalar)
            .map(|p| txt(&p["impressao"]));
        let c = corpo(
            &fonte.get_untracked(),
            &nome.get_untracked(),
            impressao.as_deref(),
            copyleft.get_untracked(),
        );
        ocupado.set(true);
        erro.set(None);
        feito.set(None);
        leptos::task::spawn_local(async move {
            match crate::gateway_http::post_json_detalhado::<_, Value>(
                "/api/v1/skills/importar",
                &c,
            )
            .await
            {
                Ok(v) if instalar => {
                    feito.set(Some(crate::tf!(
                        "Skill {} instalada como não verificada.",
                        "Skill {} installed as unverified.",
                        txt(&v["nome"])
                    )));
                    previa.set(None);
                    ao_instalar.run(());
                }
                Ok(v) => previa.set(Some(v)),
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    view! {
        <div class="run-item">
            <strong>{crate::t!("Importar skill de um repositório", "Import skill from a repository")}</strong>
            <span class="muted">{crate::t!(
                "URL https de um repositório git (um catálogo ou uma skill). Nada é instalado antes da prévia.",
                "https URL of a git repository (a catalog or one skill). Nothing is installed before the preview."
            )}</span>
            <div class="timeline-row">
                <input class="input" placeholder="https://github.com/…" prop:value=move || fonte.get()
                    on:input=move |ev| { fonte.set(event_target_value(&ev)); previa.set(None); } />
                <input class="input" placeholder=crate::t!("nome ou caminho (catálogo)", "name or path (catalog)")
                    prop:value=move || nome.get()
                    on:input=move |ev| { nome.set(event_target_value(&ev)); previa.set(None); } />
                <button class="btn btn-sm" disabled=move || ocupado.get() || fonte.get().trim().is_empty()
                    on:click=move |_| enviar(false)>
                    {crate::t!("Ver prévia", "Preview")}
                </button>
            </div>
            {move || ocupado.get().then(|| view! { <p class="muted" aria-busy="true">{crate::t!("Baixando e conferindo…", "Downloading and checking…")}</p> })}
            {move || erro.get().map(|e| view! { <p class="erro" role="alert">{e}</p> })}
            {move || feito.get().map(|t| view! { <p class="ok" role="status">{t}</p> })}
            {move || previa.get().map(|p| {
                let bloqueada = p["bloqueada"] == true;
                let pede_copyleft = p["licenca_copyleft"] == true;
                let ferramentas = lista(&p["ferramentas"]).join(", ");
                let avisos = lista(&p["avisos"]);
                view! {
                    <div class="cartao-previa">
                        <h4>{txt(&p["nome"])}</h4>
                        <p>{txt(&p["descricao"])}</p>
                        <p class="muted">{crate::tf!(
                            "Licença: {} · Varredura: {} · Ferramentas: {}",
                            "License: {} · Scan: {} · Tools: {}",
                            p["licenca"].as_str().unwrap_or("?"),
                            txt(&p["veredito"]),
                            if ferramentas.is_empty() { "—".to_string() } else { ferramentas }
                        )}</p>
                        <pre class="tool-result">{txt(&p["instrucoes"])}</pre>
                        {(!avisos.is_empty()).then(|| view! {
                            <ul class="avisos">{avisos.into_iter().map(|a| view! { <li>{a}</li> }).collect_view()}</ul>
                        })}
                        {if bloqueada {
                            view! { <p class="erro" role="alert">{crate::t!(
                                "A varredura bloqueou esta skill: ela não pode ser instalada.",
                                "The scan blocked this skill: it cannot be installed."
                            )}</p> }.into_any()
                        } else {
                            view! {
                                <div class="timeline-row">
                                    {pede_copyleft.then(|| view! {
                                        <label>
                                            <input type="checkbox" prop:checked=move || copyleft.get()
                                                on:change=move |ev| copyleft.set(event_target_checked(&ev)) />
                                            {crate::t!(" Li a licença copyleft e quero instalar", " I read the copyleft license and want to install")}
                                        </label>
                                    })}
                                    <button class="btn btn-sm btn-primary"
                                        disabled=move || ocupado.get() || (pede_copyleft && !copyleft.get())
                                        on:click=move |_| enviar(true)>
                                        {crate::t!("Instalar", "Install")}
                                    </button>
                                </div>
                            }.into_any()
                        }}
                    </div>
                }
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpo_da_previa_e_da_instalacao() {
        let p = corpo(" https://x.invalid/r.git ", "  ", None, false);
        assert_eq!(p["fonte"], "https://x.invalid/r.git");
        assert!(p["nome"].is_null());
        assert!(p["impressao"].is_null());
        let i = corpo(
            "https://x.invalid/r.git",
            "skills/rust-pro",
            Some("sha256:ab"),
            true,
        );
        assert_eq!(i["nome"], "skills/rust-pro");
        assert_eq!(i["impressao"], "sha256:ab");
        assert_eq!(i["aceitar_copyleft"], true);
        assert_eq!(lista(&json!(["a", "b"])), vec!["a", "b"]);
    }
}
