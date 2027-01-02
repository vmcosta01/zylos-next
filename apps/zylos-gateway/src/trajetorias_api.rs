//! Trajetórias para ajuste fino (F25.1n, estilo smithtune).
//!
//! `GET /trajetorias?bot=&validacao=0.1&semente=&aceitar_erros=&limite=`: as execuções
//! concluídas que o pedinte pode ver, no formato de chat com ferramentas (uma linha por
//! exemplo), divididas em treino e validação, com o manifesto e as descartadas com o motivo.
//! A regra do que fica de fora está em [`zylos_agente::trajetorias`].
//!
//! `POST /trajetorias/aulas`: só os momentos que valem aula, das tarefas que o professor passa e
//! o aluno não (F109.3, [`zylos_agente::momentos`]).

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use zylos_agente::momentos::{self, Quem, Tentativa};
use zylos_agente::trajetorias;
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/trajetorias", get(exportar))
        .route("/trajetorias/aulas", post(aulas))
}

#[derive(Deserialize)]
struct Filtro {
    bot: Option<String>,
    #[serde(default = "dez_por_cento")]
    validacao: f64,
    #[serde(default)]
    semente: String,
    #[serde(default)]
    aceitar_erros: bool,
    limite: Option<usize>,
}

fn dez_por_cento() -> f64 {
    0.1
}

async fn exportar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(f): Query<Filtro>,
) -> Response {
    let mut lista: Vec<zylos_agente::Execucao> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            if !quem.pode_ver(&e.tenant) || f.bot.as_deref().is_some_and(|b| b != e.bot) {
                return None;
            }
            Some(e.clone())
        })
        .collect();
    // Mais antigas primeiro: a ordem do arquivo não muda quando chegam execuções novas.
    lista.sort_by(|a, b| a.criada_em.cmp(&b.criada_em).then(a.id.cmp(&b.id)));
    lista.truncate(f.limite.unwrap_or(5_000).min(50_000));
    let defs = definicoes(&st, &lista);
    let x = trajetorias::exportar(
        &lista,
        &|n| defs.get(n).cloned(),
        f.aceitar_erros,
        f.validacao.clamp(0.0, 0.5),
        &f.semente,
    );
    Json(json!({
        "treino": x.treino,
        "validacao": x.validacao,
        "manifesto": x.manifesto,
        "descartadas": x.descartadas,
    }))
    .into_response()
}

/// A definição de cada ferramenta usada nas execuções.
fn definicoes(
    st: &ExecucoesState,
    lista: &[zylos_agente::Execucao],
) -> HashMap<String, DefinicaoFerramenta> {
    let Ok(registro) = st.ferramentas.read() else {
        return HashMap::new();
    };
    lista
        .iter()
        .flat_map(|e| &e.mensagens)
        .filter_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .filter_map(|c| Some((c.nome.clone(), registro.perfil(&c.nome)?.definicao())))
        .collect()
}

#[derive(Deserialize)]
struct PedidoAulas {
    tentativas: Vec<Tentativa>,
    #[serde(default = "trinta_por_cento")]
    prova: f64,
    #[serde(default)]
    semente: String,
}

fn trinta_por_cento() -> f64 {
    0.3
}

/// F109.3: as aulas tiradas das tarefas que o professor passa e o aluno não.
async fn aulas(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoAulas>,
) -> Response {
    // Execução que o pedinte não pode ver sai como não achada.
    let lista: Vec<zylos_agente::Execucao> = p
        .tentativas
        .iter()
        .filter(|t| t.quem == Quem::Professor && t.passou)
        .filter_map(|t| {
            let e = st.execucoes.get(&t.execucao)?.execucao.lock().ok()?.clone();
            quem.pode_ver(&e.tenant).then_some(e)
        })
        .collect();
    let defs = definicoes(&st, &lista);
    Json(momentos::escolher(
        &p.tentativas,
        &|id| lista.iter().find(|e| e.id == id).cloned(),
        &|n| defs.get(n).cloned(),
        p.prova.clamp(0.0, 0.5),
        &p.semente,
    ))
    .into_response()
}
