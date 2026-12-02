//! F33 trilha A no gateway: a evolução (`zylos-evolucao`) ligada às execuções e às rotas.
//!
//! - No começo de cada execução, as memórias do tenant entram no fim da mensagem de sistema
//!   ([`trecho_de_memoria`]).
//! - Quando uma execução de primeiro nível termina, o revisor roda em segundo plano
//!   ([`revisar_em_segundo_plano`]): grava o rastro bruto e, se a conversa tem sinais, chama o
//!   modelo do próprio bot dentro do teto diário (US$ 0,30).
//! - Cada mudança é um commit no `~/.zylos/conhecimento` e uma entrada `evolucao.mudanca` no
//!   livro de evidências.
//!
//! Ambiente: `ZYLOS_EVOLUCAO` = `desligado` (não liga), `observar` (nível 0: só propõe) ou
//! vazio/`sozinho` (nível 1, o padrão aprovado em 02/12/2026).
//!
//! ## Endpoints (sob `/api/v1`, só quem administra a instalação: o conhecimento é da máquina)
//! - `GET  /evolucao/resumo?dia=AAAA-MM-DD`  resumo do dia (JSON e `markdown`)
//! - `GET  /evolucao/historico?limite=N`     últimos commits do conhecimento
//! - `GET  /evolucao/propostas`              propostas (pendentes primeiro)
//! - `POST /evolucao/propostas/:id/aprovar`  aplica a proposta
//! - `POST /evolucao/propostas/:id/rejeitar` guarda como rejeitada
//! - `POST /evolucao/desfazer`               `{"commit": "..."}` ou `{"desde": "RFC 3339"}`;
//!   sem corpo, tudo que mudou sozinho hoje

use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::{
    extract::{Path as Caminho, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::json;
use zylos_evidence_ledger::AppendRequest;
use zylos_evolucao::curador::Contadores;
use zylos_evolucao::{
    memoria, Conversa, ErroEvolucao, Evolucao, LivroEmMemoria, LivroEvolucao, Nivel, Pastas,
    Politica, RegistroEvolucao, ResumoDiario, Revisor, TIPO_EVIDENCIA,
};

use crate::identidade::IdentidadeAdmin;
use crate::livro::LivroGateway;

/// A evolução do gateway.
pub struct EvolucaoGateway {
    pub ev: Evolucao,
    pub contadores: Mutex<Contadores>,
}

/// O livro de evidências do gateway visto pela evolução.
struct LivroDoGateway(Arc<LivroGateway>);

#[async_trait]
impl LivroEvolucao for LivroDoGateway {
    async fn registrar(&self, r: &RegistroEvolucao) -> Result<String, String> {
        let payload = serde_json::to_value(r).map_err(|e| e.to_string())?;
        let e = self
            .0
            .anexar(AppendRequest {
                evidence_type: TIPO_EVIDENCIA.into(),
                actor: "zylos-evolucao".into(),
                description: r.motivo.clone(),
                payload,
                tags: vec![r.commit.clone()],
            })
            .await?;
        Ok(e.id)
    }
}

impl EvolucaoGateway {
    /// Abre na casa dada.
    pub fn abrir(
        casa: &Path,
        nivel: Nivel,
        livro: Option<Arc<LivroGateway>>,
    ) -> Result<Self, ErroEvolucao> {
        let livro: Arc<dyn LivroEvolucao> = match livro {
            Some(l) => Arc::new(LivroDoGateway(l)),
            None => Arc::new(LivroEmMemoria::default()),
        };
        let pastas = Pastas::na_casa(casa);
        let contadores = Contadores::abrir(pastas.contadores())?;
        let ev = Evolucao::abrir(pastas, Politica { nivel }, livro)?;
        Ok(Self {
            ev,
            contadores: Mutex::new(contadores),
        })
    }
}

/// Liga a evolução conforme `ZYLOS_EVOLUCAO`. Falha (sem `git`, pasta sem permissão) não
/// derruba o gateway: fica desligada e avisa no log.
pub fn do_ambiente(
    ambiente: &dyn Fn(&str) -> Option<String>,
    livro: Option<Arc<LivroGateway>>,
) -> Option<Arc<EvolucaoGateway>> {
    let modo = ambiente("ZYLOS_EVOLUCAO").unwrap_or_default();
    let nivel = match modo.trim() {
        "desligado" | "0" | "false" => return None,
        "observar" => Nivel::Observar,
        _ => Nivel::Sozinho,
    };
    let casa = zylos_pensar::casa_zylos(ambiente);
    match EvolucaoGateway::abrir(&casa, nivel, livro) {
        Ok(e) => {
            tracing::info!(nivel = ?nivel, pasta = %casa.join("conhecimento").display(), "evolução ligada");
            Some(Arc::new(e))
        }
        Err(e) => {
            tracing::warn!(erro = %e, "evolução desligada");
            None
        }
    }
}

/// O trecho de memória do tenant para o fim da mensagem de sistema.
pub fn trecho_de_memoria(evo: &EvolucaoGateway, tenant: &str) -> Option<String> {
    match memoria::para_prompt(evo.ev.conhecimento(), tenant) {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!(erro = %e, "memória da evolução ilegível");
            None
        }
    }
}

/// Revisa uma execução terminada sem segurar quem chamou.
pub fn revisar_em_segundo_plano(
    evo: Arc<EvolucaoGateway>,
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    precos: Arc<crate::precos::Precos>,
    conversa: Conversa,
) {
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return;
    };
    h.spawn(async move {
        let revisor = Revisor {
            cerebro,
            tarifa: Arc::new(move |p, m, e, s| precos.custo_usd(p, m, e, s)),
        };
        match revisor
            .revisar(&evo.ev, Some(&evo.contadores), &conversa)
            .await
        {
            Ok(rel) => {
                if rel.esgotou_agora {
                    tracing::warn!(
                        teto = evo.ev.orcamento().teto_usd(),
                        "evolução bateu o teto do dia e parou até amanhã"
                    );
                }
                tracing::debug!(execucao = %conversa.execucao_id, sinais = ?rel.sinais, memorias = rel.memorias.len(), "revisão feita");
            }
            Err(e) => tracing::warn!(erro = %e, execucao = %conversa.execucao_id, "revisão falhou"),
        }
    });
}

type Estado = Option<Arc<EvolucaoGateway>>;

fn desligada() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"error": "a evolução está desligada (ZYLOS_EVOLUCAO=desligado ou sem git)"})),
    )
        .into_response()
}

fn erro(e: ErroEvolucao) -> Response {
    let status = match e {
        ErroEvolucao::PropostaDesconhecida(_) | ErroEvolucao::CommitDesconhecido(_) => {
            StatusCode::NOT_FOUND
        }
        ErroEvolucao::CaminhoProibido(_) | ErroEvolucao::MudancaVazia => StatusCode::BAD_REQUEST,
        ErroEvolucao::Git { .. } => StatusCode::CONFLICT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({"error": e.to_string()}))).into_response()
}

#[derive(Debug, Deserialize)]
struct ConsultaResumo {
    dia: Option<NaiveDate>,
}

async fn resumo(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaResumo>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let dia = q.dia.unwrap_or_else(zylos_evolucao::orcamento::hoje_local);
    let r = tokio::task::spawn_blocking(move || ResumoDiario::montar(&evo.ev, dia, &chrono::Local))
        .await;
    match r {
        Ok(Ok(r)) => Json(json!({"resumo": r, "markdown": r.para_markdown()})).into_response(),
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

#[derive(Debug, Deserialize)]
struct ConsultaHistorico {
    limite: Option<usize>,
}

async fn historico(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaHistorico>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let limite = q.limite.unwrap_or(50).clamp(1, 500);
    match tokio::task::spawn_blocking(move || evo.ev.conhecimento().historico(limite)).await {
        Ok(Ok(v)) => Json(json!({"commits": v})).into_response(),
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

async fn propostas(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.ev.propostas() {
        Ok(mut v) => {
            v.sort_by_key(|p| p.estado != zylos_evolucao::EstadoProposta::Pendente);
            Json(json!({"propostas": v})).into_response()
        }
        Err(e) => erro(e),
    }
}

async fn aprovar(
    State(st): State<Estado>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Caminho(id): Caminho<String>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.ev.aprovar(&id, &quem.dono).await {
        Ok(d) => Json(json!({"desfecho": d})).into_response(),
        Err(e) => erro(e),
    }
}

async fn rejeitar(
    State(st): State<Estado>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Caminho(id): Caminho<String>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.ev.rejeitar(&id, &quem.dono) {
        Ok(p) => Json(json!({"proposta": p})).into_response(),
        Err(e) => erro(e),
    }
}

#[derive(Debug, Default, Deserialize)]
struct PedidoDesfazer {
    commit: Option<String>,
    desde: Option<DateTime<Utc>>,
}

async fn desfazer(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    corpo: Option<Json<PedidoDesfazer>>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let p = corpo.map(|Json(p)| p).unwrap_or_default();
    let r = match p.commit {
        Some(c) => evo.ev.desfazer(&c).await.map(|c| vec![c]),
        None => {
            let desde = p.desde.unwrap_or_else(|| {
                zylos_evolucao::resumo::limites_do_dia(
                    zylos_evolucao::orcamento::hoje_local(),
                    &chrono::Local,
                )
                .0
            });
            evo.ev.desfazer_automaticas(desde).await
        }
    };
    match r {
        Ok(v) => Json(json!({"desfeitos": v})).into_response(),
        Err(e) => erro(e),
    }
}

/// As rotas (estado próprio; vira `Router<()>` para o `.merge`).
pub fn router(st: Estado) -> Router {
    Router::new()
        .route("/evolucao/resumo", get(resumo))
        .route("/evolucao/historico", get(historico))
        .route("/evolucao/propostas", get(propostas))
        .route("/evolucao/propostas/:id/aprovar", post(aprovar))
        .route("/evolucao/propostas/:id/rejeitar", post(rejeitar))
        .route("/evolucao/desfazer", post(desfazer))
        .with_state(st)
}

/// A conversa de uma execução terminada, para o revisor.
pub fn conversa_da(e: &zylos_agente::tipos::Execucao) -> Conversa {
    Conversa::das_mensagens(
        &e.id,
        &e.tenant,
        &e.bot,
        e.atualizada_em,
        &e.mensagens,
        e.estado == zylos_agente::tipos::EstadoExecucao::Concluida,
    )
}
