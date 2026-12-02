//! TaskTriagePanel — painel de triagem de tarefas com 4 seções visuais
//!
//! Inspirado em: Rerun (`InboxSurface.tsx`) com seções needsYou/headsUps/errors/done.
//! Substitui lista plana de tarefas por visão priorizada que diferencia
//! visualmente o que requer atenção imediata do que pode esperar.
//!
//! ## Seções
//! - 🔴 Needs You: approvals pendentes, tarefas bloqueadas, perguntas do agente
//! - 🟡 Can Wait: tarefas em andamento, goals com deadline > 7d
//! - 🔵 Errors: falhas recentes, integrações offline, timeouts
//! - ✅ Done: tarefas completadas nas últimas 24h (colapsada por padrão)
//!
//! ## Related Documents
//! - Implementation Plan: [IMPLEMENTATION_PLAN_DETAILED.md](../../docs/IMPLEMENTATION_PLAN_DETAILED.md) §3.2
//! - Design System: [DESIGN_SYSTEM.md](../../docs/DESIGN_SYSTEM.md)

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

/// Um item individual na triagem
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TriageItem {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub priority: String, // critical, high, medium, low
    pub source: String,   // approval, task, goal, integration, error
    pub action_url: Option<String>,
    pub created_at: String,
}

/// Dados agregados de triagem vindos da API
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TriageData {
    pub needs_you: Vec<TriageItem>,
    pub can_wait: Vec<TriageItem>,
    pub errors: Vec<TriageItem>,
    pub done: Vec<TriageItem>,
    pub updated_at: String,
}

/// Estado do componente
#[derive(Debug, Clone, PartialEq)]
enum TriageState {
    Loading,
    Loaded(TriageData),
    Error(String),
}

#[component]
pub fn TaskTriagePanel() -> impl IntoView {
    let state = RwSignal::new(TriageState::Loading);
    let done_expanded = RwSignal::new(false);

    // Fetch dados ao montar
    Effect::new(move |_| {
        spawn_local(async move {
            state.set(TriageState::Loading);

            let needs_you = fetch_needs_you().await;
            let errors = fetch_errors().await;
            let can_wait = fetch_can_wait().await;
            let done = fetch_done().await;

            match (needs_you, errors, can_wait, done) {
                (Ok(ny), Ok(err), Ok(cw), Ok(dn)) => {
                    state.set(TriageState::Loaded(TriageData {
                        needs_you: ny,
                        errors: err,
                        can_wait: cw,
                        done: dn,
                        updated_at: js_timestamp(),
                    }));
                }
                _ => {
                    state.set(TriageState::Error(
                        crate::t!(
                            "Falha ao carregar dados de triagem",
                            "Failed to load triage data"
                        )
                        .into(),
                    ));
                }
            }
        });
    });

    view! {
        <div class="triage-panel">
            <div class="triage-header">
                <h2 class="triage-title"><i class="ph ph-clipboard-text" aria-hidden="true"></i>{crate::t!(" Triagem de Tarefas", " Task triage")}</h2>
                <button
                    class="triage-refresh-btn"
                    on:click=move |_| {
                        spawn_local(async move {
                            state.set(TriageState::Loading);
                            let ny = fetch_needs_you().await.unwrap_or_default();
                            let err = fetch_errors().await.unwrap_or_default();
                            let cw = fetch_can_wait().await.unwrap_or_default();
                            let dn = fetch_done().await.unwrap_or_default();
                            state.set(TriageState::Loaded(TriageData {
                                needs_you: ny,
                                errors: err,
                                can_wait: cw,
                                done: dn,
                                updated_at: js_timestamp(),
                            }));
                        });
                    }
                    title={crate::t!("Atualizar", "Refresh")}
                >
                    <i class="ph ph-arrows-clockwise" aria-hidden="true"></i>
                </button>
            </div>

            {move || match state.read().clone() {
                TriageState::Loading => view! {
                    <div class="triage-loading">
                        <span class="spinner"></span>
                        <span>{crate::t!("Carregando triagem...", "Loading triage...")}</span>
                    </div>
                }.into_any(),

                TriageState::Error(msg) => view! {
                    <div class="triage-error">
                        <span><i class="ph ph-warning" aria-hidden="true"></i></span>
                        <span>{msg.clone()}</span>
                    </div>
                }.into_any(),

                TriageState::Loaded(data) => {
                    let ny_count = data.needs_you.len();
                    let cw_count = data.can_wait.len();
                    let err_count = data.errors.len();
                    let done_count = data.done.len();
                    let _done_exp = done_expanded.get();

                    view! {
                        <div class="triage-sections">
                            // Seção 1: Needs You
                            <div class="triage-section triage-section-critical">
                                <div class="triage-section-header">
                                    <span class="triage-section-icon"><i class="ph ph-warning-circle" aria-hidden="true"></i></span>
                                    <span class="triage-section-name">{crate::t!("Precisa de Você", "Needs you")}</span>
                                    <span class="triage-section-count">{ny_count}</span>
                                </div>
                                {if ny_count == 0 {
                                    view! { <div class="triage-empty">{crate::t!("Nenhuma ação urgente pendente", "No urgent action pending")}</div> }.into_any()
                                } else {
                                    view! {
                                        <ul class="triage-list">
                                            {data.needs_you.iter().map(|item| {
                                                let title = item.title.clone();
                                                let desc = item.description.clone();
                                                let url = item.action_url.clone();
                                                view! {
                                                    <li class="triage-item triage-item-critical">
                                                        <div class="triage-item-content">
                                                            <span class="triage-item-title">{title}</span>
                                                            {desc.map(|d| view! { <span class="triage-item-desc">{d}</span> })}
                                                        </div>
                                                        {url.map(|u| view! {
                                                            <a href=u class="triage-item-action">{crate::t!("Ver →", "See →")}</a>
                                                        })}
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                }}
                            </div>

                            // Seção 2: Errors
                            <div class="triage-section triage-section-error">
                                <div class="triage-section-header">
                                    <span class="triage-section-icon"><i class="ph ph-info" aria-hidden="true"></i></span>
                                    <span class="triage-section-name">{crate::t!("Erros", "Errors")}</span>
                                    <span class="triage-section-count">{err_count}</span>
                                </div>
                                {if err_count == 0 {
                                    view! { <div class="triage-empty">{crate::t!("Sem erros recentes", "No recent errors")}</div> }.into_any()
                                } else {
                                    view! {
                                        <ul class="triage-list">
                                            {data.errors.iter().map(|item| {
                                                let title = item.title.clone();
                                                let desc = item.description.clone();
                                                view! {
                                                    <li class="triage-item triage-item-error">
                                                        <div class="triage-item-content">
                                                            <span class="triage-item-title">{title}</span>
                                                            {desc.map(|d| view! { <span class="triage-item-desc">{d}</span> })}
                                                        </div>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                }}
                            </div>

                            // Seção 3: Can Wait
                            <div class="triage-section triage-section-warning">
                                <div class="triage-section-header">
                                    <span class="triage-section-icon"><i class="ph ph-clock-counter-clockwise" aria-hidden="true"></i></span>
                                    <span class="triage-section-name">{crate::t!("Pode Esperar", "Can wait")}</span>
                                    <span class="triage-section-count">{cw_count}</span>
                                </div>
                                {if cw_count == 0 {
                                    view! { <div class="triage-empty">{crate::t!("Nenhuma tarefa em andamento", "No task in progress")}</div> }.into_any()
                                } else {
                                    view! {
                                        <ul class="triage-list">
                                            {data.can_wait.iter().map(|item| {
                                                let title = item.title.clone();
                                                let desc = item.description.clone();
                                                view! {
                                                    <li class="triage-item triage-item-warning">
                                                        <div class="triage-item-content">
                                                            <span class="triage-item-title">{title}</span>
                                                            {desc.map(|d| view! { <span class="triage-item-desc">{d}</span> })}
                                                        </div>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                }}
                            </div>

                            // Seção 4: Done (colapsável)
                            <div class="triage-section triage-section-success">
                                <button
                                    type="button"
                                    class="triage-section-header triage-section-collapsible"
                                    aria-expanded=move || done_expanded.get().to_string()
                                    on:click=move |_| done_expanded.update(|v| *v = !*v)
                                >
                                    <span class="triage-section-icon"><i class="ph ph-check-circle" aria-hidden="true"></i></span>
                                    <span class="triage-section-name">{crate::t!("Concluídas (24h)", "Done (24h)")}</span>
                                    <span class="triage-section-count">{done_count}</span>
                                    <span class="triage-collapse-indicator" aria-hidden="true">
                                        {move || if done_expanded.get() { "▼" } else { "▶" }}
                                    </span>
                                </button>
                                {move || {
                                 let expanded = done_expanded.get();
                                 if expanded && done_count > 0 {
                                    view! {
                                        <ul class="triage-list">
                                            {data.done.iter().map(|item| {
                                                let title = item.title.clone();
                                                view! {
                                                    <li class="triage-item triage-item-done">
                                                        <span class="triage-item-title">{title}</span>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                } else if expanded {
                                    view! { <div class="triage-empty">{crate::t!("Nenhuma tarefa concluída nas últimas 24h", "No task done in the last 24h")}</div> }.into_any()
                                } else {
                                    view! { <div></div> }.into_any()
                                }}}
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}

// === Helpers ===

fn js_timestamp() -> String {
    let date = js_sys::Date::new_0();
    date.to_iso_string().as_string().unwrap_or_default()
}

// === Funções de fetch ===

async fn fetch_needs_you() -> Result<Vec<TriageItem>, String> {
    // Approvals pendentes
    let resp = crate::auth::authed(gloo_net::http::Request::get(&crate::gateway_http::api_url(
        "/api/v1/aprovacoes?estado=pendente",
    )?))
    .send()
    .await
    .map_err(|e| format!("Network error: {}", e))?;

    if !resp.ok() {
        return Ok(vec![]); // Endpoint pode não existir ainda
    }

    #[derive(Deserialize)]
    struct ApprovalSummary {
        id: String,
        bot_id: String,
        tool_name: String,
        summary: String,
        created_at: String,
    }

    #[derive(Deserialize)]
    struct ApprovalsResp {
        #[serde(alias = "aprovacoes")]
        approvals: Vec<ApprovalSummary>,
    }

    let body: ApprovalsResp = resp
        .json()
        .await
        .map_err(|e| format!("Parse error: {}", e))?;

    Ok(body
        .approvals
        .into_iter()
        .map(|a| TriageItem {
            id: format!("approval-{}", a.id),
            title: a.summary,
            description: Some(format!("Bot: {} | Tool: {}", a.bot_id, a.tool_name)),
            priority: "critical".into(),
            source: "approval".into(),
            action_url: Some(format!("/chat?approval={}", a.id)),
            created_at: a.created_at,
        })
        .collect())
}

/// Falha de agente como o gateway a devolve em `GET /api/v1/failures`.
#[derive(Debug, Deserialize)]
struct FailureRow {
    id: i64,
    agent_id: String,
    title: String,
    created_at: String,
}

fn failure_item(f: FailureRow) -> TriageItem {
    TriageItem {
        id: format!("failure-{}", f.id),
        title: f.title,
        description: Some(crate::tf!("Agente: {}", "Agent: {}", f.agent_id)),
        priority: "high".into(),
        source: "error".into(),
        action_url: None,
        created_at: f.created_at,
    }
}

async fn fetch_errors() -> Result<Vec<TriageItem>, String> {
    // Falhas de agentes (chave, provedor, rede) que o gateway guardou.
    let resp = crate::auth::authed(gloo_net::http::Request::get(&crate::gateway_http::api_url(
        "/api/v1/failures?limit=50",
    )?))
    .send()
    .await
    .map_err(|e| format!("Network error: {}", e))?;

    if !resp.ok() {
        return Ok(vec![]);
    }

    #[derive(Deserialize)]
    struct FailuresResp {
        failures: Vec<FailureRow>,
    }

    let body: FailuresResp = resp
        .json()
        .await
        .map_err(|e| format!("Parse error: {}", e))?;
    Ok(body.failures.into_iter().map(failure_item).collect())
}

/// Um objetivo (goal) do gateway, só com o que a Triagem usa.
#[derive(Debug, Clone, Deserialize)]
struct GoalRow {
    id: String,
    title: String,
    #[serde(default)]
    owner: Option<String>,
    status: String,
    #[serde(default)]
    priority: String,
    #[serde(default)]
    created_at: String,
}

/// Objetivos em andamento (`active` e `on_track`) viram itens de "Pode Esperar".
/// `at_risk` e `blocked` não entram aqui: pedem atenção e ainda não têm seção própria.
fn objetivos_em_andamento(goals: Vec<GoalRow>) -> Vec<TriageItem> {
    goals
        .into_iter()
        .filter(|g| g.status == "active" || g.status == "on_track")
        .map(|g| TriageItem {
            id: format!("goal-{}", g.id),
            title: g.title,
            description: g
                .owner
                .map(|o| crate::tf!("Responsável: {o}", "Owner: {o}")),
            priority: if g.priority.is_empty() {
                "medium".into()
            } else {
                g.priority
            },
            source: "goal".into(),
            action_url: None,
            created_at: g.created_at,
        })
        .collect()
}

async fn fetch_can_wait() -> Result<Vec<TriageItem>, String> {
    // Objetivos em andamento no gateway (`GET /api/v1/goals`).
    #[derive(Deserialize)]
    struct GoalsResp {
        goals: Vec<GoalRow>,
    }
    let r: GoalsResp = crate::gateway_http::get_json("/api/v1/goals").await?;
    Ok(objetivos_em_andamento(r.goals))
}

async fn fetch_done() -> Result<Vec<TriageItem>, String> {
    // Pedidos que uma regra "sempre permitir" resolveu sem perguntar.
    let resp = crate::auth::authed(gloo_net::http::Request::get(&crate::gateway_http::api_url(
        "/api/v1/approvals/handled",
    )?))
    .send()
    .await
    .map_err(|e| format!("Network error: {}", e))?;

    if !resp.ok() {
        return Ok(vec![]);
    }

    #[derive(Deserialize)]
    struct HandledResp {
        items: Vec<HandledItem>,
    }
    #[derive(Deserialize)]
    struct HandledItem {
        id: String,
        bot_id: String,
        tool_name: String,
        summary: String,
        decided_at: Option<String>,
    }

    let body: HandledResp = resp
        .json()
        .await
        .map_err(|e| format!("Parse error: {}", e))?;

    Ok(body
        .items
        .into_iter()
        .map(|h| TriageItem {
            id: format!("done-{}", h.id),
            title: crate::tf!("{} resolvido por regra", "{} resolved by rule", h.tool_name),
            description: Some(format!("Bot: {} | {}", h.bot_id, h.summary)),
            priority: "low".into(),
            source: "task".into(),
            action_url: None,
            created_at: h.decided_at.unwrap_or_default(),
        })
        .collect())
}

#[cfg(test)]
mod testes_falhas {
    use super::*;

    #[test]
    fn so_objetivo_em_andamento_vira_pode_esperar() {
        let g = |id: &str, status: &str| GoalRow {
            id: id.into(),
            title: format!("Meta {id}"),
            owner: Some("tech-lead".into()),
            status: status.into(),
            priority: "high".into(),
            created_at: "2026-11-20T10:00:00Z".into(),
        };
        let itens = objetivos_em_andamento(vec![
            g("1", "active"),
            g("2", "on_track"),
            g("3", "blocked"),
            g("4", "at_risk"),
            g("5", "completed"),
            g("6", "draft"),
            g("7", "cancelled"),
        ]);
        let ids: Vec<_> = itens.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["goal-1", "goal-2"]);
        assert_eq!(itens[0].source, "goal");
        assert_eq!(
            itens[0].description.as_deref(),
            Some("Responsável: tech-lead")
        );
        assert_eq!(itens[0].priority, "high");
    }

    #[test]
    fn resposta_de_goals_do_gateway_le() {
        let r: Vec<GoalRow> = serde_json::from_str(
            r#"[{"id":"g1","title":"Lançar MVP","owner":null,"status":"active","priority":"medium","created_at":"2026-11-20T10:00:00Z","extra":1}]"#,
        )
        .unwrap();
        assert_eq!(objetivos_em_andamento(r)[0].description, None);
    }

    #[test]
    fn falha_do_gateway_vira_item_de_erro() {
        let item = failure_item(FailureRow {
            id: 7,
            agent_id: "vigia".into(),
            title: "Chave de API faltando".into(),
            created_at: "2026-11-20T10:00:00+00:00".into(),
        });
        assert_eq!(item.id, "failure-7");
        assert_eq!(item.title, "Chave de API faltando");
        assert_eq!(item.description.as_deref(), Some("Agente: vigia"));
        assert_eq!(item.source, "error");
    }
}
