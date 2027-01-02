//! Approvals API — list and resolve HITL approval requests
//!
//! Endpoints:
//! - `GET  /api/v1/approvals` — list pending approval requests
//! - `POST /api/v1/approvals` — create an approval request (agents / services); publishes
//!   `ApprovalRequested` on the SSE bus; the deadline watcher (`iniciar_vigia`) sends
//!   `ApprovalReminder` halfway and `ApprovalTimeout` when it expires
//! - `POST /api/v1/approvals/resolve` — resolve an approval; publishes `ApprovalResolved`
//! - `GET  /api/v1/approvals/rules` — regras "sempre permitir" ativas
//! - `POST /api/v1/approvals/rules/revoke` — revoga uma regra (admin)

use axum::{
    extract::State,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use zylos_approval::{ApprovalDecision, ApprovalRequest, ApprovalStore, CreateApprovalRequest};
use zylos_live_comm::{CustomEvent, EventBus, ZylosEvent};

use crate::caixa_aprovacoes::{status_da_decisao, Avisos};
use crate::identidade::Identidade;

/// Assinatura ligada quando a variável de ambiente vale "1".
pub(crate) fn assinatura_ligada() -> bool {
    std::env::var("ZYLOS_APROVACAO_ASSINADA").as_deref() == Ok("1")
}

/// Extrai chaves separadas por vírgula de um texto, ignorando espaços e vazios.
fn chaves_de(texto: &str) -> Vec<String> {
    texto
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// Lê as chaves cadastradas da variável de ambiente.
fn chaves_cadastradas() -> Vec<String> {
    let texto = std::env::var("ZYLOS_APROVACAO_CHAVES").unwrap_or_default();
    chaves_de(&texto)
}

/// SHA-256 em hexadecimal dos argumentos do pedido.
fn hash_argumentos(p: &ApprovalRequest) -> String {
    zylos_approval::assinatura_local::hash_argumentos(&p.arguments_json)
}

fn sem_permissao() -> axum::response::Response {
    (
        axum::http::StatusCode::FORBIDDEN,
        Json(serde_json::json!({ "error": "seu papel não permite decidir aprovações" })),
    )
        .into_response()
}

#[derive(Clone)]
pub struct ApprovalsState {
    store: Arc<ApprovalStore>,
    avisos: Avisos,
    /// Pedidos abertos por execuções do agente: decidir aqui destrava a execução.
    ponte: Option<Arc<crate::caixa_aprovacoes::Ponte>>,
    /// Remediações do Sentinela esperando uma pessoa: decidir aqui decide no gate (F15.4).
    sentinela: Option<crate::sentinel_runtime::SentinelRuntimeHandle>,
    /// F39.48: chaves públicas que podem assinar aprovações de alta consequência.
    /// `None` = assinatura desligada (lida de `ZYLOS_APROVACAO_ASSINADA`/`_CHAVES`).
    assinatura: Option<Arc<Vec<String>>>,
    /// Nonces já usados e quando: uma assinatura vale uma vez. Os mais velhos que a
    /// validade (com folga do relógio) saem a cada conferência, então não cresce sem fim.
    nonces: Arc<std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>>>,
    /// Onde a correção de documento aprovada aqui registra a decisão (F33.15).
    livro_correcao: crate::correcao_api::LivroDaCorrecao,
}

impl ApprovalsState {
    pub fn new(store: Arc<ApprovalStore>) -> Self {
        Self {
            store,
            avisos: Avisos::default(),
            ponte: None,
            sentinela: None,
            assinatura: assinatura_ligada().then(|| Arc::new(chaves_cadastradas())),
            nonces: Arc::default(),
            livro_correcao: Default::default(),
        }
    }

    /// A vaga do livro para as correções aprovadas na caixa.
    pub fn com_livro_correcao(mut self, l: crate::correcao_api::LivroDaCorrecao) -> Self {
        self.livro_correcao = l;
        self
    }

    /// Liga a exigência de assinatura com estas chaves (testes e configuração explícita).
    #[cfg(test)]
    pub fn com_assinatura(mut self, chaves: Vec<String>) -> Self {
        self.assinatura = Some(Arc::new(chaves));
        self
    }

    /// O mesmo estado preso ao tenant de quem pede (F16): pedidos e regras de outro
    /// tenant somem.
    pub fn do_tenant(&self, tenant: &str) -> Self {
        let mut s = self.clone();
        s.store = Arc::new(self.store.do_tenant(tenant));
        s
    }

    /// Liga a caixa às execuções do agente (`/api/v1/execucoes`).
    pub fn with_ponte(mut self, p: Arc<crate::caixa_aprovacoes::Ponte>) -> Self {
        self.ponte = Some(p);
        self
    }

    /// Liga o Sentinela: as remediações que esperam aprovação são decididas por aqui.
    pub fn with_sentinela(mut self, rt: crate::sentinel_runtime::SentinelRuntimeHandle) -> Self {
        self.sentinela = Some(rt);
        self
    }

    /// Passa a decisão de um pedido do Sentinela para o gate de remediação.
    fn avisar_sentinela(
        &self,
        pedido: &zylos_approval::ApprovalRequest,
        aprovar: bool,
        quem: Option<&str>,
        motivo: Option<&str>,
    ) {
        if let Some(rt) = &self.sentinela {
            if let Some(Err(e)) = rt.decidido_na_caixa(pedido, aprovar, quem, motivo) {
                tracing::warn!(pedido = %pedido.id, error = %e, "gate do Sentinela não aceitou a decisão");
            }
        }
    }

    /// Liga o barramento de eventos: o cockpit recebe aprovações em tempo real pelo SSE.
    pub fn with_event_bus(mut self, bus: EventBus) -> Self {
        self.avisos = Avisos::novo(bus);
        self
    }

    /// Vigia os prazos (F15.6): a cada `intervalo`, manda o lembrete dos pedidos que
    /// passaram da metade do prazo e expira os vencidos, avisando a execução parada
    /// neles ("negado por tempo" ou cancelamento, conforme `[aprovacao] ao_expirar`).
    pub fn iniciar_vigia(&self, intervalo: std::time::Duration) {
        let st = self.clone();
        tokio::spawn(async move {
            let mut t = tokio::time::interval(intervalo);
            t.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                t.tick().await;
                st.vigiar_uma_vez().await;
            }
        });
    }

    /// Uma passada da vigia de prazos.
    pub async fn vigiar_uma_vez(&self) {
        match self.store.lembretes_devidos().await {
            Ok(l) => {
                for p in l {
                    self.notify_custom(
                        p.tenant.as_deref(),
                        "approvals.reminder",
                        "ApprovalReminder",
                        serde_json::json!({
                            "approval_id": p.id, "summary": p.summary, "expires_at": p.expires_at
                        }),
                    )
                    .await;
                }
            }
            Err(e) => tracing::warn!(error = %e, "lembretes de aprovação falharam"),
        }
        match self.store.expirar_vencidos().await {
            Ok(x) => {
                for p in x {
                    if let Some(ponte) = &self.ponte {
                        ponte.expirou(&p.id);
                    }
                    self.avisar_sentinela(&p, false, None, Some("negado por tempo"));
                    self.notify_custom(
                        p.tenant.as_deref(),
                        "approvals.timeout",
                        "ApprovalTimeout",
                        serde_json::json!({ "approval_id": p.id, "summary": p.summary }),
                    )
                    .await;
                    let d = zylos_live_comm::approval::AprovacaoDecidida {
                        approval_id: p.id,
                        status: "expired".into(),
                        decidido_por: None,
                        motivo: Some("negado por tempo".into()),
                    };
                    self.avisos.decidido(p.tenant.as_deref(), &d).await;
                }
            }
            Err(e) => tracing::warn!(error = %e, "expiração de aprovações falhou"),
        }
    }

    async fn notify_custom(
        &self,
        tenant: Option<&str>,
        topic: &str,
        name: &str,
        payload: serde_json::Value,
    ) {
        let evento = ZylosEvent::Custom(CustomEvent {
            name: name.to_string(),
            payload,
        });
        self.avisos.publicar(tenant, topic, evento).await;
    }
}

#[derive(Debug, Deserialize)]
struct CreateBody {
    bot_id: String,
    tool_name: String,
    action_category: String,
    summary: String,
    #[serde(default = "empty_args")]
    arguments_json: String,
    expires_in_seconds: Option<u64>,
}

fn empty_args() -> String {
    "{}".to_string()
}

#[derive(Debug, Serialize)]
struct CreateResponse {
    id: String,
    status: String,
    expires_at: Option<String>,
}

/// `POST /approvals` — cria um pedido de aprovação, avisa o cockpit e agenda o aviso de expiração.
async fn create_approval(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    Json(body): Json<CreateBody>,
) -> impl IntoResponse {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_executar() {
        return sem_permissao();
    }

    if body.summary.trim().is_empty() || body.bot_id.trim().is_empty() {
        return axum::http::StatusCode::BAD_REQUEST.into_response();
    }
    let (summary, arguments_json) =
        crate::caixa_aprovacoes::a_mostra(&body.summary, &body.arguments_json);
    let id = match state
        .store
        .create(CreateApprovalRequest {
            bot_id: body.bot_id.clone(),
            tool_name: body.tool_name.clone(),
            action_category: body.action_category.clone(),
            summary,
            arguments_json,
            expires_in_seconds: body.expires_in_seconds,
            ..Default::default()
        })
        .await
    {
        Ok(id) => id,
        Err(zylos_approval::ApprovalError::InvalidCategory(_)) => {
            return axum::http::StatusCode::BAD_REQUEST.into_response();
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to create approval");
            return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    // Regra "sempre permitir" cobre o pedido: resolve sem perguntar e avisa (aba Activity).
    if let Ok(Some(rule)) = state
        .store
        .regra_que_cobre(
            &body.bot_id,
            &body.tool_name,
            &body.action_category,
            &body.arguments_json,
        )
        .await
    {
        if state.store.auto_resolve(&id, &rule.id).await.is_ok() {
            state
                .notify_custom(
                    Some(&identidade.tenant),
                    "approvals.auto",
                    "ApprovalAutoResolved",
                    serde_json::json!({
                        "approval_id": id,
                        "bot_id": body.bot_id,
                        "summary": body.summary,
                        "rule_id": rule.id,
                    }),
                )
                .await;
            return (
                axum::http::StatusCode::CREATED,
                Json(CreateResponse {
                    id,
                    status: "auto_approved".to_string(),
                    expires_at: None,
                }),
            )
                .into_response();
        }
    }

    let created = state.store.get(&id).await.ok();
    let expires_at = created.as_ref().and_then(|r| r.expires_at.clone());

    state.avisos.criado(&state.store, &id).await;

    // O prazo é vigiado por `iniciar_vigia` (lembrete na metade, expiração no fim).
    (
        axum::http::StatusCode::CREATED,
        Json(CreateResponse {
            id,
            status: "pending".to_string(),
            expires_at,
        }),
    )
        .into_response()
}

#[derive(Debug, Serialize)]
struct ApprovalResponse {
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
    por_que: Vec<String>,
}

impl From<ApprovalRequest> for ApprovalResponse {
    fn from(req: ApprovalRequest) -> Self {
        let por_que = req.por_que();
        Self {
            id: req.id,
            bot_id: req.bot_id,
            tool_name: req.tool_name,
            action_category: req.action_category,
            summary: req.summary,
            arguments_json: req.arguments_json,
            status: req.status,
            decision: req.decision,
            refuse_reason: req.refuse_reason,
            created_at: req.created_at,
            decided_at: req.decided_at,
            expires_at: req.expires_at,
            por_que,
        }
    }
}

#[derive(Debug, Deserialize)]
struct ResolveRequest {
    approval_id: String,
    decision: String,
    refuse_reason: Option<String>,
    /// Preenchido pelo gateway com o `sub` do token.
    #[serde(default)]
    resolved_by: Option<String>,
}

#[derive(Debug, Serialize)]
struct ResolveResponse {
    id: String,
    status: String,
    decided_at: String,
}

#[derive(Debug, Serialize)]
struct HandledItem {
    id: String,
    bot_id: String,
    tool_name: String,
    summary: String,
    decided_at: Option<String>,
    rule_id: Option<String>,
}

/// `GET /aprovacoes/tratadas` — pedidos que uma regra "sempre permitir" resolveu sem perguntar.
async fn listar_tratadas(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    match state.store.list_auto_resolved(50).await {
        Ok(rows) => {
            let items: Vec<HandledItem> = rows
                .into_iter()
                .map(|r| {
                    let rule_id = r
                        .receipt_json
                        .as_deref()
                        .and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok())
                        .and_then(|v| v["rule_id"].as_str().map(str::to_string));
                    HandledItem {
                        id: r.id,
                        bot_id: r.bot_id,
                        tool_name: r.tool_name,
                        summary: r.summary,
                        decided_at: r.decided_at,
                        rule_id,
                    }
                })
                .collect();
            Json(serde_json::json!({ "items": items })).into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to list handled approvals");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// `GET /approvals/handled` — rota antiga; use `GET /aprovacoes/tratadas`.
async fn list_handled(
    state: State<ApprovalsState>,
    identidade: Identidade,
) -> axum::response::Response {
    depreciada(
        listar_tratadas(state, identidade).await,
        "/aprovacoes/tratadas",
    )
}

/// `GET /approvals/rules` — rota antiga; use `GET /aprovacoes/regras`.
async fn list_rules(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    let resp = match state.store.list_all_rules().await {
        Ok(rules) => Json(serde_json::json!({ "rules": rules })).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "failed to list approval rules");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    };
    depreciada(resp, "/aprovacoes/regras")
}

#[derive(Debug, Deserialize)]
struct RevokeBody {
    rule_id: String,
    /// Preenchido pelo gateway com o `sub` do token.
    #[serde(default)]
    revoked_by: Option<String>,
}

/// `POST /approvals/rules/revoke` — rota antiga; use `POST /aprovacoes/regras/:id/revogar`.
/// A regra é revogada (fica no histórico), não apagada.
async fn revoke_rule(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    Json(body): Json<RevokeBody>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }

    let resp = match state
        .store
        .revogar_regra(&body.rule_id, body.revoked_by.as_deref())
        .await
    {
        Ok(()) => axum::http::StatusCode::NO_CONTENT.into_response(),
        Err(zylos_approval::ApprovalError::NotFound(_)) => {
            axum::http::StatusCode::NOT_FOUND.into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to revoke approval rule");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    };
    depreciada(
        resp,
        &format!("/aprovacoes/regras/{}/revogar", body.rule_id),
    )
}

/// `GET /approvals` — rota antiga; use `GET /aprovacoes?estado=pendente`.
async fn list_approvals(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    depreciada(
        list_approvals_antiga(state).await.into_response(),
        "/aprovacoes?estado=pendente",
    )
}

async fn list_approvals_antiga(state: ApprovalsState) -> impl IntoResponse {
    match state.store.list_pending().await {
        Ok(approvals) => {
            let response: Vec<ApprovalResponse> = approvals.into_iter().map(Into::into).collect();
            Json(serde_json::json!({ "approvals": response }))
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to list pending approvals");
            Json(serde_json::json!({ "error": "failed to list approvals" }))
        }
    }
}

/// Decide um pedido do store canônico: grava, destrava a execução parada nele e
/// avisa pelo barramento. Todas as rotas de decisão passam por aqui.
async fn aplicar_decisao(
    state: &ApprovalsState,
    identidade: &Identidade,
    id: &str,
    decision: ApprovalDecision,
    motivo: Option<String>,
    quem: Option<&str>,
    regra: Option<zylos_approval::regras::NovaRegra>,
) -> Result<String, axum::http::StatusCode> {
    aplicar_decisao_com(
        state, identidade, id, decision, motivo, quem, regra, None, None,
    )
    .await
}

/// Como [`aplicar_decisao`], com a opção escolhida quando o pedido é um cartão de projeto.
#[allow(
    clippy::too_many_arguments,
    reason = "a assinatura espelha os campos da decisão"
)]
async fn aplicar_decisao_com(
    state: &ApprovalsState,
    identidade: &Identidade,
    id: &str,
    decision: ApprovalDecision,
    motivo: Option<String>,
    quem: Option<&str>,
    regra: Option<zylos_approval::regras::NovaRegra>,
    opcao: Option<usize>,
    assinada: Option<&zylos_approval::assinatura_local::DecisaoAssinada>,
) -> Result<String, axum::http::StatusCode> {
    use axum::http::StatusCode;

    // F39.48: exige assinatura local nas aprovações de alta consequência.
    if let (Some(chaves), true) = (
        state.assinatura.clone(),
        decision != ApprovalDecision::Refuse,
    ) {
        // Fecha na dúvida: sem ler o pedido não há como saber se exige assinatura. E só
        // pedido pendente gasta o nonce (decidido/vencido devolve o erro de sempre abaixo).
        let pedido = match state.store.get(id).await {
            Ok(p) => p,
            Err(zylos_approval::ApprovalError::NotFound(_)) => return Err(StatusCode::NOT_FOUND),
            Err(e) => {
                tracing::error!(error = %e, "falha ao ler pedido para conferir assinatura");
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }
        };
        if pedido.status == "pending"
            && zylos_approval::assinatura_local::exige_assinatura(&pedido.action_category)
        {
            let Some(ass) = assinada else {
                return Err(StatusCode::PRECONDITION_REQUIRED);
            };
            if ass.decisao != decision.as_str() {
                tracing::warn!(motivo = "decisao divergente na assinatura", %id);
                return Err(StatusCode::FORBIDDEN);
            }
            let h = hash_argumentos(&pedido);
            let agora = chrono::Utc::now();
            // O cadeado fica preso da conferência até guardar o nonce: duas decisões
            // com a mesma assinatura ao mesmo tempo não passam as duas.
            let mut nonces = state.nonces.lock().unwrap_or_else(|e| e.into_inner());
            let validade = std::time::Duration::from_secs(300 + 120);
            nonces.retain(|_, quando| quando.elapsed() < validade);
            let vistos: std::collections::HashSet<String> = nonces.keys().cloned().collect();
            match zylos_approval::assinatura_local::conferir(
                ass, id, &h, &chaves, agora, 300, &vistos,
            ) {
                Ok(()) => {
                    nonces.insert(ass.nonce.clone(), std::time::Instant::now());
                }
                Err(recusa) => {
                    tracing::warn!(?recusa, %id, "assinatura recusada");
                    return Err(StatusCode::FORBIDDEN);
                }
            }
        }
    }

    // F21: o bloco `humano` que guarda uma revogação no cofre só é decidido por dono ou
    // admin do tenant (a mesma regra da rota do cofre); senão um operador escreveria o
    // fluxo e aprovaria o próprio pedido.
    if !identidade.papel_amplo() {
        if let Ok(p) = state.store.get(id).await {
            let exige = (p.tool_name == "fluxo.humano"
                || p.tool_name == crate::correcao_api::FERRAMENTA_CORRECAO)
                && serde_json::from_str::<serde_json::Value>(&p.arguments_json)
                    .ok()
                    .is_some_and(|a| a[crate::orchestrate_api::EXIGE_PAPEL_AMPLO] == true);
            if exige {
                return Err(StatusCode::FORBIDDEN);
            }
        }
    }
    let decided_at = match state
        .store
        .decidir_com_regra(id, decision, motivo.clone(), quem, regra)
        .await
    {
        Ok(t) => t,
        Err(zylos_approval::ApprovalError::NotFound(_)) => return Err(StatusCode::NOT_FOUND),
        Err(zylos_approval::ApprovalError::AlreadyDecided(_)) => return Err(StatusCode::CONFLICT),
        Err(zylos_approval::ApprovalError::Expired(_)) => return Err(StatusCode::GONE),
        Err(e) => {
            tracing::error!(error = %e, "failed to resolve approval");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    if let Some(p) = &state.ponte {
        p.decidido_na_caixa(id, decision, motivo.clone());
        if let Ok(pedido) = state.store.get(id).await {
            p.cartao_decidido_na_caixa(&pedido, decision, opcao, quem);
        }
    }
    // F33 (33.15): correção de documento de nível 2 aprovada grava os arquivos.
    if decision != ApprovalDecision::Refuse {
        if let Ok(pedido) = state.store.get(id).await {
            if pedido.tool_name == crate::correcao_api::FERRAMENTA_CORRECAO {
                crate::correcao_api::aprovado_na_caixa(&pedido, quem, &state.livro_correcao).await;
            }
        }
    }
    if state.sentinela.is_some() {
        if let Ok(p) = state.store.get(id).await {
            state.avisar_sentinela(
                &p,
                decision != ApprovalDecision::Refuse,
                quem,
                motivo.as_deref(),
            );
        }
    }
    let decidida = zylos_live_comm::approval::AprovacaoDecidida {
        approval_id: id.to_string(),
        status: status_da_decisao(decision).to_string(),
        decidido_por: quem.map(str::to_string),
        motivo,
    };
    state
        .avisos
        .decidido(Some(&identidade.tenant), &decidida)
        .await;
    Ok(decided_at)
}

/// Cabeçalhos de rota antiga (RFC 9745 e RFC 8594): continua funcionando por uma
/// versão e aponta para a rota nova.
fn depreciada(resp: axum::response::Response, sucessora: &str) -> axum::response::Response {
    let mut resp = resp;
    let h = resp.headers_mut();
    h.insert("deprecation", axum::http::HeaderValue::from_static("true"));
    if let Ok(v) = axum::http::HeaderValue::from_str(&format!(
        "</api/v1{sucessora}>; rel=\"successor-version\""
    )) {
        h.insert(axum::http::header::LINK, v);
    }
    resp
}

/// `POST /approvals/resolve` — rota antiga; use `POST /aprovacoes/:id/decidir`.
async fn resolve_approval(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    Json(body): Json<ResolveRequest>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }

    let sucessora = format!("/aprovacoes/{}/decidir", body.approval_id);
    let Some(decision) = ApprovalDecision::parse(&body.decision) else {
        return depreciada(
            axum::http::StatusCode::BAD_REQUEST.into_response(),
            &sucessora,
        );
    };
    if decision == ApprovalDecision::AllowAlways {
        // A mesma regra da rota nova: risco alto não vira "sempre permitir".
        // Sem conseguir ler o pedido, não arrisca criar a regra (falha fechada).
        let categoria = match state.store.get(&body.approval_id).await {
            Ok(p) => p.action_category,
            Err(zylos_approval::ApprovalError::NotFound(_)) => {
                return depreciada(
                    axum::http::StatusCode::NOT_FOUND.into_response(),
                    &sucessora,
                )
            }
            Err(_) => {
                return depreciada(
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response(),
                    &sucessora,
                )
            }
        };
        if !zylos_contrato::aprovacoes::Risco::da_categoria(&categoria).permite_regra() {
            return depreciada(
                axum::http::StatusCode::UNPROCESSABLE_ENTITY.into_response(),
                &sucessora,
            );
        }
    }
    let resp = match aplicar_decisao(
        &state,
        &identidade,
        &body.approval_id,
        decision,
        body.refuse_reason,
        body.resolved_by.as_deref(),
        None,
    )
    .await
    {
        Ok(decided_at) => Json(
            serde_json::to_value(ResolveResponse {
                id: body.approval_id,
                status: status_da_decisao(decision).to_string(),
                decided_at,
            })
            .unwrap(),
        )
        .into_response(),
        Err(r) => r.into_response(),
    };
    depreciada(resp, &sucessora)
}

/// Corpo da rota antiga do AG-UI (`POST /approval/resolve`, singular).
#[derive(Debug, Deserialize)]
struct ResolveAgUi {
    approval_id: String,
    /// `approved` ou `denied`.
    decision: String,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    resolved_by: Option<String>,
}

/// `POST /approval/resolve` — rota antiga do AG-UI, agora sobre o store canônico.
async fn resolve_agui(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    Json(body): Json<ResolveAgUi>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }

    let sucessora = format!("/aprovacoes/{}/decidir", body.approval_id);
    let decision = match body.decision.as_str() {
        "approved" => ApprovalDecision::AllowOnce,
        "denied" => ApprovalDecision::Refuse,
        _ => {
            return depreciada(
                axum::http::StatusCode::BAD_REQUEST.into_response(),
                &sucessora,
            )
        }
    };
    let resp = match aplicar_decisao(
        &state,
        &identidade,
        &body.approval_id,
        decision,
        body.reason,
        body.resolved_by.as_deref(),
        None,
    )
    .await
    {
        Ok(_) => {
            let status = if decision == ApprovalDecision::Refuse {
                "declined"
            } else {
                "approved"
            };
            Json(serde_json::json!({
                "approval_id": body.approval_id,
                "status": status,
                "message": format!("Approval {status} successfully"),
            }))
            .into_response()
        }
        Err(r) => r.into_response(),
    };
    depreciada(resp, &sucessora)
}

#[derive(Debug, Deserialize)]
struct FiltroAprovacoes {
    /// `pendente` (padrão), `aprovada`, `negada`, `expirada` ou `todas`.
    #[serde(default)]
    estado: Option<String>,
    #[serde(default)]
    limite: Option<i64>,
}

/// O pedido como a tela e a linha de comando o leem: os campos do banco, o `por_que` em
/// linguagem simples (defeito 176) e, quando a ponte sabe, `nesta_execucao` com o escopo
/// da liberação de sessão que o pedido aceita ("conversa" ou "tarefa").
fn com_por_que(
    p: ApprovalRequest,
    ponte: Option<&crate::caixa_aprovacoes::Ponte>,
) -> serde_json::Value {
    let por_que = p.por_que();
    let mut v = serde_json::json!(p);
    v["por_que"] = serde_json::json!(por_que);
    if let Some(ponte) = ponte {
        if let Some(onde) = ponte.nesta_execucao(&p.id) {
            v["nesta_execucao"] = serde_json::json!(onde);
        }
    }
    v
}

/// `GET /aprovacoes?estado=pendente` — a lista única de aprovações, no tipo canônico.
async fn listar_aprovacoes(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Query(f): axum::extract::Query<FiltroAprovacoes>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    let status = match f.estado.as_deref().unwrap_or("pendente") {
        "pendente" => Some("pending"),
        "aprovada" => Some("approved"),
        "negada" => Some("refused"),
        "expirada" => Some("expired"),
        "todas" => None,
        _ => return axum::http::StatusCode::BAD_REQUEST.into_response(),
    };
    match state
        .store
        .listar(status, f.limite.unwrap_or(100).clamp(1, 500))
        .await
    {
        Ok(itens) => {
            let ponte = state.ponte.as_deref();
            let itens: Vec<_> = itens.into_iter().map(|p| com_por_que(p, ponte)).collect();
            Json(serde_json::json!({ "aprovacoes": itens })).into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to list approvals");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// `GET /aprovacoes/:id` — um pedido, no tipo canônico.
async fn obter_aprovacao(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    match state.store.get(&id).await {
        Ok(p) => Json(com_por_que(p, state.ponte.as_deref())).into_response(),
        Err(zylos_approval::ApprovalError::NotFound(_)) => {
            axum::http::StatusCode::NOT_FOUND.into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to get approval");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// `POST /aprovacoes/:id/link` (F15 15.8): um link assinado, de uso único, para quem pede
/// decidir esta aprovação fora do cockpit (por exemplo, mandando o link por e-mail).
async fn criar_link(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> axum::response::Response {
    use crate::link_assinado as l;
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }
    let pedido = match state.store.get(&id).await {
        Ok(p) => p,
        Err(zylos_approval::ApprovalError::NotFound(_)) => {
            return axum::http::StatusCode::NOT_FOUND.into_response()
        }
        Err(_) => return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    if pedido.status != "pending" {
        return (
            axum::http::StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "a aprovação já foi decidida" })),
        )
            .into_response();
    }
    let agora = chrono::Utc::now().timestamp();
    let vence_pedido = pedido
        .expires_at
        .as_deref()
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.timestamp());
    let expira_em = vence_pedido
        .unwrap_or(i64::MAX)
        .min(agora + l::VALIDADE_MAX);
    let chave = match l::chave() {
        Ok(k) => k,
        Err(e) => {
            tracing::error!(erro = %e, "chave dos links indisponível");
            return axum::http::StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };
    let token = l::assinar(
        &chave,
        &l::Conteudo {
            aprovacao: id,
            tenant: identidade.tenant.clone(),
            dono: identidade.dono.clone(),
            expira_em,
        },
    );
    let caminho = l::caminho(&token);
    (
        axum::http::StatusCode::CREATED,
        Json(serde_json::json!({
            "url": l::url_publica().map(|u| format!("{u}{caminho}")),
            "caminho": caminho,
            "expira_em": expira_em,
            "decide_como": identidade.dono,
        })),
    )
        .into_response()
}

/// O link conferido e o pedido dele (no tenant do link).
async fn pedido_do_link(
    state: &ApprovalsState,
    token: &str,
) -> Result<
    (
        crate::link_assinado::Conteudo,
        zylos_approval::ApprovalRequest,
        ApprovalsState,
    ),
    Box<axum::response::Response>,
> {
    use crate::link_assinado as l;
    let pagina = |st: axum::http::StatusCode, titulo: &str, texto: &str| {
        (
            st,
            [("cache-control", "no-store")],
            axum::response::Html(l::pagina(titulo, &format!("<p>{}</p>", l::html(texto)))),
        )
            .into_response()
    };
    let chave = l::chave().map_err(|_| {
        Box::new(pagina(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "Indisponível",
            "Os links de aprovação estão indisponíveis agora.",
        ))
    })?;
    let Some(c) = l::conferir(&chave, token, chrono::Utc::now().timestamp()) else {
        return Err(Box::new(pagina(
            axum::http::StatusCode::NOT_FOUND,
            "Link inválido",
            "Este link não vale (ou já venceu). Peça um novo no zylos.",
        )));
    };
    let st = state.do_tenant(&c.tenant);
    match st.store.get(&c.aprovacao).await {
        Ok(p) => Ok((c, p, st)),
        Err(_) => Err(Box::new(pagina(
            axum::http::StatusCode::NOT_FOUND,
            "Não encontrada",
            "Esta aprovação não existe mais.",
        ))),
    }
}

/// `GET /aprovacoes/link/:token`: mostra o pedido e os botões. Não decide nada.
async fn ver_link(
    State(state): State<ApprovalsState>,
    axum::extract::Path(token): axum::extract::Path<String>,
) -> axum::response::Response {
    use crate::link_assinado as l;
    let (c, p, _) = match pedido_do_link(&state, &token).await {
        Ok(x) => x,
        Err(r) => return *r,
    };
    let mut corpo = format!(
        "<p><b>{bot}</b> quer usar <b>{ferr}</b>.</p><p>{resumo}</p><pre>{args}</pre>",
        bot = l::html(&p.bot_id),
        ferr = l::html(&p.tool_name),
        resumo = l::html(&p.summary),
        args = l::html(&p.arguments_json.chars().take(4000).collect::<String>()),
    );
    if p.status == "pending" {
        corpo.push_str(&format!(
            "<form method=\"post\"><p>Você decide como <b>{dono}</b>.</p>\
             <button class=\"sim\" name=\"decisao\" value=\"aprovar\">Aprovar</button>\
             <button class=\"nao\" name=\"decisao\" value=\"negar\">Negar</button></form>",
            dono = l::html(&c.dono)
        ));
    } else {
        corpo.push_str(&format!(
            "<p>Já decidida: {}.</p>",
            l::html(p.decision.as_deref().unwrap_or(&p.status))
        ));
    }
    (
        [("cache-control", "no-store")],
        axum::response::Html(l::pagina("Aprovação", &corpo)),
    )
        .into_response()
}

#[derive(Deserialize)]
struct FormLink {
    decisao: String,
}

/// `POST /aprovacoes/link/:token` com `decisao=aprovar|negar`: decide, uma vez.
async fn decidir_link(
    State(state): State<ApprovalsState>,
    axum::extract::Path(token): axum::extract::Path<String>,
    axum::Form(f): axum::Form<FormLink>,
) -> axum::response::Response {
    use crate::link_assinado as l;
    use axum::http::StatusCode;
    let (c, _, st) = match pedido_do_link(&state, &token).await {
        Ok(x) => x,
        Err(r) => return *r,
    };
    let decisao = match f.decisao.as_str() {
        "aprovar" => ApprovalDecision::AllowOnce,
        "negar" => ApprovalDecision::Refuse,
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };
    let motivo = (decisao == ApprovalDecision::Refuse).then(|| "negado pelo link".to_string());
    // Quem tem o link só aprova: passo que exige dono ou admin do tenant (F21) não sai por link.
    let quem = crate::identidade::Identidade {
        tenant: c.tenant.clone(),
        dono: c.dono.clone(),
        papeis: vec![crate::identidade::Papel::Aprovador],
    };
    let (status, titulo, texto) = match aplicar_decisao(
        &st,
        &quem,
        &c.aprovacao,
        decisao,
        motivo,
        Some(&c.dono),
        None,
    )
    .await
    {
        Ok(_) if decisao == ApprovalDecision::Refuse => {
            (StatusCode::OK, "Negado", "Pronto: a ação foi negada.")
        }
        Ok(_) => (StatusCode::OK, "Aprovado", "Pronto: a ação foi aprovada."),
        Err(StatusCode::CONFLICT) => (
            StatusCode::CONFLICT,
            "Já decidida",
            "Esta aprovação já tinha sido decidida; o link não vale de novo.",
        ),
        Err(StatusCode::GONE) => (StatusCode::GONE, "Vencida", "Esta aprovação já venceu."),
        Err(s) => (s, "Erro", "Não consegui registrar a decisão."),
    };
    let mut r = (
        status,
        [("cache-control", "no-store")],
        axum::response::Html(l::pagina(titulo, &format!("<p>{}</p>", l::html(texto)))),
    )
        .into_response();
    // A auditoria (que roda fora deste handler) registra quem o link diz.
    r.extensions_mut().insert(Identidade {
        tenant: c.tenant,
        dono: c.dono,
        papeis: Vec::new(),
    });
    r
}

/// Por quanto tempo a decisão vale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Lembrar {
    /// Só este pedido.
    #[default]
    Nunca,
    /// Até o fim desta execução.
    Execucao,
    /// Para este bot, esta ferramenta e esta categoria.
    Bot,
    /// Sempre. Até as regras com escopo do 15.5, vale como `bot`.
    Sempre,
}

#[derive(Debug, Deserialize)]
struct CorpoDecidir {
    /// `aprovar` ou `negar`.
    decisao: String,
    #[serde(default)]
    motivo: Option<String>,
    #[serde(default)]
    lembrar: Lembrar,
    /// Preenchido pelo gateway com o `sub` do token (o corpo não decide quem é).
    #[serde(default)]
    decidido_por: Option<String>,
    /// Com `lembrar: bot|sempre`: por quantos dias a regra vale (padrão: até revogar).
    #[serde(default)]
    validade_dias: Option<u32>,
    /// Com `lembrar: bot|sempre`: pares que os argumentos precisam ter, por exemplo
    /// `{"repo": "zylos-next"}` ("neste repositório").
    #[serde(default)]
    alvo: Option<serde_json::Value>,
    /// Num cartão de projeto (F31 31.5): a opção escolhida ao aprovar (padrão: a
    /// recomendada). Negar retira o cartão.
    #[serde(default)]
    opcao: Option<usize>,
    /// Assinatura local para decisões de alta consequência (F39.48).
    #[serde(default)]
    assinada: Option<zylos_approval::assinatura_local::DecisaoAssinada>,
}

/// Lê o corpo de decisão: a decisão e, com `lembrar: bot|sempre`, a regra a criar.
/// `bot_do_pedido` é o bot do pedido (a regra com `lembrar: bot` vale só para ele).
fn decisao_do_corpo(
    c: &CorpoDecidir,
    bot_do_pedido: &str,
) -> Result<(ApprovalDecision, Option<zylos_approval::regras::NovaRegra>), axum::http::StatusCode> {
    let decision = match (c.decisao.as_str(), c.lembrar) {
        ("negar", _) => ApprovalDecision::Refuse,
        ("aprovar", Lembrar::Nunca) => ApprovalDecision::AllowOnce,
        ("aprovar", Lembrar::Execucao) => ApprovalDecision::AllowSession,
        ("aprovar", Lembrar::Bot | Lembrar::Sempre) => ApprovalDecision::AllowAlways,
        _ => return Err(axum::http::StatusCode::BAD_REQUEST),
    };
    if c.alvo.as_ref().is_some_and(|a| !a.is_object()) {
        return Err(axum::http::StatusCode::BAD_REQUEST);
    }
    let regra = (decision == ApprovalDecision::AllowAlways).then(|| {
        zylos_approval::regras::NovaRegra {
            // "sempre": qualquer bot pode usar esta ferramenta sem perguntar.
            bot_id: (c.lembrar != Lembrar::Sempre).then(|| bot_do_pedido.to_string()),
            alvo: c.alvo.clone(),
            validade_dias: c.validade_dias,
            criado_por: c.decidido_por.clone(),
            ..Default::default()
        }
    });
    Ok((decision, regra))
}

/// Risco alto (pagamento, deploy, assinatura) nunca vira regra "sempre permitir": sempre
/// pergunta (decisão D1). Antes só o cockpit escondia o botão; agora o gateway recusa (422).
fn regra_proibida(categoria: &str, regra: &Option<zylos_approval::regras::NovaRegra>) -> bool {
    regra.is_some() && !zylos_contrato::aprovacoes::Risco::da_categoria(categoria).permite_regra()
}

/// `POST /aprovacoes/:id/decidir {decisao, motivo, lembrar}` — a rota única de decisão.
async fn decidir_aprovacao(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(c): Json<CorpoDecidir>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }

    let pedido = match state.store.get(&id).await {
        Ok(p) => p,
        Err(zylos_approval::ApprovalError::NotFound(_)) => {
            return axum::http::StatusCode::NOT_FOUND.into_response()
        }
        Err(_) => return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let (decision, mut regra) = match decisao_do_corpo(&c, &pedido.bot_id) {
        Ok(d) => d,
        Err(st) => return st.into_response(),
    };
    if regra_proibida(&pedido.action_category, &regra) {
        return axum::http::StatusCode::UNPROCESSABLE_ENTITY.into_response();
    }
    if crate::caixa_aprovacoes::cartao_do_pedido(&pedido).is_some() {
        // Cartão não vira regra "sempre permitir", e a opção precisa existir.
        regra = None;
        let n = serde_json::from_str::<serde_json::Value>(&pedido.arguments_json)
            .ok()
            .and_then(|v| v["opcoes"].as_array().map(Vec::len))
            .unwrap_or(0);
        if c.opcao.is_some_and(|o| o >= n) {
            return axum::http::StatusCode::UNPROCESSABLE_ENTITY.into_response();
        }
    } else if c.opcao.is_some() {
        return axum::http::StatusCode::BAD_REQUEST.into_response();
    }
    match aplicar_decisao_com(
        &state,
        &identidade,
        &id,
        decision,
        c.motivo,
        c.decidido_por.as_deref(),
        regra,
        c.opcao,
        c.assinada.as_ref(),
    )
    .await
    {
        Ok(_) => match state.store.get(&id).await {
            Ok(p) => Json(p).into_response(),
            Err(_) => axum::http::StatusCode::NO_CONTENT.into_response(),
        },
        Err(r) => r.into_response(),
    }
}

/// `GET /aprovacoes/grupos` — pendentes agrupados por hash de equivalência (F15.7).
async fn listar_grupos(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    match state.store.grupos_pendentes().await {
        Ok(g) => Json(serde_json::json!({ "grupos": g })).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "failed to group approvals");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// `POST /aprovacoes/grupos/:hash/decidir` — decide de uma vez todos os pendentes
/// iguais ("aprovar os 5"), com o mesmo corpo da rota de um pedido. Cada pedido
/// recebe a decisão, o evento e o aviso à execução, como se fosse decidido sozinho.
async fn decidir_grupo(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Path(hash): axum::extract::Path<String>,
    Json(c): Json<CorpoDecidir>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }

    let pendentes = match state.store.pendentes_equivalentes(&hash).await {
        Ok(p) if p.is_empty() => return axum::http::StatusCode::NOT_FOUND.into_response(),
        Ok(p) => p,
        Err(_) => return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let (decision, regra) = match decisao_do_corpo(&c, &pendentes[0].bot_id) {
        Ok(d) => d,
        Err(st) => return st.into_response(),
    };
    if pendentes
        .iter()
        .any(|p| regra_proibida(&p.action_category, &regra))
    {
        return axum::http::StatusCode::UNPROCESSABLE_ENTITY.into_response();
    }
    let (mut decididos, mut falhas) = (Vec::new(), Vec::new());
    for p in pendentes {
        match aplicar_decisao(
            &state,
            &identidade,
            &p.id,
            decision,
            c.motivo.clone(),
            c.decidido_por.as_deref(),
            regra.clone(),
        )
        .await
        {
            Ok(_) => decididos.push(p.id),
            // Outro canal decidiu este no meio do caminho: não é erro do lote.
            Err(_) => falhas.push(p.id),
        }
    }
    Json(serde_json::json!({
        "hash_equivalencia": hash,
        "status": status_da_decisao(decision),
        "decididos": decididos,
        "falhas": falhas,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct FiltroRegras {
    /// `true` inclui revogadas e vencidas.
    #[serde(default)]
    historico: bool,
}

/// `GET /aprovacoes/regras` — regras ativas (ou todo o histórico com `historico=true`).
async fn listar_regras(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Query(f): axum::extract::Query<FiltroRegras>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);

    let r = if f.historico {
        state.store.historico_de_regras().await
    } else {
        state.store.list_all_rules().await
    };
    match r {
        Ok(regras) => Json(serde_json::json!({ "regras": regras })).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "failed to list approval rules");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct CorpoRevogar {
    /// Preenchido pelo gateway com o `sub` do token.
    #[serde(default)]
    revogada_por: Option<String>,
}

/// `POST /aprovacoes/regras/:id/revogar` — a regra para de aprovar e fica no histórico.
async fn revogar_regra(
    State(state): State<ApprovalsState>,
    identidade: Identidade,
    axum::extract::Path(id): axum::extract::Path<String>,
    corpo: Option<Json<CorpoRevogar>>,
) -> axum::response::Response {
    let state = state.do_tenant(&identidade.tenant);
    if !identidade.pode_aprovar() {
        return sem_permissao();
    }

    let quem = corpo.and_then(|Json(c)| c.revogada_por);
    match state.store.revogar_regra(&id, quem.as_deref()).await {
        Ok(()) => axum::http::StatusCode::NO_CONTENT.into_response(),
        Err(zylos_approval::ApprovalError::NotFound(_)) => {
            axum::http::StatusCode::NOT_FOUND.into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "failed to revoke approval rule");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub fn create_approvals_router(state: ApprovalsState) -> Router {
    Router::new()
        // Rotas únicas (F15.4).
        .route("/aprovacoes", get(listar_aprovacoes))
        .route("/aprovacoes/grupos", get(listar_grupos))
        .route("/aprovacoes/grupos/:hash/decidir", post(decidir_grupo))
        .route("/aprovacoes/regras", get(listar_regras))
        .route("/aprovacoes/tratadas", get(listar_tratadas))
        .route("/aprovacoes/regras/:id/revogar", post(revogar_regra))
        .route("/aprovacoes/:id", get(obter_aprovacao))
        .route("/aprovacoes/:id/decidir", post(decidir_aprovacao))
        .route("/aprovacoes/:id/link", post(criar_link))
        .route("/aprovacoes/link/:token", get(ver_link).post(decidir_link))
        // Antigas: funcionam por uma versão e mandam `Deprecation`.
        .route("/approvals", get(list_approvals).post(create_approval))
        .route("/approvals/resolve", post(resolve_approval))
        .route("/approval/resolve", post(resolve_agui))
        .route("/approvals/rules", get(list_rules))
        .route("/approvals/handled", get(list_handled))
        .route("/approvals/rules/revoke", post(revoke_rule))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O roteador com a identidade do modo local, como o `exigir_auth` faria.
    fn create_approvals_router(state: ApprovalsState) -> Router {
        super::create_approvals_router(state)
            .layer(axum::middleware::from_fn(crate::identidade::modo_local))
    }
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;
    use zylos_approval::{ApprovalStore, CreateApprovalRequest};

    async fn setup() -> (ApprovalsState, ApprovalStore) {
        let store = ApprovalStore::connect("sqlite::memory:").await.unwrap();
        store.run_migrations().await.unwrap();
        (ApprovalsState::new(Arc::new(store.clone())), store)
    }

    /// F15 15.8: o link assinado mostra sem decidir, decide uma vez só e recusa adulteração.
    #[tokio::test]
    async fn link_assinado_decide_uma_vez() {
        std::env::set_var(
            "ZYLOS_LINKS_SEGREDO",
            "segredo-dos-links-de-teste-123456789",
        );
        let (state, store) = setup().await;
        let id = store
            .create(CreateApprovalRequest {
                bot_id: "b".into(),
                tool_name: "enviar_email".into(),
                action_category: "send_message".into(),
                summary: "Mandar <b>relatório</b>".into(),
                arguments_json: "{}".into(),
                expires_in_seconds: Some(300),
                ..Default::default()
            })
            .await
            .unwrap();
        let app = create_approvals_router(state);
        let corpo = |r: axum::response::Response| async move {
            let s = r.status();
            let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
            (s, String::from_utf8_lossy(&b).to_string())
        };
        let r = app
            .clone()
            .oneshot(
                Request::post(format!("/aprovacoes/{id}/link"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (s, b) = corpo(r).await;
        assert_eq!(s, StatusCode::CREATED, "{b}");
        let v: serde_json::Value = serde_json::from_str(&b).unwrap();
        let caminho = v["caminho"]
            .as_str()
            .unwrap()
            .strip_prefix("/api/v1")
            .unwrap()
            .to_string();
        assert_eq!(v["decide_como"], "local:dono");

        // Abrir não decide (leitores de e-mail abrem links sozinhos) e o HTML vem escapado.
        let (s, b) = corpo(
            app.clone()
                .oneshot(Request::get(&caminho).body(Body::empty()).unwrap())
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert!(
            b.contains("value=\"aprovar\"") && b.contains("&lt;b&gt;relatório"),
            "{b}"
        );
        assert_eq!(store.get(&id).await.unwrap().status, "pending");

        let postar = |c: String| {
            Request::post(c)
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("decisao=aprovar"))
                .unwrap()
        };
        // Adulterado: não vale.
        let ruim = format!("{caminho}x");
        let (s, _) = corpo(app.clone().oneshot(postar(ruim)).await.unwrap()).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        let (s, b) = corpo(app.clone().oneshot(postar(caminho.clone())).await.unwrap()).await;
        assert_eq!(s, StatusCode::OK, "{b}");
        let p = store.get(&id).await.unwrap();
        assert_ne!(p.status, "pending");
        assert_eq!(p.decidido_por.as_deref(), Some("local:dono"));
        // Uma vez só.
        let (s, _) = corpo(app.clone().oneshot(postar(caminho.clone())).await.unwrap()).await;
        assert_eq!(s, StatusCode::CONFLICT);
        // E não se cria link de aprovação já decidida.
        let r = app
            .oneshot(
                Request::post(format!("/aprovacoes/{id}/link"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn list_approvals_empty() {
        let (state, _) = setup().await;
        let app = create_approvals_router(state);

        let response = app
            .oneshot(Request::get("/approvals").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn list_approvals_with_pending() {
        let (state, store) = setup().await;

        let req = CreateApprovalRequest {
            bot_id: "test-bot".to_string(),
            tool_name: "send_email".to_string(),
            action_category: "send_message".to_string(),
            summary: "Send email to user@example.com".to_string(),
            arguments_json: r#"{"to":"user@example.com"}"#.to_string(),
            expires_in_seconds: Some(300),
            ..Default::default()
        };

        store.create(req).await.unwrap();

        let app = create_approvals_router(state);

        let response = app
            .oneshot(Request::get("/approvals").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn resolve_approval_success() {
        let (state, store) = setup().await;

        let req = CreateApprovalRequest {
            bot_id: "test-bot".to_string(),
            tool_name: "send_email".to_string(),
            action_category: "send_message".to_string(),
            summary: "Send email".to_string(),
            arguments_json: "{}".to_string(),
            expires_in_seconds: Some(300),
            ..Default::default()
        };

        let id = store.create(req).await.unwrap();

        let app = create_approvals_router(state);

        let body = serde_json::json!({
            "approval_id": id,
            "decision": "allow_once"
        });

        let response = app
            .oneshot(
                Request::post("/approvals/resolve")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    async fn resolve_with(decision: &str) -> StatusCode {
        let (state, store) = setup().await;
        let id = store
            .create(CreateApprovalRequest {
                bot_id: "test-bot".to_string(),
                tool_name: "send_email".to_string(),
                action_category: "send_message".to_string(),
                summary: "Send email".to_string(),
                arguments_json: "{}".to_string(),
                expires_in_seconds: Some(300),
                ..Default::default()
            })
            .await
            .unwrap();
        let body = serde_json::json!({ "approval_id": id, "decision": decision });
        create_approvals_router(state)
            .oneshot(
                Request::post("/approvals/resolve")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn resolve_approval_refuse_and_invalid_decision() {
        assert_eq!(resolve_with("refuse").await, StatusCode::OK);
        assert_eq!(resolve_with("talvez").await, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn regra_sempre_permitir_aparece_na_lista_e_pode_ser_revogada() {
        let (state, _bus) = setup_with_bus().await;
        let id = state
            .store
            .create(CreateApprovalRequest {
                bot_id: "chief".into(),
                tool_name: "send_email".into(),
                action_category: "send_message".into(),
                summary: "Enviar resumo".into(),
                arguments_json: "{}".into(),
                expires_in_seconds: Some(300),
                ..Default::default()
            })
            .await
            .unwrap();
        let body = serde_json::json!({ "approval_id": id, "decision": "allow_always" });
        assert_eq!(
            post_json(state.clone(), "/approvals/resolve", body).await,
            StatusCode::OK
        );

        let regras = state.store.list_all_rules().await.unwrap();
        assert_eq!(regras.len(), 1);
        assert_eq!(regras[0].decision, "allow_always");

        let revogar = serde_json::json!({ "rule_id": regras[0].id });
        assert_eq!(
            post_json(state.clone(), "/approvals/rules/revoke", revogar.clone()).await,
            StatusCode::NO_CONTENT
        );
        assert!(state.store.list_all_rules().await.unwrap().is_empty());
        assert_eq!(
            post_json(state, "/approvals/rules/revoke", revogar).await,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn regra_resolve_pedido_novo_sem_perguntar_e_aparece_em_handled() {
        let (state, bus) = setup_with_bus().await;
        // 1) cria e aprova "sempre" um pedido, gerando a regra
        let first = state
            .store
            .create(CreateApprovalRequest {
                bot_id: "chief".into(),
                tool_name: "send_email".into(),
                action_category: "send_message".into(),
                summary: "Enviar resumo".into(),
                arguments_json: "{}".into(),
                expires_in_seconds: Some(300),
                ..Default::default()
            })
            .await
            .unwrap();
        let body = serde_json::json!({ "approval_id": first, "decision": "allow_always" });
        assert_eq!(
            post_json(state.clone(), "/approvals/resolve", body).await,
            StatusCode::OK
        );

        // 2) pedido igual: nasce resolvido pela regra e publica o aviso
        let mut rx = bus.subscribe_legacy();
        let novo = serde_json::json!({
            "bot_id": "chief", "tool_name": "send_email", "action_category": "send_message",
            "summary": "Enviar resumo de novo", "expires_in_seconds": 300,
        });
        assert_eq!(
            post_json(state.clone(), "/approvals", novo).await,
            StatusCode::CREATED
        );
        assert!(state.store.list_pending().await.unwrap().is_empty());
        match next_envelope(&mut rx).await.payload {
            ZylosEvent::Custom(c) => {
                assert_eq!(c.name, "ApprovalAutoResolved");
                assert_eq!(c.payload["bot_id"], "chief");
            }
            outro => panic!("esperava ApprovalAutoResolved, veio {outro:?}"),
        }

        // 3) listado em /approvals/handled com a regra para revogar
        let handled = state.store.list_auto_resolved(10).await.unwrap();
        assert_eq!(handled.len(), 1);
        assert_eq!(handled[0].summary, "Enviar resumo de novo");
        let rule_id = state.store.list_all_rules().await.unwrap()[0].id.clone();
        assert!(handled[0]
            .receipt_json
            .as_deref()
            .unwrap()
            .contains(&rule_id));

        // 4) sem a regra, volta a perguntar
        state.store.delete_rule(&rule_id).await.unwrap();
        let outro = serde_json::json!({
            "bot_id": "chief", "tool_name": "send_email", "action_category": "send_message",
            "summary": "Depois de revogar", "expires_in_seconds": 300,
        });
        assert_eq!(
            post_json(state.clone(), "/approvals", outro).await,
            StatusCode::CREATED
        );
        assert_eq!(state.store.list_pending().await.unwrap().len(), 1);
    }

    // --- criação + eventos SSE ------------------------------------------------

    use futures_util::StreamExt;

    async fn setup_with_bus() -> (ApprovalsState, EventBus) {
        let store = ApprovalStore::connect("sqlite::memory:").await.unwrap();
        store.run_migrations().await.unwrap();
        let bus = EventBus::new(32, None);
        (
            ApprovalsState::new(Arc::new(store)).with_event_bus(bus.clone()),
            bus,
        )
    }

    async fn post_json(state: ApprovalsState, path: &str, body: serde_json::Value) -> StatusCode {
        create_approvals_router(state)
            .oneshot(
                Request::post(path)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
    }

    fn new_body(expires: Option<u64>) -> serde_json::Value {
        serde_json::json!({
            "bot_id": "backend",
            "tool_name": "deploy",
            "action_category": "deploy",
            "summary": "Publicar gateway 2.1.0",
            "expires_in_seconds": expires,
        })
    }

    async fn next_envelope<S, E: std::fmt::Debug>(
        rx: &mut S,
    ) -> zylos_live_comm::event_types::EventEnvelope
    where
        S: futures_util::Stream<Item = Result<zylos_live_comm::event_types::EventEnvelope, E>>
            + Unpin,
    {
        tokio::time::timeout(std::time::Duration::from_secs(5), rx.next())
            .await
            .expect("evento em até 5s")
            .expect("stream aberto")
            .expect("sem lag")
    }

    #[tokio::test]
    async fn criar_aprovacao_publica_approval_requested_e_aparece_na_lista() {
        let (state, bus) = setup_with_bus().await;
        let mut rx = bus.subscribe_legacy();

        assert_eq!(
            post_json(state.clone(), "/approvals", new_body(Some(300))).await,
            StatusCode::CREATED
        );

        match next_envelope(&mut rx).await.payload {
            ZylosEvent::ApprovalRequested(r) => {
                assert_eq!(r.action_description, "Publicar gateway 2.1.0");
                assert_eq!(r.requester_id, "backend");
                assert!(r.expires_at.is_some());
            }
            outro => panic!("esperava ApprovalRequested, veio {outro:?}"),
        }
        assert_eq!(state.store.list_pending().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn criar_rejeita_categoria_invalida_e_resumo_vazio() {
        let (state, _) = setup_with_bus().await;
        let mut ruim = new_body(None);
        ruim["action_category"] = "inexistente".into();
        assert_eq!(
            post_json(state.clone(), "/approvals", ruim).await,
            StatusCode::BAD_REQUEST
        );
        let mut vazio = new_body(None);
        vazio["summary"] = "  ".into();
        assert_eq!(
            post_json(state, "/approvals", vazio).await,
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn resolver_publica_approval_resolved() {
        let (state, bus) = setup_with_bus().await;
        let id = state
            .store
            .create(CreateApprovalRequest {
                bot_id: "backend".into(),
                tool_name: "deploy".into(),
                action_category: "deploy".into(),
                summary: "Publicar".into(),
                arguments_json: "{}".into(),
                expires_in_seconds: Some(300),
                ..Default::default()
            })
            .await
            .unwrap();
        let mut rx = bus.subscribe_legacy();
        let body = serde_json::json!({ "approval_id": id, "decision": "allow_once" });
        assert_eq!(
            post_json(state, "/approvals/resolve", body).await,
            StatusCode::OK
        );
        match next_envelope(&mut rx).await.payload {
            ZylosEvent::Custom(c) => {
                assert_eq!(c.name, "ApprovalResolved");
                assert_eq!(c.payload["status"], "approved");
            }
            outro => panic!("esperava ApprovalResolved, veio {outro:?}"),
        }
    }

    #[tokio::test]
    async fn aprovacao_sem_decisao_publica_approval_timeout() {
        let (state, bus) = setup_with_bus().await;
        state.iniciar_vigia(std::time::Duration::from_millis(100));
        let mut rx = bus.subscribe_legacy();
        assert_eq!(
            post_json(state, "/approvals", new_body(Some(1))).await,
            StatusCode::CREATED
        );
        // ApprovalRequested; na metade do prazo, ApprovalReminder; no fim,
        // ApprovalTimeout e ApprovalResolved "expired".
        let _requested = next_envelope(&mut rx).await;
        let mut nomes = Vec::new();
        while nomes.len() < 3 {
            match next_envelope(&mut rx).await.payload {
                ZylosEvent::Custom(c) => {
                    if c.name != "ApprovalResolved" {
                        assert_eq!(c.payload["summary"], "Publicar gateway 2.1.0");
                    } else {
                        assert_eq!(c.payload["status"], "expired");
                        assert_eq!(c.payload["motivo"], "negado por tempo");
                    }
                    nomes.push(c.name);
                }
                outro => panic!("esperava evento customizado, veio {outro:?}"),
            }
        }
        assert_eq!(
            nomes,
            ["ApprovalReminder", "ApprovalTimeout", "ApprovalResolved"]
        );
    }

    /// 226: o `/events` é de quem administra a instalação, que não vê os pedidos de outro tenant.
    #[tokio::test]
    async fn pedido_de_outro_tenant_vence_sem_avisar() {
        let (state, bus) = setup_with_bus().await;
        let mut rx = bus.subscribe_legacy();
        let mut ids = Vec::new();
        for tenant in ["acme", "local"] {
            let pedido = CreateApprovalRequest {
                bot_id: "b".into(),
                tool_name: "deploy".into(),
                action_category: "deploy".into(),
                summary: "Publicar".into(),
                arguments_json: "{}".into(),
                expires_in_seconds: Some(0),
                tenant: Some(tenant.into()),
                ..Default::default()
            };
            ids.push(state.store.create(pedido).await.unwrap());
        }
        state.vigiar_uma_vez().await;
        for id in &ids {
            assert_eq!(state.store.get(id).await.unwrap().status, "expired");
        }
        for nome in ["ApprovalReminder", "ApprovalTimeout", "ApprovalResolved"] {
            match next_envelope(&mut rx).await.payload {
                ZylosEvent::Custom(c) => {
                    assert_eq!(c.name, nome);
                    assert_eq!(c.payload["approval_id"], ids[1].as_str());
                }
                outro => panic!("{outro:?}"),
            }
        }
        let mais = tokio::time::timeout(std::time::Duration::from_millis(50), rx.next()).await;
        assert!(mais.is_err(), "{mais:?}");
    }

    async fn pedir_json(
        app: &Router,
        metodo: &str,
        uri: &str,
        corpo: Option<serde_json::Value>,
    ) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
        let b = Request::builder().method(metodo).uri(uri);
        let req = match corpo {
            Some(c) => b
                .header("content-type", "application/json")
                .body(Body::from(c.to_string()))
                .unwrap(),
            None => b.body(Body::empty()).unwrap(),
        };
        let r = app.clone().oneshot(req).await.unwrap();
        let (st, h) = (r.status(), r.headers().clone());
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let v = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (st, h, v)
    }

    #[tokio::test]
    async fn aprovar_os_iguais_de_uma_vez() {
        let (state, bus) = setup_with_bus().await;
        let store = state.store.clone();
        let app = create_approvals_router(state);
        let mut iguais = Vec::new();
        for _ in 0..3 {
            iguais.push(pedido_novo(&store, "b1").await);
        }
        let outro = pedido_novo(&store, "b2").await;
        let mut rx = bus.subscribe_legacy();

        let (st, _, v) = pedir_json(&app, "GET", "/aprovacoes/grupos", None).await;
        assert_eq!(st, StatusCode::OK);
        let grupos = v["grupos"].as_array().unwrap();
        assert_eq!(grupos.len(), 2);
        assert_eq!(grupos[0]["ids"].as_array().unwrap().len(), 3);
        let hash = grupos[0]["hash_equivalencia"].as_str().unwrap().to_string();

        let (st, _, v) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/grupos/{hash}/decidir"),
            Some(serde_json::json!({"decisao": "aprovar", "decidido_por": "ana"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["status"], "approved");
        assert_eq!(v["decididos"].as_array().unwrap().len(), 3);
        assert!(v["falhas"].as_array().unwrap().is_empty());
        // Um evento de decisão por pedido, como se cada um fosse decidido sozinho.
        for id in &iguais {
            match next_envelope(&mut rx).await.payload {
                ZylosEvent::Custom(c) => {
                    assert_eq!(c.payload["approval_id"], id.as_str());
                    assert_eq!(c.payload["decidido_por"], "ana");
                }
                outro => panic!("esperava ApprovalResolved, veio {outro:?}"),
            }
        }
        let pend = store.list_pending().await.unwrap();
        assert_eq!(pend.len(), 1);
        assert_eq!(pend[0].id, outro);

        // Grupo já decidido (ou que nunca existiu): 404. Corpo inválido: 400.
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/grupos/{hash}/decidir"),
            Some(serde_json::json!({"decisao": "aprovar"})),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let h2 = store.get(&outro).await.unwrap().hash_equivalencia.unwrap();
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/grupos/{h2}/decidir"),
            Some(serde_json::json!({"decisao": "talvez"})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn decidir_pedido_do_sentinela_executa_a_remediacao() {
        let store = Arc::new(ApprovalStore::connect("sqlite::memory:").await.unwrap());
        store.run_migrations().await.unwrap();
        let rt = crate::sentinel_runtime::para_testes_com_caixa(store.clone());
        rt.tick(1_000_000);
        let rem = rt.remediations_view().proposals[0].id.clone();
        let pedido = crate::sentinel_runtime::tests::pedido_na_caixa(&rt, &rem).await;
        let app = create_approvals_router(ApprovalsState::new(store).with_sentinela(rt.clone()));
        let (st, _, v) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{pedido}/decidir"),
            Some(serde_json::json!({"decisao": "aprovar", "decidido_por": "ana"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["status"], "approved");
        let r = &rt.remediations_view().proposals[0];
        assert_eq!(
            r.status,
            zylos_sentinel::remediation::RemediationStatus::Executed
        );
        assert_eq!(r.decided_by.as_deref(), Some("ana"));
    }

    async fn pedido_novo(store: &ApprovalStore, bot: &str) -> String {
        store
            .create(CreateApprovalRequest {
                bot_id: bot.into(),
                tool_name: "github.abrir_pr".into(),
                action_category: "send_message".into(),
                summary: "Abrir PR".into(),
                arguments_json: "{\"repo\":\"z\"}".into(),
                motivos: vec![zylos_approval::MotivoAprovacao::Risco { nivel: 3 }],
                ..Default::default()
            })
            .await
            .unwrap()
    }

    /// O roteador visto por uma pessoa de um tenant (sem passar pelo login).
    fn como(state: &ApprovalsState, tenant: &str, sub: &str, papel: &str) -> Router {
        let i = Identidade {
            tenant: tenant.into(),
            dono: format!("{tenant}:{sub}"),
            papeis: vec![crate::identidade::Papel::do_texto(papel).unwrap()],
        };
        super::create_approvals_router(state.clone()).layer(axum::middleware::from_fn(
            move |mut req: axum::extract::Request, next: axum::middleware::Next| {
                let i = i.clone();
                async move {
                    req.extensions_mut().insert(i);
                    next.run(req).await
                }
            },
        ))
    }

    /// F21 (auditoria v2, N1): o `humano` que guarda uma revogação no cofre só é decidido
    /// por dono ou admin; o operador que escreveu o fluxo não aprova o próprio pedido.
    #[tokio::test]
    async fn humano_que_guarda_o_cofre_pede_papel_amplo() {
        let (state, store) = setup().await;
        let acme = store.do_tenant("acme");
        let pedido = |exige: bool| {
            let acme = acme.clone();
            async move {
                acme.create(CreateApprovalRequest {
                    bot_id: "fluxo:revoga".into(),
                    tool_name: "fluxo.humano".into(),
                    action_category: "send_message".into(),
                    summary: "Revogar?".into(),
                    arguments_json: serde_json::json!({
                        crate::orchestrate_api::EXIGE_PAPEL_AMPLO: exige
                    })
                    .to_string(),
                    tenant: Some("acme".into()),
                    ..Default::default()
                })
                .await
                .unwrap()
            }
        };
        let guarda = pedido(true).await;
        let comum = pedido(false).await;
        let ana = como(&state, "acme", "ana", "operador");
        let dona = como(&state, "acme", "dona", "admin");
        let aprovar = serde_json::json!({"decisao": "aprovar"});
        let (st, _, _) = pedir_json(
            &ana,
            "POST",
            &format!("/aprovacoes/{guarda}/decidir"),
            Some(aprovar.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(acme.get(&guarda).await.unwrap().status, "pending");
        let (st, _, _) = pedir_json(
            &ana,
            "POST",
            &format!("/aprovacoes/{comum}/decidir"),
            Some(aprovar.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "o humano comum o operador decide");
        let (st, _, _) = pedir_json(
            &dona,
            "POST",
            &format!("/aprovacoes/{guarda}/decidir"),
            Some(aprovar),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
    }

    #[tokio::test]
    async fn outro_tenant_nao_ve_nem_decide_aprovacoes() {
        let (state, store) = setup().await;
        let id = pedido_novo(&store.do_tenant("acme"), "b1").await;
        let ana = como(&state, "acme", "ana", "operador");
        let leitor = como(&state, "acme", "leo", "leitor");
        let ze = como(&state, "outra", "ze", "admin");

        let (_, _, v) = pedir_json(&ze, "GET", "/aprovacoes", None).await;
        assert_eq!(v["aprovacoes"], serde_json::json!([]), "{v}");
        let (_, _, v) = pedir_json(&ze, "GET", "/aprovacoes/grupos", None).await;
        assert_eq!(v["grupos"], serde_json::json!([]));
        let (st, _, _) = pedir_json(&ze, "GET", &format!("/aprovacoes/{id}"), None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let decidir = serde_json::json!({"decisao": "aprovar", "lembrar": "bot"});
        let (st, _, _) = pedir_json(
            &ze,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(decidir.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        // Mesmo tenant: o leitor vê mas não decide; a operadora decide e a regra fica no acme.
        let (_, _, v) = pedir_json(&leitor, "GET", "/aprovacoes", None).await;
        assert_eq!(v["aprovacoes"].as_array().unwrap().len(), 1);
        let (st, _, _) = pedir_json(
            &leitor,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(decidir.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        let (st, _, v) = pedir_json(
            &ana,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(decidir),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{v}");
        let (_, _, v) = pedir_json(&ze, "GET", "/aprovacoes/regras", None).await;
        assert_eq!(v["regras"], serde_json::json!([]), "{v}");
        let (_, _, v) = pedir_json(&ana, "GET", "/aprovacoes/regras", None).await;
        assert_eq!(v["regras"].as_array().unwrap().len(), 1, "{v}");

        // A regra do acme não aprova sozinha o mesmo pedido em outro tenant.
        let (st, _, v) = pedir_json(
            &ze,
            "POST",
            "/approvals",
            Some(serde_json::json!({
                "bot_id": "b1", "tool_name": "github.abrir_pr",
                "action_category": "send_message", "summary": "Abrir PR",
                "arguments_json": "{\"repo\":\"z\"}"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(v["status"], "pending", "{v}");
    }

    #[tokio::test]
    async fn risco_alto_nao_vira_regra_e_tratadas_tem_rota_unica() {
        let (state, _store) = setup().await;
        let app = create_approvals_router(state);
        let (st, _, v) = pedir_json(
            &app,
            "POST",
            "/approvals",
            Some(serde_json::json!({
                "bot_id": "b1", "tool_name": "pagar",
                "action_category": "payment", "summary": "Pagar",
                "arguments_json": "{}"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
        let id = v["id"].as_str().unwrap().to_string();
        let decidir = format!("/aprovacoes/{id}/decidir");
        for lembrar in ["bot", "sempre"] {
            let corpo = serde_json::json!({"decisao": "aprovar", "lembrar": lembrar});
            let (st, _, _) = pedir_json(&app, "POST", &decidir, Some(corpo)).await;
            assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{lembrar}");
        }
        // Aprovar só desta vez continua valendo.
        let corpo = serde_json::json!({"decisao": "aprovar", "lembrar": "nunca"});
        let (st, _, _) = pedir_json(&app, "POST", &decidir, Some(corpo)).await;
        assert_eq!(st, StatusCode::OK);

        let (st, h, v) = pedir_json(&app, "GET", "/aprovacoes/tratadas", None).await;
        assert_eq!(st, StatusCode::OK);
        assert!(h.get("deprecation").is_none());
        assert!(v["items"].is_array(), "{v}");
        let (_, h, _) = pedir_json(&app, "GET", "/approvals/handled", None).await;
        assert!(h.get("deprecation").is_some());
    }

    #[tokio::test]
    async fn rota_unica_lista_mostra_e_decide() {
        let (state, store) = setup().await;
        let id = pedido_novo(&store, "bot-a").await;
        let app = create_approvals_router(state);

        let (st, _, v) = pedir_json(&app, "GET", "/aprovacoes?estado=pendente", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["aprovacoes"][0]["id"], id);
        assert_eq!(v["aprovacoes"][0]["por_que"][0], "manda algo para fora");
        assert_eq!(
            v["aprovacoes"][0]["hash_equivalencia"]
                .as_str()
                .unwrap()
                .len(),
            64
        );

        let (st, _, v) = pedir_json(&app, "GET", &format!("/aprovacoes/{id}"), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["bot_id"], "bot-a");
        assert_eq!(v["por_que"][0], "manda algo para fora");
        let (st, _, _) = pedir_json(&app, "GET", "/aprovacoes/nao-existe", None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        let corpo =
            serde_json::json!({"decisao": "aprovar", "lembrar": "bot", "decidido_por": "ana"});
        let (st, h, v) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(corpo.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(h.get("deprecation").is_none());
        assert_eq!(v["status"], "approved");
        assert_eq!(v["decision"], "allow_always");
        assert_eq!(v["decidido_por"], "ana");
        // "lembrar: bot" criou a regra; decidir de novo é conflito.
        assert_eq!(store.list_all_rules().await.unwrap().len(), 1);
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(corpo),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);

        let (st, _, v) = pedir_json(&app, "GET", "/aprovacoes?estado=aprovada", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["aprovacoes"].as_array().unwrap().len(), 1);
        let (st, _, _) = pedir_json(&app, "GET", "/aprovacoes?estado=talvez", None).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn negar_guarda_motivo_e_decisao_invalida_e_400() {
        let (state, store) = setup().await;
        let id = pedido_novo(&store, "bot-b").await;
        let app = create_approvals_router(state);
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(serde_json::json!({"decisao": "talvez"})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        let (st, _, v) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(serde_json::json!({"decisao": "negar", "motivo": "repo errado"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["status"], "refused");
        assert_eq!(v["refuse_reason"], "repo errado");
    }

    #[tokio::test]
    async fn rotas_antigas_funcionam_e_avisam_que_sao_antigas() {
        let (state, store) = setup().await;
        let app = create_approvals_router(state);

        let id = pedido_novo(&store, "bot-c").await;
        let (st, h, _) = pedir_json(
            &app,
            "POST",
            "/approvals/resolve",
            Some(serde_json::json!({"approval_id": id, "decision": "allow_once"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(h["deprecation"], "true");
        assert!(h["link"]
            .to_str()
            .unwrap()
            .contains(&format!("/aprovacoes/{id}/decidir")));

        // A singular do AG-UI agora decide no store canônico (antes era um store em memória).
        let id2 = pedido_novo(&store, "bot-c").await;
        let (st, h, v) = pedir_json(
            &app,
            "POST",
            "/approval/resolve",
            Some(serde_json::json!({"approval_id": id2, "decision": "denied", "reason": "não"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(h["deprecation"], "true");
        assert_eq!(v["status"], "declined");
        assert_eq!(store.get(&id2).await.unwrap().status, "refused");
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            "/approval/resolve",
            Some(serde_json::json!({"approval_id": id2, "decision": "approved"})),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn lembrar_com_alvo_e_validade_cria_regra_que_aprova_so_o_alvo() {
        let (state, store) = setup().await;
        let id = pedido_novo(&store, "bot-r").await;
        let app = create_approvals_router(state);
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(serde_json::json!({
                "decisao": "aprovar", "lembrar": "bot", "alvo": {"repo": "z"},
                "validade_dias": 30, "decidido_por": "ana"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (_, _, v) = pedir_json(&app, "GET", "/aprovacoes/regras", None).await;
        let r = &v["regras"][0];
        assert_eq!(r["bot_id"], "bot-r");
        assert_eq!(r["created_by"], "ana");
        assert!(r["expira_em"].is_string());
        let rid = r["id"].as_str().unwrap().to_string();

        // Mesmo bot e ferramenta: aprova sozinho só quando o alvo bate.
        let criar = |args: serde_json::Value| {
            serde_json::json!({
                "bot_id": "bot-r", "tool_name": "github.abrir_pr",
                "action_category": "send_message", "summary": "PR",
                "arguments_json": args.to_string()
            })
        };
        let (_, _, v) = pedir_json(
            &app,
            "POST",
            "/approvals",
            Some(criar(serde_json::json!({"repo": "z"}))),
        )
        .await;
        assert_eq!(v["status"], "auto_approved");
        let (_, _, v) = pedir_json(
            &app,
            "POST",
            "/approvals",
            Some(criar(serde_json::json!({"repo": "outro"}))),
        )
        .await;
        assert_eq!(v["status"], "pending");

        // Revogar: para de aprovar e fica no histórico.
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/regras/{rid}/revogar"),
            Some(serde_json::json!({"revogada_por": "bia"})),
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        let (_, _, v) = pedir_json(
            &app,
            "POST",
            "/approvals",
            Some(criar(serde_json::json!({"repo": "z"}))),
        )
        .await;
        assert_eq!(v["status"], "pending");
        let (_, _, v) = pedir_json(&app, "GET", "/aprovacoes/regras", None).await;
        assert!(v["regras"].as_array().unwrap().is_empty());
        let (_, _, v) = pedir_json(&app, "GET", "/aprovacoes/regras?historico=true", None).await;
        assert_eq!(v["regras"][0]["revogada_por"], "bia");
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/regras/{rid}/revogar"),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn lembrar_sempre_vale_para_todos_os_bots_e_alvo_invalido_e_400() {
        let (state, store) = setup().await;
        let app = create_approvals_router(state);
        let id = pedido_novo(&store, "bot-s").await;
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(serde_json::json!({"decisao": "aprovar", "lembrar": "sempre", "alvo": "texto"})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        let (st, _, _) = pedir_json(
            &app,
            "POST",
            &format!("/aprovacoes/{id}/decidir"),
            Some(serde_json::json!({"decisao": "aprovar", "lembrar": "sempre"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(store
            .regra_que_cobre("outro-bot", "github.abrir_pr", "send_message", "{}")
            .await
            .unwrap()
            .is_some());
    }

    #[tokio::test]
    async fn rotas_antigas_de_regras_avisam_e_revogam_sem_apagar() {
        let (state, store) = setup().await;
        let app = create_approvals_router(state);
        let id = pedido_novo(&store, "bot-t").await;
        store
            .decide(&id, ApprovalDecision::AllowAlways, None)
            .await
            .unwrap();
        let (st, h, v) = pedir_json(&app, "GET", "/approvals/rules", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(h["deprecation"], "true");
        let rid = v["rules"][0]["id"].as_str().unwrap().to_string();
        let (st, h, _) = pedir_json(
            &app,
            "POST",
            "/approvals/rules/revoke",
            Some(serde_json::json!({"rule_id": rid, "revoked_by": "ana"})),
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        assert_eq!(h["deprecation"], "true");
        let h = store.historico_de_regras().await.unwrap();
        assert_eq!(h[0].revogada_por.as_deref(), Some("ana"));
    }

    /// F39.48: com a assinatura ligada, aprovar um envio exige decisão assinada por chave
    /// cadastrada, presa a este pedido e a estes argumentos, e cada assinatura vale uma vez.
    #[tokio::test]
    async fn aprovacao_de_alta_consequencia_exige_assinatura() {
        use zylos_approval::assinatura_local::ChaveLocal;
        let d = tempfile::tempdir().unwrap();
        let chave = ChaveLocal::abrir_ou_criar(&d.path().join("chave")).unwrap();
        let outra = ChaveLocal::abrir_ou_criar(&d.path().join("outra")).unwrap();
        let (state, store) = setup().await;
        let state = state.com_assinatura(vec![chave.publica_hex()]);
        let criar = || CreateApprovalRequest {
            bot_id: "b".into(),
            tool_name: "enviar_email".into(),
            action_category: "send_message".into(),
            summary: "envio".into(),
            arguments_json: r#"{"para":"x"}"#.into(),
            expires_in_seconds: Some(300),
            ..Default::default()
        };
        let id = store.create(criar()).await.unwrap();
        let app = create_approvals_router(state);
        let decidir = |id: &str, corpo: serde_json::Value| {
            Request::post(format!("/aprovacoes/{id}/decidir"))
                .header("content-type", "application/json")
                .body(Body::from(corpo.to_string()))
                .unwrap()
        };
        let hash = hash_argumentos(&store.get(&id).await.unwrap());

        // Sem assinatura: 428.
        let r = app
            .clone()
            .oneshot(decidir(&id, serde_json::json!({"decisao": "aprovar"})))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::PRECONDITION_REQUIRED);
        // Chave não cadastrada: 403.
        let a = outra.assinar(&id, "allow_once", &hash, chrono::Utc::now());
        let r = app
            .clone()
            .oneshot(decidir(
                &id,
                serde_json::json!({"decisao": "aprovar", "assinada": a}),
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        // Argumentos diferentes dos assinados: 403.
        let a = chave.assinar(&id, "allow_once", &"0".repeat(64), chrono::Utc::now());
        let r = app
            .clone()
            .oneshot(decidir(
                &id,
                serde_json::json!({"decisao": "aprovar", "assinada": a}),
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        // Decisão assinada diferente da pedida: 403.
        let a = chave.assinar(&id, "allow_always", &hash, chrono::Utc::now());
        let r = app
            .clone()
            .oneshot(decidir(
                &id,
                serde_json::json!({"decisao": "aprovar", "assinada": a}),
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        assert_eq!(store.get(&id).await.unwrap().status, "pending");
        // Certa: decide.
        let boa = chave.assinar(&id, "allow_once", &hash, chrono::Utc::now());
        let r = app
            .clone()
            .oneshot(decidir(
                &id,
                serde_json::json!({"decisao": "aprovar", "assinada": boa}),
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        assert_ne!(store.get(&id).await.unwrap().status, "pending");
        // A mesma assinatura em outro pedido não serve (outro id e nonce já usado).
        let id2 = store.create(criar()).await.unwrap();
        let r = app
            .clone()
            .oneshot(decidir(
                &id2,
                serde_json::json!({"decisao": "aprovar", "assinada": boa}),
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        // Negar não precisa de assinatura.
        let r = app
            .oneshot(decidir(&id2, serde_json::json!({"decisao": "negar"})))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
    }
}
