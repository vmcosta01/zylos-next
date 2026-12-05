use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{
        sse::{Event, Sse},
        IntoResponse, Response,
    },
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use tokio::sync::Mutex;

// -----------------------------------------------------------------------------
// Configuração pública
// -----------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Config {
    pub modelo: String,
    pub tokens_resposta: u32,
    pub tokens_por_segundo: f64,
    pub prefill_tokens_por_segundo: f64,
    pub tokens_em_cache: u32,
    pub tempo_carga: Duration,
    pub resposta_fixa: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            modelo: "falso-7b".to_string(),
            tokens_resposta: 16,
            tokens_por_segundo: 200.0,
            prefill_tokens_por_segundo: 2000.0,
            tokens_em_cache: 0,
            tempo_carga: Duration::ZERO,
            resposta_fixa: None,
        }
    }
}

// -----------------------------------------------------------------------------
// Contadores / tempos esperados
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Contadores {
    pub pedidos_chat: u64,
    pub sonos: u64,
    pub despertares: u64,
    pub dormindo: bool,
    pub carregando: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tempos {
    pub prompt_n: u32,
    pub prompt_ms: f64,
    pub predicted_n: u32,
    pub predicted_ms: f64,
}

pub fn tempos_esperados(cfg: &Config, tokens_prompt: u32) -> Tempos {
    let prompt_efetivo = tokens_prompt.saturating_sub(cfg.tokens_em_cache);
    let prompt_ms = (prompt_efetivo as f64 / cfg.prefill_tokens_por_segundo) * 1000.0;
    let predicted_ms = (cfg.tokens_resposta as f64 / cfg.tokens_por_segundo) * 1000.0;
    Tempos {
        prompt_n: tokens_prompt,
        prompt_ms,
        predicted_n: cfg.tokens_resposta,
        predicted_ms,
    }
}

// -----------------------------------------------------------------------------
// Estado interno
// -----------------------------------------------------------------------------

struct EstadoInterno {
    cfg: Config,
    carregando: bool,
    dormindo: bool,
    instante_carga: Instant,
    pedidos_chat: u64,
    sonos: u64,
    despertares: u64,
}

type EstadoCompartilhado = Arc<Mutex<EstadoInterno>>;

// -----------------------------------------------------------------------------
// Servidor
// -----------------------------------------------------------------------------

pub struct ModeloFalso {
    handle: tokio::task::JoinHandle<()>,
    addr: SocketAddr,
    estado: EstadoCompartilhado,
}

impl ModeloFalso {
    pub async fn iniciar(cfg: Config) -> std::io::Result<ModeloFalso> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;

        let carregando_inicial = cfg.tempo_carga > Duration::ZERO;
        let estado = Arc::new(Mutex::new(EstadoInterno {
            cfg: cfg.clone(),
            carregando: carregando_inicial,
            dormindo: false,
            instante_carga: Instant::now(),
            pedidos_chat: 0,
            sonos: 0,
            despertares: 0,
        }));

        let app = app_router(estado.clone());

        let estado_clone = estado.clone();
        let handle = tokio::spawn(async move {
            if let Err(e) = axum::serve(listener, app.into_make_service()).await {
                eprintln!("servidor falso terminou com erro: {e}");
            }
            let _ = estado_clone;
        });

        let servidor = ModeloFalso {
            handle,
            addr,
            estado,
        };

        Ok(servidor)
    }

    pub fn base(&self) -> String {
        format!("http://127.0.0.1:{}", self.addr.port())
    }

    pub fn endereco_v1(&self) -> String {
        format!("{}/v1", self.base())
    }

    pub fn contadores(&self) -> Contadores {
        // Sem bloquear: tentamos pegar o lock; se não der, devolvemos default.
        match self.estado.try_lock() {
            Ok(guard) => Contadores {
                pedidos_chat: guard.pedidos_chat,
                sonos: guard.sonos,
                despertares: guard.despertares,
                dormindo: guard.dormindo,
                carregando: guard.carregando
                    && guard.instante_carga.elapsed() < guard.cfg.tempo_carga,
            },
            Err(_) => Contadores::default(),
        }
    }
}

impl Drop for ModeloFalso {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

// -----------------------------------------------------------------------------
// Router
// -----------------------------------------------------------------------------

fn app_router(estado: EstadoCompartilhado) -> Router {
    Router::new()
        .route("/health", get(rota_health))
        .route("/v1/models", get(rota_models))
        .route("/v1/chat/completions", post(rota_chat))
        .route("/sleep", post(rota_sleep))
        .route("/wake_up", post(rota_wake_up))
        .route("/is_sleeping", get(rota_is_sleeping))
        .with_state(estado)
}

// -----------------------------------------------------------------------------
// Helpers de estado
// -----------------------------------------------------------------------------

/// Retorna o "status" atual considerando tempo de carga.
async fn status_atual(estado: &EstadoCompartilhado) -> (&'static str, bool) {
    let guard = estado.lock().await;
    if guard.dormindo {
        return ("sleeping", true);
    }
    if guard.carregando && guard.instante_carga.elapsed() < guard.cfg.tempo_carga {
        return ("loading", true);
    }
    ("ok", false)
}

fn contar_tokens_prompt(mensagens: &[serde_json::Value]) -> u32 {
    let mut soma: u32 = 0;
    for msg in mensagens {
        if let Some(c) = msg.get("content").and_then(|v| v.as_str()) {
            soma = soma.saturating_add(c.len() as u32);
        }
    }
    let tokens = (soma as f64 / 4.0).ceil() as u32;
    std::cmp::max(1, tokens)
}

// -----------------------------------------------------------------------------
// Rotas
// -----------------------------------------------------------------------------

async fn rota_health(State(estado): State<EstadoCompartilhado>) -> Response {
    let (status, _) = status_atual(&estado).await;
    let body = serde_json::json!({ "status": status });
    match status {
        "ok" => (StatusCode::OK, Json(body)).into_response(),
        _ => (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response(),
    }
}

async fn rota_models(State(estado): State<EstadoCompartilhado>) -> Json<serde_json::Value> {
    let modelo = {
        let guard = estado.lock().await;
        guard.cfg.modelo.clone()
    };
    Json(serde_json::json!({
        "object": "list",
        "data": [{ "id": modelo, "object": "model" }]
    }))
}

#[derive(Deserialize)]
struct ChatRequest {
    messages: Option<Vec<serde_json::Value>>,
    stream: Option<bool>,
    max_tokens: Option<u32>,
}

async fn rota_chat(
    State(estado): State<EstadoCompartilhado>,
    Json(req): Json<ChatRequest>,
) -> Response {
    // Verifica estado antes de processar.
    {
        let mut guard = estado.lock().await;
        // Atualiza carregando se o tempo já passou.
        if guard.carregando && guard.instante_carga.elapsed() >= guard.cfg.tempo_carga {
            guard.carregando = false;
        }
        if guard.dormindo {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": { "message": "dormindo" } })),
            )
                .into_response();
        }
        if guard.carregando {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": { "message": "carregando o modelo" } })),
            )
                .into_response();
        }
        guard.pedidos_chat = guard.pedidos_chat.saturating_add(1);
    }

    let mensagens = req.messages.unwrap_or_default();
    let tokens_prompt = contar_tokens_prompt(&mensagens);

    let (cfg, max_tokens_req) = {
        let guard = estado.lock().await;
        (guard.cfg.clone(), req.max_tokens)
    };

    let mut tokens_resposta = cfg.tokens_resposta;
    if let Some(limite) = max_tokens_req {
        if limite < tokens_resposta {
            tokens_resposta = limite;
        }
    }

    // Timings
    let prompt_efetivo = tokens_prompt.saturating_sub(cfg.tokens_em_cache);
    let prompt_ms = (prompt_efetivo as f64 / cfg.prefill_tokens_por_segundo) * 1000.0;
    let predicted_ms = (tokens_resposta as f64 / cfg.tokens_por_segundo) * 1000.0;

    let conteudo_final = construir_conteudo(&cfg, tokens_resposta);
    let stream = req.stream.unwrap_or(false);

    if stream {
        let cfg_clone = cfg.clone();
        let estado_clone = estado.clone();
        let stream = async_stream::stream! {
            // Chunk de role
            let role_chunk = serde_json::json!({
                "id": "falso-1",
                "object": "chat.completion.chunk",
                "model": cfg_clone.modelo,
                "choices": [{
                    "index": 0,
                    "delta": { "role": "assistant" },
                    "finish_reason": null
                }],
                "timings": {
                    "prompt_n": tokens_prompt,
                    "prompt_ms": prompt_ms,
                    "predicted_n": tokens_resposta,
                    "predicted_ms": predicted_ms,
                    "prompt_per_second": if prompt_ms > 0.0 { (tokens_prompt as f64 * 1000.0) / prompt_ms } else { 0.0 },
                    "predicted_per_second": if predicted_ms > 0.0 { (tokens_resposta as f64 * 1000.0) / predicted_ms } else { 0.0 }
                }
            });
            yield Ok::<_, std::convert::Infallible>(
                Event::default().data(serde_json::to_string(&role_chunk).unwrap())
            );

            // Espera prefill
            if prompt_ms > 0.0 {
                tokio::time::sleep(Duration::from_secs_f64(prompt_ms / 1000.0)).await;
            }

            // Tokens
            let tokens = quebrar_em_tokens(&cfg_clone, tokens_resposta);
            let intervalo = Duration::from_secs_f64(1.0 / cfg_clone.tokens_por_segundo);
            for tok in tokens {
                let chunk = serde_json::json!({
                    "id": "falso-1",
                    "object": "chat.completion.chunk",
                    "model": cfg_clone.modelo,
                    "choices": [{
                        "index": 0,
                        "delta": { "content": tok },
                        "finish_reason": null
                    }]
                });
                yield Ok(Event::default().data(serde_json::to_string(&chunk).unwrap()));
                tokio::time::sleep(intervalo).await;
            }

            // Chunk final
            let final_chunk = serde_json::json!({
                "id": "falso-1",
                "object": "chat.completion.chunk",
                "model": cfg_clone.modelo,
                "choices": [{
                    "index": 0,
                    "delta": {},
                    "finish_reason": "stop"
                }],
                "timings": {
                    "prompt_n": tokens_prompt,
                    "prompt_ms": prompt_ms,
                    "predicted_n": tokens_resposta,
                    "predicted_ms": predicted_ms,
                    "prompt_per_second": if prompt_ms > 0.0 { (tokens_prompt as f64 * 1000.0) / prompt_ms } else { 0.0 },
                    "predicted_per_second": if predicted_ms > 0.0 { (tokens_resposta as f64 * 1000.0) / predicted_ms } else { 0.0 }
                }
            });
            yield Ok(Event::default().data(serde_json::to_string(&final_chunk).unwrap()));

            // [DONE]
            yield Ok(Event::default().data("[DONE]"));

            // Mantém o estado vivo até o stream terminar
            let _ = estado_clone;
        };

        Sse::new(stream).into_response()
    } else {
        // Não-streaming: aguarda tempo total e responde
        let tempo_total = Duration::from_secs_f64((prompt_ms + predicted_ms) / 1000.0);
        tokio::time::sleep(tempo_total).await;

        let resposta = serde_json::json!({
            "id": "falso-1",
            "object": "chat.completion",
            "model": cfg.modelo,
            "choices": [{
                "index": 0,
                "message": { "role": "assistant", "content": conteudo_final },
                "finish_reason": "stop"
            }],
            "usage": {
                "prompt_tokens": tokens_prompt,
                "completion_tokens": tokens_resposta,
                "total_tokens": tokens_prompt + tokens_resposta
            },
            "timings": {
                "prompt_n": tokens_prompt,
                "prompt_ms": prompt_ms,
                "predicted_n": tokens_resposta,
                "predicted_ms": predicted_ms,
                "prompt_per_second": if prompt_ms > 0.0 { (tokens_prompt as f64 * 1000.0) / prompt_ms } else { 0.0 },
                "predicted_per_second": if predicted_ms > 0.0 { (tokens_resposta as f64 * 1000.0) / predicted_ms } else { 0.0 }
            }
        });
        Json(resposta).into_response()
    }
}

fn construir_conteudo(cfg: &Config, n: u32) -> String {
    if let Some(ref fixo) = cfg.resposta_fixa {
        fixo.clone()
    } else {
        let mut s = String::new();
        for i in 0..n {
            s.push_str(&format!("tok{i} "));
        }
        s
    }
}

fn quebrar_em_tokens(cfg: &Config, n: u32) -> Vec<String> {
    if let Some(ref fixo) = cfg.resposta_fixa {
        fixo.split_whitespace().map(|s| format!("{s} ")).collect()
    } else {
        (0..n).map(|i| format!("tok{i} ")).collect()
    }
}

#[derive(Deserialize)]
struct SleepQuery {
    #[allow(dead_code)]
    level: Option<u32>,
}

async fn rota_sleep(
    State(estado): State<EstadoCompartilhado>,
    Query(_q): Query<SleepQuery>,
) -> StatusCode {
    let mut guard = estado.lock().await;
    guard.dormindo = true;
    guard.sonos = guard.sonos.saturating_add(1);
    StatusCode::OK
}

async fn rota_wake_up(State(estado): State<EstadoCompartilhado>) -> StatusCode {
    let mut guard = estado.lock().await;
    guard.dormindo = false;
    guard.carregando = true;
    guard.instante_carga = Instant::now();
    guard.despertares = guard.despertares.saturating_add(1);
    StatusCode::OK
}

async fn rota_is_sleeping(State(estado): State<EstadoCompartilhado>) -> Json<serde_json::Value> {
    let dormindo = {
        let guard = estado.lock().await;
        guard.dormindo
    };
    Json(serde_json::json!({ "is_sleeping": dormindo }))
}
