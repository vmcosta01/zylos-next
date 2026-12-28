//! Tela do que nasce desligado (90.5): lista, liga e desliga para a próxima subida.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::bots_api::ambiente;
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::recursos::{self, Recurso};

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/recursos", get(get_recursos))
        .route("/recursos/:id", put(put_recurso))
}

fn erro(status: StatusCode, mensagem: &str) -> Response {
    (status, Json(json!({ "error": mensagem }))).into_response()
}

/// Se está ligado por um ajuste guardado em outra tela, sem passar pela variável.
fn por_outra_tela(id: &str, st: &ExecucoesState, tenant: &str) -> bool {
    match id {
        "resumo-da-manha" => crate::ajustes::ler_ou_padrao().resumo_manha.ligado,
        "limite-de-gasto" => {
            let cota = st.seguranca.cotas.da(tenant);
            cota.max_custo_diario_usd.is_some()
        }
        _ => false,
    }
}

/// O valor da variável nunca vai na resposta: algumas guardam segredo.
fn item(r: &Recurso, ligados: &[String], st: &ExecucoesState, tenant: &str) -> Value {
    let agora =
        r.esta_ligado(ambiente(&r.variavel).as_deref()) || por_outra_tela(&r.id, st, tenant);
    let do_sistema = r.do_sistema() && !r.outra_tela;
    let depois = if do_sistema || r.outra_tela {
        agora
    } else {
        r.botao && ligados.contains(&r.id)
    };
    json!({
        "id": r.id,
        "variavel": r.variavel,
        "nome_pt": r.nome_pt,
        "nome_en": r.nome_en,
        "faz_pt": r.faz_pt,
        "faz_en": r.faz_en,
        "porque_pt": r.porque_pt,
        "porque_en": r.porque_en,
        "falta_pt": r.falta_pt,
        "falta_en": r.falta_en,
        "botao": r.botao,
        "outra_tela": r.outra_tela,
        "ligado_agora": agora,
        "ligado_depois": depois,
        "travado_por": do_sistema.then_some(&r.variavel),
        "falta_variavel": r.falta_variavel(&ambiente),
    })
}

fn mostrar(
    ligados: Result<Vec<String>, String>,
    st: &ExecucoesState,
    quem: &Identidade,
) -> Response {
    match ligados {
        Ok(ids) => {
            let itens: Vec<Value> = recursos::registro()
                .iter()
                .map(|r| item(r, &ids, st, &quem.tenant))
                .collect();
            Json(json!({ "recursos": itens })).into_response()
        }
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, &e),
    }
}

async fn get_recursos(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "só o administrador da instalação");
    }
    mostrar(recursos::ler(), &st, &quem)
}

#[derive(Deserialize)]
struct Pedido {
    ligado: bool,
}

async fn put_recurso(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(pedido): Json<Pedido>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "só o administrador da instalação");
    }
    let Some(r) = recursos::registro().iter().find(|r| r.id == id) else {
        return erro(StatusCode::NOT_FOUND, "recurso desconhecido");
    };
    let recusa = if !r.botao {
        Some("este recurso não se liga pela tela".to_string())
    } else if r.do_sistema() {
        Some(format!("definido pela variável do sistema {}", r.variavel))
    } else if pedido.ligado && !r.falta_variavel(&ambiente).is_empty() {
        Some(format!("falta antes: {}", r.falta_pt))
    } else {
        None
    };
    match recusa {
        Some(motivo) => erro(StatusCode::CONFLICT, &motivo),
        None => mostrar(recursos::guardar(&r.id, pedido.ligado), &st, &quem),
    }
}
