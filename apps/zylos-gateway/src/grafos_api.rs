//! Grafos explícitos pela API (F25.1c), sobre o `zylos-grafo`:
//!
//! - `POST /api/v1/grafos` `{nome, grafo}` cria (o `grafo` no formato de
//!   [`zylos_grafo::declarativo`]); `GET /api/v1/grafos`, `GET/PUT/DELETE /api/v1/grafos/:id`.
//! - `POST /api/v1/grafos/:id/threads` `{entrada, thread?, limite_passos?}` → `202 {thread}`:
//!   roda em segundo plano. `GET .../threads`, `GET .../threads/:t` (checkpoint atual e se está
//!   rodando), `GET .../threads/:t/eventos` (SSE: `atualizacao`, `estado`, `parcial`,
//!   `interrupcao`, `fim`, `erro`), `POST .../threads/:t/cancelar`.
//! - Time-travel: `GET .../threads/:t/historico` (os checkpoints, do mais novo ao mais
//!   antigo, com o pai de cada um), `POST .../threads/:t/estado` `{valores, checkpoint?,
//!   como_no?}` (edita e cria um checkpoint filho) e `POST .../threads/:t/retomar`
//!   `{resposta?, checkpoint?}` (segue do mais recente ou de um antigo, num ramo novo).
//! - Memória de longo prazo do tenant (o store do LangGraph), com busca pelos embeddings do
//!   F22: `GET /api/v1/grafos-memoria?espaco=a/b&consulta=...`, `PUT` `{espaco, chave,
//!   valor}`, `DELETE ?espaco=a/b&chave=k`. Os nós `lembrar` e `recordar` usam a mesma.
//!
//! Tudo fica em `<avaliacoes>/grafos/` por tenant: `<id>.json`, `threads/<id>/` (um arquivo
//! por thread) e `memoria.json`.

use std::collections::HashMap;
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};

use async_trait::async_trait;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use zylos_agente::avaliacao::Caso;
use zylos_agente::LimitesPedidos;
use zylos_grafo::declarativo::{self, Especificacao, Executor};
use zylos_grafo::{Armazem, ArmazemEmPasta, Compilado, Contexto, Evento, GuardiaoEmPasta, Opcoes};
use zylos_pensar::conversa::Mensagem;

use crate::avaliacao_api::{
    erro_interno, gravar, id_valido, ler, nao_achou, pasta, rodar_um, ruim, sem_permissao, todos,
};
use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

const MAX_PASSOS: u64 = 200;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/grafos", get(listar).post(criar))
        .route("/grafos/:id", get(ler_um).put(trocar).delete(apagar))
        .route("/grafos/:id/threads", get(threads).post(iniciar))
        .route("/grafos/:id/threads/:t", get(thread))
        .route("/grafos/:id/threads/:t/historico", get(historico))
        .route("/grafos/:id/threads/:t/eventos", get(eventos))
        .route("/grafos/:id/threads/:t/estado", post(editar))
        .route("/grafos/:id/threads/:t/retomar", post(retomar))
        .route("/grafos/:id/threads/:t/cancelar", post(cancelar))
        .route(
            "/grafos-memoria",
            get(memoria_buscar)
                .put(memoria_guardar)
                .delete(memoria_apagar),
        )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrafoSalvo {
    pub id: String,
    pub nome: String,
    pub dono: String,
    pub grafo: Especificacao,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
}

/// Rodadas em andamento: `(tenant, grafo, thread)` → eventos e cancelamento.
type Chave = (String, String, String);
type Ativos = HashMap<Chave, (broadcast::Sender<Value>, CancellationToken)>;
static ATIVOS: LazyLock<Mutex<Ativos>> = LazyLock::new(Default::default);

fn ativos() -> std::sync::MutexGuard<'static, Ativos> {
    ATIVOS.lock().unwrap_or_else(|e| e.into_inner())
}

fn dir(st: &ExecucoesState, quem: &Identidade) -> PathBuf {
    pasta(st, &quem.tenant, "grafos")
}

/// Memórias abertas por arquivo (uma por tenant), para não reler a cada nó.
static MEMORIAS: LazyLock<Mutex<HashMap<PathBuf, Arc<ArmazemEmPasta>>>> =
    LazyLock::new(Default::default);

fn memoria(st: &ExecucoesState, quem: &Identidade) -> Result<Arc<ArmazemEmPasta>, String> {
    let arq = dir(st, quem).join("memoria.json");
    let mut m = MEMORIAS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(a) = m.get(&arq) {
        return Ok(a.clone());
    }
    let a = Arc::new(ArmazemEmPasta::novo(
        &arq,
        Some(st.areas.documentos.embeddings()),
    )?);
    m.insert(arq, a.clone());
    Ok(a)
}

/// Os nós `modelo` e `bot` rodam com o tenant de quem pediu.
struct PeloGateway {
    st: ExecucoesState,
    quem: Identidade,
}

#[async_trait]
impl Executor for PeloGateway {
    async fn modelo(
        &self,
        bot: &str,
        sistema: &str,
        prompt: &str,
        ctx: &Contexto,
    ) -> Result<(String, u64, u64), String> {
        let c = crate::execucoes_api::cerebro_do_bot(&self.st, &self.quem.tenant, bot).await?;
        let msgs = [Mensagem::usuario(prompt)];
        let r = tokio::select! {
            r = c.pensar(sistema, &msgs, &[]) => r,
            _ = ctx.cancelar.cancelled() => return Err("cancelado".into()),
        }
        .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        let uso = r.uso.unwrap_or_default();
        Ok((r.texto(), uso.entrada, uso.saida))
    }

    async fn bot(&self, bot: &str, tarefa: &str, _ctx: &Contexto) -> Result<String, String> {
        let caso = Caso {
            id: "grafo".into(),
            entrada: tarefa.to_string(),
            esperado: None,
            criterios: Vec::new(),
            execucao_id: None,
        };
        let r = rodar_um(
            &self.st,
            &self.quem,
            0,
            bot,
            &caso,
            None,
            &LimitesPedidos::default(),
            None,
        )
        .await;
        match (r.resposta, r.erro) {
            (Some(t), None) => Ok(t),
            (_, Some(e)) => Err(format!("bot {bot}: {e}")),
            (None, None) => Err(format!("bot {bot} terminou sem resposta ({})", r.estado)),
        }
    }
}

fn compilar(st: &ExecucoesState, quem: &Identidade, g: &GrafoSalvo) -> Result<Compilado, String> {
    let guardiao = Arc::new(GuardiaoEmPasta::novo(
        dir(st, quem).join("threads").join(&g.id),
    )?);
    let exec = Arc::new(PeloGateway {
        st: st.clone(),
        quem: quem.clone(),
    });
    Ok(declarativo::montar(&g.grafo, exec, guardiao)?.com_armazem(memoria(st, quem)?))
}

/// Confere o grafo sem rodar nada (montar com um executor que não roda).
fn validar(spec: &Especificacao) -> Result<(), String> {
    struct Nada;
    #[async_trait]
    impl Executor for Nada {
        async fn modelo(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &Contexto,
        ) -> Result<(String, u64, u64), String> {
            Err("não roda".into())
        }
        async fn bot(&self, _: &str, _: &str, _: &Contexto) -> Result<String, String> {
            Err("não roda".into())
        }
    }
    declarativo::montar(
        spec,
        Arc::new(Nada),
        Arc::new(zylos_grafo::GuardiaoNaMemoria::default()),
    )
    .map(|_| ())
}

fn achar(st: &ExecucoesState, quem: &Identidade, id: &str) -> Option<GrafoSalvo> {
    ler::<GrafoSalvo>(&dir(st, quem), id)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NovoGrafo {
    nome: String,
    grafo: Especificacao,
}

async fn criar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(b): Json<NovoGrafo>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    if b.nome.trim().is_empty() {
        return ruim("dê um nome ao grafo");
    }
    if let Err(e) = validar(&b.grafo) {
        return ruim(e);
    }
    let agora = Utc::now();
    let g = GrafoSalvo {
        id: uuid::Uuid::new_v4().simple().to_string()[..12].to_string(),
        nome: b.nome.trim().to_string(),
        dono: quem.dono.clone(),
        grafo: b.grafo,
        criado_em: agora,
        atualizado_em: agora,
    };
    match gravar(&dir(&st, &quem), &g.id, &g) {
        Ok(()) => (StatusCode::CREATED, Json(json!({"id": g.id}))).into_response(),
        Err(e) => erro_interno(e),
    }
}

async fn listar(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let mut v: Vec<GrafoSalvo> = todos(&dir(&st, &quem));
    v.sort_by_key(|g| std::cmp::Reverse(g.atualizado_em));
    let resumo: Vec<Value> = v
        .iter()
        .map(|g| {
            json!({"id": g.id, "nome": g.nome, "dono": g.dono, "nos": g.grafo.nos.len(),
                   "bots": declarativo::bots(&g.grafo), "atualizado_em": g.atualizado_em})
        })
        .collect();
    Json(json!({"grafos": resumo})).into_response()
}

async fn ler_um(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let desenho = compilar(&st, &quem, &g).map(|c| c.desenho()).ok();
    Json(json!({"grafo": g, "desenho": desenho})).into_response()
}

async fn trocar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(b): Json<NovoGrafo>,
) -> Response {
    let Some(mut g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    if !quem.pode_alterar(&quem.tenant, &g.dono) {
        return sem_permissao();
    }
    if let Err(e) = validar(&b.grafo) {
        return ruim(e);
    }
    g.nome = b.nome;
    g.grafo = b.grafo;
    g.atualizado_em = Utc::now();
    match gravar(&dir(&st, &quem), &g.id, &g) {
        Ok(()) => Json(json!({"id": g.id})).into_response(),
        Err(e) => erro_interno(e),
    }
}

async fn apagar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    if !quem.pode_alterar(&quem.tenant, &g.dono) {
        return sem_permissao();
    }
    let d = dir(&st, &quem);
    let _ = std::fs::remove_dir_all(d.join("threads").join(&id));
    match std::fs::remove_file(d.join(format!("{id}.json"))) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => erro_interno(e),
    }
}

async fn threads(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let c = match compilar(&st, &quem, &g) {
        Ok(c) => c,
        Err(e) => return erro_interno(e),
    };
    let v: Vec<Value> = c
        .threads()
        .into_iter()
        .filter(|t| !t.contains('/'))
        .filter_map(|t| c.atual(&t))
        .map(|a| resumo_thread(&g.id, &a))
        .collect();
    Json(json!({"threads": v})).into_response()
}

fn rodando(tenant: &str, grafo: &str, t: &str) -> bool {
    ativos().contains_key(&(tenant.into(), grafo.into(), t.into()))
}

fn resumo_thread(grafo: &str, a: &zylos_grafo::Checkpoint) -> Value {
    json!({
        "thread": a.thread, "checkpoint": a.id, "passo": a.passo, "proximos": a.proximos,
        "interrupcao": a.interrupcao, "atualizado_em": a.criado_em, "grafo": grafo,
    })
}

async fn thread(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, t)): Path<(String, String)>,
) -> Response {
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let c = match compilar(&st, &quem, &g) {
        Ok(c) => c,
        Err(e) => return erro_interno(e),
    };
    // Pergunta se está rodando ANTES de ler o checkpoint: na ordem inversa, a rodada podia
    // terminar entre as duas leituras e a resposta juntava o checkpoint velho com
    // `rodando: false` (o teste de grafos via `proximos: ["lembrar"]` de vez em quando).
    let rodando = rodando(&quem.tenant, &id, &t);
    let Some(a) = c.atual(&t) else {
        return nao_achou("thread", &t);
    };
    Json(json!({
        "rodando": rodando,
        "estado": a.estado,
        "resumo": resumo_thread(&id, &a),
    }))
    .into_response()
}

async fn historico(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, t)): Path<(String, String)>,
) -> Response {
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let c = match compilar(&st, &quem, &g) {
        Ok(c) => c,
        Err(e) => return erro_interno(e),
    };
    let h = c.historico(&t);
    if h.is_empty() {
        return nao_achou("thread", &t);
    }
    Json(json!({"checkpoints": h})).into_response()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NovaThread {
    #[serde(default)]
    entrada: Value,
    #[serde(default)]
    thread: Option<String>,
    #[serde(default)]
    limite_passos: Option<u64>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Retomar {
    #[serde(default)]
    resposta: Option<Value>,
    #[serde(default)]
    checkpoint: Option<String>,
    #[serde(default)]
    limite_passos: Option<u64>,
}

enum Como {
    Inicio(Value),
    Retomar(Option<Value>, Option<String>),
}

/// Roda em segundo plano e manda os eventos para quem ouve o SSE.
fn disparar(
    st: &ExecucoesState,
    quem: &Identidade,
    g: &GrafoSalvo,
    t: &str,
    como: Como,
    limite: Option<u64>,
) -> Response {
    let c = match compilar(st, quem, g) {
        Ok(c) => c,
        Err(e) => return erro_interno(e),
    };
    let chave = (quem.tenant.clone(), g.id.clone(), t.to_string());
    let (tx, cancelar) = {
        let mut a = ativos();
        if a.contains_key(&chave) {
            return problema_simples(
                StatusCode::CONFLICT,
                "rodando",
                "Já está rodando",
                format!("a thread {t} já está rodando"),
            );
        }
        let tx = broadcast::channel(256).0;
        let cancelar = CancellationToken::new();
        a.insert(chave.clone(), (tx.clone(), cancelar.clone()));
        (tx, cancelar)
    };
    let (avisos, mut rx) = tokio::sync::mpsc::unbounded_channel::<Evento>();
    let tx2 = tx.clone();
    tokio::spawn(async move {
        while let Some(e) = rx.recv().await {
            let _ = tx2.send(serde_json::to_value(&e).unwrap_or(Value::Null));
        }
    });
    let op = Opcoes {
        limite_passos: limite.unwrap_or(25).clamp(1, MAX_PASSOS),
        avisos: Some(avisos),
        cancelar,
        armazem: None,
    };
    let t2 = t.to_string();
    tokio::spawn(async move {
        let r = match como {
            Como::Inicio(entrada) => c.invocar(&t2, entrada, op).await,
            Como::Retomar(resposta, None) => c.retomar(&t2, resposta, op).await,
            Como::Retomar(resposta, Some(cp)) => c.retomar_de(&t2, &cp, resposta, op).await,
        };
        if let Err(e) = r {
            let _ = tx.send(json!({"tipo": "erro", "erro": e}));
            let _ = tx.send(json!({"tipo": "fim", "erro": true}));
        }
        ativos().remove(&chave);
    });
    (
        StatusCode::ACCEPTED,
        Json(json!({"grafo": g.id, "thread": t})),
    )
        .into_response()
}

async fn iniciar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(b): Json<NovaThread>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let t = b
        .thread
        .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string()[..12].to_string());
    if !id_valido(&t) {
        return ruim("thread: letras, números, - e _ (até 64)");
    }
    let entrada = if b.entrada.is_null() {
        json!({})
    } else {
        b.entrada
    };
    if !entrada.is_object() {
        return ruim("entrada deve ser um objeto com os campos do estado");
    }
    disparar(&st, &quem, &g, &t, Como::Inicio(entrada), b.limite_passos)
}

async fn retomar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, t)): Path<(String, String)>,
    b: Option<Json<Retomar>>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let b = b.map(|j| j.0).unwrap_or_default();
    disparar(
        &st,
        &quem,
        &g,
        &t,
        Como::Retomar(b.resposta, b.checkpoint),
        b.limite_passos,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edicao {
    valores: Value,
    #[serde(default)]
    checkpoint: Option<String>,
    #[serde(default)]
    como_no: Option<String>,
}

async fn editar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, t)): Path<(String, String)>,
    Json(b): Json<Edicao>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    if rodando(&quem.tenant, &id, &t) {
        return problema_simples(
            StatusCode::CONFLICT,
            "rodando",
            "Já está rodando",
            "espere a thread parar para editar o estado".into(),
        );
    }
    let c = match compilar(&st, &quem, &g) {
        Ok(c) => c,
        Err(e) => return erro_interno(e),
    };
    match c.atualizar_estado(&t, b.checkpoint.as_deref(), b.valores, b.como_no.as_deref()) {
        Ok(cp) => (StatusCode::CREATED, Json(json!({"checkpoint": cp}))).into_response(),
        Err(e) => ruim(e),
    }
}

async fn cancelar(
    State(_st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, t)): Path<(String, String)>,
) -> Response {
    match ativos().get(&(quem.tenant.clone(), id, t.clone())) {
        Some((_, c)) => {
            c.cancel();
            StatusCode::ACCEPTED.into_response()
        }
        None => nao_achou("rodada da thread", &t),
    }
}

async fn eventos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, t)): Path<(String, String)>,
) -> Response {
    let Some(g) = achar(&st, &quem, &id) else {
        return nao_achou("grafo", &id);
    };
    let rx = ativos()
        .get(&(quem.tenant.clone(), id.clone(), t.clone()))
        .map(|(tx, _)| tx.subscribe());
    let atual = compilar(&st, &quem, &g)
        .ok()
        .and_then(|c| c.atual(&t))
        .map(|a| resumo_thread(&id, &a));
    let fluxo = async_stream::stream! {
        yield Ok::<_, Infallible>(Event::default().event("inicio")
            .data(json!({"rodando": rx.is_some(), "atual": atual}).to_string()));
        if let Some(mut rx) = rx {
            loop {
                match rx.recv().await {
                    Ok(v) => {
                        let tipo = v["tipo"].as_str().unwrap_or("evento").to_string();
                        let fim = tipo == "fim";
                        yield Ok(Event::default().event(tipo).data(v.to_string()));
                        if fim {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
        }
    };
    Sse::new(fluxo)
        .keep_alive(KeepAlive::default())
        .into_response()
}

fn espaco(s: &str) -> Vec<String> {
    s.split('/')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

#[derive(Deserialize)]
struct BuscaMemoria {
    #[serde(default)]
    espaco: String,
    #[serde(default)]
    consulta: Option<String>,
    #[serde(default)]
    chave: Option<String>,
    #[serde(default)]
    limite: Option<usize>,
}

async fn memoria_buscar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(q): Query<BuscaMemoria>,
) -> Response {
    let m = match memoria(&st, &quem) {
        Ok(m) => m,
        Err(e) => return erro_interno(e),
    };
    let e = espaco(&q.espaco);
    if let Some(k) = q.chave {
        return match m.obter(&e, &k).await {
            Ok(Some(i)) => Json(json!({"itens": [i]})).into_response(),
            Ok(None) => nao_achou("item", &k),
            Err(x) => erro_interno(x),
        };
    }
    match m
        .buscar(&e, q.consulta.as_deref(), q.limite.unwrap_or(20).min(200))
        .await
    {
        Ok(v) => Json(json!({"itens": v})).into_response(),
        Err(x) => erro_interno(x),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemNovo {
    espaco: String,
    chave: String,
    valor: Value,
}

async fn memoria_guardar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(b): Json<ItemNovo>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    if b.chave.trim().is_empty() || espaco(&b.espaco).is_empty() {
        return ruim("diga o espaço (a/b) e a chave");
    }
    let m = match memoria(&st, &quem) {
        Ok(m) => m,
        Err(e) => return erro_interno(e),
    };
    match m.guardar(&espaco(&b.espaco), &b.chave, b.valor).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => erro_interno(e),
    }
}

async fn memoria_apagar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(q): Query<BuscaMemoria>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(k) = q.chave else {
        return ruim("diga a chave");
    };
    let m = match memoria(&st, &quem) {
        Ok(m) => m,
        Err(e) => return erro_interno(e),
    };
    match m.apagar(&espaco(&q.espaco), &k).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => nao_achou("item", &k),
        Err(e) => erro_interno(e),
    }
}
