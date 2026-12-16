//! Skills (F23.2): as skills que os agentes usam de verdade e os contratos do editor.
//!
//! - `GET /api/v1/skills/instaladas`: pastas com `SKILL.md`/`skill.json` que a ferramenta
//!   `skills.listar` enxerga. Abrir mostra as instruções; "Testar no chat" leva ao chat com um
//!   pedido que usa a skill (o agente lê com `skills.ler`).
//! - `GET /api/v1/skills/contracts`: contratos salvos no Editor de Skills.
//!
//! [`pedido_de_teste`] é puro e testado fora do navegador.

use leptos::prelude::*;
use serde_json::Value;

/// O texto que vai para o chat ao testar a skill `nome`.
pub fn pedido_de_teste(nome: &str) -> String {
    crate::tf!(
        "Use a skill \"{nome}\" (leia as instruções com skills.ler) para: ",
        "Use the skill \"{nome}\" (read the instructions with skills.ler) to: "
    )
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[derive(Clone, PartialEq)]
enum Lista {
    Carregando,
    Pronta(Vec<Value>),
    Erro(String),
}

#[component]
pub fn PainelSkills() -> impl IntoView {
    let instaladas = RwSignal::new(Lista::Carregando);
    let pastas = RwSignal::new(Vec::<String>::new());
    let contratos = RwSignal::new(Lista::Carregando);
    let aberta = RwSignal::new(None::<Value>);
    // F33: skill sendo gravada e portada (painel da direita).
    let assimilando = RwSignal::new(None::<String>);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/skills/instaladas").await {
                Ok(v) => {
                    pastas.set(
                        v["pastas"]
                            .as_array()
                            .map(|a| a.iter().map(txt).collect())
                            .unwrap_or_default(),
                    );
                    instaladas.set(Lista::Pronta(
                        v["skills"].as_array().cloned().unwrap_or_default(),
                    ));
                }
                Err(e) => instaladas.set(Lista::Erro(crate::ui_error::report("skills", &e))),
            }
            match crate::gateway_http::get_json::<Value>("/api/v1/skills/contracts").await {
                Ok(v) => contratos.set(Lista::Pronta(
                    v["contracts"].as_array().cloned().unwrap_or_default(),
                )),
                Err(e) => contratos.set(Lista::Erro(crate::ui_error::report("contratos", &e))),
            }
        });
    };
    carregar();

    let abrir = move |nome: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!(
                "/api/v1/skills/instaladas/{}",
                crate::auth::url_encode(&nome)
            );
            match crate::gateway_http::get_json::<Value>(&caminho).await {
                Ok(v) => {
                    assimilando.set(None);
                    aberta.set(Some(v));
                }
                Err(e) => instaladas.set(Lista::Erro(crate::ui_error::report("skill", &e))),
            }
        });
    };

    let testar = move |nome: String| {
        crate::nativo::pedir_abertura("chat-texto", &pedido_de_teste(&nome));
    };

    view! {
        <div class="runs-panel skills-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Skills dos agentes", "Agents' skills")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                {move || match instaladas.get() {
                    Lista::Carregando => view! {
                        <div class="skeleton-grid" aria-busy="true"><div class="skeleton-card pulse"></div></div>
                    }.into_any(),
                    Lista::Erro(e) => view! {
                        <div class="error-banner" role="alert">
                            <p>{e}</p>
                            <button class="cta-retry" on:click=move |_| carregar()>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any(),
                    Lista::Pronta(l) if l.is_empty() => view! {
                        <div class="empty-state">
                            <p>{crate::t!("Nenhuma skill instalada.", "No skills installed.")}</p>
                            <p class="muted">{format!(
                                "Uma skill é uma pasta com SKILL.md (nome e descrição no cabeçalho). Os agentes procuram em: {}.",
                                pastas.get().join(", ")
                            )}</p>
                        </div>
                    }.into_any(),
                    Lista::Pronta(l) => l.into_iter().map(|s| {
                        let nome = txt(&s["nome"]);
                        let (n1, n2, n3) = (nome.clone(), nome.clone(), nome.clone());
                        view! {
                            <div class="run-item">
                                <strong>{nome}</strong>
                                <span class="muted">{txt(&s["descricao"])}</span>
                                <div class="timeline-row">
                                    <button class="btn btn-sm" on:click=move |_| abrir(n1.clone())>{crate::t!("Ver instruções", "See instructions")}</button>
                                    <button class="btn btn-sm btn-primary" on:click=move |_| testar(n2.clone())>{crate::t!("Testar no chat", "Test in chat")}</button>
                                    <button class="btn btn-sm" on:click=move |_| assimilando.set(Some(n3.clone()))>{crate::t!("Gravar e portar", "Record and port")}</button>
                                </div>
                            </div>
                        }
                    }).collect_view().into_any(),
                }}

                <crate::components::assimilador_panel::ImportarCli ao_importar=move || carregar() />
                <crate::components::skill_importar::ImportarSkill ao_instalar=move || carregar() />

                <div class="runs-head"><h2>{crate::t!("Contratos do Editor de Skills", "Skill Editor contracts")}</h2></div>
                {move || match contratos.get() {
                    Lista::Carregando => ().into_any(),
                    Lista::Erro(e) => view! { <p class="erro" role="alert">{e}</p> }.into_any(),
                    Lista::Pronta(l) if l.is_empty() => view! {
                        <p class="muted">{crate::t!("Nenhum contrato salvo. Crie um na aba Editor de Skills.", "No contracts saved. Create one in the Skill Editor tab.")}</p>
                    }.into_any(),
                    Lista::Pronta(l) => l.into_iter().map(|c| view! {
                        <div class="run-item">
                            <strong>{txt(&c["name"])}</strong>
                            <span class="muted">{format!("{} · {}", txt(&c["category"]), txt(&c["updated_at"]))}</span>
                            <span>{txt(&c["description"])}</span>
                        </div>
                    }).collect_view().into_any(),
                }}
            </div>
            <div class="runs-timeline">
                {move || assimilando.get().map(|n| view! {
                    <crate::components::assimilador_panel::GravarEPortar nome=n />
                })}
                {move || match aberta.get() {
                    _ if assimilando.get().is_some() => ().into_any(),
                    None => view! { <p class="muted">{crate::t!("Escolha uma skill para ver as instruções que o agente recebe.", "Choose a skill to see the instructions the agent receives.")}</p> }.into_any(),
                    Some(s) => view! {
                        <h3>{txt(&s["nome"])}</h3>
                        <p class="muted">{txt(&s["pasta"])}</p>
                        <pre class="tool-result">{txt(&s["conteudo"])}</pre>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pedido_cita_a_skill() {
        let p = pedido_de_teste("resumir-pdf");
        assert!(p.contains("\"resumir-pdf\""));
        assert!(p.contains("skills.ler"));
    }
}
