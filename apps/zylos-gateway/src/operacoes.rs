//! Chave de operação (F39.77 + F39.106): duplo clique, retry de rede ou o mesmo pedido
//! repetido nunca aplica duas vezes.
//!
//! O cliente manda `Idempotency-Key` num pedido que muda estado. O primeiro roda; a repetição
//! com o mesmo corpo devolve a resposta guardada, com `idempotent-replayed: true` e
//! `"deduplicado": true` no JSON, sem rodar de novo. A mesma chave com outro corpo é recusada
//! (422) e a repetição enquanto o primeiro ainda roda também (409). Só respostas 2xx ficam
//! guardadas (um erro pode ser tentado de novo) e fluxos SSE nunca ficam. O escopo é a pessoa
//! (tenant e dono), o método e o caminho: a chave de um não esbarra na de outro.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use dashmap::mapref::entry::Entry;
use dashmap::DashMap;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::execucoes_api::problema_simples;
use crate::identidade::Identidade;

/// Cabeçalho da resposta repetida (não rodou de novo).
pub const CABECALHO_REPETIDA: &str = "idempotent-replayed";
/// Cabeçalho do pedido com a chave de operação.
pub const CABECALHO_CHAVE: &str = "idempotency-key";

const LIMITE_CORPO_PEDIDO: usize = 1 << 20;
const LIMITE_CORPO_RESPOSTA: usize = 4 << 20;
const INTERVALO_LIMPEZA: Duration = Duration::from_secs(60);
const TAMANHO_MAXIMO_CHAVE: usize = 200;
/// Teto de operações guardadas: cheio (mesmo depois de limpar), o pedido roda sem guarda.
const MAXIMO_ENTRADAS: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Escopo {
    tenant: String,
    dono: String,
    metodo: Method,
    caminho: String,
    chave: String,
}

#[derive(Debug, Clone)]
enum Estado {
    EmAndamento,
    Pronta {
        hash: String,
        status: StatusCode,
        cabecalhos: HeaderMap,
        corpo: Bytes,
        quando: Instant,
    },
}

/// As operações já feitas (ou em curso), por escopo.
#[derive(Debug)]
pub struct Operacoes {
    validade: Duration,
    exigir: bool,
    estados: Arc<DashMap<Escopo, Estado>>,
    ultima_limpeza: Mutex<Instant>,
}

impl Operacoes {
    pub fn nova(validade: Duration) -> Self {
        Operacoes {
            validade,
            exigir: false,
            estados: Arc::new(DashMap::new()),
            ultima_limpeza: Mutex::new(Instant::now()),
        }
    }

    /// Recusa `POST .../executar` sem chave (400 `chave-operacao-ausente`).
    pub fn exigindo_em_executar(mut self, sim: bool) -> Self {
        self.exigir = sim;
        self
    }

    /// Validade de 24 h; `ZYLOS_EXIGIR_CHAVE_OPERACAO=1` exige a chave ao executar.
    pub fn do_ambiente() -> Self {
        let exigir = std::env::var("ZYLOS_EXIGIR_CHAVE_OPERACAO").is_ok_and(|v| v == "1");
        Self::nova(Duration::from_secs(24 * 3600)).exigindo_em_executar(exigir)
    }

    /// Tira as respostas vencidas, no máximo uma vez por minuto (ou já, se `agora`).
    fn limpar(&self, agora: bool) {
        {
            let Ok(mut ultima) = self.ultima_limpeza.lock() else {
                return;
            };
            if !agora && ultima.elapsed() < INTERVALO_LIMPEZA {
                return;
            }
            *ultima = Instant::now();
        }
        let validade = self.validade;
        self.estados.retain(|_, e| match e {
            Estado::Pronta { quando, .. } => quando.elapsed() < validade,
            Estado::EmAndamento => true,
        });
    }
}

/// Tira o `EmAndamento` se o pedido for abandonado no meio (cliente desconectou).
struct Sentinela {
    estados: Arc<DashMap<Escopo, Estado>>,
    escopo: Escopo,
    armada: bool,
}

impl Drop for Sentinela {
    fn drop(&mut self) {
        if self.armada {
            self.estados.remove(&self.escopo);
        }
    }
}

fn invalida(detalhe: &str) -> Response {
    problema_simples(
        StatusCode::BAD_REQUEST,
        "chave-operacao-invalida",
        "Chave de operação inválida",
        detalhe.into(),
    )
}

/// A resposta guardada (status, cabeçalhos e corpo), marcada como repetida.
fn repetida(status: StatusCode, cabecalhos: &HeaderMap, corpo: &Bytes) -> Response {
    let json = cabecalhos
        .get(header::CONTENT_TYPE)
        .and_then(|c| c.to_str().ok())
        .is_some_and(|c| c.contains("json"));
    let corpo = match serde_json::from_slice::<Value>(corpo) {
        Ok(Value::Object(mut m)) if json => {
            m.insert("deduplicado".into(), Value::Bool(true));
            Bytes::from(Value::Object(m).to_string())
        }
        _ => corpo.clone(),
    };
    let mut r = Response::new(Body::from(corpo));
    *r.status_mut() = status;
    *r.headers_mut() = cabecalhos.clone();
    // O corpo pode ter ganhado o campo `deduplicado`: o tamanho é recalculado.
    r.headers_mut().remove(header::CONTENT_LENGTH);
    r.headers_mut()
        .insert(CABECALHO_REPETIDA, HeaderValue::from_static("true"));
    r
}

/// Middleware (`from_fn_with_state`) da chave de operação.
pub async fn guardar(State(op): State<Arc<Operacoes>>, req: Request, next: Next) -> Response {
    let metodo = req.method().clone();
    if !matches!(
        metodo,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    ) {
        return next.run(req).await;
    }
    let caminho = req.uri().path().to_owned();
    let Some(chave) = req.headers().get(CABECALHO_CHAVE).cloned() else {
        if op.exigir && caminho.ends_with("/executar") {
            return problema_simples(
                StatusCode::BAD_REQUEST,
                "chave-operacao-ausente",
                "Chave de operação ausente",
                "mande o cabeçalho Idempotency-Key para executar".into(),
            );
        }
        return next.run(req).await;
    };
    let chave = chave.as_bytes();
    if chave.is_empty() || chave.len() > TAMANHO_MAXIMO_CHAVE {
        return invalida("a chave deve ter de 1 a 200 caracteres");
    }
    if !chave.iter().all(|b| (0x21..=0x7E).contains(b)) {
        return invalida("a chave só pode ter caracteres ASCII visíveis, sem espaço");
    }
    let chave = String::from_utf8_lossy(chave).into_owned();
    let Some(quem) = req.extensions().get::<Identidade>().cloned() else {
        return next.run(req).await;
    };
    op.limpar(false);
    if op.estados.len() >= MAXIMO_ENTRADAS {
        op.limpar(true);
        if op.estados.len() >= MAXIMO_ENTRADAS {
            tracing::warn!("chave de operação: guarda cheia, pedido roda sem deduplicar");
            return next.run(req).await;
        }
    }

    let (partes, corpo) = req.into_parts();
    let Ok(bytes) = axum::body::to_bytes(corpo, LIMITE_CORPO_PEDIDO).await else {
        return problema_simples(
            StatusCode::PAYLOAD_TOO_LARGE,
            "pedido-grande-demais",
            "Pedido grande demais",
            "o corpo passa de 1 MiB".into(),
        );
    };
    let hash = hex::encode(Sha256::digest(&bytes));
    let req = Request::from_parts(partes, Body::from(bytes));
    let escopo = Escopo {
        tenant: quem.tenant,
        dono: quem.dono,
        metodo,
        caminho,
        chave,
    };

    // Conferir e reservar numa operação só: dois pedidos iguais não passam juntos.
    match op.estados.entry(escopo.clone()) {
        Entry::Vacant(v) => {
            v.insert(Estado::EmAndamento);
        }
        Entry::Occupied(mut o) => match o.get() {
            Estado::EmAndamento => {
                return problema_simples(
                    StatusCode::CONFLICT,
                    "operacao-em-andamento",
                    "Operação em andamento",
                    "o mesmo pedido ainda está rodando".into(),
                )
            }
            Estado::Pronta { quando, .. } if quando.elapsed() >= op.validade => {
                o.insert(Estado::EmAndamento);
            }
            Estado::Pronta { hash: h, .. } if *h != hash => {
                return problema_simples(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "chave-operacao-reusada",
                    "Chave de operação já usada",
                    "esta chave já foi usada com outro pedido".into(),
                )
            }
            Estado::Pronta {
                status,
                cabecalhos,
                corpo,
                ..
            } => return repetida(*status, cabecalhos, corpo),
        },
    }
    let mut sentinela = Sentinela {
        estados: op.estados.clone(),
        escopo: escopo.clone(),
        armada: true,
    };

    let resp = next.run(req).await;
    let sse = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|c| c.contains("text/event-stream"));
    // Corpo sem tamanho declarado (fluxo) ou grande demais não é lido: a resposta passa
    // intacta e a reserva sai.
    let cabe = axum::body::HttpBody::size_hint(resp.body())
        .exact()
        .is_some_and(|n| n <= LIMITE_CORPO_RESPOSTA as u64);
    if !resp.status().is_success() || sse || !cabe {
        // A sentinela tira a reserva: quem pediu pode tentar de novo.
        return resp;
    }
    let (partes, corpo) = resp.into_parts();
    let Ok(bytes) = axum::body::to_bytes(corpo, LIMITE_CORPO_RESPOSTA).await else {
        return problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "resposta-ilegivel",
            "Resposta ilegível",
            "a resposta não pôde ser guardada para repetir".into(),
        );
    };
    op.estados.insert(
        escopo,
        Estado::Pronta {
            hash,
            status: partes.status,
            cabecalhos: partes.headers.clone(),

            corpo: bytes.clone(),
            quando: Instant::now(),
        },
    );
    sentinela.armada = false;
    Response::from_parts(partes, Body::from(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use axum::{Json, Router};
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;

    type Contador = State<Arc<AtomicUsize>>;

    fn mais_um(c: &AtomicUsize) -> usize {
        c.fetch_add(1, Ordering::SeqCst) + 1
    }

    async fn x(State(c): Contador) -> (StatusCode, Json<Value>) {
        (StatusCode::ACCEPTED, Json(json!({ "n": mais_um(&c) })))
    }

    async fn erro(State(c): Contador) -> StatusCode {
        mais_um(&c);
        StatusCode::UNPROCESSABLE_ENTITY
    }

    async fn lento(State(c): Contador) -> Json<Value> {
        tokio::time::sleep(Duration::from_millis(200)).await;
        mais_um(&c);
        Json(json!({}))
    }

    async fn sse(State(c): Contador) -> Response {
        mais_um(&c);
        let mut r = Response::new(Body::from("data: x\n\n"));
        r.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/event-stream"),
        );
        r
    }

    async fn identidade(mut req: Request, next: Next) -> Response {
        let mut quem = Identidade::local();
        if let Some(d) = req.headers().get("x-dono").and_then(|v| v.to_str().ok()) {
            quem.dono = d.to_string();
        }
        req.extensions_mut().insert(quem);
        next.run(req).await
    }

    fn app(op: Operacoes) -> (Router, Arc<AtomicUsize>) {
        let c = Arc::new(AtomicUsize::new(0));
        let r = Router::new()
            .route("/x", post(x))
            .route("/erro", post(erro))
            .route("/lento", post(lento))
            .route(
                "/bots/a/executar",
                post(|| async { (StatusCode::ACCEPTED, Json(json!({}))) }),
            )
            .route("/sse", post(sse))
            .with_state(c.clone())
            .layer(axum::middleware::from_fn_with_state(Arc::new(op), guardar))
            .layer(axum::middleware::from_fn(identidade));
        (r, c)
    }

    fn hora() -> Operacoes {
        Operacoes::nova(Duration::from_secs(3600))
    }

    async fn pedir(
        app: &Router,
        caminho: &str,
        chave: Option<&[u8]>,
        corpo: &str,
        dono: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut b = Request::builder()
            .method(Method::POST)
            .uri(caminho)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(k) = chave {
            b = b.header(CABECALHO_CHAVE, HeaderValue::from_bytes(k).unwrap());
        }
        if let Some(d) = dono {
            b = b.header("x-dono", d);
        }
        let r = app
            .clone()
            .oneshot(b.body(Body::from(corpo.to_string())).unwrap())
            .await
            .unwrap();
        let (s, h) = (r.status(), r.headers().clone());
        let bytes = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (s, h, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    #[tokio::test]
    async fn repetir_devolve_a_mesma_resposta_sem_rodar() {
        let (a, c) = app(hora());
        let (s1, h1, v1) = pedir(&a, "/x", Some(b"k1"), "{}", None).await;
        let (s2, h2, v2) = pedir(&a, "/x", Some(b"k1"), "{}", None).await;
        assert_eq!((s1, s2), (StatusCode::ACCEPTED, StatusCode::ACCEPTED));
        assert_eq!((v1["n"].clone(), v2["n"].clone()), (json!(1), json!(1)));
        assert!(h1.get(CABECALHO_REPETIDA).is_none());
        assert!(v1.get("deduplicado").is_none());
        assert_eq!(h2[CABECALHO_REPETIDA], "true");
        assert_eq!(v2["deduplicado"], true);
        assert_eq!(c.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn mesma_chave_com_outro_corpo_e_recusada() {
        let (a, c) = app(hora());
        assert_eq!(
            pedir(&a, "/x", Some(b"k"), r#"{"a":1}"#, None).await.0,
            StatusCode::ACCEPTED
        );
        let (s, _, v) = pedir(&a, "/x", Some(b"k"), r#"{"a":2}"#, None).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(v["type"]
            .as_str()
            .unwrap()
            .ends_with("chave-operacao-reusada"));
        assert_eq!(c.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn sem_chave_roda_sempre() {
        let (a, c) = app(hora());
        pedir(&a, "/x", None, "{}", None).await;
        let (_, _, v) = pedir(&a, "/x", None, "{}", None).await;
        assert_eq!(v["n"], 2);
        assert_eq!(c.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_chave_de_um_nao_esbarra_na_de_outro() {
        let (a, c) = app(hora());
        pedir(&a, "/x", Some(b"k"), "{}", Some("ana")).await;
        let (_, h, v) = pedir(&a, "/x", Some(b"k"), "{}", Some("bia")).await;
        assert_eq!(v["n"], 2);
        assert!(h.get(CABECALHO_REPETIDA).is_none());
        assert_eq!(c.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn erro_nao_fica_guardado() {
        let (a, c) = app(hora());
        for _ in 0..2 {
            let (s, _, _) = pedir(&a, "/erro", Some(b"k"), "{}", None).await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        }
        assert_eq!(c.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn dois_iguais_ao_mesmo_tempo_rodam_uma_vez() {
        let (a, c) = app(hora());
        let (r1, r2) = tokio::join!(
            pedir(&a, "/lento", Some(b"k"), "{}", None),
            pedir(&a, "/lento", Some(b"k"), "{}", None),
        );
        let mut s = [r1.0, r2.0];
        s.sort();
        assert_eq!(s, [StatusCode::OK, StatusCode::CONFLICT]);
        assert_eq!(c.load(Ordering::SeqCst), 1);
        // Terminado o primeiro, a repetição vem guardada.
        let (s3, h3, _) = pedir(&a, "/lento", Some(b"k"), "{}", None).await;
        assert_eq!(s3, StatusCode::OK);
        assert_eq!(h3[CABECALHO_REPETIDA], "true");
    }

    #[tokio::test]
    async fn executar_pode_exigir_a_chave() {
        let (a, _) = app(hora().exigindo_em_executar(true));
        let (s, _, v) = pedir(&a, "/bots/a/executar", None, "{}", None).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert!(v["type"]
            .as_str()
            .unwrap()
            .ends_with("chave-operacao-ausente"));
        let (s, _, _) = pedir(&a, "/bots/a/executar", Some(b"k"), "{}", None).await;
        assert_eq!(s, StatusCode::ACCEPTED);
        // As outras rotas seguem sem chave.
        assert_eq!(
            pedir(&a, "/x", None, "{}", None).await.0,
            StatusCode::ACCEPTED
        );
    }

    #[tokio::test]
    async fn sse_nunca_fica_guardado() {
        let (a, c) = app(hora());
        pedir(&a, "/sse", Some(b"k"), "", None).await;
        let (s, h, _) = pedir(&a, "/sse", Some(b"k"), "", None).await;
        assert_eq!(s, StatusCode::OK);
        assert!(h.get(CABECALHO_REPETIDA).is_none());
        assert_eq!(c.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn chave_invalida_e_recusada() {
        let (a, c) = app(hora());
        let longa = vec![b'a'; 201];
        for k in [&b"a b"[..], "ação".as_bytes(), &longa] {
            let (s, _, v) = pedir(&a, "/x", Some(k), "{}", None).await;
            assert_eq!(s, StatusCode::BAD_REQUEST, "{k:?}");
            assert!(v["type"]
                .as_str()
                .unwrap()
                .ends_with("chave-operacao-invalida"));
        }
        assert_eq!(c.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn repetida_guarda_os_cabecalhos() {
        let c = Arc::new(AtomicUsize::new(0));
        let a = Router::new()
            .route(
                "/loc",
                post(|State(c): Contador| async move {
                    mais_um(&c);
                    (
                        StatusCode::CREATED,
                        [(header::LOCATION, "/coisas/1")],
                        Json(json!({"id": 1})),
                    )
                }),
            )
            .with_state(c.clone())
            .layer(axum::middleware::from_fn_with_state(
                Arc::new(hora()),
                guardar,
            ))
            .layer(axum::middleware::from_fn(identidade));
        pedir(&a, "/loc", Some(b"k"), "{}", None).await;
        let (s, h, v) = pedir(&a, "/loc", Some(b"k"), "{}", None).await;
        assert_eq!(s, StatusCode::CREATED);
        assert_eq!(h[header::LOCATION], "/coisas/1");
        assert_eq!(v, json!({"id": 1, "deduplicado": true}));
        assert_eq!(c.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn resposta_vencida_roda_de_novo() {
        let (a, c) = app(Operacoes::nova(Duration::ZERO));
        pedir(&a, "/x", Some(b"k"), "{}", None).await;
        let (_, h, v) = pedir(&a, "/x", Some(b"k"), "{}", None).await;
        assert_eq!(v["n"], 2);
        assert!(h.get(CABECALHO_REPETIDA).is_none());
        assert_eq!(c.load(Ordering::SeqCst), 2);
    }
}
