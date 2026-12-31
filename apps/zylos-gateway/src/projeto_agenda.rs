//! O que está agendado num projeto (31.11), numa lista só: os retornos que o coordenador marcou,
//! os lembretes das conversas paradas, o pulso dos cargos, os fluxos com agenda e os gatilhos.
//!
//! - `GET /api/v1/projetos/:nome/agenda`: a lista, do que acontece primeiro ao último.
//! - `DELETE /api/v1/projetos/:nome/agenda/:id`: cancela um retorno do coordenador.

use std::collections::HashSet;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::{DateTime, Local, SecondsFormat, TimeZone, Utc};
use serde::Serialize;
use serde_json::json;
use zylos_empresa::projeto::{deslocamento_min, ler_data};
use zylos_empresa::{Empresa, Loja, Situacao};
use zylos_fluxos::agenda::Cron;
use zylos_fluxos::TipoNo;

use crate::empresas_api::{erro, nao_achou, resposta_erro, sem_permissao, Erro};
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/projetos/:nome/agenda", get(get_agenda))
        .route("/projetos/:nome/agenda/:id", delete(delete_agenda))
}

/// Uma linha da agenda; `id` só existe no que dá para cancelar.
#[derive(Serialize, Default)]
struct Item {
    tipo: &'static str,
    id: Option<u64>,
    titulo: String,
    quando: Option<String>,
    repete: Option<String>,
    detalhe: String,
    tentativas: u32,
    erro: String,
    conversa: Option<u64>,
    pode_cancelar: bool,
}

fn em_utc<Tz: TimeZone>(t: DateTime<Tz>) -> String {
    t.with_timezone(&Utc)
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Pela hora, com o que não tem hora no fim; empate pelo título.
fn ordenar(itens: &mut [Item]) {
    itens.sort_by_cached_key(|i| {
        let quando = i.quando.as_deref().and_then(ler_data);
        (quando.is_none(), quando, i.titulo.clone())
    });
}

async fn get_agenda(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let Some(e) = loja.ler(&nome) else {
        return resposta_erro(nao_achou(&nome));
    };
    let mut itens = despertares(&loja, &nome);
    itens.extend(lembretes(&loja, &nome));
    itens.extend(pulsos(&e));
    itens.extend(fluxos(&st, &quem, &e));
    if quem.administra_a_instalacao() {
        itens.extend(gatilhos(&e));
    }
    ordenar(&mut itens);
    Json(json!({
        "itens": itens,
        "deslocamento_min": deslocamento_min(e.fuso.as_deref(), Utc::now()),
    }))
    .into_response()
}

async fn delete_agenda(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, id)): Path<(String, u64)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("cancelar o que está agendado");
    }
    let loja = st.areas.empresas.do_tenant(&quem.tenant);
    let _g = st.areas.empresas.trava.lock().await;
    match cancelar(&loja, &nome, id) {
        Ok(()) => Json(json!({"cancelado": id})).into_response(),
        Err(e) => resposta_erro(e),
    }
}

/// Quem chama segura a trava das empresas.
fn cancelar(loja: &Loja, nome: &str, id: u64) -> Result<(), Erro> {
    if !loja.existe(nome) {
        return Err(nao_achou(nome));
    }
    let mut agenda = loja.agenda(nome);
    if !agenda.desmarcar(id) {
        return Err(erro(
            StatusCode::NOT_FOUND,
            "agendado-inexistente",
            format!("não há nada agendado com o número {id}"),
        ));
    }
    loja.gravar_agenda(nome, &agenda)
        .map_err(|m| erro(StatusCode::INTERNAL_SERVER_ERROR, "gravacao", m))
}

fn despertares(loja: &Loja, nome: &str) -> Vec<Item> {
    loja.agenda(nome)
        .despertares
        .into_iter()
        .map(|d| Item {
            tipo: "despertar",
            id: Some(d.id),
            titulo: d.motivo,
            quando: Some(d.quando),
            tentativas: d.tentativas,
            erro: d.ultimo_erro,
            pode_cancelar: true,
            ..Default::default()
        })
        .collect()
}

fn lembretes(loja: &Loja, nome: &str) -> Vec<Item> {
    loja.quadro(nome)
        .tarefas
        .into_iter()
        .filter(|t| t.situacao == Situacao::Parada && t.arquivada_em.is_none())
        .filter(|t| t.lembrar_em.is_some())
        .map(|t| Item {
            tipo: "lembrete",
            titulo: t.titulo,
            quando: t.lembrar_em,
            conversa: Some(t.id),
            ..Default::default()
        })
        .collect()
}

/// O que segue um cron na hora do servidor (pulso e fluxo).
fn pelo_cron(tipo: &'static str, titulo: &str, bot: &str, cron: &str) -> Item {
    let proxima = Cron::ler(cron).ok().and_then(|c| c.proxima(Local::now()));
    let erro = if proxima.is_none() {
        "horário inválido"
    } else {
        ""
    };
    Item {
        tipo,
        titulo: titulo.to_string(),
        quando: proxima.map(em_utc),
        repete: Some(cron.to_string()),
        detalhe: bot.to_string(),
        erro: erro.to_string(),
        ..Default::default()
    }
}

fn pulsos(e: &Empresa) -> Vec<Item> {
    e.cargos
        .iter()
        .filter_map(|c| Some(pelo_cron("pulso", &c.titulo, &c.bot, c.pulso.as_deref()?)))
        .collect()
}

/// Os fluxos com agenda que usam algum bot do projeto.
fn fluxos(st: &ExecucoesState, quem: &Identidade, e: &Empresa) -> Vec<Item> {
    let bots: HashSet<&str> = e.cargos.iter().map(|c| c.bot.as_str()).collect();
    st.areas
        .fluxos
        .do_tenant(&quem.tenant)
        .listar()
        .iter()
        .filter_map(|f| {
            let cron = f.agenda.as_deref()?;
            let bot = f
                .nos
                .iter()
                .filter(|n| n.tipo == TipoNo::Agente)
                .filter_map(|n| n.config["bot"].as_str())
                .find(|b| bots.contains(b))?;
            Some(pelo_cron("fluxo", &f.nome, bot, cron))
        })
        .collect()
}

fn gatilhos(e: &Empresa) -> Vec<Item> {
    crate::gatilhos_api::agendados(&e.pastas)
        .into_iter()
        .map(|g| Item {
            tipo: "gatilho",
            titulo: g.id,
            quando: g.quando.map(em_utc),
            repete: Some(g.repete),
            detalhe: g.bot,
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordena_pela_hora_e_deixa_o_sem_hora_no_fim() {
        let item = |titulo: &str, quando: Option<&str>| Item {
            titulo: titulo.into(),
            quando: quando.map(String::from),
            ..Default::default()
        };
        let mut itens = vec![
            item("sem hora", None),
            item("b", Some("2026-01-01T12:00:00Z")),
            // 09:00 em Brasília é 12:00 em UTC: empata com o de cima e vai pelo título.
            item("a", Some("2026-01-01T09:00:00-03:00")),
            item("primeiro", Some("2026-01-01T08:00:00Z")),
        ];
        ordenar(&mut itens);
        let titulos: Vec<&str> = itens.iter().map(|i| i.titulo.as_str()).collect();
        assert_eq!(titulos, ["primeiro", "a", "b", "sem hora"]);
    }
}
