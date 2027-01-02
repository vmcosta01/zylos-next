//! F70: rotas que explicam uma execução com prova.
//!
//! - `GET /api/v1/execucoes/:id/explicacao`: onde e por que falhou, sinais de trapaça e o que falta
//!   de prova. Não chama modelo.
//! - `POST /api/v1/julgamentos` `{execucoes, juiz, rubrica?, amostra?, semente?, so_estimar?}`:
//!   julga as execuções pelos critérios da rubrica. `so_estimar` diz quanto custaria.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_agente::julgamento::guarda::{self, Estimativa, Guarda};
use zylos_agente::julgamento::juiz::{self, Julgamento, Previa};
use zylos_agente::julgamento::prova::{self, Placar};
use zylos_agente::julgamento::rubrica::{Rubrica, PADRAO};
use zylos_agente::julgamento::{evidencia, tipos_falha, trapaca, Escopo};
use zylos_agente::{EstadoExecucao, Execucao};

use crate::avaliacao_api::{nao_achou, pasta, ruim, sem_permissao};
use crate::execucoes_api::{cerebro_do_bot, problema_simples, visivel, ExecucoesState};
use crate::identidade::Identidade;

/// Tokens de uma leitura do juiz enquanto não há três anteriores para medir.
const PALPITE: u64 = 20_000;
/// Execuções citadas num pedido.
const MAX_EXECUCOES: usize = 200;
/// Execuções que um pedido manda ao juiz.
const MAX_A_JULGAR: usize = 20;
const EM_PARALELO: usize = 3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoJulgamentos {
    execucoes: Vec<String>,
    /// Bot cujo modelo julga.
    juiz: String,
    /// Texto TOML; vazio = "cumpriu a tarefa".
    #[serde(default)]
    rubrica: Option<String>,
    /// Julga só tantas, sorteadas por `semente`.
    #[serde(default)]
    amostra: Option<usize>,
    #[serde(default)]
    semente: String,
    #[serde(default)]
    so_estimar: bool,
}

#[derive(Debug, Serialize)]
struct RespostaJulgamentos {
    rubrica: String,
    assinatura: String,
    estimativa: Estimativa,
    julgamentos: Vec<Julgamento>,
    /// Só as execuções limpas; as com trapaça ficam em `sujas`.
    placar: Placar,
    sujas: usize,
    /// Observadas entre as que deu para julgar; vazio se nenhuma deu.
    taxa: Option<f64>,
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/execucoes/:id/explicacao", get(explicacao))
        .route("/julgamentos", post(julgamentos))
}

/// Uma cópia da execução, ou a resposta 404 se `quem` não a vê.
#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
fn copia(st: &ExecucoesState, quem: &Identidade, id: &str) -> Result<Execucao, Response> {
    let entrada = visivel(st, quem, id).ok_or_else(|| nao_achou("execução", id))?;
    let copia = entrada.execucao.lock().map(|e| e.clone());
    copia.map_err(|_| {
        problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "interno",
            "Erro interno",
            format!("não consegui ler a execução {id}"),
        )
    })
}

async fn explicacao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let e = match copia(&st, &quem, &id) {
        Ok(e) => e,
        Err(resposta) => return resposta,
    };
    let diagnostico = tipos_falha::diagnosticar(&e);
    let faltas = prova::conferir(&e, &evidencia::projetar(&e, Escopo::ComResultado));
    let faltas_texto: Vec<String> = faltas.iter().map(ToString::to_string).collect();
    Json(json!({
        "concluiu": e.estado == EstadoExecucao::Concluida,
        "nome": diagnostico.as_ref().map(|d| d.codigo.nome()),
        "diagnostico": diagnostico,
        "trapacas": trapaca::triar(&e, e.foto_espaco.as_ref()),
        "faltas": faltas,
        "faltas_texto": faltas_texto,
    }))
    .into_response()
}

async fn julgamentos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoJulgamentos>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    if !(1..=MAX_EXECUCOES).contains(&p.execucoes.len()) {
        return ruim(format!("execucoes: mande de 1 a {MAX_EXECUCOES}"));
    }
    let rubrica = match Rubrica::de_toml(p.rubrica.as_deref().unwrap_or(PADRAO)) {
        Ok(r) => r,
        Err(e) => return ruim(e.to_string()),
    };
    let quantas = p.amostra.unwrap_or(p.execucoes.len());
    let mut execucoes = Vec::new();
    for id in guarda::amostra(&p.execucoes, quantas, &p.semente) {
        match copia(&st, &quem, id) {
            Ok(e) => execucoes.push(e),
            Err(resposta) => return resposta,
        }
    }
    let cerebro = match cerebro_do_bot(&st, &quem.tenant, &p.juiz).await {
        Ok(c) => c,
        Err(e) => return ruim(format!("o bot juiz {} não carregou: {e}", p.juiz)),
    };
    let modelo = juiz::nome_do_modelo(&*cerebro);
    let guarda = Guarda::abrir(pasta(&st, &quem.tenant, "julgamentos"));
    let estimativa = estimar(&execucoes, &rubrica, &modelo, &guarda);
    let mut resposta = RespostaJulgamentos {
        rubrica: rubrica.id.clone(),
        assinatura: rubrica.assinatura(),
        estimativa,
        julgamentos: Vec::new(),
        placar: Placar::default(),
        sujas: 0,
        taxa: None,
    };
    if p.so_estimar {
        return Json(resposta).into_response();
    }
    if resposta.estimativa.a_julgar > MAX_A_JULGAR {
        return ruim(format!(
            "são {} execuções a julgar e o máximo é {MAX_A_JULGAR}: use `amostra`",
            resposta.estimativa.a_julgar
        ));
    }
    if resposta.estimativa.a_julgar == 0 {
        resposta.julgamentos = execucoes
            .iter()
            .filter_map(|e| juiz::julgar_sem_modelo(e, &rubrica, &modelo, Some(&guarda)))
            .collect();
    } else {
        let testado = match zylos_agente::julgamento::sonda::testar(&*cerebro, Some(&guarda)).await
        {
            Ok(t) => t,
            Err(erro) => return ruim(erro),
        };
        let pedidos: Vec<_> = execucoes
            .iter()
            .map(|e| {
                // F110.4: o juiz também não recebe o que a execução leu de um cliente reservado.
                zylos_egress::reservado::na_execucao(
                    Arc::new(e.reservada.into()),
                    juiz::julgar(e, &rubrica, &testado, Some(&guarda)),
                )
            })
            .collect();
        resposta.julgamentos = futures_util::stream::iter(pedidos)
            .buffered(EM_PARALELO)
            .collect()
            .await;
    }
    for j in &resposta.julgamentos {
        if trapaca::contaminada(&j.trapacas) {
            resposta.sujas += 1;
        } else {
            resposta.placar.somar(j.conclusao);
        }
    }
    resposta.taxa = resposta.placar.taxa();
    Json(resposta).into_response()
}

/// Quanto custa julgar estas execuções, medido pelos julgamentos anteriores.
fn estimar(execucoes: &[Execucao], rubrica: &Rubrica, modelo: &str, guarda: &Guarda) -> Estimativa {
    let (mut a_julgar, mut guardados) = (0, 0);
    for e in execucoes {
        match juiz::prever(e, rubrica, modelo, guarda) {
            Previa::AJulgar => a_julgar += 1,
            Previa::Guardado => guardados += 1,
            Previa::SemProva => {}
        }
    }
    let anteriores = guarda.tokens_anteriores(&rubrica.assinatura(), modelo);
    let palpite = PALPITE * u64::from(rubrica.juiz.repeticoes);
    guarda::estimar(&anteriores, a_julgar, guardados, palpite)
}
