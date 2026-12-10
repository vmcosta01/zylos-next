//! Visor quadro a quadro das execuções (F25.1m), estilo rerun.
//!
//! - `GET /execucoes/:id/quadros`: as capturas da execução em ordem (cada uma com o passo, a
//!   ferramenta e o instante desde o começo) e as métricas de cada passo no mesmo eixo de tempo
//!   (duração, tokens, custo), para o cockpit desenhar a linha do tempo sincronizada.
//! - `GET /execucoes/:id/quadros/:arquivo`: a imagem.
//!
//! As imagens são gravadas pelo agente ([`zylos_agente::capturas`]) na pasta `.capturas` do
//! tenant, ao lado dos instantâneos.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_agente::{capturas, Execucao, TipoPasso};

use crate::execucoes_api::{nao_encontrada, problema_simples, visivel, ExecucoesState};
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/execucoes/:id/quadros", get(listar))
        .route("/execucoes/:id/quadros/:arquivo", get(imagem))
}

fn tipo(t: &TipoPasso) -> &'static str {
    match t {
        TipoPasso::Pensamento => "pensamento",
        TipoPasso::Ferramenta => "ferramenta",
        TipoPasso::Aprovacao => "aprovacao",
        TipoPasso::Compactacao => "compactacao",
        TipoPasso::Coordenacao => "coordenacao",
        TipoPasso::Verificacao => "verificacao",
        TipoPasso::Gancho => "gancho",
        TipoPasso::Modo => "modo",
    }
}

/// Quadros e métricas de uma execução (puro, testado).
pub fn montar(e: &Execucao) -> Value {
    let t = |d: chrono::DateTime<chrono::Utc>| (d - e.criada_em).num_milliseconds().max(0);
    let mut quadros = Vec::new();
    let mut metricas = Vec::new();
    for p in &e.passos {
        let ferramenta = p.detalhe["nome"].as_str().unwrap_or_default();
        let inicio = t(p.inicio);
        let duracao = p
            .fim
            .map(|f| (f - p.inicio).num_milliseconds().max(0))
            .unwrap_or(0);
        if let Some(cs) = p.detalhe["capturas"].as_array() {
            for c in cs.iter().filter_map(Value::as_str) {
                quadros.push(json!({
                    "indice": quadros.len(),
                    "passo": p.numero,
                    "ferramenta": ferramenta,
                    // A imagem é o resultado: vale o fim do passo.
                    "t_ms": inicio + duracao,
                    "arquivo": c,
                    "erro": p.detalhe["erro"].as_bool().unwrap_or(false),
                }));
            }
        }
        let uso = p.uso.as_ref();
        metricas.push(json!({
            "passo": p.numero,
            "tipo": tipo(&p.tipo),
            "ferramenta": (!ferramenta.is_empty()).then_some(ferramenta),
            "t_ms": inicio,
            "duracao_ms": duracao,
            "tokens_entrada": uso.map(|u| u.entrada).unwrap_or(0),
            "tokens_saida": uso.map(|u| u.saida).unwrap_or(0),
            "custo_usd": p.custo_usd,
        }));
    }
    let total = e
        .passos
        .iter()
        .filter_map(|p| p.fim.or(Some(p.inicio)))
        .map(t)
        .max()
        .unwrap_or(0);
    json!({
        "execucao_id": e.id,
        "duracao_ms": total,
        "quadros": quadros,
        "metricas": metricas,
    })
}

async fn listar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let v = match entrada.execucao.lock() {
        Ok(e) => montar(&e),
        Err(_) => return nao_encontrada(&id),
    };
    Json(v).into_response()
}

async fn imagem(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, arquivo)): Path<(String, String)>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let Ok(tenant) = entrada.execucao.lock().map(|e| e.tenant.clone()) else {
        return nao_encontrada(&id);
    };
    let raiz = st.espacos_do_tenant(&tenant).join(".capturas");
    let nome = arquivo.clone();
    match tokio::task::spawn_blocking(move || capturas::ler(&raiz, &id, &nome)).await {
        Ok(Ok(b)) => (
            [
                (header::CONTENT_TYPE, capturas::mime_de(&arquivo)),
                (header::CACHE_CONTROL, "private, max-age=86400, immutable"),
            ],
            b,
        )
            .into_response(),
        Ok(Err(e)) => {
            let status = match e.kind() {
                std::io::ErrorKind::InvalidInput => StatusCode::BAD_REQUEST,
                _ => StatusCode::NOT_FOUND,
            };
            problema_simples(status, "quadro", "Quadro", e.to_string())
        }
        Err(_) => problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "quadro",
            "Quadro",
            "tarefa interrompida".into(),
        ),
    }
}
