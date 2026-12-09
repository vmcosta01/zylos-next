//! Servidores MCP declarados dentro do repositório (`.zylos/mcp.toml`, F37.16), com
//! aprovação por repositório.
//!
//! Quando uma execução começa numa pasta real que tem `.zylos/mcp.toml` ainda não aprovado
//! (ou que mudou desde a aprovação), o pedido aparece no cockpit com o que cada servidor vai
//! rodar. Só um admin aprova (ligar é rodar comandos no computador). Aprovado, o conteúdo
//! entra junto com o `mcp.toml` global na próxima conexão; se o arquivo mudar, para de valer
//! até aprovar de novo.
//!
//! - `GET  /api/v1/mcp/projetos` → pedidos pendentes
//! - `POST /api/v1/mcp/projetos/decidir` → `{pasta, hash, aprovar}`; o `hash` é o do
//!   conteúdo mostrado: se o arquivo mudou entretanto, a decisão é recusada (409)

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_ferramentas::mcp::ArquivoMcp;
use zylos_ferramentas::mcp_projeto::{self, Estado};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, IdentidadeAdmin};

#[derive(Debug, Clone)]
struct Pendente {
    hash: String,
    mudou: bool,
    linhas: Vec<String>,
    tenant: String,
}

fn pendentes() -> &'static DashMap<String, Pendente> {
    static P: OnceLock<DashMap<String, Pendente>> = OnceLock::new();
    P.get_or_init(DashMap::new)
}

/// Chamado quando uma execução começa numa pasta real: anota o pedido de aprovação, ou
/// conecta os servidores já aprovados que ainda não estão ligados.
pub async fn ao_iniciar(st: &ExecucoesState, pasta: &Path, tenant: &str) {
    // Os servidores MCP valem para o gateway inteiro: só o tenant local (o dono do
    // computador) pode ligar os do repositório. Os outros tenants não leem o arquivo.
    if tenant != zylos_agente::TENANT_LOCAL {
        return;
    }
    let p = pasta.to_path_buf();
    let Ok(estado) = tokio::task::spawn_blocking(move || mcp_projeto::estado(&p)).await else {
        return;
    };
    let chave = pasta
        .canonicalize()
        .unwrap_or_else(|_| pasta.to_path_buf())
        .to_string_lossy()
        .into_owned();
    match estado {
        Estado::Pendente {
            arquivo,
            hash,
            mudou,
        } => {
            pendentes().insert(
                chave,
                Pendente {
                    hash,
                    mudou,
                    linhas: mcp_projeto::resumo(&arquivo),
                    tenant: tenant.to_string(),
                },
            );
        }
        Estado::Aprovado { arquivo, .. } => {
            pendentes().remove(&chave);
            let faltando = st
                .mcp
                .read()
                .map(|m| {
                    arquivo
                        .servidores
                        .iter()
                        .filter(|s| s.ligado)
                        .any(|s| !m.status.contains_key(&s.nome))
                })
                .unwrap_or(false);
            // Execuções em paralelo na mesma pasta não reconectam tudo várias vezes.
            static RECONECTANDO: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if faltando && !RECONECTANDO.swap(true, std::sync::atomic::Ordering::SeqCst) {
                let st = st.clone();
                // Solta a marca mesmo se a tarefa cair ou for abortada.
                struct Soltar;
                impl Drop for Soltar {
                    fn drop(&mut self) {
                        RECONECTANDO.store(false, std::sync::atomic::Ordering::SeqCst);
                    }
                }
                let soltar = Soltar;
                tokio::spawn(async move {
                    let _soltar = soltar;
                    if let Err(e) = crate::ferramentas_api::recarregar(&st).await {
                        tracing::warn!(erro = %e, "MCP do repositório não conectou");
                    }
                });
            }
        }
        Estado::Invalido(m) => {
            tracing::warn!(pasta = %pasta.display(), erro = %m, ".zylos/mcp.toml ignorado");
        }
        Estado::Nenhum | Estado::Recusado { .. } => {
            pendentes().remove(&chave);
        }
    }
}

/// Junta ao arquivo global os servidores dos repositórios aprovados (e não mudados). Nome
/// repetido não entra: vale o global, ou o primeiro repositório.
pub fn juntar_aprovados(global: &mut ArquivoMcp) {
    for (pasta, d) in mcp_projeto::decisoes() {
        if !d.aprovado {
            continue;
        }
        let Estado::Aprovado { arquivo, .. } = mcp_projeto::estado(&PathBuf::from(&pasta)) else {
            continue;
        };
        for s in arquivo.servidores {
            if global.servidores.iter().any(|g| g.nome == s.nome) {
                tracing::warn!(servidor = %s.nome, %pasta, "servidor MCP do repositório com nome repetido; ignorado");
                continue;
            }
            global.servidores.push(s);
        }
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/mcp/projetos", get(get_projetos))
        .route("/mcp/projetos/decidir", post(post_decidir))
}

async fn get_projetos(quem: Identidade) -> Json<Value> {
    let lista: Vec<Value> = pendentes()
        .iter()
        .filter(|p| p.value().tenant == quem.tenant)
        .map(|p| {
            json!({
                "pasta": p.key(),
                "hash": p.value().hash,
                "mudou": p.value().mudou,
                "servidores": p.value().linhas,
            })
        })
        .collect();
    Json(json!({"projetos": lista}))
}

#[derive(Deserialize)]
struct Decidir {
    pasta: String,
    hash: String,
    aprovar: bool,
}

async fn post_decidir(
    State(st): State<ExecucoesState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Json(d): Json<Decidir>,
) -> Response {
    let erro = |s: StatusCode, m: &str| (s, Json(json!({"erro": m}))).into_response();
    // Só o que está pendente (a pasta veio de uma execução, não de quem chama a API).
    let Some(p) = pendentes().get(&d.pasta).map(|p| p.value().clone()) else {
        return erro(
            StatusCode::NOT_FOUND,
            "não há pedido pendente para essa pasta",
        );
    };
    if p.tenant != quem.tenant {
        return erro(
            StatusCode::NOT_FOUND,
            "não há pedido pendente para essa pasta",
        );
    }
    let pasta = PathBuf::from(&d.pasta);
    let p2 = pasta.clone();
    let atual = tokio::task::spawn_blocking(move || mcp_projeto::estado(&p2))
        .await
        .unwrap_or(Estado::Invalido("falhou".into()));
    let hash_atual = match &atual {
        Estado::Pendente { hash, .. } => hash.clone(),
        _ => {
            pendentes().remove(&d.pasta);
            return erro(
                StatusCode::CONFLICT,
                "o arquivo mudou ou já foi decidido; abra de novo",
            );
        }
    };
    if hash_atual != d.hash || hash_atual != p.hash {
        pendentes().remove(&d.pasta);
        return erro(
            StatusCode::CONFLICT,
            "o .zylos/mcp.toml mudou depois de mostrado; ele vai aparecer de novo na próxima execução",
        );
    }
    let (h, a) = (d.hash.clone(), d.aprovar);
    let gravou = tokio::task::spawn_blocking(move || mcp_projeto::decidir(&pasta, &h, a)).await;
    match gravou {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return erro(StatusCode::INTERNAL_SERVER_ERROR, &e),
        Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
    pendentes().remove(&d.pasta);
    tracing::info!(pasta = %d.pasta, quem = %quem.dono, aprovar = d.aprovar, "decisão sobre .zylos/mcp.toml");
    if d.aprovar {
        tokio::spawn(async move {
            if let Err(e) = crate::ferramentas_api::recarregar(&st).await {
                tracing::warn!(erro = %e, "MCP do repositório não conectou");
            }
        });
    }
    Json(json!({"ok": true})).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junta_so_aprovados_sem_repetir_nome() {
        let _t = crate::mcp_projetos::tests::trava();
        let dec = tempfile::tempdir().unwrap();
        std::env::set_var("ZYLOS_MCP_PROJETOS_FILE", dec.path().join("d.json"));
        let repo = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(repo.path().join(".zylos")).unwrap();
        let t = "[[servidor]]\nnome = \"fs\"\ncomando = \"a\"\n\n[[servidor]]\nnome = \"novo\"\ncomando = \"b\"\n";
        std::fs::write(repo.path().join(".zylos/mcp.toml"), t).unwrap();
        let mut global =
            ArquivoMcp::de_toml("[[servidor]]\nnome = \"fs\"\ncomando = \"g\"\n").unwrap();
        juntar_aprovados(&mut global);
        assert_eq!(global.servidores.len(), 1, "sem aprovação não entra");
        mcp_projeto::decidir(repo.path(), &mcp_projeto::impressao(t), true).unwrap();
        juntar_aprovados(&mut global);
        let nomes: Vec<&str> = global.servidores.iter().map(|s| s.nome.as_str()).collect();
        assert_eq!(nomes, vec!["fs", "novo"]);
        assert_eq!(
            global.servidores[0].comando.as_deref(),
            Some("g"),
            "vale o global"
        );
        std::env::remove_var("ZYLOS_MCP_PROJETOS_FILE");
    }

    pub(crate) fn trava() -> std::sync::MutexGuard<'static, ()> {
        static T: std::sync::Mutex<()> = std::sync::Mutex::new(());
        T.lock().unwrap_or_else(|e| e.into_inner())
    }
}
