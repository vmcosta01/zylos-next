//! Modelo forte planeja, barato executa (F34.22).
//!
//! - `POST /api/v1/planos/arvore` `{bot_forte, objetivo, contexto}`: o bot forte monta a árvore
//!   de decisões; volta a árvore e a primeira rodada de perguntas (toda a fronteira de uma vez,
//!   cada uma com a resposta recomendada).
//! - `POST /api/v1/planos/responder` `{arvore, rodada, texto}`: aplica as respostas ("1: sim",
//!   "2 - SQLite", "sim" para tudo) e devolve a próxima rodada, ou `decidida: true`.
//! - `POST /api/v1/planos/plano` `{bot_forte, objetivo, contexto, arvore}`: com a árvore
//!   decidida, o bot forte escreve o plano autocontido; volta o plano, os problemas que a
//!   validação achou e o plano em Markdown.
//! - `POST /api/v1/planos/executar` `{bot_barato, bot_forte, plano}`: plano sem problema é
//!   executado pelo bot barato (passo a passo, com a verificação de cada um) e revisado pelo
//!   bot forte contra o "pronto quando". Plano com problema é recusado antes de gastar.
//!
//! Tudo sem estado no gateway: o cockpit guarda a árvore e o plano entre as chamadas. Cada
//! chamada de bot é uma execução normal (aparece na lista, com custo e aprovações).

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_agente::afiar::{self, ArvoreDecisoes, PlanoAutocontido, Rodada};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::orchestrate_api::rodar_agente;

pub fn router() -> Router<ExecucoesState> {
    Router::new()
        .route("/planos/arvore", post(post_arvore))
        .route("/planos/responder", post(post_responder))
        .route("/planos/plano", post(post_plano))
        .route("/planos/executar", post(post_executar))
}

fn recusa(status: StatusCode, msg: impl Into<String>, extra: Value) -> Response {
    let mut v = json!({"erro": msg.into()});
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        o.extend(e.clone());
    }
    (status, Json(v)).into_response()
}

/// Roda um bot com o pedido e devolve (texto, custo).
async fn pedir(
    st: &ExecucoesState,
    quem: &Identidade,
    bot: &str,
    pedido: String,
) -> Result<(String, f64), Box<Response>> {
    // O plano tem a própria conferência (o bot forte revisa contra o "pronto quando"), e as
    // respostas daqui são texto: o juiz de objetivo (F32.3) leria "test result: ok" de um
    // plano como afirmação de teste rodado.
    let p = json!({"tarefa": pedido, "limites": {"sem_juiz_objetivo": true}});
    match rodar_agente(st, quem, bot, &p, 0).await {
        Ok(v) => Ok((
            v["resposta"].as_str().unwrap_or_default().to_string(),
            v["custo_usd"].as_f64().unwrap_or(0.0),
        )),
        Err((m, _)) => Err(Box::new(recusa(
            StatusCode::BAD_GATEWAY,
            m,
            json!({"bot": bot}),
        ))),
    }
}

#[derive(Deserialize)]
struct PedidoArvore {
    bot_forte: String,
    objetivo: String,
    #[serde(default)]
    contexto: String,
}

async fn post_arvore(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoArvore>,
) -> Response {
    if !quem.pode_executar() {
        return recusa(
            StatusCode::FORBIDDEN,
            "sem permissão para rodar bots",
            json!({}),
        );
    }
    if p.objetivo.trim().is_empty() {
        return recusa(
            StatusCode::UNPROCESSABLE_ENTITY,
            "diga o objetivo",
            json!({}),
        );
    }
    let (t, custo) = match pedir(
        &st,
        &quem,
        &p.bot_forte,
        afiar::pedido_arvore(&p.objetivo, &p.contexto),
    )
    .await
    {
        Ok(x) => x,
        Err(r) => return *r,
    };
    match afiar::ler_arvore(&t) {
        Ok(a) => {
            let r = afiar::proxima_rodada(&a, 1);
            Json(json!({
                "arvore": a,
                "decidida": r.is_none(),
                "texto": r.as_ref().map(afiar::texto_da_rodada),
                "rodada": r,
                "custo_usd": custo,
            }))
            .into_response()
        }
        Err(problemas) => recusa(
            StatusCode::BAD_GATEWAY,
            "o bot forte não devolveu uma árvore válida",
            json!({"problemas": problemas, "resposta": t, "custo_usd": custo}),
        ),
    }
}

#[derive(Deserialize)]
struct PedidoResponder {
    arvore: ArvoreDecisoes,
    rodada: Rodada,
    texto: String,
}

async fn post_responder(quem: Identidade, Json(mut p): Json<PedidoResponder>) -> Response {
    if !quem.pode_executar() {
        return recusa(StatusCode::FORBIDDEN, "sem permissão", json!({}));
    }
    let respostas = afiar::ler_respostas(&p.texto, &p.rodada);
    if respostas.is_empty() {
        return recusa(
            StatusCode::UNPROCESSABLE_ENTITY,
            "não achei respostas: use \"1: sim\", \"2 - outra coisa\" ou só \"sim\"",
            json!({}),
        );
    }
    let mut erros = Vec::new();
    for (id, r) in &respostas {
        if let Err(e) = p.arvore.responder(id, r) {
            erros.push(e);
        }
    }
    let prox = afiar::proxima_rodada(&p.arvore, p.rodada.numero + 1);
    Json(json!({
        "arvore": p.arvore,
        "decidida": prox.is_none(),
        "texto": prox.as_ref().map(afiar::texto_da_rodada),
        "rodada": prox,
        "erros": erros,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct PedidoPlano {
    bot_forte: String,
    objetivo: String,
    #[serde(default)]
    contexto: String,
    arvore: ArvoreDecisoes,
}

async fn post_plano(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoPlano>,
) -> Response {
    if !quem.pode_executar() {
        return recusa(
            StatusCode::FORBIDDEN,
            "sem permissão para rodar bots",
            json!({}),
        );
    }
    if !p.arvore.decidida() {
        return recusa(
            StatusCode::CONFLICT,
            "ainda há decisões em aberto: responda a rodada antes de pedir o plano",
            json!({"rodada": afiar::proxima_rodada(&p.arvore, 1)}),
        );
    }
    let (t, custo) = match pedir(
        &st,
        &quem,
        &p.bot_forte,
        afiar::pedido_plano(&p.objetivo, &p.contexto, &p.arvore),
    )
    .await
    {
        Ok(x) => x,
        Err(r) => return *r,
    };
    match afiar::ler_plano(&t) {
        Ok(plano) => {
            let problemas = afiar::validar_plano(&plano);
            Json(json!({
                "markdown": afiar::plano_em_markdown(&plano),
                "plano": plano,
                "problemas": problemas,
                "custo_usd": custo,
            }))
            .into_response()
        }
        Err(e) => recusa(
            StatusCode::BAD_GATEWAY,
            format!("o bot forte não devolveu um plano: {e}"),
            json!({"resposta": t, "custo_usd": custo}),
        ),
    }
}

#[derive(Deserialize)]
struct PedidoExecutar {
    bot_barato: String,
    bot_forte: String,
    plano: PlanoAutocontido,
}

async fn post_executar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoExecutar>,
) -> Response {
    if !quem.pode_executar() {
        return recusa(
            StatusCode::FORBIDDEN,
            "sem permissão para rodar bots",
            json!({}),
        );
    }
    // O contrato vem antes do gasto: plano que o executor não consegue seguir sozinho volta.
    let problemas = afiar::validar_plano(&p.plano);
    if !problemas.is_empty() {
        return recusa(
            StatusCode::UNPROCESSABLE_ENTITY,
            "o plano não é autocontido",
            json!({"problemas": problemas}),
        );
    }
    let (relato, c1) =
        match pedir(&st, &quem, &p.bot_barato, afiar::pedido_execucao(&p.plano)).await {
            Ok(x) => x,
            Err(r) => return *r,
        };
    let (rev, c2) = match pedir(
        &st,
        &quem,
        &p.bot_forte,
        afiar::pedido_revisao(&p.plano, "", &relato),
    )
    .await
    {
        Ok(x) => x,
        Err(r) => return *r,
    };
    let (aprovado, faltas) = afiar::ler_revisao(&rev).unwrap_or((
        false,
        vec!["o revisor não devolveu um veredito legível".to_string()],
    ));
    let aprovado = aprovado && afiar::revisao_valida(&p.plano, aprovado, &faltas);
    Json(json!({
        "aprovado": aprovado,
        "faltas": faltas,
        "relato": relato,
        "revisao": rev,
        "custo_usd": c1 + c2,
    }))
    .into_response()
}
