//! Sites que os bots da pessoa aprenderam a consultar (F34.6): listar e esquecer. Cada um só
//! vê os seus.

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_rastreador::aprender::{Aprendida, Guardadas};
use zylos_rastreador::{dono_de, ferramenta_aprender};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/crawl/aprendidos", get(listar))
        .route("/crawl/aprendidos/:nome", delete(esquecer))
}

fn guardadas() -> Guardadas {
    Guardadas::nova(ferramenta_aprender::pasta_do_ambiente(
        &crate::bots_api::ambiente,
    ))
}

/// Nunca leva cabeçalhos nem a resposta de exemplo.
fn para_tela(nome: String, a: &Aprendida) -> Value {
    let site = url::Url::parse(&a.receita.url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string));
    json!({
        "nome": nome,
        "descricao": a.descricao,
        "site": site,
        "parametros": a.receita.nomes(),
        "sem_navegador": a.operacao.as_ref().is_some_and(|o| o.nivel_minimo == zylos_rastreador::operacoes::Nivel::Http),
        "quando": a.quando,
    })
}

fn falhou(e: String) -> Response {
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "aprendidos-inacessiveis",
        "Sites aprendidos inacessíveis",
        e,
    )
}

async fn listar(quem: Identidade) -> Response {
    let dono = dono_de(Some(&quem.tenant), Some(&quem.dono));
    let lidos = tokio::task::spawn_blocking(move || {
        guardadas()
            .listar(&dono)
            .into_iter()
            .map(|(nome, a)| para_tela(nome, &a))
            .collect::<Vec<_>>()
    })
    .await;
    match lidos {
        Ok(v) => Json(json!({ "aprendidos": v })).into_response(),
        Err(e) => falhou(e.to_string()),
    }
}

async fn esquecer(quem: Identidade, Path(nome): Path<String>) -> Response {
    if !quem.pode_executar() {
        return problema_simples(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "seu papel não permite esquecer sites aprendidos".to_string(),
        );
    }
    let dono = dono_de(Some(&quem.tenant), Some(&quem.dono));
    let alvo = nome.clone();
    let feito = tokio::task::spawn_blocking(move || guardadas().apagar(&dono, &alvo))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    match feito {
        Ok(true) => Json(json!({"esquecido": true})).into_response(),
        Ok(false) => problema_simples(
            StatusCode::NOT_FOUND,
            "aprendido-inexistente",
            "Site não encontrado",
            format!("não há nada aprendido com o nome {nome}"),
        ),
        Err(e) => falhou(e),
    }
}
