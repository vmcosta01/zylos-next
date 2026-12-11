use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::sync::OnceLock;
use tokio::sync::watch;
use zylos_agente::hibernacao::{Guardas, Hibernavel, InfoSessao, Metas, Monitor};

use crate::identidade::Identidade;

/// Estimativa conservadora de memória por aba do Chromium.
const BYTES_POR_ABA: u64 = 40 * 1024 * 1024;

/// Fonte de sessões baseada no navegador interno.
struct FonteNavegador;

#[async_trait::async_trait]
impl Hibernavel for FonteNavegador {
    fn nome(&self) -> &str {
        "navegador"
    }

    async fn sessoes(&self) -> Vec<InfoSessao> {
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let mut resultado = Vec::new();
        for instancia in zylos_ferramentas::navegador::todas() {
            for (id, ociosa_s) in instancia.abas().await {
                resultado.push(InfoSessao {
                    id,
                    ocioso_desde: agora.saturating_sub(ociosa_s as i64),
                    bytes_cache: BYTES_POR_ABA,
                    hibernada: false,
                    guardas: Guardas::default(),
                });
            }
        }
        resultado
    }

    async fn hibernar(&self, id: &str) -> u64 {
        for instancia in zylos_ferramentas::navegador::todas() {
            if instancia.hibernar(id).await {
                return BYTES_POR_ABA;
            }
        }
        0
    }
}

static MONITOR: OnceLock<Arc<Monitor>> = OnceLock::new();
static PARAR_TX: OnceLock<watch::Sender<bool>> = OnceLock::new();

/// Metas do ambiente; o que não vier vale o padrão de [`Metas`]. Antes, sem as variáveis,
/// tudo virava 0: aba do navegador ociosa há 0 s já hibernava, e a varredura de 10 s fechava
/// a página entre um `navegador.abrir` e o `navegador.retrato` seguinte (aceite com modelo
/// real: "nenhuma página aberta" cinco vezes seguidas).
fn metas_do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Metas {
    let padrao = Metas::default();
    let numero = |nome: &str| get(nome).and_then(|v| v.trim().parse::<u64>().ok());
    Metas {
        ocioso_s: numero("ZYLOS_HIBERNAR_OCIOSO_S").unwrap_or(padrao.ocioso_s),
        sessao_bytes: numero("ZYLOS_META_SESSAO_MB")
            .map(|mb| mb.saturating_mul(1024 * 1024))
            .unwrap_or(padrao.sessao_bytes),
        primeira_tecla_ms: numero("ZYLOS_META_TECLA_MS").unwrap_or(padrao.primeira_tecla_ms),
    }
}

/// Obtém ou cria o monitor global com metas vindas do ambiente.
pub fn monitor() -> Arc<Monitor> {
    MONITOR
        .get_or_init(|| {
            let metas = metas_do_ambiente(&|k| std::env::var(k).ok());
            Arc::new(Monitor::novo(metas).com_fonte(Arc::new(FonteNavegador)))
        })
        .clone()
}

/// Inicia o ciclo automático de varredura a cada 10 segundos.
pub fn ligar() {
    let (tx, rx) = watch::channel(false);
    let _ = PARAR_TX.set(tx);
    let m = monitor();
    tokio::spawn(async move {
        m.rodar(Duration::from_secs(10), rx).await;
    });
}

/// Rotas de desempenho e hibernação.
pub fn router<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/desempenho", get(get_desempenho))
        .route("/desempenho/varrer", post(post_varrer))
        .route("/desempenho/latencia", get(get_latencia))
}

fn recusa(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "erro": msg.into() }))).into_response()
}

/// Retorna o relatório atual de uso de memória e sessões.
async fn get_desempenho(quem: Identidade) -> Response {
    if !quem.pode_executar() {
        return recusa(StatusCode::FORBIDDEN, "permissão insuficiente");
    }
    let rel = monitor().relatorio().await;
    let medido_em = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut v = serde_json::to_value(rel).unwrap_or_else(|_| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("medido_em".into(), json!(medido_em));
    }
    Json(v).into_response()
}

/// Força uma varredura imediata de hibernação.
async fn post_varrer(quem: Identidade) -> Response {
    if !quem.pode_aprovar() {
        return recusa(StatusCode::FORBIDDEN, "aprovação necessária");
    }
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let varredura = monitor().varrer(agora).await;
    (StatusCode::OK, Json(varredura)).into_response()
}

/// Mede a latência interna do gateway (serialização + yield).
async fn get_latencia(quem: Identidade) -> Response {
    if !quem.pode_executar() {
        return recusa(StatusCode::FORBIDDEN, "permissão insuficiente");
    }
    let meta_ms = monitor().metas().primeira_tecla_ms;
    let mut amostras = Vec::with_capacity(200);
    for _ in 0..200 {
        let inicio = Instant::now();
        let evento = json!({ "tipo": "tecla", "codigo": "Enter" });
        let s = serde_json::to_vec(&evento).unwrap_or_default();
        let _: Value = serde_json::from_slice(&s).unwrap_or(Value::Null);
        tokio::task::yield_now().await;
        amostras.push(inicio.elapsed().as_micros() as u64);
    }
    let (mediana_us, p95_us) = percentis(&mut amostras);
    let dentro_da_meta = p95_us <= meta_ms * 1000;
    (
        StatusCode::OK,
        Json(json!({
            "amostras": 200,
            "mediana_us": mediana_us,
            "p95_us": p95_us,
            "meta_ms": meta_ms,
            "dentro_da_meta": dentro_da_meta,
        })),
    )
        .into_response()
}

/// Calcula mediana e p95 de um slice ordenável.
fn percentis(v: &mut [u64]) -> (u64, u64) {
    if v.is_empty() {
        return (0, 0);
    }
    v.sort_unstable();
    let len = v.len();
    let mediana = if len.is_multiple_of(2) {
        (v[len / 2 - 1] + v[len / 2]) / 2
    } else {
        v[len / 2]
    };
    let idx_p95 = ((len as f64) * 0.95).ceil() as usize;
    let p95 = v[idx_p95.saturating_sub(1).min(len - 1)];
    (mediana, p95)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn sem_variaveis_vale_o_padrao_e_nao_zero() {
        let m = metas_do_ambiente(&|_| None);
        assert_eq!(m, Metas::default());
        assert_eq!(m.ocioso_s, 300);
        let m = metas_do_ambiente(&|k| (k == "ZYLOS_HIBERNAR_OCIOSO_S").then(|| "60".into()));
        assert_eq!(m.ocioso_s, 60);
        assert_eq!(m.sessao_bytes, Metas::default().sessao_bytes);
    }
    use zylos_agente::hibernacao::{Guardas, Hibernavel, InfoSessao, Metas, Monitor};

    struct FonteFalsa {
        ociosa: AtomicBool,
    }

    #[async_trait::async_trait]
    impl Hibernavel for FonteFalsa {
        fn nome(&self) -> &str {
            "falsa"
        }

        async fn sessoes(&self) -> Vec<InfoSessao> {
            if self.ociosa.load(Ordering::SeqCst) {
                vec![InfoSessao {
                    id: "aba-1".into(),
                    ocioso_desde: 0,
                    bytes_cache: BYTES_POR_ABA,
                    hibernada: false,
                    guardas: Guardas::default(),
                }]
            } else {
                vec![]
            }
        }

        async fn hibernar(&self, id: &str) -> u64 {
            if id == "aba-1" {
                self.ociosa.store(false, Ordering::SeqCst);
                BYTES_POR_ABA
            } else {
                0
            }
        }
    }

    #[tokio::test]
    async fn varrer_hiberna_aba_ociosa() {
        let fonte = Arc::new(FonteFalsa {
            ociosa: AtomicBool::new(true),
        });
        let metas = Metas {
            ocioso_s: 0,
            sessao_bytes: BYTES_POR_ABA,
            primeira_tecla_ms: 100,
        };
        let mon = Arc::new(Monitor::novo(metas).com_fonte(fonte.clone()));
        let varredura = mon.varrer(1000).await;
        assert!(!varredura.hibernadas.is_empty());
        assert!(!fonte.ociosa.load(Ordering::SeqCst));
    }

    #[test]
    fn percentis_dados_fixos() {
        let mut dados = vec![10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
        let (med, p95) = percentis(&mut dados);
        assert_eq!(med, 55);
        assert_eq!(p95, 100);
    }
}
