//! API do livro de evidências (F14.5), montada sob `/api/v1`.
//!
//! - `GET /evidence/stats` — total, raiz Merkle e chave pública atual.
//! - `GET /evidence/entries?limit=&offset=&execucao=` — entradas (de uma execução, com `execucao`).
//! - `GET /evidence/entries/:id/prova` — prova Merkle de inclusão da entrada.
//! - `GET /evidence/verificar` — confere a cadeia inteira (hashes, assinaturas, elos, chave).
//! - `GET /evidence/exportar` — JSONL para o verificador independente.
//! - `GET /evidence/chave` — a chave pública atual.

use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use zylos_evidence_ledger::verificar_cadeia;

use crate::identidade::Identidade;
use crate::identidade::IdentidadeAdmin;
use crate::livro::LivroGateway;

pub type EvidenceHandle = Arc<LivroGateway>;

/// Limite de uma página de `entries`.
const PAGINA_MAX: u64 = 500;

#[derive(Debug, Deserialize)]
pub struct EntriesQuery {
    pub limit: Option<u64>,
    pub offset: Option<u64>,
    pub execucao: Option<String>,
}

pub fn create_evidence_router(handle: EvidenceHandle) -> Router {
    Router::new()
        .route("/evidence/stats", get(evidence_stats))
        .route("/evidence/entries", get(evidence_entries))
        .route("/evidence/entries/:id/prova", get(evidence_prova))
        .route("/evidence/verificar", get(evidence_verificar))
        .route("/evidence/exportar", get(evidence_exportar))
        .route("/evidence/chave", get(evidence_chave))
        .route("/evidence/rotacionar", post(evidence_rotacionar))
        .with_state(handle)
}

fn erro(status: StatusCode, m: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error": m.to_string() }))).into_response()
}

async fn evidence_stats(State(l): State<EvidenceHandle>, _quem: IdentidadeAdmin) -> Response {
    match l.ledger.stats().await {
        Ok(s) => Json(json!({
            "total_entries": s.total_entries,
            "merkle_root": s.merkle_root.unwrap_or_default(),
            "chave_publica": l.chave_publica(),
        }))
        .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn evidence_entries(
    State(l): State<EvidenceHandle>,
    _quem: IdentidadeAdmin,
    Query(q): Query<EntriesQuery>,
) -> Response {
    let limit = q.limit.unwrap_or(50).min(PAGINA_MAX);
    let offset = q.offset.unwrap_or(0);
    let r = match q.execucao.as_deref().filter(|s| !s.is_empty()) {
        Some(id) => l.ledger.list_by_tag(id, offset, limit).await,
        None => l.ledger.list_entries(offset, limit).await,
    };
    match r {
        Ok(entries) => Json(json!({
            "entries": entries,
            "limit": limit,
            "offset": offset,
            "execucao": q.execucao,
        }))
        .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn evidence_prova(
    State(l): State<EvidenceHandle>,
    _quem: IdentidadeAdmin,
    Path(id): Path<String>,
) -> Response {
    match l.ledger.get_entry(&id).await {
        Ok(None) => return erro(StatusCode::NOT_FOUND, "entrada não existe"),
        Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Ok(Some(_)) => {}
    }
    match l.ledger.merkle_proof(&id).await {
        Ok(p) => Json(json!({
            "prova": p,
            "valida": zylos_evidence_ledger::verify_merkle_proof(&p),
        }))
        .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn evidence_verificar(State(l): State<EvidenceHandle>, _quem: IdentidadeAdmin) -> Response {
    let todas = match l.ledger.list_entries(0, u64::MAX).await {
        Ok(t) => t,
        Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    let chave = l.chave_publica();
    let r = verificar_cadeia(&todas, &chave);
    let invalidas: Vec<_> = r.iter().filter(|v| !v.valid).collect();
    Json(json!({
        "valida": invalidas.is_empty(),
        "total": r.len(),
        "invalidas": invalidas,
        "chave_publica": chave,
    }))
    .into_response()
}

async fn evidence_exportar(State(l): State<EvidenceHandle>, _quem: IdentidadeAdmin) -> Response {
    match l.ledger.export_jsonl().await {
        Ok(t) => (
            [
                (header::CONTENT_TYPE, "application/x-ndjson"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"evidencias.jsonl\"",
                ),
            ],
            t,
        )
            .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn evidence_chave(State(l): State<EvidenceHandle>, _quem: Identidade) -> Response {
    Json(json!({ "chave_publica": l.chave_publica(), "algoritmo": "ed25519" })).into_response()
}

async fn evidence_rotacionar(State(l): State<EvidenceHandle>, _quem: IdentidadeAdmin) -> Response {
    match l.rotacionar().await {
        Ok(e) => Json(json!({
            "chave_publica": l.chave_publica(),
            "entrada": e.id,
        }))
        .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    use zylos_agente::governanca::{Livro, RegistroChamada};

    async fn com_duas() -> (EvidenceHandle, String) {
        let l = Arc::new(LivroGateway::em_memoria().await);
        let mut id = String::new();
        for (i, ex) in ["ex-a", "ex-b"].iter().enumerate() {
            let ev = l
                .registrar(RegistroChamada {
                    execucao_id: ex.to_string(),
                    bot: "ana".into(),
                    passo: i as u32 + 1,
                    ferramenta: "notas.anotar".into(),
                    id_chamada: format!("c{i}"),
                    hash_argumentos: "0".repeat(64),
                    hash_resultado: "1".repeat(64),
                    erro: false,
                    veredito_egress: "liberar".into(),
                    achados: vec![],
                    injecao_suspeita: false,
                    aprovacao_passo: None,
                    aprovado_por: None,
                    tenant: None,
                    dono: None,
                    instante: chrono::Utc::now(),
                    segredos: Vec::new(),
                    detalhe: None,
                    custo_execucao_usd: None,
                })
                .await
                .unwrap();
            id = ev.id;
        }
        (l, id)
    }

    async fn get(r: &Router, uri: &str) -> (StatusCode, String) {
        let resp = r
            .clone()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let s = resp.status();
        let b = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        (s, String::from_utf8_lossy(&b).into_owned())
    }

    #[tokio::test]
    async fn rotacionar_troca_a_chave_e_a_cadeia_continua_valida() {
        let (l, _) = com_duas().await;
        let chave_antes = l.chave_publica();
        let r = create_evidence_router(l.clone())
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let resp = r
            .clone()
            .oneshot(
                Request::post("/evidence/rotacionar")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let b = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        assert_eq!(v["chave_publica"], l.chave_publica());
        assert_ne!(v["chave_publica"], chave_antes);
        let todas = l.ledger.list_entries(0, u64::MAX).await.unwrap();
        assert!(verificar_cadeia(&todas, &l.chave_publica())
            .iter()
            .all(|v| v.valid));
    }

    #[tokio::test]
    async fn rotas_do_livro() {
        let (l, id) = com_duas().await;
        let chave = l.chave_publica();
        let r = create_evidence_router(l)
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));

        let (s, b) = get(&r, "/evidence/stats").await;
        assert_eq!(s, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&b).unwrap();
        assert_eq!(v["total_entries"], 2);
        assert_eq!(v["chave_publica"], chave);

        let (_, b) = get(&r, "/evidence/entries?execucao=ex-b").await;
        let v: serde_json::Value = serde_json::from_str(&b).unwrap();
        assert_eq!(v["entries"].as_array().unwrap().len(), 1);
        assert_eq!(v["entries"][0]["id"], id.as_str());

        let (s, b) = get(&r, &format!("/evidence/entries/{id}/prova")).await;
        assert_eq!(s, StatusCode::OK, "{b}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&b).unwrap()["valida"],
            true
        );
        let (s, _) = get(&r, "/evidence/entries/nao-existe/prova").await;
        assert_eq!(s, StatusCode::NOT_FOUND);

        let (_, b) = get(&r, "/evidence/verificar").await;
        let v: serde_json::Value = serde_json::from_str(&b).unwrap();
        assert_eq!(v["valida"], true, "{b}");
        assert_eq!(v["total"], 2);

        let (s, b) = get(&r, "/evidence/exportar").await;
        assert_eq!(s, StatusCode::OK);
        let lidas = zylos_evidence_ledger::ler_jsonl(&b).unwrap();
        assert_eq!(lidas.len(), 2);
        assert!(verificar_cadeia(&lidas, &chave).iter().all(|v| v.valid));
    }
}
