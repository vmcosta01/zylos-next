//! `POST /api/v1/voz/falar`: o painel pede o áudio de um trecho da resposta de um bot. Sem voz
//! instalada responde 503 com o que falta, e o painel cai na voz do navegador.
//!
//! `GET /api/v1/voz/vozes` lista as vozes (F49.21) e `POST /api/v1/voz/vozes/:id/baixar` baixa
//! uma, em segundo plano.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_contrato::voz::{timbre, Programa, PADRAO, TIMBRES};
use zylos_rag::voz::locutor;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::sala_voz::{ambiente, falador_do_painel, formato, Falador, FaladorLocal};

/// O painel manda poucas frases por vez, para começar a falar logo.
const MAX_TEXTO: usize = 1_000;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/voz/falar", post(falar))
        .route("/voz/vozes", get(get_vozes))
        .route("/voz/vozes/:id/baixar", post(baixar))
}

/// Com `voz`, fala essa voz (é a amostra da tela); com `bot`, a dele; sem nenhum, a padrão.
#[derive(Deserialize)]
struct Pedido {
    texto: String,
    bot: Option<String>,
    voz: Option<String>,
}

fn erro(status: StatusCode, mensagem: &str) -> Response {
    (status, Json(json!({ "error": mensagem }))).into_response()
}

async fn falar(State(st): State<ExecucoesState>, _: Identidade, Json(p): Json<Pedido>) -> Response {
    if p.texto.trim().is_empty() || p.texto.chars().count() > MAX_TEXTO {
        return erro(
            StatusCode::BAD_REQUEST,
            "mande de 1 a 1.000 caracteres por vez",
        );
    }
    let audio = if let Some(id) = p.voz {
        let Some(t) = timbre(&id) else {
            return erro(StatusCode::BAD_REQUEST, "voz desconhecida");
        };
        if !locutor::presente(t.programa, &ambiente) {
            return erro(
                StatusCode::SERVICE_UNAVAILABLE,
                "esta voz ainda não foi baixada",
            );
        }
        FaladorLocal.falar(&p.texto, t).await
    } else {
        let Some(falador) = falador_do_painel() else {
            return erro(
                StatusCode::SERVICE_UNAVAILABLE,
                "nenhuma voz do zylos foi baixada; baixe uma nas Preferências ou rode `zylos voz baixar`",
            );
        };
        let t = p.bot.map_or(PADRAO, |b| {
            crate::vozes::do_bot(&st.cfg.pasta_bots, b.trim())
        });
        falador.falar(&p.texto, t).await
    };
    match audio {
        Ok(a) => Json(json!({
            "formato": formato(&a),
            "audio": base64::engine::general_purpose::STANDARD.encode(a),
        }))
        .into_response(),
        Err(e) => erro(StatusCode::SERVICE_UNAVAILABLE, &e),
    }
}

/// Os downloads desta execução do gateway: `None` está em andamento, `Some` é o erro do último.
type Downloads = HashMap<Programa, Option<String>>;

fn downloads() -> MutexGuard<'static, Downloads> {
    static DOWNLOADS: LazyLock<Mutex<Downloads>> = LazyLock::new(Mutex::default);
    DOWNLOADS.lock().unwrap_or_else(|e| e.into_inner())
}

/// `GET /api/v1/voz/vozes` — as vozes, com o tamanho e o estado do download de cada uma.
async fn get_vozes(_: Identidade) -> Json<Value> {
    let downloads = downloads();
    let vozes = TIMBRES.map(|t| {
        let download = downloads.get(&t.programa);
        let baixando = download == Some(&None);
        json!({
            "id": t.id,
            "megabytes": t.programa.megabytes(),
            "pronta": !baixando && locutor::presente(t.programa, &ambiente),
            "baixando": baixando.then(|| locutor::megabytes_no_disco(t.programa, &ambiente)),
            "erro": download.cloned().flatten(),
        })
    });
    Json(json!({ "vozes": vozes }))
}

/// `POST /api/v1/voz/vozes/:id/baixar` — começa a baixar a voz; [`get_vozes`] acompanha.
async fn baixar(quem: Identidade, Path(id): Path<String>) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "seu papel não pode baixar vozes");
    }
    let Some(programa) = timbre(&id).map(|t| t.programa) else {
        return erro(StatusCode::NOT_FOUND, "voz desconhecida");
    };
    let em_andamento = downloads().insert(programa, None) == Some(None);
    if !em_andamento {
        // Num task próprio: um pânico no download também vira erro na tela.
        let download = tokio::spawn(async move { locutor::baixar(programa, &ambiente).await });
        tokio::spawn(async move {
            let falha = download.await.map_err(|e| e.to_string()).and_then(|r| r);
            if let Err(e) = &falha {
                tracing::warn!("voz: o download falhou: {e}");
            }
            let mut downloads = downloads();
            match falha {
                Ok(()) => downloads.remove(&programa),
                Err(e) => downloads.insert(programa, Some(e)),
            };
        });
    }
    (StatusCode::ACCEPTED, Json(json!({ "voz": id }))).into_response()
}
