//! Expanded EventBus with typed events, topic routing, backpressure strategies,
//! dual SSE/WebSocket transport support, persistence replay, filtering, DLQ,
//! schema registry and observability metrics.

use crate::error::LiveCommError;
use crate::event_filter::{topic_matches, CompiledFilter, FilterCache};
use crate::event_persistence::EventStore;
use crate::event_types::{EventEnvelope, SchemaRegistry, ZylosEvent};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, info_span, Instrument};

// ---------------------------------------------------------------------------
// Backpressure strategy
// ---------------------------------------------------------------------------

/// Strategy applied when a subscriber's bounded channel is full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Enumeração BackpressureStrategy.
#[derive(Default)]
pub enum BackpressureStrategy {
    #[default]
    DropOldest,
    DropNewest,
    BlockProducer,
    SlowConsumerAlert,
}

// ---------------------------------------------------------------------------
// Subscriber descriptor
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Subscriber {
    #[allow(
        dead_code,
        reason = "id do inscrito guardado para diagnóstico, não lido na entrega"
    )]
    id: String,
    topic_pattern: String,
    filter: Option<CompiledFilter>,
    tx: broadcast::Sender<EventEnvelope>,
    #[allow(
        dead_code,
        reason = "estratégia de contrapressão guardada no inscrito para inspeção"
    )]
    strategy: BackpressureStrategy,
}

// ---------------------------------------------------------------------------
// Observability counters
// ---------------------------------------------------------------------------

/// Per-topic metrics exposed for scraping / dashboards.
#[derive(Debug, Default)]
/// Estrutura TopicMetrics.
pub struct TopicMetrics {
    /// Campo publish count.
    pub publish_count: AtomicU64,
    /// Campo subscriber count.
    pub subscriber_count: AtomicU64,
    /// Campo drop count.
    pub drop_count: AtomicU64,
    /// Campo latency sum us.
    pub latency_sum_us: AtomicU64,
}

impl TopicMetrics {
    /// Função publish rate.
    pub fn publish_rate(&self) -> u64 {
        self.publish_count.load(Ordering::Relaxed)
    }
    /// Função subscribers.
    pub fn subscribers(&self) -> u64 {
        self.subscriber_count.load(Ordering::Relaxed)
    }
    /// Função drops.
    pub fn drops(&self) -> u64 {
        self.drop_count.load(Ordering::Relaxed)
    }
}

// ---------------------------------------------------------------------------
// Diário em memória / retomada
// ---------------------------------------------------------------------------

/// Por que a retomada não conseguiu devolver tudo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoLacuna {
    /// O diário (ou o store) já descartou eventos posteriores ao cursor.
    Descartados,
    /// O cursor é maior que tudo o que este processo numerou: o servidor reiniciou e a
    /// numeração recomeçou. O cliente deve recarregar o estado e seguir do zero.
    Reinicio,
}

/// Intervalo de sequências que o cliente perdeu e que não dá mais para entregar.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Lacuna {
    /// Cursor do cliente (última sequência vista).
    pub desde: u64,
    /// Última sequência perdida.
    pub ate: u64,
    /// Motivo da lacuna.
    pub motivo: MotivoLacuna,
}

/// Resultado de uma retomada: eventos recuperáveis e, se faltou algo, a lacuna.
#[derive(Debug, serde::Serialize)]
pub struct Retomada {
    /// Eventos posteriores ao cursor, em ordem de sequência.
    pub eventos: Vec<EventEnvelope>,
    /// O que se perdeu, se algo se perdeu.
    pub lacuna: Option<Lacuna>,
    /// Última sequência numerada até agora (0 se nada foi publicado).
    pub ultima: u64,
}

// ---------------------------------------------------------------------------
// EventBus
// ---------------------------------------------------------------------------

/// Central event bus integrating typed events, topic routing, backpressure,
/// persistence, filtering, DLQ, schema validation and observability.
#[derive(Clone)]
/// Estrutura EventBus.
pub struct EventBus {
    inner: Arc<Inner>,
}

struct Inner {
    global_tx: broadcast::Sender<EventEnvelope>,
    subscribers: RwLock<HashMap<String, Subscriber>>,
    store: Option<Arc<EventStore>>,
    schema_registry: Arc<SchemaRegistry>,
    filter_cache: Arc<FilterCache>,
    metrics: RwLock<HashMap<String, Arc<TopicMetrics>>>,
    default_capacity: usize,
    default_strategy: BackpressureStrategy,
    #[allow(
        dead_code,
        reason = "limite de tentativas antes da fila de mortos, exposto na configuração"
    )]
    max_retries_before_dlq: u32,
    diario: Mutex<VecDeque<EventEnvelope>>,
    diario_cap: usize,
    seq_sem_store: AtomicU64,
}

impl EventBus {
    /// Create a new EventBus.
    ///
    /// * `capacity` – default broadcast channel size per subscriber.
    /// * `store` – optional persistent backend; pass `None` for in-memory only.
    pub fn new(capacity: usize, store: Option<EventStore>) -> Self {
        let (global_tx, _) = broadcast::channel(capacity.max(1));
        // Variante Self.
        Self {
            inner: Arc::new(Inner {
                global_tx,
                subscribers: RwLock::new(HashMap::new()),
                store: store.map(Arc::new),
                schema_registry: Arc::new(SchemaRegistry::new()),
                filter_cache: Arc::new(FilterCache::new()),
                metrics: RwLock::new(HashMap::new()),
                default_capacity: capacity,
                default_strategy: BackpressureStrategy::default(),
                max_retries_before_dlq: 3,
                diario: Mutex::new(VecDeque::new()),
                diario_cap: capacity.max(1).saturating_mul(4).max(1024),
                seq_sem_store: AtomicU64::new(1),
            }),
        }
    }

    // -- configuration ------------------------------------------------------

    /// Função with strategy.
    pub fn with_strategy(mut self, s: BackpressureStrategy) -> Self {
        Arc::get_mut(&mut self.inner).unwrap().default_strategy = s;
        self
    }

    /// Função with max retries.
    pub fn with_max_retries(mut self, n: u32) -> Self {
        Arc::get_mut(&mut self.inner)
            .unwrap()
            .max_retries_before_dlq = n;
        self
    }

    /// Define a capacidade do diário em memória (padrão: max(capacity * 4, 1024)).
    pub fn with_diario(mut self, n: usize) -> Self {
        Arc::get_mut(&mut self.inner).unwrap().diario_cap = n.max(1);
        self
    }

    // -- publishing ---------------------------------------------------------

    /// Publish a typed event on a hierarchical topic.
    pub async fn publish(
        &self,
        topic: impl Into<String>,
        event: ZylosEvent,
        schema_version: u32,
    ) -> Result<u64, LiveCommError> {
        let topic = topic.into();
        let span = info_span!("event_bus.publish", topic = %topic);
        async move {
            let event_type_name = match &event {
                ZylosEvent::AgentStateChanged(_) => "AgentStateChanged",
                ZylosEvent::TaskCompleted(_) => "TaskCompleted",
                ZylosEvent::MemoryUpdated(_) => "MemoryUpdated",
                ZylosEvent::ApprovalRequested(_) => "ApprovalRequested",
                ZylosEvent::DagProgressChanged(_) => "DagProgressChanged",
                ZylosEvent::SkillInvoked(_) => "SkillInvoked",
                ZylosEvent::Custom(c) => c.name.as_str(),
            };
            let payload_value =
                serde_json::to_value(&event).map_err(LiveCommError::Serialization)?;
            self.inner
                .schema_registry
                .validate(event_type_name, schema_version, &payload_value)
                .map_err(LiveCommError::InvalidEvent)?;

            let mut envelope = EventEnvelope::new(&topic, event, schema_version);

            let start = std::time::Instant::now();

            self.numerar_e_difundir(&mut envelope)?;

            let subs = self.inner.subscribers.read().await;
            let mut delivered = 0u64;
            for sub in subs.values() {
                if !topic_matches(&sub.topic_pattern, &topic) {
                    continue;
                }
                if let Some(ref f) = sub.filter {
                    if !f.matches(&envelope) {
                        continue;
                    }
                }
                match sub.tx.send(envelope.clone()) {
                    // Variante Ok.
                    Ok(_) => delivered += 1,
                    // Variante Err.
                    Err(_) => {
                        self.inc_drop(&topic).await;
                    }
                }
            }
            drop(subs);

            self.inc_publish(&topic).await;
            let elapsed = start.elapsed().as_micros() as u64;
            self.add_latency(&topic, elapsed).await;

            debug!(seq = envelope.sequence, delivered, "published");
            // Variante Ok.
            Ok(envelope.sequence)
        }
        .instrument(span)
        .await
    }

    // -- subscribing --------------------------------------------------------

    /// Subscribe to events matching a topic pattern (wildcards supported).
    pub async fn subscribe(
        &self,
        id: impl Into<String>,
        topic_pattern: impl Into<String>,
        filter_expr: Option<&str>,
    ) -> Result<broadcast::Receiver<EventEnvelope>, LiveCommError> {
        let id = id.into();
        let topic_pattern = topic_pattern.into();
        let filter = match filter_expr {
            // Variante Some.
            Some(expr) if !expr.is_empty() => Some(
                self.inner
                    .filter_cache
                    .get_or_compile(expr)
                    .map_err(LiveCommError::InvalidEvent)?,
            ),
            _ => None,
        };
        let (tx, rx) = broadcast::channel(self.inner.default_capacity);
        let sub = Subscriber {
            id: id.clone(),
            topic_pattern: topic_pattern.clone(),
            filter,
            tx,
            strategy: self.inner.default_strategy,
        };
        {
            let mut map = self.inner.subscribers.write().await;
            map.insert(id, sub);
        }
        self.inc_sub_count(&topic_pattern).await;
        // Variante Ok.
        Ok(rx)
    }

    /// Unsubscribe by id. Drops the per-subscriber sender so existing
    /// receivers immediately observe `RecvError::Closed` on next `recv()`.
    pub async fn unsubscribe(&self, id: &str) {
        let mut map = self.inner.subscribers.write().await;
        if let Some(sub) = map.remove(id) {
            // Explicitly drop the sender while still holding the write lock
            // to guarantee no concurrent publish can send after removal.
            drop(sub.tx);
            drop(map);
            self.dec_sub_count(&sub.topic_pattern).await;
        }
    }

    // -- replay -------------------------------------------------------------

    /// Função replay.
    pub fn replay(
        &self,
        topic: &str,
        last_sequence: u64,
        limit: u64,
    ) -> Result<Vec<EventEnvelope>, LiveCommError> {
        match &self.inner.store {
            // Variante Some.
            Some(store) => store
                .replay(topic, last_sequence, limit)
                .map_err(|e| LiveCommError::Persistence(e.to_string())),
            // Variante None.
            None => Ok(Vec::new()),
        }
    }

    // -- retomada ------------------------------------------------------------

    /// Retoma eventos perdidos a partir do `cursor` (última sequência vista pelo cliente, F46.3).
    /// Cursor 0 significa cliente novo: nada a retomar, sem lacuna. Quando o diário em memória (e o
    /// store, se houver) já não tem tudo o que veio depois do cursor, devolve o que sobrou e uma
    /// [`Lacuna`] explícita, em vez de fingir que nada se perdeu.
    pub fn retomar(&self, cursor: u64, limite: usize) -> Result<Retomada, LiveCommError> {
        let diario = self.inner.diario.lock().unwrap_or_else(|e| e.into_inner());
        let ultima = match diario.back() {
            Some(e) => e.sequence,
            None => match &self.inner.store {
                None => self.inner.seq_sem_store.load(Ordering::SeqCst) - 1,
                Some(store) => store
                    .ultima_sequencia()
                    .map_err(|e| LiveCommError::Persistence(e.to_string()))?,
            },
        };
        if cursor == 0 {
            return Ok(Retomada {
                eventos: Vec::new(),
                lacuna: None,
                ultima,
            });
        }
        if cursor > ultima {
            // O cliente viu sequências que este processo nunca deu: o servidor reiniciou.
            return Ok(Retomada {
                eventos: Vec::new(),
                lacuna: Some(Lacuna {
                    desde: cursor,
                    ate: cursor,
                    motivo: MotivoLacuna::Reinicio,
                }),
                ultima,
            });
        }
        let do_diario = |diario: &VecDeque<EventEnvelope>| -> Vec<EventEnvelope> {
            diario
                .iter()
                .filter(|e| e.sequence > cursor)
                .take(limite)
                .cloned()
                .collect()
        };
        match (diario.front(), &self.inner.store) {
            (Some(primeira), _) if primeira.sequence <= cursor + 1 => Ok(Retomada {
                eventos: do_diario(&diario),
                lacuna: None,
                ultima,
            }),
            (None, None) => Ok(Retomada {
                eventos: Vec::new(),
                lacuna: None,
                ultima,
            }),
            (_, Some(store)) => {
                drop(diario);
                let eventos = store
                    .replay_todos(cursor, limite as u64)
                    .map_err(|e| LiveCommError::Persistence(e.to_string()))?;
                let lacuna = eventos
                    .first()
                    .filter(|e| e.sequence > cursor + 1)
                    .map(|e| Lacuna {
                        desde: cursor,
                        ate: e.sequence - 1,
                        motivo: MotivoLacuna::Descartados,
                    });
                Ok(Retomada {
                    eventos,
                    lacuna,
                    ultima,
                })
            }
            (Some(primeira), None) => Ok(Retomada {
                lacuna: Some(Lacuna {
                    desde: cursor,
                    ate: primeira.sequence - 1,
                    motivo: MotivoLacuna::Descartados,
                }),
                eventos: do_diario(&diario),
                ultima,
            }),
        }
    }

    // -- dead letter queue --------------------------------------------------

    /// Função list dead letters.
    pub fn list_dead_letters(
        &self,
        limit: u32,
    ) -> Result<Vec<crate::event_persistence::DeadLetterEntry>, LiveCommError> {
        match &self.inner.store {
            // Variante Some.
            Some(store) => store
                .list_dead_letters(limit)
                .map_err(|e| LiveCommError::Persistence(e.to_string())),
            // Variante None.
            None => Ok(Vec::new()),
        }
    }

    /// Função ack dead letter.
    pub fn ack_dead_letter(&self, id: &str) -> Result<bool, LiveCommError> {
        match &self.inner.store {
            // Variante Some.
            Some(store) => store
                .ack_dead_letter(id)
                .map_err(|e| LiveCommError::Persistence(e.to_string())),
            // Variante None.
            None => Ok(false),
        }
    }

    // -- schema registry access ---------------------------------------------

    /// Função schema registry.
    pub fn schema_registry(&self) -> &SchemaRegistry {
        &self.inner.schema_registry
    }

    // -- observability ------------------------------------------------------

    /// Função topic metrics.
    pub async fn topic_metrics(&self, topic: &str) -> Option<Arc<TopicMetrics>> {
        let map = self.inner.metrics.read().await;
        map.get(topic).cloned()
    }

    /// Função receiver count.
    pub fn receiver_count(&self) -> usize {
        self.inner.global_tx.receiver_count()
    }

    // -- backward-compatible API (AgUiEvent) --------------------------------

    /// Publish a legacy AgUiEvent on the global broadcast channel.
    /// Wraps the event in a Custom ZylosEvent for compatibility with existing callers.
    pub fn publish_agui(&self, event: crate::agui::AgUiEvent) -> Result<usize, LiveCommError> {
        let mut envelope = EventEnvelope::new(
            "agui.legacy",
            ZylosEvent::Custom(crate::event_types::CustomEvent {
                name: "AgUiEvent".into(),
                payload: serde_json::to_value(&event).unwrap_or_default(),
            }),
            1,
        );
        // Sem ninguém ouvindo agora não é falha: o evento já ficou no diário com sequência e
        // quem reconectar recebe pela retomada (F46.3). Devolver erro aqui levaria quem chamou
        // a publicar de novo e duplicar o evento.
        self.numerar_e_difundir(&mut envelope)
    }

    /// Dá a sequência ao envelope (do store, se houver, senão do contador), guarda no diário e
    /// manda no canal global, tudo sob o mesmo lock: a ordem de entrega bate com a ordem das
    /// sequências e a retomada (F46.3) nunca vê um buraco que não existe. Devolve quantos
    /// receptores o canal global tinha.
    fn numerar_e_difundir(&self, envelope: &mut EventEnvelope) -> Result<usize, LiveCommError> {
        let mut diario = self.inner.diario.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref store) = self.inner.store {
            store
                .append(envelope)
                .map_err(|e| LiveCommError::Persistence(e.to_string()))?;
        } else {
            envelope.sequence = self.inner.seq_sem_store.fetch_add(1, Ordering::SeqCst);
        }
        while diario.len() >= self.inner.diario_cap {
            diario.pop_front();
        }
        diario.push_back(envelope.clone());
        Ok(self.inner.global_tx.send(envelope.clone()).unwrap_or(0))
    }

    /// Subscribe to the raw global broadcast stream (legacy AgUiEvent consumers).
    /// Returns a BroadcastStream wrapping EventEnvelope; callers can extract the
    /// original AgUiEvent from the Custom payload if needed.
    pub fn subscribe_legacy(&self) -> tokio_stream::wrappers::BroadcastStream<EventEnvelope> {
        tokio_stream::wrappers::BroadcastStream::new(self.inner.global_tx.subscribe())
    }

    /// Subscribe with a filter predicate on EventEnvelope (legacy API shim).
    pub fn subscribe_filtered_legacy<F>(
        &self,
        filter: F,
    ) -> impl futures::Stream<
        Item = Result<EventEnvelope, tokio_stream::wrappers::errors::BroadcastStreamRecvError>,
    > + Send
           + 'static
    where
        F: Fn(&EventEnvelope) -> bool + Clone + Send + 'static,
    {
        use futures::StreamExt;
        let stream = tokio_stream::wrappers::BroadcastStream::new(self.inner.global_tx.subscribe());
        stream.filter_map(move |item| {
            let f = filter.clone();
            async move {
                match item {
                    // Variante Ok.
                    Ok(env) if f(&env) => Some(Ok(env)),
                    // Variante Ok.
                    Ok(_) => None,
                    // Variante Err.
                    Err(e) => Some(Err(e)),
                }
            }
        })
    }

    // -- internal helpers ---------------------------------------------------

    async fn get_or_create_metrics(&self, topic: &str) -> Arc<TopicMetrics> {
        {
            let map = self.inner.metrics.read().await;
            if let Some(m) = map.get(topic) {
                return m.clone();
            }
        }
        let mut map = self.inner.metrics.write().await;
        map.entry(topic.to_string())
            .or_insert_with(|| Arc::new(TopicMetrics::default()))
            .clone()
    }

    async fn inc_publish(&self, topic: &str) {
        let m = self.get_or_create_metrics(topic).await;
        m.publish_count.fetch_add(1, Ordering::Relaxed);
    }

    async fn inc_drop(&self, topic: &str) {
        let m = self.get_or_create_metrics(topic).await;
        m.drop_count.fetch_add(1, Ordering::Relaxed);
    }

    async fn add_latency(&self, topic: &str, us: u64) {
        let m = self.get_or_create_metrics(topic).await;
        m.latency_sum_us.fetch_add(us, Ordering::Relaxed);
    }

    async fn inc_sub_count(&self, topic: &str) {
        let m = self.get_or_create_metrics(topic).await;
        m.subscriber_count.fetch_add(1, Ordering::Relaxed);
    }

    async fn dec_sub_count(&self, topic: &str) {
        let m = self.get_or_create_metrics(topic).await;
        m.subscriber_count.fetch_sub(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_types::{AgentStateChanged, TaskCompleted};

    fn make_bus() -> EventBus {
        let store = EventStore::open(":memory:").unwrap();
        EventBus::new(64, Some(store))
    }

    #[tokio::test]
    async fn test_publish_and_subscribe_topic_match() {
        let bus = make_bus();
        let mut rx = bus.subscribe("s1", "agents.*.state", None).await.unwrap();

        bus.publish(
            "agents.a1.state",
            ZylosEvent::AgentStateChanged(AgentStateChanged {
                agent_id: "a1".into(),
                previous_state: "idle".into(),
                new_state: "running".into(),
                reason: None,
            }),
            1,
        )
        .await
        .unwrap();

        let env = rx.recv().await.unwrap();
        assert_eq!(env.topic, "agents.a1.state");
    }

    #[tokio::test]
    async fn test_topic_wildcard_no_match() {
        let bus = make_bus();
        let mut rx = bus.subscribe("s1", "tasks.*.progress", None).await.unwrap();

        bus.publish(
            "agents.a1.state",
            ZylosEvent::AgentStateChanged(AgentStateChanged {
                agent_id: "a1".into(),
                previous_state: "idle".into(),
                new_state: "running".into(),
                reason: None,
            }),
            1,
        )
        .await
        .unwrap();

        let result = tokio::time::timeout(std::time::Duration::from_millis(50), rx.recv()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_filter_expression() {
        let bus = make_bus();
        let mut rx = bus
            .subscribe(
                "s1",
                "agents.**",
                Some(r#"event_type == "AgentStateChanged""#),
            )
            .await
            .unwrap();

        bus.publish(
            "agents.a1.state",
            ZylosEvent::AgentStateChanged(AgentStateChanged {
                agent_id: "a1".into(),
                previous_state: "idle".into(),
                new_state: "running".into(),
                reason: None,
            }),
            1,
        )
        .await
        .unwrap();

        bus.publish(
            "agents.a1.done",
            ZylosEvent::TaskCompleted(TaskCompleted {
                task_id: "t1".into(),
                agent_id: "a1".into(),
                outcome: "ok".into(),
                duration_ms: 10,
                profundidade: 0,
            }),
            1,
        )
        .await
        .unwrap();

        let env = rx.recv().await.unwrap();
        assert_eq!(env.topic, "agents.a1.state");

        let result = tokio::time::timeout(std::time::Duration::from_millis(50), rx.recv()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_replay_from_persistence() {
        let bus = make_bus();

        for i in 0..3 {
            bus.publish(
                "agents.a1.state",
                ZylosEvent::AgentStateChanged(AgentStateChanged {
                    agent_id: "a1".into(),
                    previous_state: format!("s{}", i),
                    new_state: format!("s{}", i + 1),
                    reason: None,
                }),
                1,
            )
            .await
            .unwrap();
        }

        let replayed = bus.replay("agents.a1.state", 0, 10).unwrap();
        assert_eq!(replayed.len(), 3);
        assert_eq!(replayed[0].sequence, 1);
        assert_eq!(replayed[2].sequence, 3);

        let from_2 = bus.replay("agents.a1.state", 2, 10).unwrap();
        assert_eq!(from_2.len(), 1);
        assert_eq!(from_2[0].sequence, 3);
    }

    #[tokio::test]
    async fn test_schema_validation_rejects_unknown_version() {
        let bus = make_bus();
        let result = bus
            .publish(
                "agents.a1.state",
                ZylosEvent::AgentStateChanged(AgentStateChanged {
                    agent_id: "a1".into(),
                    previous_state: "i".into(),
                    new_state: "r".into(),
                    reason: None,
                }),
                999,
            )
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_unsubscribe_stops_delivery() {
        let bus = make_bus();
        let mut rx = bus.subscribe("s1", "agents.**", None).await.unwrap();

        bus.publish(
            "agents.a1.state",
            ZylosEvent::AgentStateChanged(AgentStateChanged {
                agent_id: "a1".into(),
                previous_state: "i".into(),
                new_state: "r".into(),
                reason: None,
            }),
            1,
        )
        .await
        .unwrap();
        assert!(rx.recv().await.is_ok());

        bus.unsubscribe("s1").await;

        bus.publish(
            "agents.a1.state",
            ZylosEvent::AgentStateChanged(AgentStateChanged {
                agent_id: "a1".into(),
                previous_state: "r".into(),
                new_state: "done".into(),
                reason: None,
            }),
            1,
        )
        .await
        .unwrap();

        // After unsubscribe, the per-subscriber sender is dropped,
        // so recv() returns RecvError::Closed immediately.
        let result = rx.recv().await;
        assert!(
            result.is_err(),
            "Expected RecvError::Closed after unsubscribe"
        );
    }

    /// F62.10: um ouvinte que se descadastra no meio de uma rajada não faz os outros
    /// perderem nem receberem em dobro, e ele mesmo recebe um prefixo sem repetição.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn ouvinte_que_sai_no_meio_nao_atrapalha_os_outros() {
        const TOTAL: usize = 40;
        const SAI_DEPOIS_DE: usize = 5;
        let bus = make_bus();
        let mut tarefas = Vec::new();
        for i in 0..5 {
            let id = format!("s{i}");
            let mut rx = bus.subscribe(id.clone(), "agents.**", None).await.unwrap();
            let bus = bus.clone();
            tarefas.push(tokio::spawn(async move {
                let mut vistos = Vec::new();
                while let Ok(env) = rx.recv().await {
                    let ZylosEvent::AgentStateChanged(ev) = env.payload else {
                        panic!("evento inesperado");
                    };
                    vistos.push(ev.new_state.parse::<usize>().unwrap());
                    if id == "s2" && vistos.len() == SAI_DEPOIS_DE {
                        bus.unsubscribe(&id).await;
                    }
                    if vistos.len() == TOTAL {
                        break;
                    }
                }
                (id, vistos)
            }));
        }
        for n in 0..TOTAL {
            bus.publish(
                "agents.a1.state",
                ZylosEvent::AgentStateChanged(AgentStateChanged {
                    agent_id: "a1".into(),
                    previous_state: "x".into(),
                    new_state: n.to_string(),
                    reason: None,
                }),
                1,
            )
            .await
            .unwrap();
            tokio::task::yield_now().await;
        }
        for t in tarefas {
            let (id, vistos) = t.await.unwrap();
            if id == "s2" {
                assert!(vistos.len() >= SAI_DEPOIS_DE, "{id}: {vistos:?}");
                assert_eq!(vistos, (0..vistos.len()).collect::<Vec<_>>(), "{id}");
            } else {
                assert_eq!(vistos, (0..TOTAL).collect::<Vec<_>>(), "{id}");
            }
        }
        assert_eq!(bus.inner.subscribers.read().await.len(), 4);
    }

    #[tokio::test]
    async fn test_retomar_sem_lacuna() {
        let bus = EventBus::new(64, None);
        for i in 0..3 {
            bus.publish(
                "agents.a1.state",
                ZylosEvent::AgentStateChanged(AgentStateChanged {
                    agent_id: "a1".into(),
                    previous_state: format!("s{}", i),
                    new_state: format!("s{}", i + 1),
                    reason: None,
                }),
                1,
            )
            .await
            .unwrap();
        }
        let r = bus.retomar(1, 10).unwrap();
        assert!(r.lacuna.is_none());
        assert_eq!(r.eventos.len(), 2);
        assert_eq!(r.eventos[0].sequence, 2);
        assert_eq!(r.eventos[1].sequence, 3);
    }

    #[tokio::test]
    async fn test_retomar_diario_estourado_lacuna() {
        let bus = EventBus::new(64, None).with_diario(2);
        for i in 0..4 {
            bus.publish(
                "agents.a1.state",
                ZylosEvent::AgentStateChanged(AgentStateChanged {
                    agent_id: "a1".into(),
                    previous_state: format!("s{}", i),
                    new_state: format!("s{}", i + 1),
                    reason: None,
                }),
                1,
            )
            .await
            .unwrap();
        }
        let r = bus.retomar(1, 10).unwrap();
        let lac = r.lacuna.expect("esperava lacuna");
        assert_eq!(lac.desde, 1);
        assert_eq!(lac.ate, 2);
        assert_eq!(r.eventos.len(), 2);
        assert_eq!(r.eventos[0].sequence, 3);
        assert_eq!(r.eventos[1].sequence, 4);
    }

    #[tokio::test]
    async fn test_retomar_cursor_zero() {
        let bus = EventBus::new(64, None);
        bus.publish(
            "agents.a1.state",
            ZylosEvent::AgentStateChanged(AgentStateChanged {
                agent_id: "a1".into(),
                previous_state: "i".into(),
                new_state: "r".into(),
                reason: None,
            }),
            1,
        )
        .await
        .unwrap();
        let r = bus.retomar(0, 10).unwrap();
        assert!(r.eventos.is_empty());
        assert!(r.lacuna.is_none());
    }

    #[tokio::test]
    async fn test_retomar_sequencias_contiguas_sem_store() {
        let bus = EventBus::new(64, None);
        for i in 0..5 {
            bus.publish(
                "agents.a1.state",
                ZylosEvent::AgentStateChanged(AgentStateChanged {
                    agent_id: "a1".into(),
                    previous_state: format!("s{}", i),
                    new_state: format!("s{}", i + 1),
                    reason: None,
                }),
                1,
            )
            .await
            .unwrap();
        }
        let r = bus.retomar(2, 10).unwrap();
        assert!(r.lacuna.is_none());
        assert_eq!(r.eventos.len(), 3);
        for (idx, ev) in r.eventos.iter().enumerate() {
            assert_eq!(ev.sequence, 3 + idx as u64);
        }
    }

    fn estado(i: u32) -> ZylosEvent {
        ZylosEvent::AgentStateChanged(AgentStateChanged {
            agent_id: "a1".into(),
            previous_state: format!("s{i}"),
            new_state: format!("s{}", i + 1),
            reason: None,
        })
    }

    #[tokio::test]
    async fn retomar_depois_de_reinicio_avisa_e_nao_esconde_o_ao_vivo() {
        let bus = EventBus::new(16, None);
        bus.publish("agents.a1.state", estado(0), 1).await.unwrap();
        // Cliente diz ter visto a 50, mas este processo só numerou a 1.
        let r = bus.retomar(50, 10).unwrap();
        assert!(r.eventos.is_empty());
        assert_eq!(r.ultima, 1);
        let l = r.lacuna.expect("reinício vira lacuna");
        assert_eq!(l.motivo, MotivoLacuna::Reinicio);
    }

    #[tokio::test]
    async fn retomar_usa_o_store_quando_o_diario_nao_cobre() {
        let bus = EventBus::new(16, Some(EventStore::open(":memory:").unwrap())).with_diario(2);
        for i in 0..5 {
            bus.publish("agents.a1.state", estado(i), 1).await.unwrap();
        }
        let r = bus.retomar(1, 10).unwrap();
        assert!(r.lacuna.is_none(), "o store tem tudo");
        let seqs: Vec<u64> = r.eventos.iter().map(|e| e.sequence).collect();
        assert_eq!(seqs, vec![2, 3, 4, 5]);
    }

    #[tokio::test]
    async fn processo_novo_com_o_mesmo_store_retoma_do_disco_e_detecta_cursor_adiante() {
        let caminho = std::env::temp_dir().join(format!("zylos-f46-3-{}.db", uuid::Uuid::new_v4()));
        {
            let bus = EventBus::new(16, Some(EventStore::open(&caminho).unwrap()));
            for i in 0..3 {
                bus.publish("agents.a1.state", estado(i), 1).await.unwrap();
            }
        }
        // Outro processo: diário vazio, mesmo arquivo.
        let bus = EventBus::new(16, Some(EventStore::open(&caminho).unwrap()));
        let r = bus.retomar(1, 10).unwrap();
        assert!(r.lacuna.is_none());
        assert_eq!(
            r.eventos.iter().map(|e| e.sequence).collect::<Vec<_>>(),
            vec![2, 3]
        );
        let r = bus.retomar(10, 10).unwrap();
        assert_eq!(r.ultima, 3);
        assert_eq!(r.lacuna.map(|l| l.motivo), Some(MotivoLacuna::Reinicio));
        let _ = std::fs::remove_file(&caminho);
    }
}
