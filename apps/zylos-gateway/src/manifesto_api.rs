//! Documentos do manifesto do próprio zylos (F33 trilha C, crate `zylos-documentos`).
//!
//! - `GET /api/v1/manifesto/documentos`: o índice em 5 famílias (33.14), com o resumo por
//!   família, os pares `.md` ↔ `.runbook.yaml` e os obrigatórios da camada 5.
//! - `GET /api/v1/manifesto/deriva`: o relatório do auditor de deriva (33.16) e quantos erros
//!   são novos em relação à linha de base `docs/deriva/base.txt`.
//! - `POST /api/v1/manifesto/sugerir` `{incidente, limite?}`: os documentos operacionais que
//!   combinam com um incidente (primeiro passo do ciclo de correção, 33.15). O SOAR usa a mesma
//!   busca e anexa as sugestões a cada incidente (`documentos` no incidente).
//!
//! - `GET /api/v1/manifesto/publicacao`: a versão no ar e os itens que esperam correção
//!   (F39.107 e F39.108), da pasta `publicado` da casa do zylos.
//!
//! Nas outras rotas, a pasta é a do repositório: `ZYLOS_MANIFESTO_DIR`, ou a pasta atual quando ela tem
//! `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`. Sem pasta, as rotas respondem 404 dizendo isso.

use std::path::PathBuf;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_documentos::{deriva, Incidente, Indice};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// O manifesto que marca a raiz do repositório.
const MARCA: &str = "docs/CONCEITOS-DESENVOLVIMENTO-IA.md";

/// A pasta do repositório com os documentos, se houver.
pub fn raiz() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("ZYLOS_MANIFESTO_DIR") {
        let p = PathBuf::from(d);
        return p.join(MARCA).exists().then_some(p);
    }
    let atual = std::env::current_dir().ok()?;
    atual
        .ancestors()
        .find(|p| p.join(MARCA).exists())
        .map(PathBuf::from)
}

fn sem_raiz() -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "erro": "pasta dos documentos não encontrada: defina ZYLOS_MANIFESTO_DIR com a raiz do repositório"
        })),
    )
        .into_response()
}

/// Sugestões para um incidente do SOAR (vazio sem pasta de documentos).
pub fn sugestoes_para(inc: &Value, limite: usize) -> Value {
    let Some(r) = raiz() else {
        return json!([]);
    };
    let ind = Indice::montar(&r);
    json!(zylos_documentos::sugerir(
        &r,
        &ind,
        &Incidente::do_json(inc),
        limite
    ))
}

async fn get_documentos(_quem: Identidade) -> Response {
    let Some(r) = raiz() else {
        return sem_raiz();
    };
    let ind = tokio::task::spawn_blocking(move || Indice::montar(&r))
        .await
        .unwrap_or_else(|_| Indice {
            documentos: Vec::new(),
            obrigatorios: Vec::new(),
        });
    Json(json!({
        "familias": ind.resumo(),
        "fora_das_familias": ind.fora_das_familias(),
        "obrigatorios": ind.obrigatorios,
        "obrigatorios_faltando": ind.obrigatorios_faltando(),
        "documentos": ind.documentos,
    }))
    .into_response()
}

async fn get_deriva(_quem: Identidade) -> Response {
    let Some(r) = raiz() else {
        return sem_raiz();
    };
    let res = tokio::task::spawn_blocking(move || {
        let rel = deriva::auditar(&r, &Indice::montar(&r));
        let base = std::fs::read_to_string(r.join("docs/deriva/base.txt"))
            .map(|t| deriva::ler_linha_de_base(&t))
            .unwrap_or_default();
        let novos: Vec<deriva::Achado> = rel.novos_erros(&base).into_iter().cloned().collect();
        json!({
            "documentos_auditados": rel.documentos_auditados,
            "erros": rel.erros(),
            "avisos": rel.avisos(),
            "por_tipo": rel.por_tipo().into_iter().map(|(t, n)| (t.nome().to_string(), n)).collect::<std::collections::BTreeMap<_, _>>(),
            "novos": novos,
            "achados": rel.achados,
        })
    })
    .await;
    match res {
        Ok(v) => Json(v).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"erro": e.to_string()})),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct PedidoSugerir {
    incidente: Value,
    #[serde(default)]
    limite: Option<usize>,
}

async fn post_sugerir(_quem: Identidade, Json(p): Json<PedidoSugerir>) -> Response {
    if raiz().is_none() {
        return sem_raiz();
    }
    let limite = p.limite.unwrap_or(3).clamp(1, 20);
    let v = tokio::task::spawn_blocking(move || sugestoes_para(&p.incidente, limite))
        .await
        .unwrap_or_else(|_| json!([]));
    Json(json!({ "sugestoes": v })).into_response()
}

async fn get_publicacao(_quem: Identidade) -> Response {
    let pasta = zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("publicado");
    match zylos_documentos::publicacao::estado(&pasta) {
        Ok(e) => Json(e.unwrap_or_default()).into_response(),
        Err(motivo) => {
            tracing::warn!(%motivo, "estado da publicação ilegível");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"erro": "não consegui ler o estado da publicação"})),
            )
                .into_response()
        }
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/manifesto/documentos", get(get_documentos))
        .route("/manifesto/deriva", get(get_deriva))
        .route("/manifesto/sugerir", post(post_sugerir))
        .route("/manifesto/publicacao", get(get_publicacao))
}
