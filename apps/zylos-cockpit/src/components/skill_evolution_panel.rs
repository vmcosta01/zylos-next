//! Skill Evolution Panel — Exibe contratos, grafo de evolução e hierarquia de skills (Fase 8).
//!
//! Consome endpoints via `/api/v1/hermes/skill-evolution/*` e exibe:
//! - Contagem de contratos ativos por tier (Planning/Functional/Atomic)
//! - Resumo do grafo de evolução (nós e arestas)
//! - Status do miner e trajectory compiler

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

/// Estado do painel de evolução de skills.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SkillEvolutionState {
    pub total_contracts: usize,
    pub planning_tier: usize,
    pub functional_tier: usize,
    pub atomic_tier: usize,
    pub graph_nodes: usize,
    pub graph_edges: usize,
    pub edge_types: Vec<String>,
    pub miner_status: String,
    pub trajectory_status: String,
}

async fn fetch_json(url: &str) -> Result<serde_json::Value, String> {
    let full_url = crate::gateway_http::api_url(url)?;
    let resp = crate::auth::authed(gloo_net::http::Request::get(&full_url))
        .send()
        .await
        .map_err(|e| format!("fetch error: {e}"))?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("json parse: {e}"))
}

/// Componente SkillEvolutionPanel para o cockpit.
#[component]
pub fn SkillEvolutionPanel() -> impl IntoView {
    let state = RwSignal::new(SkillEvolutionState::default());
    let loading = RwSignal::new(true);
    let error_msg = RwSignal::new(None::<String>);

    Effect::new(move |_| {
        spawn_local(async move {
            loading.set(true);
            error_msg.set(None);

            let mut s = SkillEvolutionState::default();

            // Fetch hierarchy stats
            match fetch_json("/api/v1/hermes/skill-evolution/hierarchy").await {
                Ok(json) => {
                    s.total_contracts =
                        json.get("total").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    s.planning_tier = json
                        .get("planning_count")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    s.functional_tier = json
                        .get("functional_count")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                    s.atomic_tier = json
                        .get("atomic_count")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize;
                }
                Err(e) => {
                    error_msg.set(Some(format!("Hierarchy: {e}")));
                }
            }

            // Fetch evolution graph summary
            if let Ok(json) = fetch_json("/api/v1/hermes/skill-evolution/graph").await {
                s.graph_nodes = json.get("nodes").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                s.graph_edges = json.get("edges").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                if let Some(types) = json.get("edge_types").and_then(|v| v.as_array()) {
                    s.edge_types = types
                        .iter()
                        .filter_map(|t| t.as_str().map(String::from))
                        .collect();
                }
            }

            // Check contracts endpoint availability
            match fetch_json("/api/v1/hermes/skill-evolution/contracts").await {
                Ok(_) => {
                    s.miner_status = "available".into();
                    s.trajectory_status = "available".into();
                }
                Err(_) => {
                    s.miner_status = "unavailable".into();
                    s.trajectory_status = "unavailable".into();
                }
            }

            state.set(s);
            loading.set(false);
        });
    });

    let estado = |ok: bool| {
        if ok {
            ("estado estado-ok", crate::t!("Disponível", "Available"))
        } else {
            (
                "estado estado-off",
                crate::t!("Indisponível", "Unavailable"),
            )
        }
    };
    view! {
        <div class="skill-evolution-panel pagina">
            <header class="pagina-cabeca">
                <div>
                    <h1>{crate::t!("Evolução", "Evolution")}</h1>
                    <p>{crate::t!("Skills que os agentes aprenderam com o uso, como se ligam e o que está rodando para minerar mais.", "Skills the agents learned from use, how they connect and what is running to mine more.")}</p>
                </div>
            </header>
            {move || {
                if loading.get() {
                    view! { <p class="muted">{crate::t!("Carregando a evolução das skills...", "Loading skill evolution data...")}</p> }.into_any()
                } else if let Some(err) = error_msg.get() {
                    view! { <p class="error-text">{err}</p> }.into_any()
                } else {
                    let s = state.get();
                    let (mc, mt) = estado(s.miner_status == "available");
                    let (tc, tt) = estado(s.trajectory_status == "available");
                    view! {
                        <h2 class="secao-titulo">{crate::tf!("Hierarquia de skills · {} contratos", "Skill hierarchy · {} contracts", s.total_contracts)}</h2>
                        <div class="numeros">
                            <div class="numero"><span class="numero-rotulo"><i class="ph ph-target" aria-hidden="true"></i>{crate::t!("Planejamento", "Planning")}</span><span class="numero-valor">{s.planning_tier}</span></div>
                            <div class="numero"><span class="numero-rotulo"><i class="ph ph-gear" aria-hidden="true"></i>{crate::t!("Funcional", "Functional")}</span><span class="numero-valor">{s.functional_tier}</span></div>
                            <div class="numero"><span class="numero-rotulo"><i class="ph ph-wrench" aria-hidden="true"></i>{crate::t!("Atômica", "Atomic")}</span><span class="numero-valor">{s.atomic_tier}</span></div>
                        </div>

                        <h2 class="secao-titulo">{crate::t!("Grafo de evolução", "Evolution graph")}</h2>
                        <div class="lista-ajustes">
                            <div class="ajuste"><span>{crate::t!("Nós", "Nodes")}</span><strong>{s.graph_nodes}</strong></div>
                            <div class="ajuste"><span>{crate::t!("Arestas", "Edges")}</span><strong>{s.graph_edges}</strong></div>
                            <div class="ajuste"><span>{crate::t!("Tipos de ligação", "Link types")}</span>
                                <span class="etiquetas">{s.edge_types.iter().map(|et| view! { <span class="etiqueta">{et.clone()}</span> }).collect_view()}</span>
                            </div>
                        </div>

                        <h2 class="secao-titulo">{crate::t!("O que está rodando", "What is running")}</h2>
                        <div class="lista-ajustes">
                            <div class="ajuste"><span>{crate::t!("Minerador de skills", "Skill miner")}</span><span class=mc>{mt}</span></div>
                            <div class="ajuste"><span>{crate::t!("Compilador de trajetórias", "Trajectory compiler")}</span><span class=tc>{tt}</span></div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
