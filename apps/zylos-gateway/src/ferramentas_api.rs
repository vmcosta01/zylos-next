//! Catálogo de ferramentas e servidores MCP (fase F2 de `docs/PLANO.md`).
//!
//! - `GET    /api/v1/ferramentas` → nome, descrição, efeito, origem e esquema de cada uma
//! - `GET    /api/v1/mcp/servidores` → servidores do `mcp.toml` e o estado de cada um
//! - `POST   /api/v1/mcp/servidores` → acrescenta um servidor ao `mcp.toml` e conecta
//! - `DELETE /api/v1/mcp/servidores/:nome` → tira do arquivo e desconecta
//! - `POST   /api/v1/mcp/recarregar` → lê o arquivo de novo e reconecta todos
//! - `GET    /api/v1/sistema/executores` → executores de código (Docker, Podman, WSL, WASM),
//!   se cada um está disponível, por quê, e o que fazer para ligar (F17.8)
//!
//! Valores de `env` e `cabecalhos` nunca saem (podem ser chaves).

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use zylos_ferramentas::mcp::{self, ArquivoMcp, ClienteMcp, ConfigServidor};

use crate::execucoes_api::ExecucoesState;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StatusServidor {
    pub conectado: bool,
    pub ferramentas: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub falha: Option<String>,
}

/// Servidores conectados e o estado de cada um.
#[derive(Default)]
pub struct EstadoMcp {
    pub arquivo: Option<std::path::PathBuf>,
    pub status: BTreeMap<String, StatusServidor>,
    /// Mantém as conexões vivas (o processo filho morre quando o cliente cai).
    pub clientes: Vec<Arc<ClienteMcp>>,
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/ferramentas", get(get_ferramentas))
        .route("/mcp/servidores", get(get_servidores).post(post_servidor))
        .route("/mcp/servidores/:nome", delete(delete_servidor))
        .route("/mcp/recarregar", post(post_recarregar))
        .route("/sistema/executores", get(get_executores))
}

/// `GET /api/v1/sistema/executores` — o mesmo diagnóstico do `zylos-cli doutor`.
async fn get_executores() -> Json<Value> {
    let op = zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok());
    Json(zylos_ferramentas::codigo::diagnostico(&op).await)
}

fn origem(nome: &str) -> &'static str {
    if nome.starts_with("mcp.") {
        "mcp"
    } else if nome.starts_with("integracoes.") {
        "integracao"
    } else {
        "nativa"
    }
}

async fn get_ferramentas(State(st): State<ExecucoesState>) -> Response {
    let lista: Vec<Value> = match st.ferramentas.read() {
        Ok(r) => r
            .nomes()
            .filter_map(|n| r.perfil(n))
            .map(|p| {
                json!({
                    "nome": p.nome,
                    "descricao": p.descricao,
                    "efeito": p.efeito,
                    "pede_aprovacao_por_padrao": p.efeito.pede_aprovacao_por_padrao(),
                    "origem": origem(&p.nome),
                    "esquema": p.esquema,
                    "tempo_limite_s": p.tempo_limite.as_secs_f64(),
                })
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    Json(json!({ "ferramentas": lista })).into_response()
}

fn publico(s: &ConfigServidor) -> Value {
    json!({
        "nome": s.nome,
        "comando": s.comando,
        "args": s.args,
        "url": s.url,
        "env": s.env.keys().collect::<Vec<_>>(),
        "cabecalhos": s.cabecalhos.keys().collect::<Vec<_>>(),
        "efeito": s.efeito,
        "efeitos": s.efeitos,
        "ligado": s.ligado,
    })
}

fn caminho(st: &ExecucoesState) -> std::path::PathBuf {
    st.mcp
        .read()
        .ok()
        .and_then(|m| m.arquivo.clone())
        .unwrap_or_else(|| mcp::caminho_do_ambiente(&crate::bots_api::ambiente))
}

fn problema(status: StatusCode, detalhe: impl Into<String>) -> Response {
    (
        status,
        [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
        Json(json!({"title": "Pedido inválido", "status": status.as_u16(), "detail": detalhe.into()})),
    )
        .into_response()
}

async fn get_servidores(State(st): State<ExecucoesState>) -> Response {
    let arq = caminho(&st);
    let a = match tokio::task::spawn_blocking(move || ArquivoMcp::ler(&arq)).await {
        Ok(Ok(a)) => a,
        Ok(Err(e)) => return problema(StatusCode::UNPROCESSABLE_ENTITY, e),
        Err(_) => return problema(StatusCode::INTERNAL_SERVER_ERROR, "falha interna"),
    };
    let status = st.mcp.read().map(|m| m.status.clone()).unwrap_or_default();
    let lista: Vec<Value> = a
        .servidores
        .iter()
        .map(|s| {
            let mut v = publico(s);
            v["estado"] = json!(status.get(&s.nome));
            v
        })
        .collect();
    Json(json!({ "servidores": lista, "arquivo": caminho(&st) })).into_response()
}

/// Lê o `mcp.toml`, desconecta tudo e conecta de novo. Devolve o estado.
pub async fn recarregar(st: &ExecucoesState) -> Result<BTreeMap<String, StatusServidor>, String> {
    let arq = caminho(st);
    let arquivo = tokio::task::spawn_blocking(move || ArquivoMcp::ler(&arq))
        .await
        .map_err(|e| e.to_string())??;
    let carga = mcp::carregar(&arquivo).await;
    let mut status = BTreeMap::new();
    for s in arquivo.servidores.iter().filter(|s| s.ligado) {
        let prefixo = format!("mcp.{}.", s.nome);
        let n = carga
            .ferramentas
            .iter()
            .filter(|f| f.perfil().nome.starts_with(&prefixo))
            .count();
        let falha = carga
            .falhas
            .iter()
            .find(|(nome, _)| *nome == s.nome)
            .map(|(_, m)| m.clone());
        status.insert(
            s.nome.clone(),
            StatusServidor {
                conectado: falha.is_none(),
                ferramentas: n,
                falha,
            },
        );
    }
    if let Ok(mut r) = st.ferramentas.write() {
        r.remover_prefixo("mcp.");
        for f in carga.ferramentas {
            if let Err(e) = r.registrar_arc(f) {
                tracing::warn!(erro = %e, "ferramenta MCP recusada");
            }
        }
    }
    if let Ok(mut m) = st.mcp.write() {
        m.status = status.clone();
        m.clientes = carga.clientes;
    }
    Ok(status)
}

async fn post_recarregar(State(st): State<ExecucoesState>) -> Response {
    match recarregar(&st).await {
        Ok(s) => Json(json!({ "servidores": s })).into_response(),
        Err(e) => problema(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

async fn alterar_arquivo(
    st: &ExecucoesState,
    mudar: impl FnOnce(&mut ArquivoMcp) -> Result<(), (StatusCode, String)> + Send + 'static,
) -> Result<(), (StatusCode, String)> {
    let arq = caminho(st);
    let r = tokio::task::spawn_blocking(move || {
        let mut a = ArquivoMcp::ler(&arq).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
        mudar(&mut a)?;
        let texto = toml::to_string_pretty(&a)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        // Valida antes de gravar.
        ArquivoMcp::de_toml(&texto).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
        if let Some(p) = arq.parent() {
            std::fs::create_dir_all(p)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }
        std::fs::write(&arq, texto).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
    })
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "falha interna".to_string(),
        )
    })?;
    r
}

async fn post_servidor(
    State(st): State<ExecucoesState>,
    Json(novo): Json<ConfigServidor>,
) -> Response {
    let nome = novo.nome.clone();
    if let Err(r) = alterar_arquivo(&st, move |a| {
        if a.servidores.iter().any(|s| s.nome == novo.nome) {
            return Err((
                StatusCode::CONFLICT,
                format!("já existe o servidor {}", novo.nome),
            ));
        }
        a.servidores.push(novo);
        Ok(())
    })
    .await
    {
        return problema(r.0, r.1);
    }
    match recarregar(&st).await {
        Ok(s) => (
            StatusCode::CREATED,
            Json(json!({ "nome": nome, "estado": s.get(&nome) })),
        )
            .into_response(),
        Err(e) => problema(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

async fn delete_servidor(State(st): State<ExecucoesState>, Path(nome): Path<String>) -> Response {
    let n = nome.clone();
    if let Err(r) = alterar_arquivo(&st, move |a| {
        let antes = a.servidores.len();
        a.servidores.retain(|s| s.nome != n);
        if a.servidores.len() == antes {
            return Err((StatusCode::NOT_FOUND, format!("não há servidor {n}")));
        }
        Ok(())
    })
    .await
    {
        return problema(r.0, r.1);
    }
    match recarregar(&st).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => problema(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}
