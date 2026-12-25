//! Domínios em que a leitura de páginas usa o modo furtivo (F69.3): listar, ligar e
//! desligar. Só quem administra a instalação; os bots não chegam aqui (`ganchos.rs`).

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use zylos_ferramentas::furtivo::{arquivo, Dominio, Lista};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

/// Cobre ler, mudar e gravar.
static TRAVA: Mutex<()> = Mutex::const_new(());

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ligar {
    dominio: String,
    motivo: String,
    #[serde(default)]
    proxies: Vec<String>,
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/crawl/furtivo", get(listar).post(ligar))
        .route("/crawl/furtivo/:dominio", delete(desligar))
}

fn negado() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "so-quem-administra",
        "Sem permissão",
        "só quem administra a instalação mexe no modo furtivo".to_string(),
    )
}

fn ilegivel(e: String) -> Response {
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "furtivo-ilegivel",
        "Lista do modo furtivo inacessível",
        e,
    )
}

/// Abre a lista, aplica `mudar` e grava se ele disser que mudou.
async fn com_lista<T: Send + 'static>(
    mudar: impl FnOnce(&mut Lista) -> (T, bool) + Send + 'static,
) -> Result<T, String> {
    let _vez = TRAVA.lock().await;
    let caminho = arquivo(&crate::bots_api::ambiente);
    tokio::task::spawn_blocking(move || {
        let mut lista = Lista::abrir(&caminho)?;
        let (saida, mudou) = mudar(&mut lista);
        if mudou {
            lista.salvar(&caminho)?;
        }
        Ok(saida)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn para_tela(d: &Dominio) -> Value {
    let mut v = json!(d);
    v["vencido"] = json!(d.rever_em <= Utc::now());
    v
}

async fn listar(quem: Identidade) -> Response {
    if !quem.administra_a_instalacao() {
        return negado();
    }
    match com_lista(|l| (l.dominios.iter().map(para_tela).collect::<Vec<_>>(), false)).await {
        Ok(dominios) => Json(json!({ "dominios": dominios })).into_response(),
        Err(e) => ilegivel(e),
    }
}

async fn ligar(quem: Identidade, Json(p): Json<Ligar>) -> Response {
    if !quem.administra_a_instalacao() {
        return negado();
    }
    let feito = com_lista(move |l| {
        let r = l
            .ligar(&p.dominio, &p.motivo, p.proxies, Utc::now())
            .map(para_tela);
        let mudou = r.is_ok();
        (r, mudou)
    })
    .await;
    match feito {
        Ok(Ok(d)) => (StatusCode::CREATED, Json(d)).into_response(),
        Ok(Err(e)) => problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "furtivo-recusado",
            "Não dá para ligar o modo furtivo",
            e,
        ),
        Err(e) => ilegivel(e),
    }
}

async fn desligar(quem: Identidade, Path(dominio): Path<String>) -> Response {
    if !quem.administra_a_instalacao() {
        return negado();
    }
    let alvo = dominio.clone();
    let feito = com_lista(move |l| {
        let achou = l.desligar(&alvo);
        (achou, achou)
    })
    .await;
    match feito {
        Ok(true) => Json(json!({"desligado": true})).into_response(),
        Ok(false) => problema_simples(
            StatusCode::NOT_FOUND,
            "furtivo-inexistente",
            "Domínio não está ligado",
            format!("{dominio} não está na lista do modo furtivo"),
        ),
        Err(e) => ilegivel(e),
    }
}
