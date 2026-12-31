//! F95 95.4: as rotas da pasta que o celular pode ler. O dono escolhe a pasta no PC; o celular
//! lista e baixa, nunca grava. O log guarda aparelho e tamanho, nunca o nome do arquivo.

use std::path::{Path, PathBuf};

use axum::extract::{Extension, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use tokio::task::spawn_blocking;

use super::arquivos::{baixar, listar};
use super::tela::{erro, permissao, sem_permissao, Aparelho, Permissao};
use crate::identidade::IdentidadeAdmin;
use crate::relay_api::{AparelhoAtivo, RelayState};

/// Confere a pasta escolhida: precisa existir e não pode guardar os dados do zylos, onde ficam
/// as conversas e as chaves.
fn conferir(pedida: &str, dados: &Path) -> Result<PathBuf, &'static str> {
    let pasta = Path::new(pedida.trim());
    if !pasta.is_absolute() || !pasta.is_dir() {
        return Err("Não achei essa pasta. Escreva o caminho completo.");
    }
    let real = pasta
        .canonicalize()
        .map_err(|_| "Não consegui abrir essa pasta.")?;
    let dados = dados.canonicalize().unwrap_or_else(|_| dados.into());
    if dados.starts_with(&real) || real.starts_with(&dados) {
        return Err("Os dados do zylos ficam aí. Escolha uma pasta mais específica.");
    }
    Ok(pasta.into())
}

/// `GET /hermes/desktop/relay/pasta`
async fn get_pasta(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
) -> Response {
    match st.store.pasta(&quem.tenant) {
        Ok(pasta) => Json(json!({ "pasta": pasta })).into_response(),
        Err(_) => sem_banco(),
    }
}

#[derive(Deserialize)]
struct Escolha {
    pasta: Option<String>,
}

/// `POST /hermes/desktop/relay/pasta` `{pasta}`: `null` ou vazio desliga.
async fn post_pasta(
    State(st): State<RelayState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Json(p): Json<Escolha>,
) -> Response {
    let pasta = match p.pasta.filter(|p| !p.trim().is_empty()) {
        None => None,
        Some(pedida) => {
            let feito = spawn_blocking(move || conferir(&pedida, &crate::dados::caminho(""))).await;
            match feito {
                Ok(Ok(pasta)) => Some(pasta.to_string_lossy().into_owned()),
                Ok(Err(motivo)) => return erro(StatusCode::UNPROCESSABLE_ENTITY, "pasta", motivo),
                Err(_) => return sem_banco(),
            }
        }
    };
    if st
        .store
        .definir_pasta(&quem.tenant, pasta.as_deref())
        .is_err()
    {
        return sem_banco();
    }
    tracing::info!(target: "auditoria", ligada = pasta.is_some(), por = %quem.dono, "celular: pasta do PC mudou");
    Json(json!({ "pasta": pasta })).into_response()
}

fn sem_banco() -> Response {
    erro(
        StatusCode::INTERNAL_SERVER_ERROR,
        "banco",
        "não consegui ler a pasta escolhida",
    )
}

fn nao_achei() -> Response {
    erro(StatusCode::NOT_FOUND, "arquivo", "não achei isso no PC")
}

/// A pasta escolhida, para um aparelho que o dono liberou para a tela do PC.
#[allow(
    clippy::result_large_err,
    reason = "o erro já é a resposta HTTP, criada uma vez por pedido"
)]
async fn pasta_para(st: &RelayState, a: &AparelhoAtivo) -> Result<Option<PathBuf>, Response> {
    if a.travado || permissao(st, a).await? < Permissao::Ver {
        return Err(sem_permissao());
    }
    let (store, tenant) = (st.store.clone(), a.identidade.tenant.clone());
    match spawn_blocking(move || store.pasta(&tenant)).await {
        Ok(Ok(pasta)) => Ok(pasta.map(PathBuf::from)),
        _ => Err(sem_banco()),
    }
}

#[derive(Deserialize)]
struct QualPasta {
    #[serde(default)]
    pasta: String,
}

/// `GET /celular/arquivos?pasta=`
async fn get_arquivos(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Query(q): Query<QualPasta>,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    let raiz = match pasta_para(&st, &a).await {
        Ok(Some(raiz)) => raiz,
        Ok(None) => {
            return Json(json!({ "escolhida": false, "pasta": "", "itens": [], "cortada": false }))
                .into_response()
        }
        Err(r) => return r,
    };
    let pasta = q.pasta.clone();
    match spawn_blocking(move || listar(&raiz, &pasta)).await {
        Ok(Some(l)) => Json(json!({
            "escolhida": true, "pasta": q.pasta, "itens": l.itens, "cortada": l.cortada
        }))
        .into_response(),
        _ => nao_achei(),
    }
}

#[derive(Deserialize)]
struct QualArquivo {
    arquivo: String,
}

/// `GET /celular/arquivos/baixar?arquivo=`
async fn get_baixar(
    State(st): State<RelayState>,
    aparelho: Aparelho,
    Query(q): Query<QualArquivo>,
    cabecalhos: HeaderMap,
) -> Response {
    let Some(Extension(a)) = aparelho else {
        return sem_permissao();
    };
    let raiz = match pasta_para(&st, &a).await {
        Ok(Some(raiz)) => raiz,
        Ok(None) => return nao_achei(),
        Err(r) => return r,
    };
    let Some(resposta) = baixar(&raiz, &q.arquivo, &cabecalhos).await else {
        return nao_achei();
    };
    let bytes = resposta
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("0");
    tracing::info!(target: "auditoria", aparelho = %a.id, bytes, "celular: baixou um arquivo do PC");
    resposta
}

pub fn rotas() -> Router<RelayState> {
    Router::new()
        .route(
            "/hermes/desktop/relay/pasta",
            get(get_pasta).post(post_pasta),
        )
        .route("/celular/arquivos", get(get_arquivos))
        .route("/celular/arquivos/baixar", get(get_baixar))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pasta_com_os_dados_do_zylos_e_recusada() {
        let base = tempfile::tempdir().unwrap();
        let dados = base.path().join("dados");
        let livre = base.path().join("livre");
        std::fs::create_dir_all(dados.join("dentro")).unwrap();
        std::fs::create_dir(&livre).unwrap();
        let pedir = |p: &Path| conferir(&p.to_string_lossy(), &dados);
        assert_eq!(pedir(&livre), Ok(livre.clone()));
        assert!(pedir(base.path()).is_err());
        assert!(pedir(&dados.join("dentro")).is_err());
        assert!(pedir(&base.path().join("nada")).is_err());
        assert!(conferir("livre", &dados).is_err());
    }
}
