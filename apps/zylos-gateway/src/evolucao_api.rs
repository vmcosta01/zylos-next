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
//! - Quando o dia vira, o resumo de ontem vai para `estado/resumos/<dia>.md` e, se algo
//!   mudou, para o Telegram ([`resumo_do_dia`]).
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
use zylos_evolucao::curador::{self, Contadores, Regras};
use zylos_evolucao::minerador::{self, Mineracao};
use zylos_evolucao::pesquisador::{Buscador, Pauta, Pesquisador, ResultadoBusca, Rodada};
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
    /// Pauta do pesquisador (33.6); uma tarefa mexe por vez.
    pub pauta: tokio::sync::Mutex<Pauta>,
    /// Quando o curador rodou pela última vez (`estado/curador.json`).
    pub curador_rodou: Mutex<Option<DateTime<Utc>>>,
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
        let pauta = Pauta::abrir(pastas.pauta())?;
        let curador_rodou = std::fs::read_to_string(pastas.estado.join("curador.txt"))
            .ok()
            .and_then(|t| DateTime::parse_from_rfc3339(t.trim()).ok())
            .map(|d| d.with_timezone(&Utc));
        let ev = Evolucao::abrir(pastas, Politica { nivel }, livro)?;
        Ok(Self {
            ev,
            contadores: Mutex::new(contadores),
            pauta: tokio::sync::Mutex::new(pauta),
            curador_rodou: Mutex::new(curador_rodou),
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
                if !rel.pesquisar.is_empty() {
                    let mut p = evo.pauta.lock().await;
                    let origem = format!("{}#{}", conversa.bot, conversa.execucao_id);
                    for q in &rel.pesquisar {
                        p.anotar(q, &origem, Utc::now());
                    }
                    if let Err(e) = p.salvar() {
                        tracing::warn!(erro = %e, "pauta do pesquisador não gravada");
                    }
                }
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

/// O `web.buscar` do registro de ferramentas do gateway.
struct BuscaDoGateway(crate::execucoes_api::ExecucoesState);

#[async_trait]
impl Buscador for BuscaDoGateway {
    async fn buscar(&self, consulta: &str) -> Result<Vec<ResultadoBusca>, String> {
        let reg = self
            .0
            .ferramentas
            .read()
            .map_err(|_| "registro de ferramentas travado".to_string())?
            .filtrar(|n| n == "web.buscar");
        let ctx = zylos_ferramentas::Contexto {
            id_execucao: "evolucao-pesquisador".into(),
            cancelar: tokio_util::sync::CancellationToken::new(),
            pasta_trabalho: None,
            bot: None,
            tenant: None,
        };
        let saida = reg
            .chamar(
                "web.buscar",
                json!({"consulta": consulta, "max_resultados": 5}),
                &ctx,
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(saida
            .dados
            .as_ref()
            .and_then(|d| d["resultados"].as_array())
            .map(|l| {
                l.iter()
                    .map(|r| ResultadoBusca {
                        titulo: r["title"].as_str().unwrap_or_default().to_string(),
                        url: r["url"].as_str().unwrap_or_default().to_string(),
                        trecho: r["snippet"].as_str().unwrap_or_default().to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
}

/// Intervalo do laço ocioso.
pub const INTERVALO_OCIOSO: std::time::Duration = std::time::Duration::from_secs(600);

/// Uma volta do laço ocioso: com o zylos parado há 2 h, roda o curador (no máximo a cada 7
/// dias) e pesquisa um item vencido da pauta. Devolve o que o pesquisador fez.
pub async fn volta_ociosa(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    agora: DateTime<Utc>,
) -> Option<Rodada> {
    let regras = Regras::default();
    let (rodando, ultima) = crate::execucoes_api::atividade(st);
    let ultima = ultima.unwrap_or(agora - regras.ocioso_minimo);
    if rodando || agora - ultima < regras.ocioso_minimo {
        return None;
    }
    let rodou = *evo.curador_rodou.lock().unwrap_or_else(|e| e.into_inner());
    if curador::deve_rodar(agora, rodou, ultima, &regras) {
        let plano = {
            let g = evo.contadores.lock().unwrap_or_else(|e| e.into_inner());
            curador::planejar(&g, evo.ev.conhecimento(), agora, &regras)
        };
        let (rel, mudanca) = plano;
        if let Some(m) = mudanca {
            match evo.ev.propor(zylos_evolucao::Acao::Arquivar, m).await {
                Ok(zylos_evolucao::Desfecho::Aplicada { .. }) => {
                    let mut g = evo.contadores.lock().unwrap_or_else(|e| e.into_inner());
                    curador::marcar_arquivadas(&mut g, &rel);
                    let _ = g.salvar();
                }
                Ok(_) => {}
                Err(e) => tracing::warn!(erro = %e, "curador falhou"),
            }
        }
        *evo.curador_rodou.lock().unwrap_or_else(|e| e.into_inner()) = Some(agora);
        let _ = std::fs::write(
            evo.ev.pastas().estado.join("curador.txt"),
            agora.to_rfc3339(),
        );
        tracing::info!(
            paradas = rel.paradas.len(),
            arquivadas = rel.arquivadas.len(),
            "curador rodou"
        );
    }
    let mut pauta = evo.pauta.lock().await;
    let item = pauta.proximo(agora)?;
    let bot = std::env::var("ZYLOS_EVOLUCAO_BOT")
        .ok()
        .filter(|b| !b.trim().is_empty())
        .or_else(|| item.origem.split_once('#').map(|(b, _)| b.to_string()))?;
    let cerebro =
        match crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &bot).await {
            Ok(c) => c,
            Err(e) => {
                tracing::debug!(erro = %e, bot, "pesquisador sem modelo");
                return None;
            }
        };
    let precos = st.precos.clone();
    let p = Pesquisador {
        cerebro,
        tarifa: Arc::new(move |pr, m, e, s| precos.custo_usd(pr, m, e, s)),
        buscador: Arc::new(BuscaDoGateway(st.clone())),
    };
    match p.rodar_uma(&evo.ev, &mut pauta, agora).await {
        Ok(r) => Some(r),
        Err(e) => {
            tracing::warn!(erro = %e, "pesquisador falhou");
            None
        }
    }
}

/// Que dia resumir agora: o de ontem, uma vez, quando o dia local virou. Na primeira volta
/// (nada guardado) só marca hoje, para não mandar um resumo velho ao ligar.
pub fn dia_a_resumir(ultimo: Option<NaiveDate>, hoje: NaiveDate) -> (Option<NaiveDate>, NaiveDate) {
    match ultimo {
        Some(u) if u < hoje => (hoje.pred_opt(), hoje),
        Some(u) => (None, u),
        None => (None, hoje),
    }
}

/// Resumo diário (33.7): quando o dia vira, grava `estado/resumos/<dia>.md` e, se algo mudou
/// ou espera aprovação, manda pelo Telegram (`ZYLOS_TELEGRAM_CHATS` com ids).
pub async fn resumo_do_dia(evo: &Arc<EvolucaoGateway>, hoje: NaiveDate) -> Option<String> {
    let estado = evo.ev.pastas().estado.clone();
    let marca = estado.join("resumo.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|t| NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok());
    let (dia, novo) = dia_a_resumir(ultimo, hoje);
    if ultimo != Some(novo) {
        let _ = std::fs::write(&marca, novo.format("%Y-%m-%d").to_string());
    }
    let dia = dia?;
    let e = Arc::clone(evo);
    let r = tokio::task::spawn_blocking(move || ResumoDiario::montar(&e.ev, dia, &chrono::Local))
        .await
        .ok()?
        .map_err(|x| tracing::warn!(erro = %x, "resumo diário falhou"))
        .ok()?;
    let md = r.para_markdown();
    let pasta = estado.join("resumos");
    let _ = std::fs::create_dir_all(&pasta);
    let _ = std::fs::write(pasta.join(format!("{}.md", dia.format("%Y-%m-%d"))), &md);
    if r.tem_novidade() {
        let n = crate::canais_api::avisar(&md).await;
        tracing::info!(%dia, chats = n, "resumo diário da evolução");
    }
    Some(md)
}

/// Quantas execuções terminadas o minerador olha de cada vez.
pub const MINERAR_ULTIMAS: usize = 500;

/// Minerador de erros (33.5): falhas do harness que se repetem viram casos herméticos em
/// `estado/casos` (conhecidos) ou `estado/heldout` (separados). Não gasta nada (replay sem
/// modelo).
pub async fn minerar_agora(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
) -> Result<Mineracao, String> {
    let execucoes = crate::execucoes_api::terminadas_recentes(st, MINERAR_ULTIMAS);
    let perfis = zylos_ferramentas::Registro::padrao_do_ambiente(&|_| None);
    minerador::minerar(
        &execucoes,
        &perfis,
        evo.ev.pastas(),
        &zylos_evolucao::portao::Regras::default(),
    )
    .await
}

/// Mina uma vez por dia, quando o dia local vira (marca em `estado/minerador.txt`).
pub async fn minerar_do_dia(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    hoje: NaiveDate,
) -> Option<Mineracao> {
    let marca = evo.ev.pastas().estado.join("minerador.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|t| NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok());
    if ultimo == Some(hoje) {
        return None;
    }
    let _ = std::fs::write(&marca, hoje.format("%Y-%m-%d").to_string());
    match minerar_agora(evo, st).await {
        Ok(m) => {
            tracing::info!(
                execucoes = m.execucoes,
                grupos = m.grupos,
                novos = m.novos.len(),
                "minerador de erros"
            );
            Some(m)
        }
        Err(e) => {
            tracing::warn!(erro = %e, "minerador de erros falhou");
            None
        }
    }
}

/// Liga o laço ocioso em segundo plano.
pub fn ligar_laco_ocioso(evo: Arc<EvolucaoGateway>, st: crate::execucoes_api::ExecucoesState) {
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return;
    };
    h.spawn(async move {
        let mut t = tokio::time::interval(INTERVALO_OCIOSO);
        t.tick().await;
        loop {
            t.tick().await;
            resumo_do_dia(&evo, chrono::Local::now().date_naive()).await;
            minerar_do_dia(&evo, &st, chrono::Local::now().date_naive()).await;
            if let Some(r) = volta_ociosa(&evo, &st, Utc::now()).await {
                tracing::info!(rodada = ?r, "pesquisador");
            }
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

#[derive(Debug, Deserialize)]
struct ConsultaSaude {
    k: Option<u32>,
}

/// Mina agora (33.5). Precisa do estado das execuções, que o gateway põe numa extensão.
async fn minerar(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    execucoes: Option<axum::Extension<crate::execucoes_api::ExecucoesState>>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let Some(axum::Extension(ex)) = execucoes else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error": "o minerador precisa das execuções do gateway"})),
        )
            .into_response();
    };
    match minerar_agora(&evo, &ex).await {
        Ok(m) => Json(json!({"mineracao": m})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

/// O harness de agora nos casos minerados (replay hermético, sem gasto).
async fn saude(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaSaude>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match minerador::saude(evo.ev.pastas(), q.k.unwrap_or(1).clamp(1, 5)).await {
        Ok(s) => Json(json!({"saude": s})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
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
        .route("/evolucao/saude", get(saude))
        .route("/evolucao/minerar", post(minerar))
        .with_state(st)
}

/// O curador conta cada `skills.ler` (vista e uso) e `skills.copiar` (uso) que o agente chamou.
/// Chamada uma vez por execução, quando ela para (termina ou espera alguém).
pub fn contar_usos(evo: &EvolucaoGateway, e: &zylos_agente::tipos::Execucao) {
    let chamadas: Vec<(bool, String)> = e
        .mensagens
        .iter()
        .filter_map(|m| match m {
            zylos_pensar::conversa::Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .filter(|c| c.nome == "skills.ler" || c.nome == "skills.copiar")
        .filter_map(|c| {
            let n = c.argumentos.get("nome").and_then(|n| n.as_str())?;
            Some((c.nome == "skills.ler", n.to_string()))
        })
        .collect();
    if chamadas.is_empty() {
        return;
    }
    let mut g = evo.contadores.lock().unwrap_or_else(|x| x.into_inner());
    for (leu, n) in &chamadas {
        // Ler a skill é vê-la e segui-la; copiar é usá-la noutro lugar.
        if *leu {
            g.vista(n, e.atualizada_em);
        }
        g.uso(n, e.atualizada_em);
    }
    if let Err(x) = g.salvar() {
        tracing::warn!(erro = %x, "contadores das skills não gravados");
    }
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
