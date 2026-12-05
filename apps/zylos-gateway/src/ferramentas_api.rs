//! Catálogo de ferramentas e servidores MCP (fase F2 de `docs/PLANO.md`).
//!
//! - `GET    /api/v1/ferramentas` → nome, descrição, efeito, origem e esquema de cada uma
//! - `GET    /api/v1/mcp/servidores` → servidores do `mcp.toml` e o estado de cada um
//! - `POST   /api/v1/mcp/servidores` → acrescenta um servidor ao `mcp.toml` e conecta
//! - `DELETE /api/v1/mcp/servidores/:nome` → tira do arquivo e desconecta
//! - `POST   /api/v1/mcp/recarregar` → lê o arquivo de novo e reconecta todos
//! - `GET    /api/v1/sistema/executores` → executores de código (Docker, Podman, WSL, WASM),
//!   se cada um está disponível, por quê, e o que fazer para ligar (F17.8)
//! - `GET    /api/v1/sistema/busca` → provedores de busca configurados e se o SearXNG responde
//!   (assistente inicial e preferências, F19.C1/C2). Nunca devolve chaves.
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
use crate::identidade::Identidade;
use crate::identidade::IdentidadeAdmin;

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
        .route("/mcp/prompts", get(crate::mcp_prompts::get_prompts))
        .route("/sistema/executores", get(get_executores))
        .route("/sistema/busca", get(get_busca))
}

/// SearXNG usado quando `ZYLOS_SEARXNG_URL` não está definido (o mesmo de `zylos-search-mcp`).
const SEARXNG_PADRAO: &str = "http://127.0.0.1:8888";

/// O que a busca na web vai usar, lido do ambiente: provedores ligados (na ordem) e o
/// endereço do SearXNG (quando ele está entre os ligados).
pub fn busca_do_ambiente(
    var: &dyn Fn(&str) -> Option<String>,
) -> (Vec<&'static str>, Option<String>) {
    let var = |n: &str| {
        var(n)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    let escolhidos: Option<Vec<String>> = var("ZYLOS_BUSCA_PROVEDORES").map(|l| {
        l.split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    });
    let quer = |n: &str| escolhidos.as_ref().is_none_or(|l| l.iter().any(|x| x == n));
    let mut lista = Vec::new();
    let mut searxng = None;
    if quer("searxng") {
        lista.push("searxng");
        searxng = Some(var("ZYLOS_SEARXNG_URL").unwrap_or_else(|| SEARXNG_PADRAO.to_string()));
    }
    for (nome, chave) in [
        ("brave", "BRAVE_API_KEY"),
        ("tavily", "TAVILY_API_KEY"),
        ("exa", "EXA_API_KEY"),
    ] {
        if quer(nome) && var(chave).is_some() {
            lista.push(nome);
        }
    }
    if lista.is_empty() {
        lista.push("searxng");
        searxng = Some(SEARXNG_PADRAO.to_string());
    }
    (lista, searxng)
}

/// Pergunta ao SearXNG uma busca de teste. `Ok` = respondeu JSON; `Err` = o motivo, legível.
async fn sondar_searxng(base: &str) -> Result<(), String> {
    let url = format!("{}/search?q=zylos&format=json", base.trim_end_matches('/'));
    let cliente = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(4))
        .build()
        .map_err(|e| e.to_string())?;
    let r = cliente
        .get(&url)
        .send()
        .await
        .map_err(|_| format!("nada respondeu em {base}; o SearXNG está rodando?"))?;
    match r.status().as_u16() {
        200 => match r.json::<Value>().await {
            Ok(v) if v.get("results").is_some() => Ok(()),
            _ => Err("respondeu, mas não parece um SearXNG".into()),
        },
        403 => Err(
            "o SearXNG recusou o formato JSON: ponha `json` em `search.formats` no settings.yml"
                .into(),
        ),
        s => Err(format!("o SearXNG respondeu HTTP {s}")),
    }
}

/// `GET /api/v1/sistema/busca`.
async fn get_busca(_quem: Identidade) -> Json<Value> {
    let (provedores, searxng) = busca_do_ambiente(&|n| std::env::var(n).ok());
    let sonda = match &searxng {
        Some(u) => Some(sondar_searxng(u).await),
        None => None,
    };
    Json(json!({
        "provedores": provedores,
        "searxng_url": searxng,
        "searxng_ok": sonda.as_ref().map(|r| r.is_ok()),
        "searxng_erro": sonda.and_then(|r| r.err()),
    }))
}

/// `GET /api/v1/sistema/executores` — o mesmo diagnóstico do `zylos-cli doutor`.
async fn get_executores(_quem: Identidade) -> Json<Value> {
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

async fn get_ferramentas(State(st): State<ExecucoesState>, _quem: Identidade) -> Response {
    let lista: Vec<Value> = match st.ferramentas.read() {
        Ok(r) => r
            .nomes()
            .filter_map(|n| r.perfil(n))
            .map(|p| {
                json!({
                    "nome": p.nome,
                    "descricao": p.descricao,
                    "efeito": p.efeito,
                    "pede_aprovacao_por_padrao": p.pede_aprovacao_por_padrao(),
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

async fn get_servidores(State(st): State<ExecucoesState>, _quem: IdentidadeAdmin) -> Response {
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
    // F37.16: mais os servidores dos repositórios aprovados (e não mudados desde então).
    let arquivo = tokio::task::spawn_blocking(move || {
        ArquivoMcp::ler(&arq).map(|mut a| {
            crate::mcp_projetos::juntar_aprovados(&mut a);
            a
        })
    })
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

async fn post_recarregar(State(st): State<ExecucoesState>, _quem: IdentidadeAdmin) -> Response {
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
    _quem: IdentidadeAdmin,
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

async fn delete_servidor(
    State(st): State<ExecucoesState>,
    _quem: IdentidadeAdmin,
    Path(nome): Path<String>,
) -> Response {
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

#[cfg(test)]
mod testes_busca {
    use super::*;

    fn amb(pares: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |n| {
            pares
                .iter()
                .find(|(k, _)| *k == n)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn busca_le_o_ambiente_sem_expor_chaves() {
        let (l, u) = busca_do_ambiente(&amb(&[]));
        assert_eq!(l, ["searxng"]);
        assert_eq!(u.as_deref(), Some(SEARXNG_PADRAO));
        let (l, u) = busca_do_ambiente(&amb(&[
            ("ZYLOS_SEARXNG_URL", "http://busca.local:8080"),
            ("BRAVE_API_KEY", "segredo"),
            ("EXA_API_KEY", " "),
        ]));
        assert_eq!(l, ["searxng", "brave"]);
        assert_eq!(u.as_deref(), Some("http://busca.local:8080"));
        let (l, u) = busca_do_ambiente(&amb(&[
            ("ZYLOS_BUSCA_PROVEDORES", "brave"),
            ("BRAVE_API_KEY", "segredo"),
        ]));
        assert_eq!(l, ["brave"]);
        assert_eq!(u, None);
        // Lista que não sobra nada volta ao SearXNG padrão (como o zylos-search-mcp).
        let (l, _) = busca_do_ambiente(&amb(&[("ZYLOS_BUSCA_PROVEDORES", "brave")]));
        assert_eq!(l, ["searxng"]);
    }

    #[tokio::test]
    async fn sonda_do_searxng_explica_o_erro() {
        let app = Router::new()
            .route("/ok/search", get(|| async { Json(json!({"results": []})) }))
            .route("/semjson/search", get(|| async { StatusCode::FORBIDDEN }));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        assert_eq!(sondar_searxng(&format!("http://{end}/ok/")).await, Ok(()));
        let e = sondar_searxng(&format!("http://{end}/semjson"))
            .await
            .unwrap_err();
        assert!(e.contains("search.formats"), "{e}");
        let e = sondar_searxng("http://127.0.0.1:1").await.unwrap_err();
        assert!(e.contains("está rodando"), "{e}");
    }
}
