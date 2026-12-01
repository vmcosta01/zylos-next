//! DAG do Swarm (F23.5): a árvore real de execuções e subagentes.
//!
//! Lê `/api/v1/execucoes?limite=100` (cada uma traz `pai_id` quando é subagente) e desenha a
//! árvore: cada execução raiz com os subagentes que ela criou, em níveis, com estado, bot e
//! custo. Abrir um nó leva à aba Execuções com aquela execução. Antes a aba mostrava só um
//! contador do orquestrador antigo e um aviso de "Sprint". [`arvore`] é pura e testada.

use leptos::prelude::*;
use serde_json::Value;

/// Um nó da árvore já em ordem de desenho: (profundidade, execução).
pub fn arvore(execucoes: &[Value]) -> Vec<(usize, Value)> {
    let id = |e: &Value| e["id"].as_str().unwrap_or_default().to_string();
    let existe = |p: &str| execucoes.iter().any(|e| id(e) == p);
    // Raiz: sem pai ou com pai fora da janela listada.
    let mut saida = Vec::new();
    let mut visitados = std::collections::HashSet::new();
    fn descer(
        e: &Value,
        nivel: usize,
        todas: &[Value],
        saida: &mut Vec<(usize, Value)>,
        visitados: &mut std::collections::HashSet<String>,
    ) {
        let eid = e["id"].as_str().unwrap_or_default().to_string();
        if !visitados.insert(eid.clone()) || nivel > 16 {
            return;
        }
        saida.push((nivel, e.clone()));
        for f in todas
            .iter()
            .filter(|f| f["pai_id"].as_str() == Some(eid.as_str()))
        {
            descer(f, nivel + 1, todas, saida, visitados);
        }
    }
    for e in execucoes {
        let raiz = match e["pai_id"].as_str() {
            None => true,
            Some(p) => !existe(p),
        };
        if raiz {
            descer(e, 0, execucoes, &mut saida, &mut visitados);
        }
    }
    saida
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[derive(Clone, PartialEq)]
enum Estado {
    Carregando,
    Pronto(Vec<Value>),
    Erro(String),
}

#[component]
pub fn SwarmDagPanel() -> impl IntoView {
    let estado = RwSignal::new(Estado::Carregando);
    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/execucoes?limite=100").await {
                Ok(v) => estado.set(Estado::Pronto(
                    v["execucoes"].as_array().cloned().unwrap_or_default(),
                )),
                Err(e) => estado.set(Estado::Erro(crate::ui_error::report("execuções", &e))),
            }
        });
    };
    carregar();
    super::vivo::repetir(std::time::Duration::from_secs(10), move || async move {
        if let Ok(v) = crate::gateway_http::get_json::<Value>("/api/v1/execucoes?limite=100").await
        {
            estado.set(Estado::Pronto(
                v["execucoes"].as_array().cloned().unwrap_or_default(),
            ));
        }
    });

    view! {
        <div class="dag-panel">
            <div class="runs-head">
                <h2>{crate::t!("Árvore de execuções", "Run tree")}</h2>
                <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
            </div>
            <p class="muted">{crate::t!("Cada execução com os subagentes que ela criou. Atualiza a cada 10 s.", "Each run with the subagents it created. Refreshes every 10 s.")}</p>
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
                Estado::Pronto(l) if l.is_empty() => view! {
                    <div class="empty-state">
                        <p>{crate::t!("Nenhuma execução ainda.", "No runs yet.")}</p>
                        <p class="muted">{crate::t!("Mande uma tarefa a um bot no Chat; quando ele delegar a subagentes, a árvore aparece aqui.", "Send a task to a bot in the Chat; when it delegates to subagents, the tree shows up here.")}</p>
                    </div>
                }.into_any(),
                Estado::Pronto(l) => {
                    let subagentes = l.iter().filter(|e| e["pai_id"].is_string()).count();
                    view! {
                        <p class="muted" role="status">{crate::tf!("{} execução(ões), {subagentes} delas de subagente", "{} run(s), {subagentes} of them from subagents", l.len())}</p>
                        <ul class="dag-arvore" role="tree">
                            {arvore(&l).into_iter().map(|(nivel, e)| {
                                let id = txt(&e["id"]);
                                let estado_txt = txt(&e["estado"]);
                                let custo = e["gasto"]["custo_usd"].as_f64().unwrap_or(0.0);
                                view! {
                                    <li role="treeitem" attr:aria-level=(nivel + 1).to_string()
                                        style=format!("margin-left: {}rem", nivel as f32 * 1.5)>
                                        <button class=format!("run-item estado-{estado_txt}") on:click=move |_| {
                                            crate::nativo::pedir_abertura("execucao", &id);
                                        }>
                                            <strong>{format!("{}{}", if nivel > 0 { "↳ " } else { "" }, txt(&e["bot"]))}</strong>
                                            <span class="muted">{format!("{estado_txt} · US$ {custo:.4}")}</span>
                                            <span>{txt(&e["tarefa"]).chars().take(120).collect::<String>()}</span>
                                        </button>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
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
    fn arvore_em_niveis() {
        let l = vec![
            json!({"id": "a"}),
            json!({"id": "b", "pai_id": "a"}),
            json!({"id": "c", "pai_id": "b"}),
            json!({"id": "d"}),
            json!({"id": "e", "pai_id": "fora-da-janela"}),
        ];
        let t: Vec<(usize, String)> = arvore(&l)
            .into_iter()
            .map(|(n, e)| (n, e["id"].as_str().unwrap().to_string()))
            .collect();
        assert_eq!(
            t,
            vec![
                (0, "a".into()),
                (1, "b".into()),
                (2, "c".into()),
                (0, "d".into()),
                (0, "e".into())
            ]
        );
    }

    #[test]
    fn ciclo_nao_trava() {
        let l = vec![
            json!({"id": "a", "pai_id": "b"}),
            json!({"id": "b", "pai_id": "a"}),
        ];
        assert!(arvore(&l).len() <= 2);
    }
}
