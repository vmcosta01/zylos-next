//! F61.15: acordar um computador de casa pela rede (Wake-on-LAN), pelo zylos que fica ligado.
//!
//! O zylos de um aparelho sempre ligado na mesma rede (outro PC, Raspberry Pi, celular velho)
//! recebe o pedido e manda o pacote mágico. Só nomes listados em `ZYLOS_ACORDAR` (ver
//! [`zylos_ferramentas::acordar`]): ninguém acorda um MAC qualquer pela API.
//!
//! - `GET /api/v1/acordar`: os nomes configurados;
//! - `POST /api/v1/acordar {"alvo": "pc"}`: manda o pacote (só quem administra);
//! - no Telegram ou webhook: `/acordar pc` (só quem administra a instalação).

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use zylos_ferramentas::acordar;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, IdentidadeAdmin};

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/acordar", get(get_alvos).post(post_acordar))
}

fn alvos() -> Result<Vec<acordar::Alvo>, acordar::ErroAcordar> {
    acordar::alvos(&crate::bots_api::ambiente("ZYLOS_ACORDAR").unwrap_or_default())
}

/// Manda o pacote ao alvo `nome`. O texto de volta serve para a API e para o canal.
pub async fn acordar_por_nome(nome: &str) -> Result<String, (StatusCode, String)> {
    let lista = alvos().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let Some(a) = lista.iter().find(|a| a.nome == nome) else {
        let nomes: Vec<&str> = lista.iter().map(|a| a.nome.as_str()).collect();
        return Err((
            StatusCode::NOT_FOUND,
            if nomes.is_empty() {
                "Nenhum computador configurado: defina ZYLOS_ACORDAR (nome=MAC) no zylos que fica ligado.".into()
            } else {
                format!(
                    "Não conheço \"{nome}\". Configurados: {}.",
                    nomes.join(", ")
                )
            },
        ));
    };
    acordar::enviar(a)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    tracing::info!(alvo = %a.nome, "acordar: pacote enviado");
    Ok(format!(
        "Pacote de acordar enviado para \"{}\". O computador leva de 10 a 60 segundos para ligar.",
        a.nome
    ))
}

/// Resposta do comando `/acordar <nome>` num canal.
pub async fn no_canal(eu: &Identidade, nome: &str) -> String {
    if !eu.administra_a_instalacao() {
        return format!(
            "{} não pode acordar computadores desta instalação.",
            eu.dono
        );
    }
    if nome.is_empty() {
        let nomes = alvos()
            .map(|l| l.into_iter().map(|a| a.nome).collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        return if nomes.is_empty() {
            "Nenhum computador configurado em ZYLOS_ACORDAR.".into()
        } else {
            format!("Use /acordar <nome>. Configurados: {nomes}.")
        };
    }
    match acordar_por_nome(nome).await {
        Ok(t) | Err((_, t)) => t,
    }
}

async fn get_alvos(_quem: Identidade) -> Response {
    match alvos() {
        Ok(l) => Json(json!({"alvos": l.iter().map(|a| a.nome.clone()).collect::<Vec<_>>()}))
            .into_response(),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct Pedido {
    alvo: String,
}

async fn post_acordar(_quem: IdentidadeAdmin, Json(p): Json<Pedido>) -> Response {
    match acordar_por_nome(p.alvo.trim()).await {
        Ok(t) => Json(json!({"enviado": true, "mensagem": t})).into_response(),
        Err((s, t)) => erro(s, &t),
    }
}

fn erro(s: StatusCode, detalhe: &str) -> Response {
    (
        s,
        Json(json!({"type": "acordar", "title": "Não acordou", "detail": detalhe})),
    )
        .into_response()
}
