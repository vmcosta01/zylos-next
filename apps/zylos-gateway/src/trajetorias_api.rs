//! Trajetórias para ajuste fino (F25.1n, estilo smithtune).
//!
//! `GET /trajetorias?bot=&validacao=0.1&semente=&aceitar_erros=&limite=`: as execuções
//! concluídas que o pedinte pode ver, no formato de chat com ferramentas (uma linha por
//! exemplo), divididas em treino e validação, com o manifesto e as descartadas com o motivo.
//! A regra do que fica de fora está em [`zylos_agente::trajetorias`].

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use zylos_agente::trajetorias;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/trajetorias", get(exportar))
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
    let defs = {
        let r = st.ferramentas.read().ok();
        let mapa: std::collections::HashMap<String, zylos_pensar::conversa::DefinicaoFerramenta> =
            lista
                .iter()
                .flat_map(|e| e.mensagens.iter())
                .filter_map(|m| match m {
                    zylos_pensar::conversa::Mensagem::Assistente { chamadas, .. } => {
                        Some(chamadas.iter().map(|c| c.nome.clone()).collect::<Vec<_>>())
                    }
                    _ => None,
                })
                .flatten()
                .filter_map(|n| {
                    let d = r.as_ref()?.perfil(&n)?.definicao();
                    Some((n, d))
                })
                .collect();
        mapa
    };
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
