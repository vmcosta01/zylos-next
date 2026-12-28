//! A ponte: guarda o que cada editor anunciou, entrega os pedidos das ferramentas a ele por
//! HTTP (busca longa) e devolve a resposta a quem chamou.
//!
//! Cada pedido é entregue no máximo uma vez: uma escrita ou um comando repetido faria
//! estrago. Se o editor some no meio, a chamada falha dizendo que não dá para saber se a
//! ação aconteceu.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use dashmap::mapref::entry::Entry;
use dashmap::DashMap;
use serde::Deserialize;
use tokio::sync::{oneshot, Notify};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::execucoes_api::problema_simples;
use crate::identidade::Identidade;
use zylos_ferramentas::editor::{Anuncio, FerramentaMcp, Pedido, Resposta, Resultado};
use zylos_ferramentas::{ErroFerramenta, Saida};

const LIMITE_POR_DONO: usize = 32;
const MAX_FERRAMENTAS_MCP: usize = 200;
const MAX_DESCRICAO: usize = 2000;
const MAX_EDITOR: usize = 60;
const MAX_SISTEMA: usize = 60;
const MAX_PASTA: usize = 1000;
const MAX_ESQUEMA: usize = 32 * 1024;
const ESPERA_MAXIMA: u64 = 25;
const JANELA_LIGADA: Duration = Duration::from_secs(60);
const JANELA_LIMPEZA: Duration = Duration::from_secs(600);
const CONFERIR_LIGADA: Duration = Duration::from_secs(5);

const DESLIGADO: &str =
    "o editor não está ligado ao zylos; reabra a conversa no editor e tente de novo";
const SUMIU: &str = "o editor desligou no meio da chamada; não dá para saber se a ação foi feita";

/// De quem é a ponte e qual é.
#[derive(Clone, Debug)]
pub(crate) struct Endereco {
    pub(crate) tenant: String,
    pub(crate) dono: String,
    pub(crate) ponte: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ErroPonte {
    /// id de ponte inválido.
    IdInvalido,
    /// ponte de outra pessoa.
    DeOutro,
    /// demais pontes para esta pessoa.
    Demais,
}

#[derive(Clone, Default)]
pub struct Pontes(Arc<DashMap<String, Arc<Ponte>>>);

struct Ponte {
    tenant: String,
    dono: String,
    anuncio: Mutex<Anuncio>,
    ultimo_contato: Mutex<Instant>,
    fila: Mutex<VecDeque<Pedido>>,
    esperando: Mutex<HashMap<String, oneshot::Sender<Resultado>>>,
    aviso: Notify,
}

fn trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Ponte {
    fn nova(tenant: String, dono: String, anuncio: Anuncio) -> Self {
        Self {
            tenant,
            dono,
            anuncio: Mutex::new(anuncio),
            ultimo_contato: Mutex::new(Instant::now()),
            fila: Mutex::new(VecDeque::new()),
            esperando: Mutex::new(HashMap::new()),
            aviso: Notify::new(),
        }
    }

    fn ligada(&self) -> bool {
        trava(&self.ultimo_contato).elapsed() < JANELA_LIGADA
    }

    fn tocar(&self) {
        *trava(&self.ultimo_contato) = Instant::now();
    }

    fn dono_e(&self, e: &Endereco) -> bool {
        self.tenant == e.tenant && self.dono == e.dono
    }
}

fn id_valido(id: &str) -> bool {
    (32..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn cortar(texto: &str, limite: usize) -> String {
    if texto.chars().count() <= limite {
        return texto.to_string();
    }
    texto.chars().take(limite).collect()
}

fn nome_mcp_valido(nome: &str) -> bool {
    let Some(resto) = nome.strip_prefix("mcp.editor_") else {
        return false;
    };
    let Some((servidor, ferramenta)) = resto.split_once('.') else {
        return false;
    };
    !servidor.is_empty()
        && !ferramenta.is_empty()
        && !ferramenta.contains('.')
        && servidor
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && ferramenta
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn limpar_anuncio(mut anuncio: Anuncio) -> Anuncio {
    anuncio.editor = cortar(&anuncio.editor, MAX_EDITOR);
    anuncio.sistema = cortar(&anuncio.sistema, MAX_SISTEMA);
    anuncio.pasta = cortar(&anuncio.pasta, MAX_PASTA);
    let mut vistos = HashSet::new();
    let mut mantidas = Vec::new();
    for ferramenta in anuncio.mcp {
        if mantidas.len() >= MAX_FERRAMENTAS_MCP {
            tracing::warn!(
                "anúncio com mais de {MAX_FERRAMENTAS_MCP} ferramentas MCP; descartando as demais"
            );
            break;
        }
        if !nome_mcp_valido(&ferramenta.nome) {
            tracing::warn!(nome = %ferramenta.nome, "ferramenta MCP descartada: nome fora do formato mcp.editor_<servidor>.<ferramenta>");
            continue;
        }
        if !vistos.insert(ferramenta.nome.clone()) {
            tracing::warn!(nome = %ferramenta.nome, "ferramenta MCP repetida descartada");
            continue;
        }
        let Ok(serializado) = serde_json::to_string(&ferramenta.esquema) else {
            tracing::warn!(nome = %ferramenta.nome, "esquema MCP não serializável; ferramenta descartada");
            continue;
        };
        if serializado.len() > MAX_ESQUEMA {
            tracing::warn!(nome = %ferramenta.nome, "esquema MCP acima de 32 KB; ferramenta descartada");
            continue;
        }
        if !ferramenta.esquema.is_object() {
            tracing::warn!(nome = %ferramenta.nome, "esquema MCP não é objeto JSON; ferramenta descartada");
            continue;
        }
        mantidas.push(FerramentaMcp {
            nome: ferramenta.nome,
            descricao: cortar(&ferramenta.descricao, MAX_DESCRICAO),
            esquema: ferramenta.esquema,
        });
    }
    anuncio.mcp = mantidas;
    anuncio
}

impl Pontes {
    /// Liga a ponte ou troca o anúncio dela.
    pub(crate) fn anunciar(&self, e: &Endereco, anuncio: Anuncio) -> Result<(), ErroPonte> {
        if !id_valido(&e.ponte) {
            return Err(ErroPonte::IdInvalido);
        }
        let anuncio = limpar_anuncio(anuncio);
        self.0
            .retain(|_, p| trava(&p.ultimo_contato).elapsed() < JANELA_LIMPEZA);
        let da_pessoa = self.0.iter().filter(|p| p.dono_e(e)).count();
        match self.0.entry(e.ponte.clone()) {
            Entry::Occupied(p) => {
                if !p.get().dono_e(e) {
                    return Err(ErroPonte::DeOutro);
                }
                *trava(&p.get().anuncio) = anuncio;
                p.get().tocar();
            }
            Entry::Vacant(vaga) => {
                if da_pessoa >= LIMITE_POR_DONO {
                    return Err(ErroPonte::Demais);
                }
                vaga.insert(Arc::new(Ponte::nova(
                    e.tenant.clone(),
                    e.dono.clone(),
                    anuncio,
                )));
            }
        }
        Ok(())
    }

    /// A ponte, se for desta pessoa. Devolve uma cópia do `Arc`: quem espera não pode
    /// segurar a trava do mapa.
    fn da_pessoa(&self, e: &Endereco) -> Option<Arc<Ponte>> {
        self.0
            .get(&e.ponte)
            .filter(|p| p.dono_e(e))
            .map(|p| Arc::clone(p.value()))
    }

    /// O que o editor oferece; `None` se a ponte não existe, é de outra pessoa ou desligou.
    pub(crate) fn anuncio(&self, e: &Endereco) -> Option<Anuncio> {
        let ponte = self.da_pessoa(e).filter(|p| p.ligada())?;
        let anuncio = trava(&ponte.anuncio).clone();
        Some(anuncio)
    }

    /// Manda a chamada ao editor e espera a resposta. O tempo-limite é o do perfil da
    /// ferramenta; largar o futuro também cancela o que estiver rodando no editor.
    pub(crate) async fn chamar(
        &self,
        e: &Endereco,
        ferramenta: &str,
        argumentos: serde_json::Value,
        cancelar: &CancellationToken,
    ) -> Result<Saida, ErroFerramenta> {
        let ponte = self
            .da_pessoa(e)
            .filter(|p| p.ligada())
            .ok_or_else(|| ErroFerramenta::falhou(DESLIGADO))?;
        let id = Uuid::new_v4().to_string();
        let (tx, mut rx) = oneshot::channel();
        trava(&ponte.esperando).insert(id.clone(), tx);
        let _guarda = Guarda {
            ponte: Arc::clone(&ponte),
            id: id.clone(),
        };
        trava(&ponte.fila).push_back(Pedido::Chamar {
            id,
            ferramenta: ferramenta.to_string(),
            argumentos,
        });
        ponte.aviso.notify_one();
        loop {
            tokio::select! {
                _ = cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
                resultado = &mut rx => {
                    return match resultado {
                        Ok(r) => r.into(),
                        // A ponte foi desligada com a chamada em aberto.
                        Err(_) => Err(ErroFerramenta::falhou(SUMIU)),
                    };
                }
                _ = tokio::time::sleep(CONFERIR_LIGADA) => {
                    if !ponte.ligada() {
                        return Err(ErroFerramenta::falhou(SUMIU));
                    }
                }
            }
        }
    }
}

/// Uma chamada em aberto. Ao sair de cena sem resposta, tira o pedido da fila ou, se ele já
/// foi entregue, manda o editor parar.
struct Guarda {
    ponte: Arc<Ponte>,
    id: String,
}

impl Drop for Guarda {
    fn drop(&mut self) {
        let respondida = trava(&self.ponte.esperando).remove(&self.id).is_none();
        if respondida {
            return;
        }
        let mut fila = trava(&self.ponte.fila);
        match fila.iter().position(|p| pedido_id(p) == self.id) {
            Some(pos) => {
                fila.remove(pos);
            }
            None => {
                fila.push_back(Pedido::Cancelar {
                    id: self.id.clone(),
                });
                self.ponte.aviso.notify_one();
            }
        }
    }
}

fn pedido_id(pedido: &Pedido) -> &str {
    match pedido {
        Pedido::Chamar { id, .. } | Pedido::Cancelar { id } => id,
    }
}

#[derive(Deserialize)]
struct Espera {
    #[serde(default)]
    esperar: Option<u64>,
}

fn endereco(quem: &Identidade, ponte: &str) -> Endereco {
    Endereco {
        tenant: quem.tenant.clone(),
        dono: quem.dono.clone(),
        ponte: ponte.to_string(),
    }
}

fn sem_permissao() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "esta pessoa não pode executar ferramentas".to_string(),
    )
}

async fn receber_anuncio(
    State(pontes): State<Pontes>,
    Extension(quem): Extension<Identidade>,
    Path(ponte): Path<String>,
    Json(anuncio): Json<Anuncio>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let e = endereco(&quem, &ponte);
    match pontes.anunciar(&e, anuncio) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(ErroPonte::IdInvalido) => problema_simples(
            StatusCode::BAD_REQUEST,
            "id-invalido",
            "Id inválido",
            "o id da ponte deve ter de 32 a 64 caracteres alfanuméricos ou '-'".to_string(),
        ),
        Err(ErroPonte::DeOutro) => problema_simples(
            StatusCode::CONFLICT,
            "ponte-em-uso",
            "Ponte em uso",
            "já existe uma ponte com este id".to_string(),
        ),
        Err(ErroPonte::Demais) => problema_simples(
            StatusCode::TOO_MANY_REQUESTS,
            "demais-pontes",
            "Demais pontes",
            "limite de pontes para esta pessoa atingido".to_string(),
        ),
    }
}

async fn buscar(
    State(pontes): State<Pontes>,
    Extension(quem): Extension<Identidade>,
    Path(ponte): Path<String>,
    Query(espera): Query<Espera>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(ponte) = pontes.da_pessoa(&endereco(&quem, &ponte)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let segundos = espera.esperar.unwrap_or(ESPERA_MAXIMA).min(ESPERA_MAXIMA);
    let fim = Instant::now() + Duration::from_secs(segundos);
    let pedidos = loop {
        ponte.tocar();
        // `notify_one` guarda o aviso: um pedido que chega entre a conferência e a espera
        // não se perde.
        let pedidos: Vec<Pedido> = trava(&ponte.fila).drain(..).collect();
        if !pedidos.is_empty() {
            break pedidos;
        }
        tokio::select! {
            _ = ponte.aviso.notified() => {}
            _ = tokio::time::sleep_until(fim) => break vec![],
        }
    };
    ponte.tocar();
    Json(serde_json::json!({ "pedidos": pedidos })).into_response()
}

async fn responder(
    State(pontes): State<Pontes>,
    Extension(quem): Extension<Identidade>,
    Path(ponte): Path<String>,
    Json(resposta): Json<Resposta>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let Some(ponte) = pontes.da_pessoa(&endereco(&quem, &ponte)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    ponte.tocar();
    let espera = trava(&ponte.esperando).remove(&resposta.id);
    let entregue = espera.is_some_and(|tx| tx.send(resposta.resultado).is_ok());
    if !entregue {
        return StatusCode::NOT_FOUND.into_response();
    }
    StatusCode::NO_CONTENT.into_response()
}

async fn desligar(
    State(pontes): State<Pontes>,
    Extension(quem): Extension<Identidade>,
    Path(ponte): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let e = endereco(&quem, &ponte);
    let Some((_, ponte)) = pontes.0.remove_if(&e.ponte, |_, p| p.dono_e(&e)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // Largar os remetentes acorda quem esperava, com o erro de editor desligado.
    trava(&ponte.esperando).clear();
    StatusCode::NO_CONTENT.into_response()
}

/// As rotas que o `zylos-cli acp` usa.
pub fn rotas<S: Clone + Send + Sync + 'static>(pontes: Pontes) -> Router<S> {
    Router::new()
        .route(
            "/editor/pontes/:ponte",
            put(receber_anuncio).delete(desligar),
        )
        .route("/editor/pontes/:ponte/pedidos", get(buscar))
        .route("/editor/pontes/:ponte/respostas", post(responder))
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .with_state(pontes)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Papel;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    fn identidade(dono: &str, papel: Papel) -> Identidade {
        Identidade {
            tenant: "acme".to_string(),
            dono: dono.to_string(),
            papeis: vec![papel],
        }
    }

    fn com_identidade(req: Request<Body>, quem: Identidade) -> Request<Body> {
        let (mut partes, corpo) = req.into_parts();
        partes.extensions.insert(quem);
        Request::from_parts(partes, corpo)
    }

    fn anuncio_vazio() -> Anuncio {
        Anuncio::default()
    }

    fn id_teste() -> String {
        "a1b2c3d4e5f60718293a4b5c6d7e8f90".to_string()
    }

    async fn put_anuncio(
        app: &Router,
        quem: &Identidade,
        id: &str,
        anuncio: &Anuncio,
    ) -> StatusCode {
        let req = Request::builder()
            .method("PUT")
            .uri(format!("/editor/pontes/{id}"))
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_string(anuncio).unwrap()))
            .unwrap();
        let req = com_identidade(req, quem.clone());
        app.clone().oneshot(req).await.unwrap().status()
    }

    async fn get_pedidos(
        app: &Router,
        quem: &Identidade,
        id: &str,
        esperar: u64,
    ) -> (StatusCode, Vec<Pedido>) {
        let req = Request::builder()
            .method("GET")
            .uri(format!("/editor/pontes/{id}/pedidos?esperar={esperar}"))
            .body(Body::empty())
            .unwrap();
        let req = com_identidade(req, quem.clone());
        let resp = app.clone().oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let valor: serde_json::Value =
            serde_json::from_slice(&bytes).unwrap_or(serde_json::json!({}));
        let pedidos: Vec<Pedido> = serde_json::from_value(
            valor
                .get("pedidos")
                .cloned()
                .unwrap_or(serde_json::json!([])),
        )
        .unwrap_or_default();
        (status, pedidos)
    }

    async fn post_resposta(
        app: &Router,
        quem: &Identidade,
        id: &str,
        resposta: &Resposta,
    ) -> StatusCode {
        let req = Request::builder()
            .method("POST")
            .uri(format!("/editor/pontes/{id}/respostas"))
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_string(resposta).unwrap()))
            .unwrap();
        let req = com_identidade(req, quem.clone());
        app.clone().oneshot(req).await.unwrap().status()
    }

    #[tokio::test]
    async fn ida_e_volta_pelas_rotas_completa() {
        let pontes = Pontes::default();
        let app = rotas(pontes.clone());
        let quem = identidade("ana", Papel::Operador);
        let id = id_teste();
        assert_eq!(
            put_anuncio(&app, &quem, &id, &anuncio_vazio()).await,
            StatusCode::NO_CONTENT
        );
        let e = Endereco {
            tenant: "acme".into(),
            dono: "ana".into(),
            ponte: id.clone(),
        };
        let token = CancellationToken::new();
        let chamada = tokio::spawn({
            let pontes = pontes.clone();
            let e = e.clone();
            let token = token.clone();
            async move {
                pontes
                    .chamar(
                        &e,
                        "arquivos.ler",
                        serde_json::json!({"caminho": "a.txt"}),
                        &token,
                    )
                    .await
            }
        });
        let (status, pedidos) = get_pedidos(&app, &quem, &id, 5).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(pedidos.len(), 1);
        let Pedido::Chamar {
            id: pid,
            ferramenta,
            argumentos,
        } = &pedidos[0]
        else {
            panic!("pedido esperado");
        };
        assert_eq!(*ferramenta, "arquivos.ler");
        assert_eq!(*argumentos, serde_json::json!({"caminho": "a.txt"}));
        let resposta = Resposta {
            id: pid.clone(),
            resultado: Resultado::Feito {
                saida: Saida::texto("conteúdo"),
                completa: Some("conteúdo completo".to_string()),
            },
        };
        assert_eq!(
            post_resposta(&app, &quem, &id, &resposta).await,
            StatusCode::NO_CONTENT
        );
        let saida = chamada.await.unwrap().unwrap();
        assert_eq!(saida.completa.as_deref(), Some("conteúdo completo"));
    }

    #[tokio::test]
    async fn ponte_de_outro_dono_nao_e_lida_nem_respondida_e_put_da_409() {
        let pontes = Pontes::default();
        let app = rotas(pontes.clone());
        let ana = identidade("ana", Papel::Operador);
        let beto = identidade("beto", Papel::Operador);
        let id = id_teste();
        assert_eq!(
            put_anuncio(&app, &ana, &id, &anuncio_vazio()).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            put_anuncio(&app, &beto, &id, &anuncio_vazio()).await,
            StatusCode::CONFLICT
        );
        let (status, _) = get_pedidos(&app, &beto, &id, 0).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let resposta = Resposta {
            id: "qualquer".to_string(),
            resultado: Resultado::Feito {
                saida: Saida::texto("x"),
                completa: None,
            },
        };
        assert_eq!(
            post_resposta(&app, &beto, &id, &resposta).await,
            StatusCode::NOT_FOUND
        );
        let e = Endereco {
            tenant: "acme".into(),
            dono: "beto".into(),
            ponte: id.clone(),
        };
        let token = CancellationToken::new();
        let r = pontes
            .chamar(&e, "arquivos.ler", serde_json::json!({}), &token)
            .await;
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn pedido_so_e_entregue_uma_vez() {
        let pontes = Pontes::default();
        let app = rotas(pontes.clone());
        let quem = identidade("ana", Papel::Operador);
        let id = id_teste();
        assert_eq!(
            put_anuncio(&app, &quem, &id, &anuncio_vazio()).await,
            StatusCode::NO_CONTENT
        );
        let e = Endereco {
            tenant: "acme".into(),
            dono: "ana".into(),
            ponte: id.clone(),
        };
        let token = CancellationToken::new();
        let chamada = tokio::spawn({
            let pontes = pontes.clone();
            let e = e.clone();
            let token = token.clone();
            async move {
                pontes
                    .chamar(
                        &e,
                        "codigo.executar",
                        serde_json::json!({"comando": "ls"}),
                        &token,
                    )
                    .await
            }
        });
        let (_, pedidos) = get_pedidos(&app, &quem, &id, 5).await;
        assert_eq!(pedidos.len(), 1);
        let (_, pedidos2) = get_pedidos(&app, &quem, &id, 0).await;
        assert!(pedidos2.is_empty());
        token.cancel();
        let _ = chamada.await;
    }

    #[tokio::test]
    async fn largar_futuro_depois_de_entregue_gera_cancelar() {
        let pontes = Pontes::default();
        let app = rotas(pontes.clone());
        let quem = identidade("ana", Papel::Operador);
        let id = id_teste();
        assert_eq!(
            put_anuncio(&app, &quem, &id, &anuncio_vazio()).await,
            StatusCode::NO_CONTENT
        );
        let e = Endereco {
            tenant: "acme".into(),
            dono: "ana".into(),
            ponte: id.clone(),
        };
        let token = CancellationToken::new();
        let chamada = tokio::spawn({
            let pontes = pontes.clone();
            let e = e.clone();
            let token = token.clone();
            async move {
                pontes
                    .chamar(
                        &e,
                        "codigo.executar",
                        serde_json::json!({"comando": "sleep 10"}),
                        &token,
                    )
                    .await
            }
        });
        let (_, pedidos) = get_pedidos(&app, &quem, &id, 5).await;
        assert_eq!(pedidos.len(), 1);
        chamada.abort();
        tokio::time::sleep(Duration::from_millis(50)).await;
        let (_, pedidos) = get_pedidos(&app, &quem, &id, 0).await;
        assert_eq!(pedidos.len(), 1);
        assert!(matches!(&pedidos[0], Pedido::Cancelar { .. }));
    }

    #[tokio::test]
    async fn largar_antes_de_entregue_nao_deixa_nada_na_fila() {
        let pontes = Pontes::default();
        let app = rotas(pontes.clone());
        let quem = identidade("ana", Papel::Operador);
        let id = id_teste();
        assert_eq!(
            put_anuncio(&app, &quem, &id, &anuncio_vazio()).await,
            StatusCode::NO_CONTENT
        );
        let e = Endereco {
            tenant: "acme".into(),
            dono: "ana".into(),
            ponte: id.clone(),
        };
        let token = CancellationToken::new();
        let chamada = tokio::spawn({
            let pontes = pontes.clone();
            let e = e.clone();
            let token = token.clone();
            async move {
                pontes
                    .chamar(
                        &e,
                        "codigo.executar",
                        serde_json::json!({"comando": "ls"}),
                        &token,
                    )
                    .await
            }
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        chamada.abort();
        tokio::time::sleep(Duration::from_millis(50)).await;
        let (_, pedidos) = get_pedidos(&app, &quem, &id, 0).await;
        assert!(pedidos.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn sem_contato_por_60s_a_chamada_falha() {
        let pontes = Pontes::default();
        let id = id_teste();
        let e = Endereco {
            tenant: "acme".into(),
            dono: "ana".into(),
            ponte: id.clone(),
        };
        assert_eq!(pontes.anunciar(&e, anuncio_vazio()), Ok(()));
        let token = CancellationToken::new();
        let chamada = tokio::spawn({
            let pontes = pontes.clone();
            let e = e.clone();
            let token = token.clone();
            async move {
                pontes
                    .chamar(&e, "arquivos.ler", serde_json::json!({}), &token)
                    .await
            }
        });
        tokio::time::sleep(Duration::from_secs(61)).await;
        let r = chamada.await.unwrap();
        assert!(r.is_err());
    }

    #[tokio::test]
    async fn anuncio_com_ferramenta_mcp_de_nome_errado_e_descartada() {
        let pontes = Pontes::default();
        let id = id_teste();
        let e = Endereco {
            tenant: "acme".into(),
            dono: "ana".into(),
            ponte: id.clone(),
        };
        let mut anuncio = Anuncio::default();
        anuncio.mcp.push(FerramentaMcp {
            nome: "codigo.executar".to_string(),
            descricao: "x".to_string(),
            esquema: serde_json::json!({}),
        });
        anuncio.mcp.push(FerramentaMcp {
            nome: "mcp.editor_busca.web".to_string(),
            descricao: "ok".to_string(),
            esquema: serde_json::json!({}),
        });
        assert_eq!(pontes.anunciar(&e, anuncio), Ok(()));
        let guardado = pontes.anuncio(&e).unwrap();
        assert_eq!(guardado.mcp.len(), 1);
        assert_eq!(guardado.mcp[0].nome, "mcp.editor_busca.web");
    }

    #[tokio::test]
    async fn papel_leitor_recebe_403() {
        let pontes = Pontes::default();
        let app = rotas(pontes);
        let leitor = identidade("ana", Papel::Leitor);
        let id = id_teste();
        assert_eq!(
            put_anuncio(&app, &leitor, &id, &anuncio_vazio()).await,
            StatusCode::FORBIDDEN
        );
        let (status, _) = get_pedidos(&app, &leitor, &id, 0).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}
