//! Tarefas (F23.5): o quadro de tarefas de todas as empresas, com dados reais.
//!
//! Lê `/api/v1/empresas` e o quadro de cada uma (`/api/v1/empresas/:nome/quadro`) e junta as
//! tarefas nas mesmas colunas do quadro da empresa. Antes a aba só mostrava um contador do
//! orquestrador antigo, que nada alimentava. [`juntar`] é pura e testada fora do navegador.

use leptos::prelude::*;
use serde_json::Value;

use super::empresas_panel::colunas;

/// Junta as tarefas dos quadros, marcando cada uma com a empresa (`_empresa`).
pub fn juntar(quadros: &[(String, Value)]) -> Vec<Value> {
    let mut todas = Vec::new();
    for (empresa, q) in quadros {
        for t in q["tarefas"].as_array().into_iter().flatten() {
            let mut t = t.clone();
            if let Some(m) = t.as_object_mut() {
                m.insert("_empresa".into(), Value::String(empresa.clone()));
            }
            todas.push(t);
        }
    }
    todas
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[derive(Clone, PartialEq)]
enum Estado {
    Carregando,
    Pronto {
        empresas: usize,
        tarefas: Vec<Value>,
    },
    Erro(String),
}

#[component]
pub fn TasksDag() -> impl IntoView {
    let estado = RwSignal::new(Estado::Carregando);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            let lista = match crate::gateway_http::get_json::<Value>("/api/v1/empresas").await {
                Ok(v) => v["empresas"].as_array().cloned().unwrap_or_default(),
                Err(e) => {
                    estado.set(Estado::Erro(crate::ui_error::report("tarefas", &e)));
                    return;
                }
            };
            let mut quadros = Vec::new();
            for e in &lista {
                let nome = txt(&e["nome"]);
                let c = format!("/api/v1/empresas/{}/quadro", crate::auth::url_encode(&nome));
                if let Ok(q) = crate::gateway_http::get_json::<Value>(&c).await {
                    quadros.push((super::projetos_panel::titulo_do_projeto(e), q));
                }
            }
            estado.set(Estado::Pronto {
                empresas: lista.len(),
                tarefas: juntar(&quadros),
            });
        });
    };
    carregar();

    view! {
        <div class="tasks-panel">
            <div class="runs-head">
                <h2>{crate::t!("Tarefas", "Tasks")}</h2>
                <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
            </div>
            {move || match estado.get() {
                Estado::Carregando => view! {
                    <div class="skeleton-grid" aria-busy="true"><div class="skeleton-card pulse"></div></div>
                }.into_any(),
                Estado::Erro(e) => view! {
                    <div class="error-banner" role="alert">
                        <p>{e}</p>
                        <button class="cta-retry" on:click=move |_| carregar()>{crate::t!("Tentar novamente", "Try again")}</button>
                    </div>
                }.into_any(),
                Estado::Pronto { empresas: 0, .. } => view! {
                    <div class="empty-state">
                        <p>{crate::t!("Nenhum projeto ainda.", "No projects yet.")}</p>
                        <p class="muted">{crate::t!("As tarefas nascem das metas de um projeto. Crie um na aba Projetos.", "Tasks are born from the goals of a project. Create one in the Projects tab.")}</p>
                    </div>
                }.into_any(),
                Estado::Pronto { empresas, tarefas } if tarefas.is_empty() => view! {
                    <div class="empty-state">
                        <p>{crate::tf!("Nenhuma tarefa em {empresas} projeto(s).", "No tasks in {empresas} project(s).")}</p>
                        <p class="muted">{crate::t!("Dê uma meta a um projeto (aba Projetos) e o coordenador planeja as tarefas.", "Give a goal to a project (Projects tab) and the coordinator plans the tasks.")}</p>
                    </div>
                }.into_any(),
                Estado::Pronto { empresas, tarefas } => {
                    let total = tarefas.len();
                    view! {
                        <p class="muted" role="status">{crate::tf!("{total} tarefa(s) em {empresas} projeto(s)", "{total} task(s) in {empresas} project(s)")}</p>
                        <div class="kanban">
                            {colunas(&tarefas).into_iter().map(|(_, nome, ts)| view! {
                                <section class="kanban-coluna" aria-label=nome>
                                    <h3>{format!("{nome} ({})", ts.len())}</h3>
                                    {ts.into_iter().map(|t| view! {
                                        <div class="kanban-cartao">
                                            <strong>{format!("#{} {}", t["id"].as_u64().unwrap_or(0), txt(&t["titulo"]))}</strong>
                                            <span class="muted">{format!("{} · {}", txt(&t["_empresa"]), txt(&t["cargo"]))}</span>
                                            {t["erro"].as_str().map(|e| view! { <span class="error-text">{e.to_string()}</span> })}
                                        </div>
                                    }).collect_view()}
                                </section>
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn junta_marcando_a_empresa() {
        let q = vec![
            (
                "acme".to_string(),
                json!({"tarefas": [{"id": 1, "situacao": "aberta"}]}),
            ),
            (
                "beta".to_string(),
                json!({"tarefas": [{"id": 2, "situacao": "feita"}, {"id": 3, "situacao": "aberta"}]}),
            ),
            ("vazia".to_string(), json!({})),
        ];
        let t = juntar(&q);
        assert_eq!(t.len(), 3);
        assert_eq!(t[0]["_empresa"], "acme");
        assert_eq!(t[2]["_empresa"], "beta");
        let abertas = colunas(&t)
            .into_iter()
            .find(|(s, _, _)| *s == "aberta")
            .unwrap()
            .2;
        assert_eq!(abertas.len(), 2);
    }
}
