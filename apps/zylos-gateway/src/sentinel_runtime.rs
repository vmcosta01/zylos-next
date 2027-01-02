//! Runtime do Sentinel no gateway (T11.7.2 / T11.7.4 / T11.7.5 / T11.7.6).
//!
//! - Middleware [`track_requests`] mede latência, 5xx e requisições em voo
//!   (fila) de todas as rotas.
//! - [`SentinelRuntime::tick`] (a cada `SENTINEL_TICK_SECS`, padrão 5 s) fecha a
//!   janela de métricas, roda detecção Z-score + regras YAML, propõe
//!   remediações no gate HITL e envia tudo ao Axiom (dataset
//!   `AXIOM_SENTINEL_DATASET`, fallback `AXIOM_DATASET`).
//! - Eventos de remediação viram incidentes do SOAR (F21, `soar_api::ParaIncidentes`).
//!
//! Rotas (sob `/api/v1`):
//! - `GET  /sentinel/metrics` — snapshot atual, séries (ring buffer), anomalias, alertas
//! - `GET  /sentinel/remediations` — propostas + auditoria + modo do gate
//! - `POST /sentinel/remediations/:id/approve` — `{ "approver": "..." }`
//! - `POST /sentinel/remediations/:id/reject` — `{ "approver": "...", "reason": "..." }`
//!
//! Segurança: o modo do gate vem de `SENTINEL_REMEDIATION_MODE`. Sem ela é `auto`, que só
//! avisa sozinho; valor inválido vira `dry_run`. Reiniciar ([`ExecutorDoGateway`]) pede sempre
//! o sim de uma pessoa.

use crate::identidade::IdentidadeAdmin;
use axum::{
    extract::{Path, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tracing::{info, warn};
use zylos_sentinel::alert_rules::{AlertRulesEngine, TriggeredAlert};
use zylos_sentinel::metrics::{
    Anomaly, BaselineDetector, MetricHistory, MetricSnapshot, MetricsCollector, SystemProbe,
};
use zylos_sentinel::remediation::{
    GateConfig, GateMode, PendingRemediation, RemediationAction, RemediationAuditEntry,
    RemediationExecutor, RemediationGate, SoarRemediationEvent,
};
use zylos_sentinel::sonda::SondaDoSistema;

/// Regras padrão (usadas quando `SENTINEL_RULES_PATH` não está definido). Todas só avisam: a
/// causa e a pergunta de reiniciar ficam no playbook `soar-zylos-doente` (F100).
pub const DEFAULT_RULES_YAML: &str = r#"
- name: cpu-spike
  description: "Processador acima de 95%"
  metric: cpu_percent
  operator: ">"
  threshold: 95.0
  severity: SEV-3
  cooldown_minutes: 60
  remediation:
    action: notify-oncall
    gated: false
- name: memory-critical
  description: "Memória acima de 95%"
  metric: memory_percent
  operator: ">"
  threshold: 95.0
  severity: SEV-2
  cooldown_minutes: 30
  remediation:
    action: notify-oncall
    gated: false
- name: error-rate-high
  description: "Mais de 10% das respostas com erro interno"
  metric: error_rate_percent
  operator: ">"
  threshold: 10.0
  severity: SEV-2
  cooldown_minutes: 15
  remediation:
    action: notify-oncall
    gated: false
- name: latency-degraded
  description: "Respostas acima de 1500 ms"
  metric: latency_p95_ms
  operator: ">"
  threshold: 1500.0
  severity: SEV-3
  cooldown_minutes: 15
  remediation:
    action: notify-oncall
    gated: false
- name: queue-backlog
  description: "Mais de 200 pedidos esperando resposta"
  metric: queue_depth
  operator: ">"
  threshold: 200.0
  severity: SEV-2
  cooldown_minutes: 15
  remediation:
    action: notify-oncall
    gated: false
"#;

const MAX_RECENT: usize = 100;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Destino das métricas/eventos do Sentinel (Axiom em produção).
pub trait MetricsSink: Send + Sync {
    /// Envia um lote de eventos JSON. Não deve bloquear.
    fn push(&self, events: Vec<Value>);
}

/// Sink que descarta (Axiom não configurado).
#[derive(Debug, Default)]
pub struct NoopSink;
impl MetricsSink for NoopSink {
    fn push(&self, _events: Vec<Value>) {}
}

/// Sink que guarda eventos em memória (testes).
#[derive(Debug, Default)]
pub struct MemorySink(pub Mutex<Vec<Value>>);
impl MetricsSink for MemorySink {
    fn push(&self, events: Vec<Value>) {
        if let Ok(mut v) = self.0.lock() {
            v.extend(events);
        }
    }
}

/// Sink HTTP para a ingest API do Axiom (`POST {endpoint}/{dataset}/ingest`).
pub struct AxiomMetricsSink {
    tx: tokio::sync::mpsc::Sender<Vec<Value>>,
}

impl AxiomMetricsSink {
    /// Cria a partir das env vars (`AXIOM_TOKEN`, `AXIOM_SENTINEL_DATASET` ou
    /// `AXIOM_DATASET`, `AXIOM_ENDPOINT`). `None` se não configurado.
    pub fn from_env() -> Option<Self> {
        let mut cfg = crate::axiom_logging::AxiomConfig::from_env()?;
        if let Ok(ds) = std::env::var("AXIOM_SENTINEL_DATASET") {
            if !ds.is_empty() {
                cfg.dataset = ds;
            }
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .ok()?;
        let (tx, mut rx) = tokio::sync::mpsc::channel::<Vec<Value>>(256);
        let url = format!("{}/{}/ingest", cfg.endpoint, cfg.dataset);
        let token = cfg.token.clone();
        // Função auxiliar para gravar o recibo antes do envio de dados da pessoa.
        fn recibo(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
            use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
            let destino = Destino::de_url(TipoDestino::Telemetria, url);
            let consentimento = Consentimento::Configuracao {
                chave: chave.into(),
            };
            recibo::registrar(&destino, corpo, consentimento)
                .map(|_| ())
                .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))
        }

        tokio::spawn(async move {
            while let Some(batch) = rx.recv().await {
                if batch.is_empty() {
                    continue;
                }
                // Serializa os bytes exatos que serão enviados no corpo para o recibo.
                let body_bytes = match serde_json::to_vec(&batch) {
                    Ok(b) => b,
                    Err(e) => {
                        warn!(error = %e, "falha ao serializar batch Axiom sentinel");
                        continue;
                    }
                };
                if let Err(msg) = recibo(&url, &body_bytes, "telemetria:axiom") {
                    warn!(motivo = %msg, "envio de telemetria Axiom bloqueado por recibo");
                    continue;
                }
                match client
                    .post(&url)
                    .bearer_auth(&token)
                    .header("content-type", "application/json")
                    .body(body_bytes)
                    .send()
                    .await
                {
                    Ok(r) if r.status().is_success() => {}
                    Ok(r) => warn!(status = %r.status(), "Axiom sentinel ingest falhou"),
                    Err(e) => warn!(error = %e, "Axiom sentinel ingest erro de rede"),
                }
            }
        });
        info!(dataset = %cfg.dataset, "Sentinel → Axiom ingest habilitado");
        Some(Self { tx })
    }
}

impl MetricsSink for AxiomMetricsSink {
    fn push(&self, events: Vec<Value>) {
        if self.tx.try_send(events).is_err() {
            warn!("buffer Axiom do Sentinel cheio; lote descartado");
        }
    }
}

/// Converte um tick em eventos Axiom (um por snapshot/anomalia/alerta/remediação).
pub fn axiom_events(
    snap: &MetricSnapshot,
    anomalies: &[Anomaly],
    alerts: &[TriggeredAlert],
    remediations: &[PendingRemediation],
) -> Vec<Value> {
    let time = (snap.timestamp_ms / 1000).to_string();
    let mut out = Vec::with_capacity(1 + anomalies.len() + alerts.len() + remediations.len());
    out.push(json!({
        "_time": time, "service": "zylos-gateway", "kind": "sentinel_metric",
        "cpu_percent": snap.cpu_percent, "memory_percent": snap.memory_percent,
        "latency_p95_ms": snap.latency_p95_ms, "error_rate_percent": snap.error_rate_percent,
        "queue_depth": snap.queue_depth, "request_count": snap.request_count,
    }));
    for a in anomalies {
        out.push(json!({
            "_time": time, "service": "zylos-gateway", "kind": "sentinel_anomaly",
            "metric": a.metric, "value": a.value, "z_score": a.z_score,
            "baseline_mean": a.baseline_mean, "baseline_stddev": a.baseline_stddev,
        }));
    }
    for a in alerts {
        out.push(json!({
            "_time": time, "service": "zylos-gateway", "kind": "sentinel_alert",
            "rule_name": a.rule_name, "severity": a.severity, "value": a.current_value,
            "threshold": a.threshold, "confirmed": Value::Null,
        }));
    }
    for r in remediations {
        out.push(json!({
            "_time": time, "service": "zylos-gateway", "kind": "sentinel_remediation",
            "remediation_id": r.id, "rule_name": r.rule_name, "action": r.action.label(),
            "status": r.status,
        }));
    }
    out
}

/// Executor do gateway (F100.4). Reiniciar só chega aqui com o sim de uma pessoa (invariante do
/// gate); avisar é com o playbook, que recebe o mesmo evento.
#[derive(Debug, Default)]
pub struct ExecutorDoGateway;
impl RemediationExecutor for ExecutorDoGateway {
    fn execute(&self, action: &RemediationAction) -> Result<String, String> {
        info!(action = %action.label(), "remediação do Sentinel");
        match action {
            RemediationAction::RestartService { .. } => {
                crate::encerramento::reiniciar().map(|()| "reiniciando o zylos".to_string())
            }
            RemediationAction::NotifyOncall { .. } => Ok("aviso entregue ao SOAR".into()),
            RemediationAction::ScaleReplicas { .. } => {
                Err("o zylos roda num computador só: não há cópias para aumentar".into())
            }
        }
    }
}

/// Destino dos eventos SOAR (abstrai o orquestrador para testes).
pub trait SoarForwarder: Send + Sync {
    /// Encaminha eventos de remediação.
    fn forward(&self, events: Vec<SoarRemediationEvent>);
}

/// O corpo de incidente do SOAR (F21) para uma remediação do Sentinel; o encaminhador
/// real é o `soar_api::ParaIncidentes`.
pub fn corpo_do_incidente(ev: &SoarRemediationEvent) -> Value {
    serde_json::json!({
        "titulo": ev.title,
        "descricao": ev.description,
        "severidade": ev.severity,
        "categoria": "remediacao_sentinela",
        "ativos": ev.affected_assets,
        "dados": ev.raw_payload,
    })
}

/// Encaminhador que guarda eventos (testes / SOAR ausente).
#[derive(Debug, Default)]
pub struct MemoryForwarder(pub Mutex<Vec<SoarRemediationEvent>>);
impl SoarForwarder for MemoryForwarder {
    fn forward(&self, events: Vec<SoarRemediationEvent>) {
        if let Ok(mut v) = self.0.lock() {
            v.extend(events);
        }
    }
}

struct Inner {
    collector: MetricsCollector,
    detector: BaselineDetector,
    history: MetricHistory,
    engine: AlertRulesEngine,
    gate: RemediationGate,
    last: Option<MetricSnapshot>,
    anomalies: VecDeque<Anomaly>,
    alerts: VecDeque<TriggeredAlert>,
}

/// Estado compartilhado do Sentinel no gateway.
pub struct SentinelRuntime {
    inner: Mutex<Inner>,
    in_flight: AtomicI64,
    sink: Box<dyn MetricsSink>,
    soar: Box<dyn SoarForwarder>,
    /// Barramento SSE: cada alerta disparado vira um aviso `SentinelAlert` no cockpit.
    bus: Option<zylos_live_comm::EventBus>,
    /// Caixa única de aprovações (F15.4): cada remediação que espera uma pessoa vira um
    /// pedido lá, e decidir o pedido decide a remediação.
    aprovacoes: Option<Arc<zylos_approval::ApprovalStore>>,
    /// remediação → pedido na caixa.
    pedidos: Arc<dashmap::DashMap<String, String>>,
}

/// Bot dono dos pedidos de remediação na caixa de aprovações.
pub const BOT_SENTINELA: &str = "sentinel";

/// Handle compartilhado.
pub type SentinelRuntimeHandle = Arc<SentinelRuntime>;

impl SentinelRuntime {
    /// Construtor explícito (testes).
    pub fn new(
        probe: Box<dyn SystemProbe>,
        engine: AlertRulesEngine,
        gate: RemediationGate,
        sink: Box<dyn MetricsSink>,
        soar: Box<dyn SoarForwarder>,
    ) -> Self {
        Self {
            inner: Mutex::new(Inner {
                collector: MetricsCollector::new(probe),
                detector: BaselineDetector::default(),
                history: MetricHistory::new(120),
                engine,
                gate,
                last: None,
                anomalies: VecDeque::new(),
                alerts: VecDeque::new(),
            }),
            in_flight: AtomicI64::new(0),
            sink,
            soar,
            bus: None,
            aprovacoes: None,
            pedidos: Arc::new(dashmap::DashMap::new()),
        }
    }

    /// Liga a caixa única de aprovações (F15.4).
    pub fn with_aprovacoes(mut self, store: Arc<zylos_approval::ApprovalStore>) -> Self {
        self.aprovacoes = Some(store);
        self
    }

    /// O pedido da caixa aberto para esta remediação, se houver.
    pub fn pedido_de(&self, remediacao_id: &str) -> Option<String> {
        self.pedidos.get(remediacao_id).map(|v| v.clone())
    }

    /// Abre na caixa um pedido para cada remediação que espera aprovação.
    fn abrir_pedidos(&self, propostas: Vec<PendingRemediation>) {
        let Some(store) = self.aprovacoes.clone() else {
            return;
        };
        let propostas: Vec<PendingRemediation> = propostas
            .into_iter()
            .filter(|p| p.status == zylos_sentinel::remediation::RemediationStatus::PendingApproval)
            .collect();
        if propostas.is_empty() {
            return;
        }
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let bus = self.bus.clone();
        let pedidos = self.pedidos.clone();
        handle.spawn(async move {
            for p in propostas {
                match store.create(pedido_da_remediacao(&p)).await {
                    Ok(id) => {
                        pedidos.insert(p.id.clone(), id.clone());
                        if let (Some(bus), Ok(criado)) = (&bus, store.get(&id).await) {
                            let _ = bus
                                .publish(
                                    zylos_live_comm::approval::TOPICO_CRIADA,
                                    zylos_live_comm::approval::aprovacao_criada(&criado),
                                    1,
                                )
                                .await;
                        }
                    }
                    Err(e) => {
                        warn!(remediacao = %p.id, error = %e, "remediação não entrou na caixa")
                    }
                }
            }
        });
    }

    /// A caixa decidiu `pedido` (aprovar, negar ou expirar). Se é de uma remediação,
    /// decide a remediação no gate. Devolve a remediação decidida.
    pub fn decidido_na_caixa(
        &self,
        pedido: &zylos_approval::ApprovalRequest,
        aprovar: bool,
        quem: Option<&str>,
        motivo: Option<&str>,
    ) -> Option<Result<PendingRemediation, String>> {
        if pedido.bot_id != BOT_SENTINELA {
            return None;
        }
        let rem = serde_json::from_str::<Value>(&pedido.arguments_json)
            .ok()?
            .get("remediacao_id")?
            .as_str()?
            .to_string();
        self.pedidos.remove(&rem);
        let body = DecisionBody {
            approver: quem.unwrap_or("caixa").to_string(),
            reason: motivo.map(str::to_string),
        };
        Some(self.decide(&rem, &body, aprovar))
    }

    /// Liga o barramento de eventos para publicar `SentinelAlert` a cada alerta disparado.
    pub fn with_event_bus(mut self, bus: zylos_live_comm::EventBus) -> Self {
        self.bus = Some(bus);
        self
    }

    /// Publica um aviso no SSE (ignora silenciosamente fora de um runtime tokio, como em testes sync).
    fn publish_alerts(&self, messages: Vec<String>) {
        let Some(bus) = self.bus.clone() else { return };
        if messages.is_empty() {
            return;
        }
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        handle.spawn(async move {
            for message in messages {
                let event = zylos_live_comm::ZylosEvent::Custom(zylos_live_comm::CustomEvent {
                    name: "SentinelAlert".to_string(),
                    payload: json!({ "message": message }),
                });
                if let Err(e) = bus.publish("sentinel.alert", event, 1).await {
                    warn!(error = %e, "falha ao publicar SentinelAlert");
                }
            }
        });
    }

    /// Constrói a partir do ambiente (gateway real).
    pub fn from_env(soar: Box<dyn SoarForwarder>) -> Self {
        let engine = std::env::var("SENTINEL_RULES_PATH")
            .ok()
            .and_then(|p| match std::fs::read_to_string(&p) {
                Ok(c) => match AlertRulesEngine::load_from_yaml(&c) {
                    Ok(e) => Some(e),
                    Err(err) => {
                        warn!(path = %p, error = %err, "regras do Sentinel inválidas; usando padrão");
                        None
                    }
                },
                Err(err) => {
                    warn!(path = %p, error = %err, "falha lendo regras do Sentinel; usando padrão");
                    None
                }
            })
            .unwrap_or_else(|| {
                AlertRulesEngine::load_from_yaml(DEFAULT_RULES_YAML).unwrap_or_default()
            });
        let mode =
            // Sem a variável, avisa sozinho; reiniciar sempre pede o sim (invariante do gate).
            std::env::var("SENTINEL_REMEDIATION_MODE")
                .map_or(GateMode::Auto, |v| GateMode::from_env_value(Some(&v)));
        info!(
            ?mode,
            rules = engine.rule_count(),
            "Sentinel runtime inicializado"
        );
        let gate = RemediationGate::new(
            GateConfig {
                mode,
                ..GateConfig::default()
            },
            Box::new(ExecutorDoGateway),
        );
        let sink: Box<dyn MetricsSink> = match AxiomMetricsSink::from_env() {
            Some(s) => Box::new(s),
            None => Box::new(NoopSink),
        };
        Self::new(
            Box::new(SondaDoSistema::default()),
            engine,
            gate,
            sink,
            soar,
        )
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Registra requisição concluída.
    pub fn record_request(&self, latency_ms: f64, is_error: bool) {
        self.lock().collector.record_request(latency_ms, is_error);
    }

    /// Executa um ciclo de coleta/detecção. Retorna `(anomalias, alertas, propostas)`.
    pub fn tick(&self, timestamp_ms: u64) -> (usize, usize, usize) {
        let now_secs = timestamp_ms / 1000;
        let depth = self.in_flight.load(Ordering::Relaxed).max(0) as f64;
        let (events, soar_events, counts, alert_messages, novas) = {
            let mut g = self.lock();
            let inner = &mut *g;
            inner.collector.set_queue_depth(depth);
            let snap = inner.collector.snapshot(timestamp_ms);
            let anomalies = inner.detector.observe_snapshot(&snap);
            inner.history.push(&snap, &anomalies);
            let alerts = inner.engine.evaluate(&snap.to_map());
            let mut proposals = Vec::new();
            for a in &alerts {
                match inner.gate.propose(&inner.engine, a, now_secs) {
                    Ok(Some(p)) => proposals.push(p),
                    Ok(None) => {}
                    Err(e) => warn!(rule = %a.rule_name, error = %e, "remediação inválida"),
                }
            }
            let events = axiom_events(&snap, &anomalies, &alerts, &proposals);
            for a in &anomalies {
                inner.anomalies.push_back(a.clone());
            }
            for a in &alerts {
                inner.alerts.push_back(a.clone());
            }
            while inner.anomalies.len() > MAX_RECENT {
                inner.anomalies.pop_front();
            }
            while inner.alerts.len() > MAX_RECENT {
                inner.alerts.pop_front();
            }
            inner.last = Some(snap);
            let counts = (anomalies.len(), alerts.len(), proposals.len());
            let novas = proposals.clone();
            let alert_messages: Vec<String> = alerts
                .iter()
                .map(|a| {
                    format!(
                        "{}: valor {:.1}, limite {:.1}",
                        a.rule_name, a.current_value, a.threshold
                    )
                })
                .collect();
            (
                events,
                inner.gate.drain_soar_events(),
                counts,
                alert_messages,
                novas,
            )
        };
        self.publish_alerts(alert_messages);
        self.abrir_pedidos(novas);
        self.sink.push(events);
        if !soar_events.is_empty() {
            self.soar.forward(soar_events);
        }
        counts
    }

    /// Payload de `GET /sentinel/metrics`.
    pub fn metrics_view(&self) -> Value {
        let g = self.lock();
        json!({
            "current": g.last,
            "series": g.history.to_map(),
            "anomalies": g.anomalies.iter().rev().take(20).collect::<Vec<_>>(),
            "alerts": g.alerts.iter().rev().take(20).collect::<Vec<_>>(),
            "remediation_mode": g.gate.mode(),
            "pending_remediations": g.gate.proposals().iter()
                .filter(|p| p.status == zylos_sentinel::remediation::RemediationStatus::PendingApproval)
                .count(),
            "rules": g.engine.rule_count(),
        })
    }

    /// Payload de `GET /sentinel/remediations`.
    pub fn remediations_view(&self) -> RemediationsView {
        let g = self.lock();
        RemediationsView {
            mode: g.gate.mode(),
            proposals: g.gate.proposals().to_vec(),
            audit: g.gate.audit().to_vec(),
            aprovacoes: self
                .pedidos
                .iter()
                .map(|e| (e.key().clone(), e.value().clone()))
                .collect(),
        }
    }

    fn decide(
        &self,
        id: &str,
        body: &DecisionBody,
        approve: bool,
    ) -> Result<PendingRemediation, String> {
        let now = now_ms() / 1000;
        let (res, soar_events) = {
            let mut g = self.lock();
            let res = if approve {
                g.gate.approve(id, &body.approver, now)
            } else {
                g.gate.reject(
                    id,
                    &body.approver,
                    body.reason.as_deref().unwrap_or(""),
                    now,
                )
            };
            (res, g.gate.drain_soar_events())
        };
        if !soar_events.is_empty() {
            self.soar.forward(soar_events);
        }
        res
    }

    /// Spawna o loop periódico de ticks.
    pub fn spawn_loop(self: &Arc<Self>, every: Duration) {
        let rt = Arc::clone(self);
        tokio::spawn(async move {
            let mut iv = tokio::time::interval(every);
            let mut ultima_gravacao: Option<tokio::time::Instant> = None;
            loop {
                iv.tick().await;
                rt.tick(now_ms());
                let agora = tokio::time::Instant::now();
                if ultima_gravacao
                    .is_none_or(|u| agora.duration_since(u) >= Duration::from_secs(60))
                {
                    ultima_gravacao = Some(agora);
                    crate::saude::anotar_verificacao(
                        crate::saude::SENTINELA,
                        zylos_sentinel::marcador::Estado::Verificou { ok: true },
                    );
                }
            }
        });
    }
}

/// O pedido da caixa para uma remediação: o Sentinela é o bot, a ação é a ferramenta.
fn pedido_da_remediacao(p: &PendingRemediation) -> zylos_approval::CreateApprovalRequest {
    use zylos_sentinel::remediation::RemediationAction;
    let categoria = match p.action {
        RemediationAction::NotifyOncall { .. } => "send_message",
        _ => "deploy",
    };
    zylos_approval::CreateApprovalRequest {
        bot_id: BOT_SENTINELA.into(),
        tool_name: "sentinel.remediacao".into(),
        action_category: categoria.into(),
        summary: format!(
            "O Sentinela quer {} (regra {}, valor {:.1})",
            p.action.label(),
            p.rule_name,
            p.current_value
        ),
        arguments_json: json!({
            "remediacao_id": p.id,
            "acao": p.action,
            "regra": p.rule_name,
            "valor": p.current_value,
        })
        .to_string(),
        ..Default::default()
    }
}

/// Resposta de `GET /sentinel/remediations`.
#[derive(Debug, Serialize)]
pub struct RemediationsView {
    /// Modo do gate.
    pub mode: GateMode,
    /// Propostas.
    pub proposals: Vec<PendingRemediation>,
    /// Auditoria.
    pub audit: Vec<RemediationAuditEntry>,
    /// Remediação → pedido na caixa única: decida por `/aprovacoes/:id/decidir` (F15.4).
    pub aprovacoes: std::collections::BTreeMap<String, String>,
}

/// Corpo de aprovação/rejeição.
#[derive(Debug, Deserialize)]
pub struct DecisionBody {
    /// Quem decide (obrigatório).
    pub approver: String,
    /// Motivo (rejeição).
    #[serde(default)]
    pub reason: Option<String>,
}

/// Middleware que alimenta o coletor (latência, 5xx, fila).
pub async fn track_requests(
    State(rt): State<SentinelRuntimeHandle>,
    req: Request,
    next: Next,
) -> Response {
    rt.in_flight.fetch_add(1, Ordering::Relaxed);
    let start = Instant::now();
    let resp = next.run(req).await;
    rt.in_flight.fetch_sub(1, Ordering::Relaxed);
    rt.record_request(
        start.elapsed().as_secs_f64() * 1000.0,
        resp.status().is_server_error(),
    );
    resp
}

async fn get_metrics(
    State(rt): State<SentinelRuntimeHandle>,
    _quem: IdentidadeAdmin,
) -> Json<Value> {
    Json(rt.metrics_view())
}

async fn get_remediations(
    State(rt): State<SentinelRuntimeHandle>,
    _quem: IdentidadeAdmin,
) -> Json<RemediationsView> {
    Json(rt.remediations_view())
}

fn decision_response(r: Result<PendingRemediation, String>) -> Response {
    match r {
        Ok(p) => Json(p).into_response(),
        Err(e) if e.contains("não encontrada") => {
            (StatusCode::NOT_FOUND, Json(json!({ "error": e }))).into_response()
        }
        Err(e) if e.contains("obrigatório") => {
            (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response()
        }
        Err(e) => (StatusCode::CONFLICT, Json(json!({ "error": e }))).into_response(),
    }
}

/// Rotas antigas de decisão (F15.4): decidem no gate como antes, fecham o pedido na
/// caixa única e avisam com `Deprecation` que a rota nova é `/aprovacoes/:id/decidir`.
async fn decidir_pela_rota_antiga(
    rt: SentinelRuntimeHandle,
    id: String,
    body: DecisionBody,
    aprovar: bool,
) -> Response {
    let pedido = rt.pedidos.remove(&id).map(|(_, p)| p);
    let r = rt.decide(&id, &body, aprovar);
    if r.is_err() {
        // A remediação não mudou: o pedido continua aberto.
        if let Some(p) = &pedido {
            rt.pedidos.insert(id.clone(), p.clone());
        }
    } else if let (Some(p), Some(store)) = (&pedido, &rt.aprovacoes) {
        let decisao = if aprovar {
            zylos_approval::ApprovalDecision::AllowOnce
        } else {
            zylos_approval::ApprovalDecision::Refuse
        };
        match store
            .decidir(p, decisao, body.reason.clone(), Some(&body.approver))
            .await
        {
            Ok(_) => {
                if let Some(bus) = &rt.bus {
                    let d = zylos_live_comm::approval::AprovacaoDecidida {
                        approval_id: p.clone(),
                        status: if aprovar { "approved" } else { "refused" }.into(),
                        decidido_por: Some(body.approver.clone()),
                        motivo: body.reason.clone(),
                    };
                    let _ = bus
                        .publish(
                            zylos_live_comm::approval::TOPICO_DECIDIDA,
                            zylos_live_comm::approval::aprovacao_decidida(&d),
                            1,
                        )
                        .await;
                }
            }
            Err(e) => warn!(pedido = %p, error = %e, "pedido da remediação já estava fechado"),
        }
    }
    let mut resp = decision_response(r);
    let h = resp.headers_mut();
    h.insert("deprecation", axum::http::HeaderValue::from_static("true"));
    let sucessora = match &pedido {
        Some(p) => format!("/api/v1/aprovacoes/{p}/decidir"),
        None => "/api/v1/aprovacoes".to_string(),
    };
    if let Ok(v) =
        axum::http::HeaderValue::from_str(&format!("<{sucessora}>; rel=\"successor-version\""))
    {
        h.insert(axum::http::header::LINK, v);
    }
    resp
}

/// `POST /sentinel/remediations/:id/approve` — rota antiga; use `/aprovacoes/:id/decidir`.
async fn approve(
    State(rt): State<SentinelRuntimeHandle>,
    _quem: IdentidadeAdmin,
    Path(id): Path<String>,
    Json(body): Json<DecisionBody>,
) -> Response {
    decidir_pela_rota_antiga(rt, id, body, true).await
}

/// `POST /sentinel/remediations/:id/reject` — rota antiga; use `/aprovacoes/:id/decidir`.
async fn reject(
    State(rt): State<SentinelRuntimeHandle>,
    _quem: IdentidadeAdmin,
    Path(id): Path<String>,
    Json(body): Json<DecisionBody>,
) -> Response {
    decidir_pela_rota_antiga(rt, id, body, false).await
}

/// Router do runtime do Sentinel.
pub fn create_sentinel_runtime_router(rt: SentinelRuntimeHandle) -> Router {
    Router::new()
        .route("/sentinel/metrics", get(get_metrics))
        .route("/sentinel/remediations", get(get_remediations))
        .route("/sentinel/remediations/:id/approve", post(approve))
        .route("/sentinel/remediations/:id/reject", post(reject))
        .with_state(rt)
}

/// Intervalo do tick (`SENTINEL_TICK_SECS`, padrão 5 s, mínimo 1 s).
pub fn tick_interval_from_env() -> Duration {
    let secs = std::env::var("SENTINEL_TICK_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(5)
        .max(1);
    Duration::from_secs(secs)
}

/// A regra dos testes: `cpu-spike` que pede para reiniciar.
#[cfg(test)]
const REGRA_DE_TESTE: &str = r#"
- name: cpu-spike
  metric: cpu_percent
  operator: ">"
  threshold: 80.0
  severity: SEV-2
  cooldown_minutes: 5
  remediation:
    action: restart-gateway
    gated: true
"#;

/// Sentinela de teste com CPU em 95% (dispara `cpu-spike`), gate exigindo aprovação,
/// executor que só registra e a caixa de aprovações ligada.
#[cfg(test)]
pub(crate) fn para_testes_com_caixa(
    store: Arc<zylos_approval::ApprovalStore>,
) -> SentinelRuntimeHandle {
    Arc::new(
        SentinelRuntime::new(
            Box::new(zylos_sentinel::metrics::StaticProbe {
                cpu: Some(95.0),
                memory: Some(40.0),
            }),
            AlertRulesEngine::load_from_yaml(REGRA_DE_TESTE).unwrap(),
            RemediationGate::new(
                GateConfig {
                    mode: GateMode::RequireApproval,
                    approval_ttl_secs: u64::MAX / 4,
                },
                Box::new(zylos_sentinel::remediation::RecordingExecutor::default()),
            ),
            Box::new(NoopSink),
            Box::new(MemoryForwarder::default()),
        )
        .with_aprovacoes(store),
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request as HttpRequest;
    use tower::ServiceExt;
    use zylos_sentinel::metrics::StaticProbe;
    use zylos_sentinel::remediation::{RecordingExecutor, RemediationStatus};

    struct SharedSink(Arc<MemorySink>);
    impl MetricsSink for SharedSink {
        fn push(&self, e: Vec<Value>) {
            self.0.push(e)
        }
    }
    struct SharedFwd(Arc<MemoryForwarder>);
    impl SoarForwarder for SharedFwd {
        fn forward(&self, e: Vec<SoarRemediationEvent>) {
            self.0.forward(e)
        }
    }

    fn runtime(
        cpu: f64,
        mode: GateMode,
    ) -> (SentinelRuntimeHandle, Arc<MemorySink>, Arc<MemoryForwarder>) {
        let sink = Arc::new(MemorySink::default());
        let fwd = Arc::new(MemoryForwarder::default());
        let rt = SentinelRuntime::new(
            Box::new(StaticProbe {
                cpu: Some(cpu),
                memory: Some(40.0),
            }),
            AlertRulesEngine::load_from_yaml(REGRA_DE_TESTE).unwrap(),
            RemediationGate::new(
                GateConfig {
                    mode,
                    approval_ttl_secs: u64::MAX / 4,
                },
                Box::new(RecordingExecutor::default()),
            ),
            Box::new(SharedSink(sink.clone())),
            Box::new(SharedFwd(fwd.clone())),
        );
        (Arc::new(rt), sink, fwd)
    }

    async fn runtime_com_caixa() -> (SentinelRuntimeHandle, Arc<zylos_approval::ApprovalStore>) {
        let store = zylos_approval::ApprovalStore::connect("sqlite::memory:")
            .await
            .unwrap();
        store.run_migrations().await.unwrap();
        let store = Arc::new(store);
        (para_testes_com_caixa(store.clone()), store)
    }

    /// Espera o pedido da remediação aparecer na caixa (é criado numa tarefa).
    pub(crate) async fn pedido_na_caixa(rt: &SentinelRuntime, rem: &str) -> String {
        for _ in 0..100 {
            if let Some(p) = rt.pedido_de(rem) {
                return p;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("a remediação {rem} não entrou na caixa");
    }

    #[tokio::test]
    async fn remediacao_vira_pedido_e_decidir_na_caixa_executa() {
        let (rt, store) = runtime_com_caixa().await;
        rt.tick(now_ms());
        let rem = rt.remediations_view().proposals[0].id.clone();
        let pedido_id = pedido_na_caixa(&rt, &rem).await;
        let pedido = store.get(&pedido_id).await.unwrap();
        assert_eq!(pedido.bot_id, BOT_SENTINELA);
        assert_eq!(pedido.action_category, "deploy");
        assert!(pedido.summary.contains("cpu-spike"), "{}", pedido.summary);

        // Decidir pela rota única (o gateway chama isto depois de gravar a decisão).
        store
            .decidir(
                &pedido_id,
                zylos_approval::ApprovalDecision::AllowOnce,
                None,
                Some("ana"),
            )
            .await
            .unwrap();
        let p = store.get(&pedido_id).await.unwrap();
        let r = rt
            .decidido_na_caixa(&p, true, Some("ana"), None)
            .unwrap()
            .unwrap();
        assert_eq!(r.status, RemediationStatus::Executed);
        assert_eq!(r.decided_by.as_deref(), Some("ana"));
        assert!(rt.pedido_de(&rem).is_none());
        // Pedido de outro bot não é do Sentinela.
        let mut outro = p.clone();
        outro.bot_id = "calc".into();
        assert!(rt.decidido_na_caixa(&outro, true, None, None).is_none());
    }

    #[tokio::test]
    async fn rota_antiga_fecha_o_pedido_e_avisa_que_e_depreciada() {
        let (rt, store) = runtime_com_caixa().await;
        rt.tick(now_ms());
        let rem = rt.remediations_view().proposals[0].id.clone();
        let pedido_id = pedido_na_caixa(&rt, &rem).await;
        let app = create_sentinel_runtime_router(rt.clone())
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let resp = app
            .oneshot(
                HttpRequest::post(format!("/sentinel/remediations/{rem}/reject"))
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"approver":"sre","reason":"falso alarme"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(resp.headers()["deprecation"], "true");
        assert!(resp.headers()["link"]
            .to_str()
            .unwrap()
            .contains(&format!("/api/v1/aprovacoes/{pedido_id}/decidir")));
        let p = store.get(&pedido_id).await.unwrap();
        assert_eq!(p.status, "refused");
        assert_eq!(p.refuse_reason.as_deref(), Some("falso alarme"));
        assert_eq!(
            rt.remediations_view().proposals[0].status,
            RemediationStatus::Rejected
        );
    }

    #[test]
    fn default_rules_parse() {
        let e = AlertRulesEngine::load_from_yaml(DEFAULT_RULES_YAML).unwrap();
        assert_eq!(e.rule_count(), 5);
    }

    /// O padrão da instalação só avisa; quem pergunta se pode reiniciar é o playbook.
    #[test]
    fn regras_padrao_nao_pedem_reinicio() {
        assert!(!DEFAULT_RULES_YAML.contains("restart"));
        assert!(!DEFAULT_RULES_YAML.contains("gated: true"));
    }

    #[test]
    fn tick_sends_axiom_events_and_soar() {
        let (rt, sink, fwd) = runtime(95.0, GateMode::RequireApproval);
        for _ in 0..50 {
            rt.record_request(10.0, false);
        }
        let (_, alerts, proposals) = rt.tick(10_000);
        assert_eq!(alerts, 1);
        assert_eq!(proposals, 1);
        let ev = sink.0.lock().unwrap().clone();
        assert!(ev
            .iter()
            .any(|e| e["kind"] == "sentinel_metric" && e["cpu_percent"] == 95.0));
        assert!(ev
            .iter()
            .any(|e| e["kind"] == "sentinel_alert" && e["rule_name"] == "cpu-spike"));
        assert!(ev
            .iter()
            .any(|e| e["kind"] == "sentinel_remediation" && e["status"] == "pending_approval"));
        let soar = fwd.0.lock().unwrap().clone();
        assert_eq!(soar.len(), 1);
        let corpo = corpo_do_incidente(&soar[0]);
        let inc = crate::soar_api::normalizar("sentinela", None, &corpo).unwrap();
        assert_eq!(inc["severidade"], "alta");
        assert_eq!(inc["categoria"], "remediacao_sentinela");
    }

    #[tokio::test]
    async fn http_approve_flow_requires_approver() {
        let (rt, _, fwd) = runtime(95.0, GateMode::RequireApproval);
        rt.tick(now_ms());
        let app = create_sentinel_runtime_router(rt.clone())
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));

        let resp = app
            .clone()
            .oneshot(
                HttpRequest::get("/sentinel/metrics")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["pending_remediations"], 1);
        assert_eq!(v["series"]["cpu_percent"].as_array().unwrap().len(), 1);

        let id = rt.remediations_view().proposals[0].id.clone();
        let bad = HttpRequest::post(format!("/sentinel/remediations/{id}/approve"))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"approver":"  "}"#))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(bad).await.unwrap().status(),
            StatusCode::BAD_REQUEST
        );

        let ok = HttpRequest::post(format!("/sentinel/remediations/{id}/approve"))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"approver":"sre"}"#))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(ok).await.unwrap().status(),
            StatusCode::OK
        );
        assert_eq!(
            rt.remediations_view().proposals[0].status,
            RemediationStatus::Executed
        );

        let again = HttpRequest::post(format!("/sentinel/remediations/{id}/approve"))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"approver":"sre"}"#))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(again).await.unwrap().status(),
            StatusCode::CONFLICT
        );

        let missing = HttpRequest::post("/sentinel/remediations/rem-999/reject")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"approver":"sre"}"#))
            .unwrap();
        assert_eq!(
            app.oneshot(missing).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            fwd.0.lock().unwrap().len(),
            2,
            "proposta + execução enviadas ao SOAR"
        );
    }

    #[test]
    fn dry_run_default_never_executes() {
        let (rt, _, _) = runtime(95.0, GateMode::DryRun);
        rt.tick(1_000);
        let v = rt.remediations_view();
        assert_eq!(v.proposals[0].status, RemediationStatus::DryRun);
        assert!(rt
            .decide(
                &v.proposals[0].id,
                &DecisionBody {
                    approver: "x".into(),
                    reason: None
                },
                true
            )
            .is_err());
    }

    #[tokio::test]
    async fn middleware_records_errors_and_latency() {
        let (rt, _, _) = runtime(10.0, GateMode::DryRun);
        let app = Router::new()
            .route("/ok", get(|| async { "ok" }))
            .route("/boom", get(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
            .layer(axum::middleware::from_fn_with_state(
                rt.clone(),
                track_requests,
            ));
        for path in ["/ok", "/ok", "/ok", "/boom"] {
            let _ = app
                .clone()
                .oneshot(HttpRequest::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
        }
        rt.tick(5_000);
        let v = rt.metrics_view();
        assert_eq!(v["current"]["request_count"], 4);
        assert_eq!(v["current"]["error_rate_percent"], 25.0);
        assert_eq!(v["current"]["queue_depth"], 0.0);
    }
}
