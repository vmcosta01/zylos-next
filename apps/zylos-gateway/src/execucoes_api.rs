//! Execuções do agente (fase F1 de `docs/PLANO.md`).
//!
//! - `POST /api/v1/bots/:nome/executar` `{tarefa, conversa_id?, limites?}` → `202 {execucao_id}`
//! - `GET  /api/v1/execucoes/:id` → estado, passos, mensagens e gasto
//! - `GET  /api/v1/execucoes?bot=&estado=&limite=` → resumo, mais novas primeiro
//! - `POST /api/v1/execucoes/:id/cancelar`
//! - `POST /api/v1/execucoes/:id/decidir` `{aprovar, motivo?}` → retoma a execução que aguarda aprovação
//!
//! Como `/bots/:nome/perguntar`, fica atrás da trava só-desta-máquina. As execuções vivem em
//! memória (até [`MAX_GUARDADAS`]); a fase F4 as leva para o SQLite com checkpoint.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{
    Agente, CerebroProvedor, Decisao, EstadoExecucao, EventoAgente, Execucao, Limites,
    LimitesPedidos, Observador, PedidoExecucao, Precificador,
};
use zylos_ferramentas::Registro;
use zylos_pensar::conversa::UsoConversa;
use zylos_pensar::{Config, ErroPensar, LIMITE_PERGUNTA};

/// Execuções guardadas em memória; ao passar disto, as terminadas mais antigas saem.
pub const MAX_GUARDADAS: usize = 500;

struct Entrada {
    execucao: Mutex<Execucao>,
    cancelar: CancellationToken,
    agente: Arc<Agente>,
}

#[derive(Clone)]
pub struct ExecucoesState {
    pub cfg: Arc<Config>,
    pub cliente: reqwest::Client,
    pub precos: Arc<crate::precos::Precos>,
    /// Todas as ferramentas que o gateway conhece; cada bot vê só as do seu `[ferramentas]`.
    pub ferramentas: Arc<std::sync::RwLock<Registro>>,
    /// Servidores MCP conectados (nome → estado), para `GET /mcp/servidores`.
    pub mcp: Arc<std::sync::RwLock<crate::ferramentas_api::EstadoMcp>>,
    /// Raiz dos espaços de trabalho (`ZYLOS_ESPACOS_DIR`, senão `~/.zylos/espacos`).
    pub espacos: std::path::PathBuf,
    execucoes: Arc<DashMap<String, Arc<Entrada>>>,
}

impl ExecucoesState {
    pub fn novo(cfg: Config, precos: crate::precos::Precos, ferramentas: Registro) -> Self {
        ExecucoesState {
            cfg: Arc::new(cfg),
            cliente: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            precos: Arc::new(precos),
            ferramentas: Arc::new(std::sync::RwLock::new(ferramentas)),
            mcp: Default::default(),
            espacos: std::env::var("ZYLOS_ESPACOS_DIR")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("espacos")
                }),
            execucoes: Arc::new(DashMap::new()),
        }
    }

    /// Usa este `mcp.toml` em vez do do ambiente.
    pub fn com_arquivo_mcp(self, p: impl Into<std::path::PathBuf>) -> Self {
        if let Ok(mut m) = self.mcp.write() {
            m.arquivo = Some(p.into());
        }
        self
    }

    pub fn com_espacos(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.espacos = raiz.into();
        self
    }

    fn guardar(&self, id: String, e: Arc<Entrada>) {
        self.execucoes.insert(id, e);
        if self.execucoes.len() <= MAX_GUARDADAS {
            return;
        }
        let mut terminadas: Vec<(String, chrono::DateTime<chrono::Utc>)> = self
            .execucoes
            .iter()
            .filter_map(|kv| {
                let ex = kv.value().execucao.lock().ok()?;
                ex.estado
                    .terminou()
                    .then(|| (kv.key().clone(), ex.atualizada_em))
            })
            .collect();
        terminadas.sort_by_key(|(_, t)| *t);
        let sobra = self.execucoes.len() - MAX_GUARDADAS;
        for (id, _) in terminadas.into_iter().take(sobra) {
            self.execucoes.remove(&id);
        }
    }
}

/// Liga a tabela de preços do operador ao agente.
struct PrecosDoOperador(Arc<crate::precos::Precos>);

impl Precificador for PrecosDoOperador {
    fn custo_usd(&self, provedor: &str, modelo: &str, uso: &UsoConversa) -> Option<f64> {
        self.0.custo_usd(provedor, modelo, uso.entrada, uso.saida)
    }
}

/// Copia o estado da execução para o mapa a cada evento (o `GET` lê dali).
struct Espelho(Arc<Mutex<Option<Arc<Entrada>>>>);

#[async_trait]
impl Observador for Espelho {
    async fn evento(&self, _: &EventoAgente, e: &Execucao) {
        let alvo = self.0.lock().ok().and_then(|g| g.clone());
        if let Some(entrada) = alvo {
            if let Ok(mut g) = entrada.execucao.lock() {
                *g = e.clone();
            }
        }
    }
}

pub fn create_execucoes_router(st: ExecucoesState) -> Router {
    Router::new()
        .merge(crate::ferramentas_api::rotas())
        .merge(crate::mcp_servidor_api::rotas())
        .route("/bots/:nome/executar", post(post_executar))
        .route("/execucoes", get(get_execucoes))
        .route("/execucoes/:id", get(get_execucao))
        .route("/execucoes/:id/cancelar", post(post_cancelar))
        .route("/execucoes/:id/decidir", post(post_decidir))
        .route("/execucoes/:id/responder", post(post_responder))
        .with_state(st)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoExecutar {
    tarefa: String,
    #[serde(default)]
    conversa_id: Option<String>,
    #[serde(default)]
    limites: LimitesPedidos,
}

fn problema_simples(status: StatusCode, tipo: &str, titulo: &str, detalhe: String) -> Response {
    (
        status,
        [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
        Json(json!({
            "type": format!("https://zylos.dev/errors/{tipo}"),
            "title": titulo,
            "status": status.as_u16(),
            "detail": detalhe,
        })),
    )
        .into_response()
}

async fn post_executar(
    State(st): State<ExecucoesState>,
    Path(nome): Path<String>,
    Json(pedido): Json<PedidoExecutar>,
) -> Response {
    let instancia = format!("/api/v1/bots/{nome}/executar");
    if pedido.tarefa.trim().is_empty() {
        return crate::bots_api::problema(&ErroPensar::PerguntaVazia, instancia);
    }
    if pedido.tarefa.len() > LIMITE_PERGUNTA {
        return crate::bots_api::problema(&ErroPensar::PerguntaGrande, instancia);
    }
    let cfg = st.cfg.clone();
    let n = nome.clone();
    let pronto = match tokio::task::spawn_blocking(move || {
        zylos_pensar::preparar(&cfg, &crate::bots_api::ambiente, &n)
    })
    .await
    {
        Ok(Ok(p)) => p,
        Ok(Err(e)) => return crate::bots_api::problema(&e, instancia),
        Err(_) => {
            return problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "erro-interno",
                "Erro interno",
                "falha ao carregar o bot".into(),
            )
        }
    };

    let ferramentas = match st.ferramentas.read() {
        Ok(r) => r.para_bot(&pronto.bot.agente.ferramentas),
        Err(_) => Registro::novo(),
    };
    let limites = Limites::default()
        .com_bot(&pronto.bot.agente.limites)
        .apertar(&pedido.limites);
    let mut execucao = Execucao::nova(PedidoExecucao {
        bot: nome.clone(),
        sistema: pronto.bot.alma.clone(),
        tarefa: pedido.tarefa,
        historico: Vec::new(),
        limites,
        aprovacao: pronto.bot.agente.aprovacao.clone(),
        conversa_id: pedido.conversa_id,
    });
    let id = execucao.id.clone();

    let vaga: Arc<Mutex<Option<Arc<Entrada>>>> = Arc::new(Mutex::new(None));
    let agente = Arc::new(
        Agente::novo(
            CerebroProvedor::novo(st.cliente.clone(), &pronto).em_arc(),
            ferramentas,
        )
        .com_precificador(Arc::new(PrecosDoOperador(st.precos.clone())))
        .com_espacos(st.espacos.clone())
        .com_observador(Arc::new(Espelho(vaga.clone()))),
    );
    let entrada = Arc::new(Entrada {
        execucao: Mutex::new(execucao.clone()),
        cancelar: CancellationToken::new(),
        agente: agente.clone(),
    });
    if let Ok(mut v) = vaga.lock() {
        *v = Some(entrada.clone());
    }
    st.guardar(id.clone(), entrada.clone());

    let cancelar = entrada.cancelar.clone();
    tokio::spawn(async move {
        agente.executar_existente(&mut execucao, cancelar).await;
        if let Ok(mut g) = entrada.execucao.lock() {
            *g = execucao;
        }
    });

    (
        StatusCode::ACCEPTED,
        Json(json!({
            "execucao_id": id,
            "estado": EstadoExecucao::Pendente,
            "url": format!("/api/v1/execucoes/{id}"),
        })),
    )
        .into_response()
}

/// A execução sem a mensagem de sistema (a ALMA do bot não sai pela API).
fn publica(e: &Execucao) -> Value {
    let mut v = serde_json::to_value(e).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        o.remove("sistema");
        o.remove("ultima_assinatura");
    }
    v
}

fn resumo(e: &Execucao) -> Value {
    let tarefa: String = e.tarefa.chars().take(200).collect();
    json!({
        "id": e.id,
        "bot": e.bot,
        "estado": e.estado,
        "motivo_fim": e.motivo_fim,
        "tarefa": tarefa,
        "gasto": e.gasto,
        "pendentes": e.pendentes.len(),
        "criada_em": e.criada_em,
        "atualizada_em": e.atualizada_em,
    })
}

fn nao_encontrada(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "execucao-inexistente",
        "Execução não existe",
        format!("nenhuma execução com id {id} (as execuções ficam em memória até a fase F4)"),
    )
}

async fn get_execucao(State(st): State<ExecucoesState>, Path(id): Path<String>) -> Response {
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    let v = entrada.execucao.lock().map(|e| publica(&e));
    match v {
        Ok(v) => Json(v).into_response(),
        Err(_) => nao_encontrada(&id),
    }
}

#[derive(Debug, Deserialize)]
struct FiltroLista {
    bot: Option<String>,
    estado: Option<EstadoExecucao>,
    limite: Option<usize>,
}

async fn get_execucoes(State(st): State<ExecucoesState>, Query(f): Query<FiltroLista>) -> Response {
    let mut lista: Vec<(chrono::DateTime<chrono::Utc>, Value)> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            if f.bot.as_deref().is_some_and(|b| b != e.bot) {
                return None;
            }
            if f.estado.is_some_and(|s| s != e.estado) {
                return None;
            }
            Some((e.criada_em, resumo(&e)))
        })
        .collect();
    lista.sort_by_key(|x| std::cmp::Reverse(x.0));
    let limite = f.limite.unwrap_or(50).min(200);
    let itens: Vec<Value> = lista.into_iter().take(limite).map(|(_, v)| v).collect();
    Json(json!({ "execucoes": itens })).into_response()
}

async fn post_cancelar(State(st): State<ExecucoesState>, Path(id): Path<String>) -> Response {
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    let estado = entrada.execucao.lock().map(|e| e.estado).ok();
    match estado {
        Some(s) if s.terminou() => problema_simples(
            StatusCode::CONFLICT,
            "execucao-terminada",
            "A execução já terminou",
            format!("a execução está em {s:?}"),
        ),
        Some(s) if s.aguardando() => {
            // Nada rodando: marca direto.
            entrada.cancelar.cancel();
            if let Ok(mut e) = entrada.execucao.lock() {
                e.estado = EstadoExecucao::Cancelada;
                e.motivo_fim = Some(zylos_agente::MotivoFim::Cancelada);
                e.pendentes.clear();
                e.atualizada_em = chrono::Utc::now();
            }
            Json(json!({"estado": EstadoExecucao::Cancelada})).into_response()
        }
        _ => {
            entrada.cancelar.cancel();
            Json(json!({"estado": "cancelando"})).into_response()
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Resposta {
    resposta: String,
    #[serde(default)]
    quem: Option<String>,
}

/// Atalho para responder a `humano.perguntar`.
async fn post_responder(
    st: State<ExecucoesState>,
    id: Path<String>,
    Json(r): Json<Resposta>,
) -> Response {
    post_decidir(
        st,
        id,
        Json(Decisao {
            aprovar: true,
            motivo: None,
            quem: r.quem,
            resposta: Some(r.resposta),
        }),
    )
    .await
}

async fn post_decidir(
    State(st): State<ExecucoesState>,
    Path(id): Path<String>,
    Json(decisao): Json<Decisao>,
) -> Response {
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    let copia = match entrada.execucao.lock() {
        Ok(e) if e.estado.aguardando() => {
            let c = e.clone();
            drop(e);
            c
        }
        Ok(e) => {
            return problema_simples(
                StatusCode::CONFLICT,
                "sem-aprovacao-pendente",
                "Nada aguardando aprovação ou resposta",
                format!("a execução está em {:?}", e.estado),
            )
        }
        Err(_) => return nao_encontrada(&id),
    };
    // Marca como rodando já, para uma segunda decisão não passar.
    if let Ok(mut e) = entrada.execucao.lock() {
        e.estado = EstadoExecucao::Rodando;
    }
    let aprovado = decisao.aprovar;
    tokio::spawn(async move {
        let mut e = copia;
        let agente = entrada.agente.clone();
        let _ = agente
            .retomar(&mut e, decisao, entrada.cancelar.clone())
            .await;
        if let Ok(mut g) = entrada.execucao.lock() {
            *g = e;
        }
    });
    (
        StatusCode::ACCEPTED,
        Json(json!({"aprovado": aprovado, "estado": EstadoExecucao::Rodando})),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn estado(pasta: &std::path::Path) -> ExecucoesState {
        let cfg = Config {
            pasta_bots: pasta.to_path_buf(),
            ..Config::do_ambiente()
        };
        ExecucoesState::novo(cfg, Default::default(), Registro::com_embutidas())
    }

    async fn pedir(app: &Router, metodo: &str, uri: &str, corpo: Value) -> (StatusCode, Value) {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(metodo)
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(corpo.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let s = r.status();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }

    #[tokio::test]
    async fn bot_inexistente_da_404() {
        let d = tempfile::tempdir().unwrap();
        let app = create_execucoes_router(estado(d.path()));
        let (s, v) = pedir(&app, "POST", "/bots/nada/executar", json!({"tarefa": "oi"})).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    }

    #[tokio::test]
    async fn tarefa_vazia_da_422() {
        let d = tempfile::tempdir().unwrap();
        let app = create_execucoes_router(estado(d.path()));
        let (s, _) = pedir(&app, "POST", "/bots/x/executar", json!({"tarefa": " "})).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn execucao_inexistente_da_404() {
        let d = tempfile::tempdir().unwrap();
        let app = create_execucoes_router(estado(d.path()));
        let (s, _) = pedir(&app, "GET", "/execucoes/abc", Value::Null).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        let (s, v) = pedir(&app, "GET", "/execucoes", Value::Null).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["execucoes"], json!([]));
    }
}
