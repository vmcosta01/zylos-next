//! Rastreamento de sites como serviço (F7):
//!
//! - `POST /api/v1/crawl` → `202 {crawl_id}`: começa em segundo plano.
//! - `GET  /api/v1/crawl`: os rastreamentos, do mais novo ao mais velho.
//! - `GET  /api/v1/crawl/:id?desde=1&limite=50`: progresso e as páginas.
//! - `GET  /api/v1/crawl/:id/eventos` (SSE): `inicio`, `pagina`, `erro`, `fim`.
//! - `POST /api/v1/crawl/:id/cancelar`.
//!
//! Os rastreamentos ficam em `ZYLOS_RASTREIOS_DIR` (padrão `~/.zylos/rastreios`) e os que
//! pararam no meio (o gateway caiu) são retomados quando ele sobe de novo.
//!
//! F25.1a: `sessao` (perfil de login de [`crate::crawl_perfis`] ou cookies do cofre do
//! tenant), `acoes` no navegador, `filtro` de relevância (palavras + embeddings do F22) e
//! `orcamento`.

use std::convert::Infallible;
use std::sync::{Arc, RwLock, Weak};

use async_trait::async_trait;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use zylos_agente::Cerebro;
use zylos_ferramentas::roteiro::{ler_cookies, Roteiro};
use zylos_rastreador::{
    Credenciais, Embutidor, ExtratorLlm, Pedido, Rastreador, Renderizador, Sessao, SessaoPronta,
    Situacao,
};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

/// Rastreamentos em andamento neste processo.
pub struct Rastreios {
    pub rastreador: Rastreador,
    ativos: DashMap<String, (CancellationToken, broadcast::Sender<Value>)>,
    pub perfis: Arc<crate::crawl_perfis::Perfis>,
    cofres: RwLock<Arc<crate::cofre_tenant::Cofres>>,
    emb: RwLock<Option<Arc<dyn zylos_rag::Embeddings>>>,
}

impl Rastreios {
    /// O rastreador do gateway na pasta `dir`: rede do ambiente (rede local só com
    /// `privados`), extração pelo modelo de um bot, páginas com JavaScript e ações pelo
    /// navegador, perfis e cofre do tenant para sessões e embeddings para relevância.
    pub fn do_gateway(
        dir: std::path::PathBuf,
        cfg: Arc<zylos_pensar::Config>,
        cliente: reqwest::Client,
        privados: bool,
        cofres: Arc<crate::cofre_tenant::Cofres>,
        emb: Option<Arc<dyn zylos_rag::Embeddings>>,
    ) -> Arc<Self> {
        let amb = &crate::bots_api::ambiente;
        let mut web = zylos_ferramentas::web::OpcoesWeb::do_ambiente(amb);
        if privados {
            web.permitir_privados = true;
        }
        let nav = zylos_ferramentas::navegador::Sessoes::do_ambiente_com(amb, web.clone());
        Arc::new_cyclic(|fraco: &Weak<Rastreios>| {
            let ponte = Arc::new(Ponte(fraco.clone()));
            let rastreador = Rastreador::novo(dir.clone(), web)
                .com_extrator(Arc::new(ExtratorDoBot { cfg, cliente }))
                .com_renderizador(Arc::new(PeloNavegador(nav.clone())))
                .com_credenciais(ponte.clone())
                .com_embutidor(ponte);
            Rastreios {
                rastreador,
                ativos: DashMap::new(),
                perfis: Arc::new(crate::crawl_perfis::Perfis::novo(dir, nav)),
                cofres: RwLock::new(cofres),
                emb: RwLock::new(emb),
            }
        })
    }

    /// Outro cofre (quando o estado troca o seu).
    pub fn ligar_cofres(&self, c: Arc<crate::cofre_tenant::Cofres>) {
        *self.cofres.write().unwrap_or_else(|e| e.into_inner()) = c;
    }

    /// Outro modelo de embeddings (quando o estado troca o dos documentos).
    pub fn ligar_embeddings(&self, e: Option<Arc<dyn zylos_rag::Embeddings>>) {
        *self.emb.write().unwrap_or_else(|e| e.into_inner()) = e;
    }
}

/// Liga o rastreador ao resto do gateway sem um ciclo de `Arc`.
struct Ponte(Weak<Rastreios>);

impl Ponte {
    fn r(&self) -> Result<Arc<Rastreios>, String> {
        self.0
            .upgrade()
            .ok_or_else(|| "o gateway está encerrando".to_string())
    }
}

#[async_trait]
impl Credenciais for Ponte {
    async fn resolver(&self, id: &str, s: &Sessao) -> Result<SessaoPronta, String> {
        let r = self.r()?;
        let tenant = dono_do_arquivo(&r.rastreador, id).0;
        let mut pronta = SessaoPronta::default();
        if let Some(nome) = &s.perfil {
            let (pasta, cookies) = r.perfis.pronta(&tenant, nome).await?;
            pronta.perfil = pasta;
            pronta.cookies = cookies;
        }
        if let Some(nome) = &s.cofre {
            let cofres = r.cofres.read().unwrap_or_else(|e| e.into_inner()).clone();
            let valores = tokio::task::spawn_blocking({
                let t = tenant.clone();
                move || cofres.valores(&t)
            })
            .await
            .map_err(|e| e.to_string())??;
            let texto = valores
                .get(nome)
                .ok_or_else(|| format!("o cofre do tenant não tem {nome}"))?;
            pronta.cookies.extend(ler_cookies(texto)?);
        }
        Ok(pronta)
    }
}

#[async_trait]
impl Embutidor for Ponte {
    async fn similaridade(&self, consulta: &str, texto: &str) -> Result<f64, String> {
        let emb = self
            .r()?
            .emb
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .ok_or("sem modelo de embeddings")?;
        // Hashing não mede significado: o filtro fica só com as palavras.
        if emb.nome().starts_with("hash") {
            return Err("embeddings por hashing não medem significado".into());
        }
        let q = emb.vetores_consulta(&[consulta.to_string()]).await?;
        let t = emb.vetores(&[texto.to_string()]).await?;
        let (Some(q), Some(t)) = (q.first(), t.first()) else {
            return Err("o modelo não devolveu vetores".into());
        };
        Ok(escala(cosseno(q, t), emb.limiar()))
    }
}

fn cosseno(a: &[f32], b: &[f32]) -> f64 {
    let (mut ab, mut aa, mut bb) = (0.0f64, 0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        ab += (*x as f64) * (*y as f64);
        aa += (*x as f64).powi(2);
        bb += (*y as f64).powi(2);
    }
    if aa == 0.0 || bb == 0.0 {
        0.0
    } else {
        ab / (aa.sqrt() * bb.sqrt())
    }
}

/// Cosseno na escala de 0 a 1 do filtro: o `limiar` do modelo (textos sem relação) vira 0.
fn escala(cos: f64, limiar: f32) -> f64 {
    let l = limiar as f64;
    ((cos - l) / (1.0 - l).max(1e-6)).clamp(0.0, 1.0)
}

/// De quem é o rastreamento: `(tenant, dono)` do arquivo `dono.json` na pasta dele; os de
/// antes do F16 são do modo local.
pub fn dono_de(st: &ExecucoesState, id: &str) -> (String, String) {
    dono_do_arquivo(&st.rastreios.rastreador, id)
}

fn dono_do_arquivo(r: &Rastreador, id: &str) -> (String, String) {
    let lido: Option<(String, String)> = std::fs::read(r.pasta(id).join("dono.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    lido.unwrap_or_else(|| {
        (
            zylos_agente::TENANT_LOCAL.to_string(),
            zylos_agente::DONO_LOCAL.to_string(),
        )
    })
}

/// O rastreamento existe e `quem` pode vê-lo (outro tenant não enxerga).
pub fn visivel(st: &ExecucoesState, quem: &Identidade, id: &str) -> bool {
    st.rastreios.rastreador.estado(id).is_some() && quem.pode_ver(&dono_de(st, id).0)
}

fn sem_permissao() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "seu papel não permite rastrear nem cancelar".to_string(),
    )
}

/// Pasta dos rastreamentos: `ZYLOS_RASTREIOS_DIR`, senão `~/.zylos/rastreios`.
pub fn pasta_do_ambiente() -> std::path::PathBuf {
    crate::bots_api::ambiente("ZYLOS_RASTREIOS_DIR")
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("rastreios"))
}

/// O modelo de um bot faz a extração por LLM (`extracao.bot`, senão `ZYLOS_RASTREIO_BOT`).
pub struct ExtratorDoBot {
    cfg: Arc<zylos_pensar::Config>,
    cliente: reqwest::Client,
}

#[async_trait]
impl ExtratorLlm for ExtratorDoBot {
    async fn completar(
        &self,
        bot: Option<&str>,
        sistema: &str,
        pedido: &str,
    ) -> Result<String, String> {
        let nome = bot
            .map(str::to_string)
            .or_else(|| crate::bots_api::ambiente("ZYLOS_RASTREIO_BOT"))
            .ok_or("diga qual bot faz a extração (extracao.bot ou ZYLOS_RASTREIO_BOT)")?;
        let cfg = self.cfg.clone();
        let pronto = tokio::task::spawn_blocking(move || {
            zylos_pensar::preparar(&cfg, &crate::bots_api::ambiente, &nome)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
        let c = zylos_agente::CerebroProvedor::novo(self.cliente.clone(), &pronto);
        let r = c
            .pensar(
                sistema,
                &[zylos_pensar::conversa::Mensagem::usuario(
                    pedido.to_string(),
                )],
                &[],
            )
            .await
            .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        Ok(r.texto())
    }
}

/// O navegador do F2 desenha as páginas que precisam de JavaScript.
pub struct PeloNavegador(pub Arc<zylos_ferramentas::navegador::Sessoes>);

#[async_trait]
impl Renderizador for PeloNavegador {
    async fn renderizar(&self, url: &str) -> Result<String, String> {
        // Uma aba isolada por página: o rastreador busca várias ao mesmo tempo.
        self.0
            .html_com_roteiro(url, &Roteiro::default())
            .await
            .map_err(|e| e.to_string())
    }

    async fn renderizar_roteiro(&self, url: &str, r: &Roteiro) -> Result<String, String> {
        self.0
            .html_com_roteiro(url, r)
            .await
            .map_err(|e| e.to_string())
    }
}

/// Começa (ou retoma) o rastreamento `id` em segundo plano.
pub fn lancar(st: &ExecucoesState, id: &str) {
    let r = st.rastreios.clone();
    if r.ativos.contains_key(id) {
        return;
    }
    let cancelar = CancellationToken::new();
    let (tx, _) = broadcast::channel(256);
    r.ativos
        .insert(id.to_string(), (cancelar.clone(), tx.clone()));
    let id = id.to_string();
    tokio::spawn(async move {
        if let Err(e) = r.rastreador.rodar(&id, cancelar, Some(tx.clone())).await {
            tracing::warn!(crawl = %id, erro = %e, "rastreamento falhou");
            let _ = tx.send(json!({"tipo": "fim", "situacao": "falhou", "motivo": e}));
        }
        r.ativos.remove(&id);
    });
}

/// Retoma os rastreamentos que estavam rodando quando o gateway parou.
pub fn retomar(st: &ExecucoesState) -> usize {
    let ids = st.rastreios.rastreador.interrompidos();
    for id in &ids {
        lancar(st, id);
    }
    ids.len()
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .merge(crate::crawl_perfis::rotas())
        .route("/crawl", post(post_crawl).get(get_lista))
        .route("/crawl/:id", get(get_crawl))
        .route("/crawl/:id/eventos", get(get_eventos))
        .route("/crawl/:id/cancelar", post(post_cancelar))
}

fn nao_achou(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "rastreamento-inexistente",
        "Rastreamento não encontrado",
        format!("não há rastreamento {id}"),
    )
}

/// Teto de rastreamentos rodando por tenant (`ZYLOS_RASTREIOS_POR_TENANT`, padrão 4).
fn rastreios_por_tenant() -> usize {
    std::env::var("ZYLOS_RASTREIOS_POR_TENANT")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(4)
}

async fn post_crawl(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    corpo: Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let pedido: Pedido = match serde_json::from_value(corpo.0) {
        Ok(p) => p,
        Err(e) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "pedido-invalido",
                "Pedido de rastreamento inválido",
                e.to_string(),
            )
        }
    };
    // Teto de rastreamentos rodando ao mesmo tempo por tenant (F16, auditoria).
    let teto = rastreios_por_tenant();
    let rodando = st
        .rastreios
        .ativos
        .iter()
        .filter(|a| dono_de(&st, a.key()).0 == quem.tenant)
        .count();
    if rodando >= teto {
        return problema_simples(
            StatusCode::TOO_MANY_REQUESTS,
            "rastreamentos-do-tenant",
            "Rastreamentos demais",
            format!(
                "o tenant já tem {rodando} rastreamentos rodando (ZYLOS_RASTREIOS_POR_TENANT = {teto})"
            ),
        );
    }
    match st.rastreios.rastreador.criar(pedido) {
        Ok(e) => {
            let dono = json!([quem.tenant, quem.dono]).to_string();
            // Sem o dono.json o rastreamento seria do tenant local: não lança.
            if let Err(m) =
                std::fs::write(st.rastreios.rastreador.pasta(&e.id).join("dono.json"), dono)
            {
                return problema_simples(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "gravacao",
                    "Rastreamento sem dono",
                    format!("não consegui gravar o dono do rastreamento {}: {m}", e.id),
                );
            }
            lancar(&st, &e.id);
            (
                StatusCode::ACCEPTED,
                Json(json!({"crawl_id": e.id, "estado": e.resumo()})),
            )
                .into_response()
        }
        Err(m) => problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "pedido-invalido",
            "Pedido de rastreamento inválido",
            m,
        ),
    }
}

async fn get_lista(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let l: Vec<Value> = st
        .rastreios
        .rastreador
        .listar()
        .iter()
        .filter(|e| quem.pode_ver(&dono_de(&st, &e.id).0))
        .take(200)
        .map(|e| e.resumo())
        .collect();
    Json(json!({"rastreamentos": l})).into_response()
}

#[derive(Deserialize)]
struct Faixa {
    #[serde(default)]
    desde: Option<usize>,
    #[serde(default)]
    limite: Option<usize>,
}

async fn get_crawl(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(f): Query<Faixa>,
) -> Response {
    if !visivel(&st, &quem, &id) {
        return nao_achou(&id);
    }
    let r = &st.rastreios.rastreador;
    let Some(e) = r.estado(&id) else {
        return nao_achou(&id);
    };
    let paginas = r.paginas(&id, f.desde.unwrap_or(1), f.limite.unwrap_or(50).min(200));
    let mut v = e.resumo();
    v["pedido"] = serde_json::to_value(&e.pedido).unwrap_or(Value::Null);
    v["ativo"] = json!(st.rastreios.ativos.contains_key(&id));
    v["erros_detalhe"] = json!(e.erros.iter().rev().take(50).collect::<Vec<_>>());
    v["resultados"] = json!(paginas);
    Json(v).into_response()
}

async fn post_cancelar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !visivel(&st, &quem, &id) {
        return nao_achou(&id);
    }
    let (tenant, dono) = dono_de(&st, &id);
    if !quem.pode_executar() || !quem.pode_alterar(&tenant, &dono) {
        return sem_permissao();
    }
    let ativo = st.rastreios.ativos.get(&id).map(|a| a.0.clone());
    if let Some(c) = ativo {
        c.cancel();
        return (StatusCode::ACCEPTED, Json(json!({"cancelando": id}))).into_response();
    }
    match st.rastreios.rastreador.marcar_cancelado(&id) {
        Some(e) => Json(e.resumo()).into_response(),
        None => nao_achou(&id),
    }
}

async fn get_eventos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if !visivel(&st, &quem, &id) {
        return nao_achou(&id);
    }
    let Some(e) = st.rastreios.rastreador.estado(&id) else {
        return nao_achou(&id);
    };
    let rx = st.rastreios.ativos.get(&id).map(|a| a.1.subscribe());
    let inicial = json!({"tipo": "estado", "estado": e.resumo()});
    let terminado = e.situacao != Situacao::Rodando;
    let fluxo = async_stream::stream! {
        yield Ok::<_, Infallible>(Event::default().event("estado").data(inicial.to_string()));
        if let (false, Some(mut rx)) = (terminado, rx) {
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
