use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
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

        let em_curso = EM_CURSO.lock().ok().and_then(|g| g.clone());
        let mut resultado = Vec::new();
        for instancia in zylos_ferramentas::navegador::todas() {
            for (id, ociosa_s) in instancia.abas().await {
                let guardas = guardas_da_aba(&id, em_curso.as_ref());
                resultado.push(InfoSessao {
                    id,
                    ocioso_desde: agora.saturating_sub(ociosa_s as i64),
                    bytes_cache: BYTES_POR_ABA,
                    hibernada: false,
                    guardas,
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

/// Diz se a execução ainda não terminou: a aba dela não é ociosa, mesmo parada esperando a
/// pessoa aprovar.
type EmCurso = Arc<dyn Fn(&str) -> bool + Send + Sync>;
static EM_CURSO: Mutex<Option<EmCurso>> = Mutex::new(None);

fn guardas_da_aba(id: &str, em_curso: Option<&EmCurso>) -> Guardas {
    Guardas {
        turno_ativo: em_curso.is_some_and(|f| f(id)),
        ..Default::default()
    }
}

/// As metas do ambiente; o que não veio (ou não é número) fica no padrão, nunca em zero: com
/// zero segundos de ociosidade, toda página aberta fechava na varredura seguinte.
fn metas_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Metas {
    let numero = |n: &str| ambiente(n).and_then(|v| v.trim().parse::<u64>().ok());
    let padrao = Metas::default();
    Metas {
        ocioso_s: numero("ZYLOS_HIBERNAR_OCIOSO_S").unwrap_or(padrao.ocioso_s),
        sessao_bytes: numero("ZYLOS_META_SESSAO_MB")
            .map_or(padrao.sessao_bytes, |mb| mb.saturating_mul(1024 * 1024)),
        primeira_tecla_ms: numero("ZYLOS_META_TECLA_MS").unwrap_or(padrao.primeira_tecla_ms),
    }
}

/// Metas gravadas pela tela, em minutos e megabytes, como chegam no corpo do `PUT`.
#[derive(Debug, Deserialize)]
struct MetasDaTela {
    ocioso_min: u64,
    sessao_mb: u64,
    primeira_tecla_ms: u64,
}

/// Converte as metas da tela para as unidades do monitor, validando as faixas.
fn metas_da_tela(m: &MetasDaTela) -> Result<Metas, String> {
    if !(1..=1440).contains(&m.ocioso_min) {
        return Err("O tempo parado precisa ficar entre 1 e 1440 minutos.".to_string());
    }
    if !(1..=4096).contains(&m.sessao_mb) {
        return Err("A memória por conversa precisa ficar entre 1 e 4096 MB.".to_string());
    }
    if !(10..=5000).contains(&m.primeira_tecla_ms) {
        return Err("O tempo da tecla precisa ficar entre 10 e 5000 milissegundos.".to_string());
    }
    Ok(Metas {
        ocioso_s: m.ocioso_min.saturating_mul(60),
        sessao_bytes: m.sessao_mb.saturating_mul(1024 * 1024),
        primeira_tecla_ms: m.primeira_tecla_ms,
    })
}

/// Metas iniciais do monitor: o arquivo gravado pela tela vale; sem arquivo, o ambiente;
/// arquivo ilegível ou fora dos limites, avisa e cai no ambiente.
fn metas_iniciais(arquivo: &Path, ambiente: &dyn Fn(&str) -> Option<String>) -> Metas {
    let Ok(conteudo) = std::fs::read(arquivo) else {
        return metas_do_ambiente(ambiente);
    };
    let Ok(m) = serde_json::from_slice::<Metas>(&conteudo) else {
        tracing::warn!(caminho = %arquivo.display(), "metas gravadas ilegíveis; usando o ambiente");
        return metas_do_ambiente(ambiente);
    };
    if !(1..=1440 * 60).contains(&m.ocioso_s)
        || !(1..=4096 * 1024 * 1024).contains(&m.sessao_bytes)
        || !(10..=5000).contains(&m.primeira_tecla_ms)
    {
        tracing::warn!(caminho = %arquivo.display(), "metas gravadas fora dos limites; usando o ambiente");
        return metas_do_ambiente(ambiente);
    }
    m
}

/// Caminho do arquivo de metas gravadas pela tela.
fn caminho_metas() -> std::path::PathBuf {
    zylos_pensar::casa_zylos(&|n| std::env::var(n).ok()).join("desempenho.json")
}

static MONITOR: OnceLock<Arc<Monitor>> = OnceLock::new();
static PARAR_TX: OnceLock<watch::Sender<bool>> = OnceLock::new();

/// Obtém ou cria o monitor global com metas do arquivo gravado ou do ambiente.
pub fn monitor() -> Arc<Monitor> {
    MONITOR
        .get_or_init(|| {
            let metas = metas_iniciais(&caminho_metas(), &|n| std::env::var(n).ok());
            Arc::new(Monitor::novo(metas).com_fonte(Arc::new(FonteNavegador)))
        })
        .clone()
}

/// Inicia o ciclo automático de varredura a cada 10 segundos. `em_curso` diz se a execução
/// de um id ainda não terminou.
pub fn ligar(em_curso: impl Fn(&str) -> bool + Send + Sync + 'static) {
    // O gateway que subiu por último manda: o anterior, no mesmo processo, já acabou.
    if let Ok(mut g) = EM_CURSO.lock() {
        *g = Some(Arc::new(em_curso));
    }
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
        .route("/desempenho/metas", put(put_metas))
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
        o.insert("pode_mudar".into(), json!(quem.administra_a_instalacao()));
    }
    Json(v).into_response()
}

/// Grava as metas pela tela e aplica no monitor, só depois de gravadas.
async fn put_metas(quem: Identidade, Json(m): Json<MetasDaTela>) -> Response {
    if !quem.administra_a_instalacao() {
        return recusa(
            StatusCode::FORBIDDEN,
            "administração da instalação necessária",
        );
    }
    let metas = match metas_da_tela(&m) {
        Ok(metas) => metas,
        Err(t) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "erro": t, "detail": t })),
            )
                .into_response();
        }
    };
    let caminho = caminho_metas();
    if let Some(pasta) = caminho.parent() {
        if let Err(e) = std::fs::create_dir_all(pasta) {
            return recusa(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("falha ao criar pasta: {e}"),
            );
        }
    }
    let Ok(conteudo) = serde_json::to_vec(&metas) else {
        return recusa(
            StatusCode::INTERNAL_SERVER_ERROR,
            "falha ao serializar metas",
        );
    };
    if let Err(e) = zylos_pensar::escrita_segura::gravar_atomico(&caminho, &conteudo, 3) {
        return recusa(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("falha ao gravar metas: {e}"),
        );
    }
    monitor().mudar_metas(metas);
    (StatusCode::OK, Json(json!({ "metas": metas }))).into_response()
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
    fn sem_ajuste_no_ambiente_a_pagina_tem_o_prazo_padrao() {
        assert_eq!(metas_do_ambiente(&|_| None), Metas::default());
        assert_eq!(metas_do_ambiente(&|_| Some("abc".into())), Metas::default());
        let m = metas_do_ambiente(&|n| (n == "ZYLOS_HIBERNAR_OCIOSO_S").then(|| "60".into()));
        assert_eq!(m.ocioso_s, 60);
        assert_eq!(m.sessao_bytes, Metas::default().sessao_bytes);
    }

    #[test]
    fn aba_de_execucao_em_curso_nao_hiberna() {
        let em_curso: EmCurso = Arc::new(|id| id == "esperando");
        assert!(!guardas_da_aba("esperando", Some(&em_curso)).livre());
        assert!(guardas_da_aba("acabou", Some(&em_curso)).livre());
        assert!(guardas_da_aba("esperando", None).livre());
    }

    #[test]
    fn metas_da_tela_convertem_e_validam() {
        let m = MetasDaTela {
            ocioso_min: 5,
            sessao_mb: 15,
            primeira_tecla_ms: 100,
        };
        assert_eq!(
            metas_da_tela(&m).unwrap(),
            Metas {
                ocioso_s: 300,
                sessao_bytes: 15 * 1024 * 1024,
                primeira_tecla_ms: 100,
            }
        );
        assert_eq!(
            metas_da_tela(&MetasDaTela { ocioso_min: 0, ..m }).unwrap_err(),
            "O tempo parado precisa ficar entre 1 e 1440 minutos."
        );
        assert_eq!(
            metas_da_tela(&MetasDaTela {
                sessao_mb: 4097,
                ..m
            })
            .unwrap_err(),
            "A memória por conversa precisa ficar entre 1 e 4096 MB."
        );
        assert_eq!(
            metas_da_tela(&MetasDaTela {
                primeira_tecla_ms: 9,
                ..m
            })
            .unwrap_err(),
            "O tempo da tecla precisa ficar entre 10 e 5000 milissegundos."
        );
    }

    #[test]
    fn metas_iniciais_le_arquivo_e_cai_no_ambiente() {
        let pasta = std::env::temp_dir().join(format!(
            "zylos-metas-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("desempenho.json");
        let ambiente = |n: &str| (n == "ZYLOS_HIBERNAR_OCIOSO_S").then(|| "60".into());

        assert_eq!(metas_iniciais(&arquivo, &ambiente).ocioso_s, 60);

        std::fs::write(
            &arquivo,
            serde_json::to_vec(&Metas {
                ocioso_s: 120,
                sessao_bytes: 32 * 1024 * 1024,
                primeira_tecla_ms: 250,
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            metas_iniciais(&arquivo, &ambiente),
            Metas {
                ocioso_s: 120,
                sessao_bytes: 32 * 1024 * 1024,
                primeira_tecla_ms: 250,
            }
        );

        std::fs::write(&arquivo, b"nao e json").unwrap();
        assert_eq!(metas_iniciais(&arquivo, &ambiente).ocioso_s, 60);

        std::fs::write(
            &arquivo,
            serde_json::to_vec(&Metas {
                ocioso_s: 0,
                sessao_bytes: 15 * 1024 * 1024,
                primeira_tecla_ms: 100,
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(metas_iniciais(&arquivo, &ambiente).ocioso_s, 60);

        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn percentis_dados_fixos() {
        let mut dados = vec![10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
        let (med, p95) = percentis(&mut dados);
        assert_eq!(med, 55);
        assert_eq!(p95, 100);
    }
}
