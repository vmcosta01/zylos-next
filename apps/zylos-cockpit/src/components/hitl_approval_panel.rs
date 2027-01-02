//! HITL Approval Panel — Inline approval cards with real API integration (ADR-001)
//!
//! Features:
//! - Lists pending approvals from GET /api/v1/aprovacoes?estado=pendente
//! - Inline cards with Approve/Reject/Escalate buttons
//! - Optimistic UI with spring animations (Fase 3)
//! - Receipt persistence in localStorage
//! - 6 mandatory states: Loading, Empty, Error, Success, Validation, Disabled

use super::janela::Janela;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use wasm_bindgen_futures::spawn_local;

use super::execucao_ao_vivo::{plano_em, PlanoParaLer, PLANO};
use crate::components::prs_sim::PrsEsperandoSim;
use crate::spring::{create_spring, SpringConfig};

/// O que o painel lê de `zylos_approval::ApprovalRequest` (o tipo canônico, ADR-014).
/// O cockpit roda em WASM e não pode depender do crate com SQLite, então só espelha
/// os campos que mostra.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PedidoNaTela {
    id: String,
    bot_id: String,
    tool_name: String,
    action_category: String,
    summary: String,
    arguments_json: String,
    status: String,
    decision: Option<String>,
    refuse_reason: Option<String>,
    created_at: String,
    decided_at: Option<String>,
    expires_at: Option<String>,
    /// Pedidos com o mesmo hash são iguais e podem ser aprovados juntos (F15.7).
    #[serde(default)]
    hash_equivalencia: Option<String>,
    /// Por que o pedido precisa de aprovação (motivos em texto simples).
    #[serde(default)]
    por_que: Vec<String>,
    /// Canal de onde o pedido veio ("telegram", "cockpit", ...), se conhecido.
    #[serde(default)]
    canal_origem: Option<String>,
    /// Escopo da liberação de sessão que o pedido aceita ("conversa" ou "tarefa"), se houver.
    #[serde(default)]
    nesta_execucao: Option<String>,
}

/// Junta os pedidos iguais (mesmo `hash_equivalencia`) mantendo a ordem em que o
/// primeiro de cada grupo apareceu. Pedidos sem hash ficam sozinhos.
fn agrupar_iguais(lista: Vec<PedidoNaTela>) -> Vec<Vec<PedidoNaTela>> {
    let mut grupos: Vec<Vec<PedidoNaTela>> = Vec::new();
    for p in lista {
        let pos = p.hash_equivalencia.as_ref().and_then(|h| {
            grupos
                .iter()
                .position(|g| g[0].hash_equivalencia.as_ref() == Some(h))
        });
        match pos {
            Some(i) => grupos[i].push(p),
            None => grupos.push(vec![p]),
        }
    }
    grupos
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ApprovalsResponse {
    #[serde(alias = "aprovacoes")]
    approvals: Vec<PedidoNaTela>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardState {
    Pending,
    Resolving,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ApprovalReceipt {
    id: String,
    decision: String,
    timestamp: String,
    summary: String,
}

/// Nível de risco do cartão: a regra (categoria → risco, e se pode virar "sempre permitir")
/// é a mesma do gateway, em `zylos_contrato`; aqui ficam só o rótulo e a cor.
use zylos_contrato::aprovacoes::Risco as Risk;

fn rotulo_risco(r: Risk) -> &'static str {
    match r {
        Risk::Alto => crate::t!("Risco alto", "High risk"),
        Risk::Medio => crate::t!("Risco médio", "Medium risk"),
        Risk::Baixo => crate::t!("Risco baixo", "Low risk"),
    }
}

fn css_risco(r: Risk) -> &'static str {
    match r {
        Risk::Alto => "risk-alto",
        Risk::Medio => "risk-medio",
        Risk::Baixo => "risk-baixo",
    }
}

const RECEIPTS_KEY: &str = "zylos_approval_receipts";
const RECEIPT_MAX_AGE_DAYS: i64 = 7;

#[component]
pub fn HitlApprovalPanel() -> impl IntoView {
    let (approvals, set_approvals) = signal(Vec::<PedidoNaTela>::new());
    let (loading, set_loading) = signal(true);
    let (error, set_error) = signal(None::<String>);

    // Busca ao montar e de novo a cada evento de aprovação do SSE (approvals_tick).
    let tick = approvals_tick();
    let mut first_load = true;
    Effect::new(move |_| {
        if let Some(t) = tick {
            let _ = t.get();
        }
        // Só a primeira carga mostra o esqueleto; as seguintes atualizam sem piscar.
        let initial = first_load;
        first_load = false;
        spawn_local(async move {
            if initial {
                set_loading.set(true);
            }
            match fetch_approvals().await {
                Ok(list) => {
                    schedule_expiry_refresh(&list, tick);
                    set_approvals.set(list);
                    set_error.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        });
    });

    view! {
        <div class="hitl-approval-panel">
            {move || {
                if loading.get() {
                    view! {
                        <div class="skeleton-grid">
                            <div class="skeleton-card pulse"></div>
                            <div class="skeleton-card pulse"></div>
                        </div>
                    }.into_any()
                } else if let Some(err) = error.get() {
                    view! {
                        <div class="error-banner">
                            <p>{crate::tf!("Erro ao carregar aprovações: {}", "Error loading approvals: {}", crate::ui_error::report("Erro", &err))}</p>
                            <button class="cta-retry" on:click=move |_| {
                                spawn_local(async move {
                                    set_loading.set(true);
                                    match fetch_approvals().await {
                                        Ok(list) => {
                                            set_approvals.set(list);
                                            set_error.set(None);
                                        }
                                        Err(e) => set_error.set(Some(e)),
                                    }
                                    set_loading.set(false);
                                });
                            }>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any()
                } else {
                    let pending = approvals.get();
                    let receipts = load_receipts();
                    if pending.is_empty() && receipts.is_empty() {
                        view! {
                            <div class="empty-state">
                                <p>{crate::t!("Nenhuma aprovação pendente", "No pending approvals")}</p>
                                <p class="muted">{crate::t!("Pedidos de aprovação HITL aparecerão aqui quando agentes solicitarem ações que requerem confirmação humana.", "HITL approval requests show up here when agents ask for actions that need human confirmation.")}</p>
                            </div>
                        }.into_any()
                    } else {
                        let pending_count = pending.len();
                        let receipt_count = receipts.len();
                        let set_approvals_clone = set_approvals;
                        view! {
                            <div class="dashboard-content">
                                <div class="metrics-bar">
                                    <div class="metric-card">
                                        <span class="metric-label">{crate::t!("Aprovações Pendentes", "Pending approvals")}</span>
                                        <span class="metric-value" style="color: var(--color-status-warning)">{pending_count.to_string()}</span>
                                    </div>
                                    <div class="metric-card">
                                        <span class="metric-label">{crate::t!("Resolvidas (7 dias)", "Resolved (7 days)")}</span>
                                        <span class="metric-value" style="color: var(--color-status-success)">{receipt_count.to_string()}</span>
                                    </div>
                                </div>
                                <div class="approval-cards-list">
                                    {pending.into_iter().map(move |approval| {
                                        let approval_for_resolve = approval.clone();
                                        let set_approvals_for_callback = set_approvals_clone;
                                        let on_resolve: Arc<dyn Fn(String, String) + Send + Sync> = Arc::new(move |id: String, decision: String| {
                                            set_approvals_for_callback.update(|list| list.retain(|a| a.id != id));
                                            save_receipt(&id, &decision, &approval_for_resolve.summary);
                                        });
                                        view! {
                                            <InlineApprovalCard
                                                approval=approval.clone()
                                                on_resolve=on_resolve
                                            />
                                        }
                                    }).collect::<Vec<_>>()}
                                    {receipts.into_iter().map(|receipt| {
                                        view! { <ApprovalReceiptCard receipt=receipt /> }
                                    }).collect::<Vec<_>>()}
                                </div>
                            </div>
                        }.into_any()
                    }
                }
            }}
            <PrsEsperandoSim />
            <ApprovalRules />
        </div>
    }
}

// ─── Regras permanentes ("Sempre permitir") ──────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
struct ApprovalRuleView {
    id: String,
    bot_id: String,
    tool_name: String,
    action_category: String,
    created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RulesResponse {
    regras: Vec<ApprovalRuleView>,
}

async fn fetch_rules() -> Result<Vec<ApprovalRuleView>, String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(&base, "/api/v1/aprovacoes/regras");
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(crate::auth::approval_error(resp.status()));
    }
    let data: RulesResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.regras)
}

pub(crate) async fn revoke_rule(rule_id: &str) -> Result<(), String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(
        &base,
        &format!(
            "/api/v1/aprovacoes/regras/{}/revogar",
            crate::auth::url_encode(rule_id)
        ),
    );
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.ok() {
        Ok(())
    } else {
        Err(crate::auth::approval_error(resp.status()))
    }
}

/// Pedido que uma regra "sempre permitir" resolveu sem perguntar (aba Activity).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HandledRow {
    pub id: String,
    pub bot_id: String,
    pub summary: String,
    pub decided_at: Option<String>,
    pub rule_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct HandledResponse {
    items: Vec<HandledRow>,
}

/// `GET /api/v1/aprovacoes/tratadas`.
pub async fn fetch_handled() -> Result<Vec<HandledRow>, String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(&base, "/api/v1/aprovacoes/tratadas");
    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(crate::auth::approval_error(resp.status()));
    }
    let data: HandledResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.items)
}

/// Lista as regras "Sempre permitir" ativas, com botão para revogar (o próximo pedido volta a perguntar).
#[component]
fn ApprovalRules() -> impl IntoView {
    let (rules, set_rules) = signal(Vec::<ApprovalRuleView>::new());
    let (error, set_error) = signal(None::<String>);
    let tick = approvals_tick();

    let reload = move || {
        spawn_local(async move {
            match fetch_rules().await {
                Ok(list) => {
                    set_rules.set(list);
                    set_error.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
        });
    };
    Effect::new(move |_| {
        if let Some(t) = tick {
            let _ = t.get();
        }
        reload();
    });

    view! {
        <section class="approval-rules" aria-labelledby="approval-rules-title">
            <h3 id="approval-rules-title">{crate::t!("Regras permanentes", "Permanent rules")}</h3>
            {move || {
                if let Some(e) = error.get() {
                    view! { <p class="approval-hint">{crate::tf!("Não foi possível carregar as regras: {}", "Could not load the rules: {}", crate::ui_error::report("Regras", &e))}</p> }.into_any()
                } else if rules.get().is_empty() {
                    view! { <p class="approval-hint">{crate::t!("Nenhuma regra. \"Sempre permitir\" cria uma aqui, e você pode revogar quando quiser.", "No rules. \"Always allow\" creates one here, and you can revoke it whenever you want.")}</p> }.into_any()
                } else {
                    view! {
                        <ul class="approval-rules-list">
                            {rules.get().into_iter().map(|r| {
                                let id = r.id.clone();
                                view! {
                                    <li class="approval-rule-row">
                                        <span class="approval-rule-text">
                                            <strong>{format!("{} · {}", r.bot_id, r.tool_name)}</strong>
                                            <span class="approval-meta">{crate::tf!("{} · criada {}", "{} · created {}", r.action_category, r.created_at)}</span>
                                        </span>
                                        <button
                                            class="cta-secondary"
                                            aria-label=crate::tf!("Revogar regra de {}", "Revoke rule for {}", r.tool_name)
                                            on:click=move |_| {
                                                let id = id.clone();
                                                spawn_local(async move {
                                                    match revoke_rule(&id).await {
                                                        Ok(()) => reload(),
                                                        Err(e) => set_error.set(Some(e)),
                                                    }
                                                });
                                            }
                                        >{crate::t!("Revogar", "Revoke")}</button>
                                    </li>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    }.into_any()
                }
            }}
        </section>
    }
}

/// Rótulo e explicação do botão de liberação de sessão, conforme o escopo que o pedido
/// aceita. `None` quando o pedido não aceita liberação de sessão.
fn textos_nesta_execucao(
    onde: Option<&str>,
    bot: &str,
    ferramenta: &str,
) -> Option<(String, String)> {
    match onde {
        Some("conversa") => Some((
            crate::t!("Permitir nesta conversa", "Allow in this conversation").to_string(),
            crate::tf!(
                "\"Permitir nesta conversa\": {bot} pode usar {ferramenta} sem perguntar de novo, só nesta conversa, por até 8 horas ou até o Zylos reiniciar.",
                "\"Allow in this conversation\": {bot} can use {ferramenta} without asking again, only in this conversation, for up to 8 hours or until Zylos restarts.",
                bot = bot,
                ferramenta = ferramenta
            ),
        )),
        Some("tarefa") => Some((
            crate::t!("Permitir nesta tarefa", "Allow in this task").to_string(),
            crate::tf!(
                "\"Permitir nesta tarefa\": {bot} pode usar {ferramenta} sem perguntar de novo, só nesta tarefa, por até 8 horas ou até o Zylos reiniciar.",
                "\"Allow in this task\": {bot} can use {ferramenta} without asking again, only in this task, for up to 8 hours or until Zylos restarts.",
                bot = bot,
                ferramenta = ferramenta
            ),
        )),
        _ => None,
    }
}

#[component]
fn InlineApprovalCard(
    approval: PedidoNaTela,
    on_resolve: Arc<dyn Fn(String, String) + Send + Sync>,
) -> impl IntoView {
    let (state, set_state) = signal(CardState::Pending);
    let (refuse_reason, set_refuse_reason) = signal(String::new());
    let (show_reason_input, set_show_reason_input) = signal(false);
    let (error_msg, set_error_msg) = signal(None::<String>);

    // Spring for card entrance
    let (entrance_scale, entrance_spring) = create_spring(0.95, SpringConfig::GESTURE);
    let (entrance_opacity, entrance_opacity_spring) = create_spring(0.0, SpringConfig::UI);

    Effect::new(move |_| {
        entrance_spring.set_target(1.0);
        entrance_opacity_spring.set_target(1.0);
    });

    let card_class = move || {
        let base = "inline-approval-card";
        match state.get() {
            CardState::Pending => format!("{} pending", base),
            CardState::Resolving => format!("{} resolving", base),
            CardState::Error => format!("{} error", base),
        }
    };

    let scale_style = move || {
        format!(
            "transform: scale({}); opacity: {}",
            entrance_scale.get(),
            entrance_opacity.get()
        )
    };

    let id_clone = approval.id.clone();
    let on_resolve_approve = on_resolve.clone();
    let on_resolve_reject = on_resolve.clone();
    let on_resolve_always = on_resolve.clone();
    let on_resolve_session = on_resolve.clone();
    let risk = Risk::da_categoria(&approval.action_category);
    let (show_always_confirm, set_show_always_confirm) = signal(false);
    let always_scope = format!("{} · {}", approval.bot_id, approval.tool_name);
    let nesta_execucao = textos_nesta_execucao(
        approval.nesta_execucao.as_deref(),
        &approval.bot_id,
        &approval.tool_name,
    );

    view! {
        <div class=card_class style=scale_style>
            <div class="approval-header">
                <div class="approval-title">
                    <strong>{approval.summary.clone()}</strong>
                    <span class="approval-meta">
                        {format!("{} · {}", approval.bot_id, approval.tool_name)}
                    </span>
                </div>
                <span class=format!("approval-risk {}", css_risco(risk))>
                    <i class="ph ph-shield-warning" aria-hidden="true"></i>
                    {rotulo_risco(risk)}
                </span>
            </div>

            <div class="approval-details">
                {approval.tool_name.contains(PLANO).then(|| view! { <PlanoParaLer plano=plano_em(&approval.arguments_json) /> })}
                <details>
                    <summary>{crate::t!("Ver argumentos", "See arguments")}</summary>
                    <pre class="approval-args">{approval.arguments_json.clone()}</pre>
                </details>
                <p class="approval-time" title={approval.created_at.clone()}>{crate::tf!("Criado: {}", "Created: {}", data_local(&approval.created_at))}</p>
            </div>

            {move || {
                if approval.por_que.is_empty() {
                    return None;
                }
                Some(view! {
                    <div class="approval-por-que">
                        <p class="approval-por-que-titulo">{crate::t!("Por que estou perguntando:", "Why I'm asking:")}</p>
                        <ul>
                            {approval.por_que.iter().map(|m| view! { <li>{m.clone()}</li> }).collect::<Vec<_>>()}
                        </ul>
                    </div>
                })
            }}

            {move || {
                approval.canal_origem.as_ref().map(|canal| {
                    view! {
                        <p class="approval-canal">{crate::tf!("Pedido feito pelo {}", "Request made via {}", canal)}</p>
                    }
                })
            }}

            {move || {
                if show_reason_input.get() && state.get() == CardState::Pending {
                    view! {
                        <div class="approval-reason">
                            <label for="refuse-reason">{crate::t!("Motivo da recusa (opcional)", "Reason for rejecting (optional)")}</label>
                            <input
                                id="refuse-reason"
                                type="text"
                                prop:value=move || refuse_reason.get()
                                on:input=move |ev| set_refuse_reason.set(event_target_value(&ev))
                                placeholder={crate::t!("Explique por que está recusando...", "Explain why you are rejecting...")}
                            />
                        </div>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}

            {move || {
                if let Some(err) = error_msg.get() {
                    view! {
                        <div class="approval-error">
                            <p>{err}</p>
                            <button class="cta-retry" on:click=move |_| {
                                set_state.set(CardState::Pending);
                                set_error_msg.set(None);
                            }>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}

            <div class="approval-actions">
                {move || {
                    if state.get() == CardState::Pending {
                        let id = id_clone.clone();
                        let on_resolve = on_resolve_approve.clone();
                        let approve_handler = move |_| {
                            set_state.set(CardState::Resolving);
                            let id = id.clone();
                            let on_resolve = on_resolve.clone();
                            spawn_local(async move {
                                match resolve_approval(&id, "allow_once", None).await {
                                    Ok(_) => {
                                        on_resolve(id, "allow_once".to_string());
                                    }
                                    Err(e) => {
                                        set_state.set(CardState::Error);
                                        set_error_msg.set(Some(crate::ui_error::report("Falha ao resolver", &e)));
                                    }
                                }
                            });
                        };

                        let id = id_clone.clone();
                        let on_resolve = on_resolve_reject.clone();
                        let reject_handler = move |_| {
                            if !show_reason_input.get() {
                                set_show_reason_input.set(true);
                                return;
                            }
                            set_state.set(CardState::Resolving);
                            let id = id.clone();
                            let on_resolve = on_resolve.clone();
                            let reason = refuse_reason.get_untracked();
                            spawn_local(async move {
                                match resolve_approval(&id, "refuse", if reason.is_empty() { None } else { Some(reason) }).await {
                                    Ok(_) => {
                                        on_resolve(id, "refuse".to_string());
                                    }
                                    Err(e) => {
                                        set_state.set(CardState::Error);
                                        set_error_msg.set(Some(crate::ui_error::report("Falha ao resolver", &e)));
                                    }
                                }
                            });
                        };

                        let id = id_clone.clone();
                        let on_resolve = on_resolve_always.clone();
                        let always_handler = move |_| {
                            set_state.set(CardState::Resolving);
                            set_show_always_confirm.set(false);
                            let id = id.clone();
                            let on_resolve = on_resolve.clone();
                            spawn_local(async move {
                                match resolve_approval(&id, "allow_always", None).await {
                                    Ok(_) => {
                                        on_resolve(id, "allow_always".to_string());
                                    }
                                    Err(e) => {
                                        set_state.set(CardState::Error);
                                        set_error_msg.set(Some(crate::ui_error::report("Falha ao resolver", &e)));
                                    }
                                }
                            });
                        };
                        let id = id_clone.clone();
                        let on_resolve = on_resolve_session.clone();
                        let session_handler = move |_| {
                            set_state.set(CardState::Resolving);
                            let id = id.clone();
                            let on_resolve = on_resolve.clone();
                            spawn_local(async move {
                                match resolve_approval(&id, "allow_session", None).await {
                                    Ok(_) => {
                                        on_resolve(id, "allow_session".to_string());
                                    }
                                    Err(e) => {
                                        set_state.set(CardState::Error);
                                        set_error_msg.set(Some(crate::ui_error::report("Falha ao resolver", &e)));
                                    }
                                }
                            });
                        };
                        let always_scope = always_scope.clone();
                        let nesta_execucao = nesta_execucao.clone();

                        view! {
                            <>
                                <button class="cta-secondary approval-btn-reject" aria-label={crate::t!("Recusar esta ação", "Reject this action")} on:click=reject_handler>
                                    <i class="ph ph-x" aria-hidden="true"></i>
                                    {crate::t!("Recusar", "Reject")}
                                </button>
                                <button class="cta-primary approval-btn-approve" aria-label={crate::t!("Permitir esta ação uma vez", "Allow this action once")} on:click=approve_handler>
                                    <i class="ph ph-check" aria-hidden="true"></i>
                                    {crate::t!("Permitir uma vez", "Allow once")}
                                </button>
                                {if let Some((rotulo, _)) = nesta_execucao.clone() {
                                    view! {
                                        <button
                                            class="cta-secondary approval-btn-session"
                                            on:click=session_handler
                                        >
                                            <i class="ph ph-clock-counter-clockwise" aria-hidden="true"></i>
                                            {rotulo}
                                        </button>
                                    }.into_any()
                                } else {
                                    ().into_any()
                                }}
                                <button
                                    class="cta-secondary approval-btn-always"
                                    aria-label={crate::t!("Sempre permitir ações como esta", "Always allow actions like this")}
                                    disabled=!risk.permite_regra()
                                    title=if risk.permite_regra() { "" } else { {crate::t!("Indisponível para risco alto", "Unavailable for high risk")} }
                                    on:click=move |_| set_show_always_confirm.set(true)
                                >
                                    <i class="ph ph-shield-check" aria-hidden="true"></i>
                                    {crate::t!("Sempre permitir", "Always allow")}
                                </button>
                                {if let Some((_, explicacao)) = nesta_execucao.clone() {
                                    view! { <p class="approval-hint">{explicacao}</p> }.into_any()
                                } else {
                                    ().into_any()
                                }}
                                <Janela
                                    aberta=show_always_confirm
                                    ao_fechar=move || set_show_always_confirm.set(false)
                                    rotulo=crate::t!("Confirmar regra permanente", "Confirm permanent rule")
                                    papel="alertdialog"
                                    clique_fora=false
                                >
                                    <p>{crate::tf!("Permitir sempre ações como esta ({}) sem perguntar de novo? Você pode revogar na seção Regras permanentes, nesta tela.", "Always allow actions like this ({}) without asking again? You can revoke it in the Permanent rules section, on this screen.", always_scope)}</p>
                                    <div class="approval-actions">
                                        <button class="cta-primary" on:click=always_handler.clone()>{crate::t!("Confirmar regra", "Confirm rule")}</button>
                                        <button class="cta-secondary" autofocus on:click=move |_| set_show_always_confirm.set(false)>{crate::t!("Cancelar", "Cancel")}</button>
                                    </div>
                                </Janela>
                                {if risk.permite_regra() {
                                    ().into_any()
                                } else {
                                    view! { <p class="approval-hint">{crate::t!("\"Sempre permitir\" fica indisponível para risco alto.", "\"Always allow\" is unavailable for high risk.")}</p> }.into_any()
                                }}
                            </>
                        }.into_any()
                    } else if state.get() == CardState::Resolving {
                        view! {
                            <div class="approval-resolving">
                                <span class="spinner"></span>
                                <span>{crate::t!("Resolvendo...", "Resolving...")}</span>
                            </div>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn ApprovalReceiptCard(receipt: ApprovalReceipt) -> impl IntoView {
    let status_class = match receipt.decision.as_str() {
        "allow_once" | "allow_session" | "allow_always" => "resolved",
        "refuse" => "rejected",
        "escalate" => "escalated",
        _ => "resolved",
    };

    let decision_text = match receipt.decision.as_str() {
        "allow_once" => crate::t!("Permitido uma vez", "Allowed once").to_string(),
        "allow_session" => {
            crate::t!("Permitido por até 8 horas", "Allowed for up to 8 hours").to_string()
        }
        "allow_always" => crate::t!("Permitido sempre", "Always allowed").to_string(),
        "refuse" => crate::t!("Recusado", "Rejected").to_string(),
        "escalate" => crate::t!("Escalado", "Escalated").to_string(),
        other => other.to_string(),
    };

    view! {
        <div class=format!("inline-approval-card {}", status_class)>
            <div class="approval-receipt">
                <strong>{receipt.summary}</strong>
                <span class="receipt-decision">{decision_text}</span>
                <span class="receipt-time">{receipt.timestamp}</span>
            </div>
        </div>
    }
}

// ─── Sincronização com o SSE, expiração e uso no chat ────────────────────────

/// Sinal que sobe a cada evento de aprovação do SSE (`None` sem contexto de stream, ex.: testes).
fn approvals_tick() -> Option<RwSignal<u32>> {
    crate::approvals_sync::use_approvals_tick()
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "constante lida só no wasm; no nativo o relógio de expiração não existe"
    )
)]
const DAY_MS: i64 = 86_400_000;

/// Milissegundos até `expires_at` (RFC 3339), se ainda estiver no futuro e a menos de 24 h.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "o aviso de expiração só roda no wasm; no nativo fica sem chamador"
    )
)]
pub(crate) fn expiry_delay_ms(expires_at: &str, now: chrono::DateTime<chrono::Utc>) -> Option<u32> {
    let exp = chrono::DateTime::parse_from_rfc3339(expires_at).ok()?;
    let delta = exp.signed_duration_since(now).num_milliseconds();
    (delta > 0 && delta <= DAY_MS).then_some(delta as u32)
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static EXPIRY_SCHEDULED: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

/// Agenda, para cada pendente (uma vez por id), a atualização da lista no instante em que expira.
/// O toast "Aprovação expirou" vem do gateway (`ApprovalTimeout` pelo SSE); isto só garante que o
/// cartão some mesmo se o SSE estiver fora do ar.
#[cfg(target_arch = "wasm32")]
fn schedule_expiry_refresh(list: &[PedidoNaTela], tick: Option<RwSignal<u32>>) {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let now = chrono::Utc::now();
    for a in list {
        let Some(delay) = a
            .expires_at
            .as_deref()
            .and_then(|e| expiry_delay_ms(e, now))
        else {
            continue;
        };
        if !EXPIRY_SCHEDULED.with(|s| s.borrow_mut().insert(a.id.clone())) {
            continue;
        }
        let cb = Closure::once(move || {
            if let Some(t) = tick {
                crate::approvals_sync::bump(t);
            }
        });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            delay as i32,
        );
        cb.forget();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn schedule_expiry_refresh(list: &[PedidoNaTela], tick: Option<RwSignal<u32>>) {
    let _ = (list, tick);
}

/// "dd/mm HH:MM" de um instante RFC 3339, deslocado `minutos` de UTC. Texto que não é data
/// volta como veio.
fn data_no_deslocamento(em: &str, minutos: i64) -> String {
    chrono::DateTime::parse_from_rfc3339(em)
        .map(|t| {
            (t.with_timezone(&chrono::Utc) + chrono::Duration::minutes(minutos))
                .format("%d/%m %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| em.to_string())
}

/// A data no fuso do navegador. Antes o cartão mostrava o instante cru
/// ("2026-12-11T01:54:03.057167300+00:00"), em UTC (aceite com modelo real).
pub(crate) fn data_local(em: &str) -> String {
    // O fuso do instante, não o de agora: com horário de verão os dois podem diferir.
    let minutos = -(js_sys::Date::new(&em.into()).get_timezone_offset() as i64);
    data_no_deslocamento(em, minutos)
}

/// Os pedidos do bot da conversa e quantos são de outros bots. Sem bot escolhido, ficam todos.
fn separar_do_bot(lista: Vec<PedidoNaTela>, bot: Option<&str>) -> (Vec<PedidoNaTela>, usize) {
    let (daqui, outros): (Vec<_>, Vec<_>) = lista
        .into_iter()
        .partition(|p| bot.is_none_or(|b| b == p.bot_id));
    (daqui, outros.len())
}

/// Aprovações pendentes dentro do chat (ADR-001): os mesmos cartões do painel HITL, sem métricas.
#[component]
pub fn InlineApprovals() -> impl IntoView {
    let (approvals, set_approvals) = signal(Vec::<PedidoNaTela>::new());
    let tick = approvals_tick();

    Effect::new(move |_| {
        if let Some(t) = tick {
            let _ = t.get();
        }
        spawn_local(async move {
            // Sem gateway ou com erro, o chat segue sem cartões (o painel HITL mostra o erro).
            if let Ok(list) = fetch_approvals().await {
                schedule_expiry_refresh(&list, tick);
                set_approvals.set(list);
            }
        });
    });

    view! {
        <div class="chat-inline-approvals" role="region" aria-label={crate::t!("Aprovações pendentes", "Pending approvals")}>
            {move || {
                let spaces = crate::spaces::use_spaces();
                // Só as do bot desta conversa: antes cada chat abria com os pedidos pendentes de
                // todos os bots (26 cartões de outros bots empurravam a conversa para fora da
                // tela; aceite com modelo real). Os outros viram uma linha com a contagem: um
                // bot que recebeu parte do trabalho pode estar esperando a pessoa.
                let bot = super::chat_panel::use_chat().and_then(|c| c.selected_bot.get());
                let (daqui, de_outros) = separar_do_bot(
                    approvals
                        .get()
                        .into_iter()
                        .filter(|a| spaces.map(|s| s.allows(&a.bot_id)).unwrap_or(true))
                        .collect(),
                    bot.as_deref(),
                );
                let cartoes = daqui
                    .into_iter()
                    .map(|approval| {
                        let summary = approval.summary.clone();
                        let on_resolve: Arc<dyn Fn(String, String) + Send + Sync> =
                            Arc::new(move |id: String, decision: String| {
                                set_approvals.update(|list| list.retain(|a| a.id != id));
                                save_receipt(&id, &decision, &summary);
                            });
                        view! { <InlineApprovalCard approval=approval on_resolve=on_resolve /> }
                    })
                    .collect::<Vec<_>>();
                view! {
                    {cartoes}
                    {(de_outros > 0).then(|| view! {
                        <p class="approval-time">{crate::tf!(
                            "Pedidos de outros bots esperando na Caixa de entrada: {}",
                            "Requests from other bots waiting in the Inbox: {}",
                            de_outros
                        )}</p>
                    })}
                }
            }}
        </div>
    }
}

/// Linha de recibo para a aba Activity: o que a pessoa decidiu.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionLine {
    pub summary: String,
    pub decision: String,
    pub at: String,
}

fn decision_text(decision: &str) -> String {
    match decision {
        "allow_once" => crate::t!("permitiu uma vez", "allowed once").to_string(),
        "allow_session" => {
            crate::t!("permitiu por até 8 horas", "allowed for up to 8 hours").to_string()
        }
        "allow_always" => crate::t!("permitiu sempre", "always allowed").to_string(),
        "refuse" => "recusou".to_string(),
        other => other.to_string(),
    }
}

/// Decisões recentes (recibos guardados no navegador por 7 dias), mais novas primeiro.
pub fn recent_decisions() -> Vec<DecisionLine> {
    let mut v: Vec<DecisionLine> = load_receipts()
        .into_iter()
        .map(|r| DecisionLine {
            summary: r.summary,
            decision: decision_text(&r.decision),
            at: r.timestamp,
        })
        .collect();
    v.sort_by(|a, b| b.at.cmp(&a.at));
    v
}

/// Pendências agrupadas por agente (aba Inbox). Mesmos cartões e ações do painel HITL.
#[component]
pub fn InboxApprovals() -> impl IntoView {
    let (approvals, set_approvals) = signal(Vec::<PedidoNaTela>::new());
    let (loaded, set_loaded) = signal(false);
    let (error, set_error) = signal(None::<String>);
    let tick = approvals_tick();
    // Só as pendências de agentes com acesso ao Space ativo.
    let visible = move |list: &[PedidoNaTela]| -> Vec<PedidoNaTela> {
        let spaces = crate::spaces::use_spaces();
        list.iter()
            .filter(|a| spaces.map(|s| s.allows(&a.bot_id)).unwrap_or(true))
            .cloned()
            .collect()
    };

    Effect::new(move |_| {
        if let Some(t) = tick {
            let _ = t.get();
        }
        spawn_local(async move {
            match fetch_approvals().await {
                Ok(list) => {
                    schedule_expiry_refresh(&list, tick);
                    set_approvals.set(list);
                    set_error.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loaded.set(true);
        });
    });

    view! {
        <div class="inbox-approvals">
            {move || {
                if !loaded.get() {
                    view! { <div class="skeleton-grid"><div class="skeleton-card pulse"></div></div> }.into_any()
                } else if let Some(e) = error.get() {
                    view! {
                        <div class="error-banner">
                            <p>{crate::tf!("Não foi possível carregar o Inbox: {}", "Could not load the Inbox: {}", crate::ui_error::report("Inbox", &e))}</p>
                            <button class="cta-retry" on:click=move |_| {
                                if let Some(t) = tick { crate::approvals_sync::bump(t); }
                            }>{crate::t!("Tentar novamente", "Try again")}</button>
                        </div>
                    }.into_any()
                } else if visible(&approvals.get()).is_empty() {
                    view! {
                        <div class="empty-state">
                            <p>{crate::t!("Nada esperando por você", "Nothing waiting for you")}</p>
                            <p class="muted">{crate::t!("Quando um agente precisar de uma aprovação, ela aparece aqui e no chat.", "When an agent needs an approval, it shows up here and in the chat.")}</p>
                        </div>
                    }.into_any()
                } else {
                    let mut groups: Vec<(String, Vec<PedidoNaTela>)> = Vec::new();
                    for a in visible(&approvals.get()) {
                        match groups.iter_mut().find(|(bot, _)| *bot == a.bot_id) {
                            Some((_, list)) => list.push(a),
                            None => groups.push((a.bot_id.clone(), vec![a])),
                        }
                    }
                    groups
                        .into_iter()
                        .map(|(bot, list)| {
                            view! {
                                <section class="inbox-group" aria-label=crate::tf!("Pendências de {}", "Pending for {}", bot)>
                                    <h3 class="inbox-group-title">{bot.clone()}</h3>
                                    {agrupar_iguais(list).into_iter().map(|iguais| {
                                        let lote = (iguais.len() > 1)
                                            .then(|| iguais[0].hash_equivalencia.clone())
                                            .flatten()
                                            .map(|hash| {
                                                let n = iguais.len();
                                                let resumo = iguais[0].summary.clone();
                                                let itens: Vec<(String, String)> = iguais
                                                    .iter()
                                                    .map(|a| (a.id.clone(), a.summary.clone()))
                                                    .collect();
                                                let (ocupado, set_ocupado) = signal(false);
                                                let (falha, set_falha) = signal(None::<String>);
                                                let aprovar = move |_| {
                                                    let hash = hash.clone();
                                                    let itens = itens.clone();
                                                    set_ocupado.set(true);
                                                    spawn_local(async move {
                                                        match decide_group(&hash, "allow_once").await {
                                                            Ok(decididos) => {
                                                                for (id, resumo) in &itens {
                                                                    if decididos.contains(id) {
                                                                        save_receipt(id, "allow_once", resumo);
                                                                    }
                                                                }
                                                                set_approvals.update(|l| l.retain(|a| !decididos.contains(&a.id)));
                                                                if let Some(t) = tick { crate::approvals_sync::bump(t); }
                                                            }
                                                            Err(e) => set_falha.set(Some(e)),
                                                        }
                                                        set_ocupado.set(false);
                                                    });
                                                };
                                                view! {
                                                    <div class="inbox-lote" role="group" aria-label=crate::tf!("{n} pedidos iguais", "{n} identical requests")>
                                                        <span class="inbox-lote-texto">{crate::tf!("{n} pedidos iguais: {resumo}", "{n} identical requests: {resumo}")}</span>
                                                        <button class="btn-approve" prop:disabled=move || ocupado.get() on:click=aprovar>
                                                            {crate::tf!("Aprovar os {n}", "Approve the {n}")}
                                                        </button>
                                                        {move || falha.get().map(|e| view! { <span class="inbox-lote-erro">{e}</span> })}
                                                    </div>
                                                }
                                            });
                                        let cartoes = iguais.into_iter().map(|approval| {
                                            let summary = approval.summary.clone();
                                            let on_resolve: Arc<dyn Fn(String, String) + Send + Sync> =
                                                Arc::new(move |id: String, decision: String| {
                                                    set_approvals.update(|l| l.retain(|a| a.id != id));
                                                    save_receipt(&id, &decision, &summary);
                                                });
                                            view! { <InlineApprovalCard approval=approval on_resolve=on_resolve /> }
                                        }).collect::<Vec<_>>();
                                        view! { {lote} {cartoes} }
                                    }).collect::<Vec<_>>()}
                                </section>
                            }
                        })
                        .collect_view()
                        .into_any()
                }
            }}
        </div>
    }
}

/// Aprova (uma vez) todas as pendentes. Devolve `(aprovadas, falhas)`. Quem chama deve confirmar antes.
pub async fn approve_all_pending() -> Result<(usize, usize), String> {
    let list = fetch_approvals().await?;
    let (mut ok, mut failed) = (0, 0);
    for a in list {
        match resolve_approval(&a.id, "allow_once", None).await {
            Ok(()) => {
                save_receipt(&a.id, "allow_once", &a.summary);
                ok += 1;
            }
            Err(_) => failed += 1,
        }
    }
    Ok((ok, failed))
}

/// Quantas aprovações estão pendentes agora (para o palette confirmar o lote).
pub async fn pending_approvals_count() -> Result<usize, String> {
    fetch_approvals().await.map(|l| l.len())
}

/// Pendentes cujo agente passa no filtro (contador do Inbox respeita o Space ativo).
pub async fn pending_approvals_count_where(allow: impl Fn(&str) -> bool) -> Result<usize, String> {
    fetch_approvals()
        .await
        .map(|l| l.iter().filter(|a| allow(&a.bot_id)).count())
}

async fn fetch_approvals() -> Result<Vec<PedidoNaTela>, String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(&base, "/api/v1/aprovacoes?estado=pendente");

    let resp = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err(crate::auth::approval_error(resp.status()));
    }

    let text = resp.text().await.map_err(|e| e.to_string())?;
    let data: ApprovalsResponse = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(data.approvals)
}

/// Corpo de `POST /aprovacoes/:id/decidir` (F15.4) para os botões do cartão.
fn corpo_decidir(decision: &str, motivo: Option<String>) -> Result<serde_json::Value, String> {
    let (decisao, lembrar) = match decision {
        "allow_once" => ("aprovar", "nunca"),
        "allow_session" => ("aprovar", "execucao"),
        "allow_always" => ("aprovar", "bot"),
        "refuse" => ("negar", "nunca"),
        outra => {
            return Err(crate::tf!(
                "decisão desconhecida: {outra}",
                "unknown decision: {outra}"
            ))
        }
    };
    Ok(serde_json::json!({ "decisao": decisao, "motivo": motivo, "lembrar": lembrar }))
}

/// `POST /aprovacoes/grupos/:hash/decidir` (F15.7): decide todos os pedidos iguais.
/// Devolve os ids decididos (um que outro canal já decidiu fica de fora).
async fn decide_group(hash: &str, decision: &str) -> Result<Vec<String>, String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(
        &base,
        &format!("/api/v1/aprovacoes/grupos/{hash}/decidir"),
    );
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .json(&corpo_decidir(decision, None)?)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(crate::auth::approval_error(resp.status()));
    }
    let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(ids_decididos(&v))
}

fn ids_decididos(v: &serde_json::Value) -> Vec<String> {
    v["decididos"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

async fn resolve_approval(
    approval_id: &str,
    decision: &str,
    refuse_reason: Option<String>,
) -> Result<(), String> {
    let base = crate::gateway_config::gateway_base().ok_or("Gateway não configurado")?;
    let url = crate::gateway_config::join_url(
        &base,
        &format!("/api/v1/aprovacoes/{approval_id}/decidir"),
    );
    let mut body = corpo_decidir(decision, refuse_reason)?;
    let enviar = |body: serde_json::Value| {
        let url = url.clone();
        async move {
            crate::auth::authed(gloo_net::http::Request::post(&url))
                .json(&body)
                .map_err(|e| e.to_string())?
                .send()
                .await
                .map_err(|e| e.to_string())
        }
    };
    let resp = enviar(body.clone()).await?;
    if resp.ok() {
        return Ok(());
    }
    // 29.E2: no celular, aprovar pede o PIN ou a biometria e repete a decisão uma vez.
    if crate::nativo::no_celular() && decision != "refuse" {
        let confirmar = resp.status() == 428
            && resp
                .json::<serde_json::Value>()
                .await
                .is_ok_and(|v| v["erro"] == "confirmar");
        if confirmar {
            if !crate::nativo::pedir_confirmacao().await {
                return Err(crate::t!("Aprovação cancelada.", "Approval cancelled.").into());
            }
            let resp = enviar(body).await?;
            return if resp.ok() {
                Ok(())
            } else {
                Err(erro_no_celular(resp.status()))
            };
        }
        return Err(erro_no_celular(resp.status()));
    }
    // F39.48: pedido de alta consequência com a assinatura ligada. No app desktop, assina
    // com a chave deste computador e tenta de novo uma vez; no navegador não há chave.
    if resp.status() != 428 || decision == "refuse" {
        return Err(crate::auth::approval_error(resp.status()));
    }
    if !crate::nativo::no_desktop() {
        return Err(format!(
            "Esta aprovação exige sua assinatura: aprove pelo app desktop ou rode \
             zylos-cli aprovacoes assinar {approval_id}"
        ));
    }
    let pedido_url =
        crate::gateway_config::join_url(&base, &format!("/api/v1/aprovacoes/{approval_id}"));
    let pedido = crate::auth::authed(gloo_net::http::Request::get(&pedido_url))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !pedido.ok() {
        return Err(crate::auth::approval_error(pedido.status()));
    }
    let pedido: serde_json::Value = pedido.json().await.map_err(|e| e.to_string())?;
    let argumentos = pedido["arguments_json"]
        .as_str()
        .ok_or("o pedido veio sem os argumentos")?;
    let assinada: serde_json::Value = crate::nativo::invocar(
        "assinar_aprovacao",
        serde_json::json!({
            "aprovacaoId": approval_id,
            "decisao": decision,
            "argumentsJson": argumentos,
        }),
    )
    .await?;
    body["assinada"] = assinada;
    let resp = enviar(body).await?;
    if resp.ok() {
        Ok(())
    } else if resp.status() == 403 {
        Err(
            "A assinatura foi recusada: cadastre a chave deste computador no gateway \
             (ZYLOS_APROVACAO_CHAVES)."
                .into(),
        )
    } else {
        Err(crate::auth::approval_error(resp.status()))
    }
}

/// No celular, 403 é quase sempre aprovação travada por PIN errado, não falta de login.
fn erro_no_celular(status: u16) -> String {
    match status {
        403 => crate::t!(
            "Este celular não pode aprovar agora: destrave-o ou mude o papel dele no app do PC.",
            "This phone cannot approve now: unlock it or change its role in the PC app."
        )
        .into(),
        428 => crate::t!(
            "Esta aprovação exige a assinatura do computador: aprove pelo app do PC.",
            "This approval requires the computer's signature: approve it in the PC app."
        )
        .into(),
        s => crate::auth::approval_error(s),
    }
}

fn load_receipts() -> Vec<ApprovalReceipt> {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return vec![],
    };
    let storage = match window.local_storage() {
        Ok(Some(s)) => s,
        _ => return vec![],
    };

    let data = match storage.get_item(RECEIPTS_KEY) {
        Ok(Some(d)) => d,
        _ => return vec![],
    };

    let mut receipts: Vec<ApprovalReceipt> = match serde_json::from_str(&data) {
        Ok(r) => r,
        Err(_) => return vec![],
    };

    // Filter out receipts older than 7 days
    let now = chrono::Utc::now();
    receipts.retain(|r| {
        if let Ok(ts) = chrono::DateTime::parse_from_rfc3339(&r.timestamp) {
            let age = now.signed_duration_since(ts);
            age.num_days() < RECEIPT_MAX_AGE_DAYS
        } else {
            false
        }
    });

    receipts
}

fn save_receipt(id: &str, decision: &str, summary: &str) {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let storage = match window.local_storage() {
        Ok(Some(s)) => s,
        _ => return,
    };

    let mut receipts = load_receipts();
    receipts.push(ApprovalReceipt {
        id: id.to_string(),
        decision: decision.to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        summary: summary.to_string(),
    });

    if let Ok(json) = serde_json::to_string(&receipts) {
        let _ = storage.set_item(RECEIPTS_KEY, &json);
    }
}

#[cfg(test)]
mod expiry_tests {
    use super::*;

    #[test]
    fn data_do_cartao_sai_legivel_no_fuso() {
        let em = "2026-12-11T01:54:03.057167300+00:00";
        assert_eq!(data_no_deslocamento(em, -180), "10/12 22:54");
        assert_eq!(data_no_deslocamento(em, 0), "11/12 01:54");
        assert_eq!(data_no_deslocamento("ontem", 0), "ontem");
    }
    use chrono::TimeZone;

    fn now() -> chrono::DateTime<chrono::Utc> {
        chrono::Utc
            .with_ymd_and_hms(2026, 11, 19, 12, 0, 0)
            .unwrap()
    }

    #[test]
    fn expira_no_futuro_proximo() {
        assert_eq!(
            expiry_delay_ms("2026-11-19T12:05:00+00:00", now()),
            Some(300_000)
        );
    }

    #[test]
    fn ignora_passado_e_muito_distante_e_invalido() {
        assert_eq!(expiry_delay_ms("2026-11-19T11:59:00+00:00", now()), None);
        assert_eq!(expiry_delay_ms("2026-11-21T12:00:00+00:00", now()), None);
        assert_eq!(expiry_delay_ms("amanha", now()), None);
    }
}

#[cfg(test)]
mod risk_tests {
    use super::*;

    #[test]
    fn risco_por_categoria() {
        assert_eq!(Risk::da_categoria("deploy"), Risk::Alto);
        assert_eq!(Risk::da_categoria("payment"), Risk::Alto);
        assert_eq!(Risk::da_categoria("send_message"), Risk::Medio);
        assert_eq!(Risk::da_categoria("low_risk"), Risk::Baixo);
        assert_eq!(Risk::da_categoria("desconhecida"), Risk::Baixo);
    }

    #[test]
    fn sempre_permitir_so_fora_do_risco_alto() {
        assert!(!Risk::Alto.permite_regra());
        assert!(Risk::Medio.permite_regra());
        assert_eq!(css_risco(Risk::Alto), "risk-alto");
        assert_eq!(rotulo_risco(Risk::Baixo), "Risco baixo");
    }
}

#[cfg(test)]
mod decision_tests {
    use super::*;

    #[test]
    fn texto_da_decisao() {
        assert_eq!(decision_text("allow_once"), "permitiu uma vez");
        assert_eq!(decision_text("allow_always"), "permitiu sempre");
        assert_eq!(decision_text("allow_session"), "permitiu por até 8 horas");
        assert_eq!(decision_text("refuse"), "recusou");
        assert_eq!(decision_text("outra"), "outra");
    }

    #[test]
    fn textos_nesta_execucao_cobrem_os_escopos() {
        let (rotulo, explicacao) =
            textos_nesta_execucao(Some("conversa"), "bot-1", "email.enviar").unwrap();
        assert_eq!(rotulo, "Permitir nesta conversa");
        assert!(explicacao.contains("só nesta conversa, por até 8 horas"));
        assert!(explicacao.contains("bot-1"));
        assert!(explicacao.contains("email.enviar"));

        let (rotulo, explicacao) =
            textos_nesta_execucao(Some("tarefa"), "bot-1", "email.enviar").unwrap();
        assert_eq!(rotulo, "Permitir nesta tarefa");
        assert!(explicacao.contains("só nesta tarefa, por até 8 horas"));

        assert_eq!(textos_nesta_execucao(None, "bot-1", "email.enviar"), None);
        assert_eq!(
            textos_nesta_execucao(Some("outro"), "bot-1", "email.enviar"),
            None
        );
    }

    #[test]
    fn botoes_viram_o_corpo_da_rota_unica() {
        let v = corpo_decidir("allow_always", None).unwrap();
        assert_eq!(v["decisao"], "aprovar");
        assert_eq!(v["lembrar"], "bot");
        let v = corpo_decidir("refuse", Some("não".into())).unwrap();
        assert_eq!(v["decisao"], "negar");
        assert_eq!(v["motivo"], "não");
        assert_eq!(
            corpo_decidir("allow_session", None).unwrap()["lembrar"],
            "execucao"
        );
        assert!(corpo_decidir("talvez", None).is_err());
    }

    fn pedido(id: &str, hash: Option<&str>) -> PedidoNaTela {
        serde_json::from_value(serde_json::json!({
            "id": id, "bot_id": "b", "tool_name": "t", "action_category": "send_message",
            "summary": "s", "arguments_json": "{}", "status": "pending", "decision": null,
            "refuse_reason": null, "created_at": "2026-12-01T00:00:00Z", "decided_at": null,
            "expires_at": null, "hash_equivalencia": hash
        }))
        .unwrap()
    }

    #[test]
    fn chat_mostra_os_pedidos_do_bot_e_conta_os_outros() {
        let mut de_outro = pedido("2", None);
        de_outro.bot_id = "outro".into();
        let lista = vec![pedido("1", None), de_outro];
        let (daqui, outros) = separar_do_bot(lista.clone(), Some("b"));
        assert_eq!((daqui.len(), daqui[0].id.as_str(), outros), (1, "1", 1));
        assert_eq!(separar_do_bot(lista, None).0.len(), 2);
    }

    #[test]
    fn iguais_ficam_juntos_na_ordem_do_primeiro() {
        let g = agrupar_iguais(vec![
            pedido("1", Some("h")),
            pedido("2", None),
            pedido("3", Some("k")),
            pedido("4", Some("h")),
            pedido("5", None),
        ]);
        let ids: Vec<Vec<&str>> = g
            .iter()
            .map(|x| x.iter().map(|p| p.id.as_str()).collect())
            .collect();
        assert_eq!(ids, vec![vec!["1", "4"], vec!["2"], vec!["3"], vec!["5"]]);
        // Resposta antiga, sem o campo: cada pedido sozinho.
        let velho: PedidoNaTela = serde_json::from_str(
            r#"{"id":"x","bot_id":"b","tool_name":"t","action_category":"c","summary":"s","arguments_json":"{}","status":"pending","decision":null,"refuse_reason":null,"created_at":"","decided_at":null,"expires_at":null}"#,
        )
        .unwrap();
        assert!(velho.hash_equivalencia.is_none());
        assert_eq!(
            ids_decididos(&serde_json::json!({"decididos": ["1", "4"], "falhas": []})),
            vec!["1", "4"]
        );
    }

    #[test]
    fn lista_aceita_a_chave_nova_e_a_antiga() {
        let nova: ApprovalsResponse = serde_json::from_str(r#"{"aprovacoes":[]}"#).unwrap();
        let antiga: ApprovalsResponse = serde_json::from_str(r#"{"approvals":[]}"#).unwrap();
        assert!(nova.approvals.is_empty() && antiga.approvals.is_empty());
    }
}
