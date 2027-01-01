//! Documentos indexados para busca por palavras e significado (F10, RAG).
//!
//! - `GET /api/v1/documentos/colecoes`: coleções, com o modelo de embeddings e os totais.
//! - `GET /api/v1/documentos/colecoes/:col`: documentos da coleção.
//! - `DELETE /api/v1/documentos/colecoes/:col`: apaga a coleção.
//! - `POST /api/v1/documentos/colecoes/:col/documentos` `{nome, texto | base64}`: indexa
//!   (Markdown, texto, HTML, DOCX ou PDF, pelo nome do arquivo).
//! - `DELETE /api/v1/documentos/colecoes/:col/documentos?nome=...`: tira um documento.
//! - `POST /api/v1/documentos/colecoes/:col/buscar` `{consulta, limite}`.
//! - `GET /api/v1/documentos/colecoes/:col/pedacos?nome=...`: como um documento foi cortado.
//! - `POST /api/v1/documentos/colecoes/:col/reindexar`: corta de novo os documentos feitos com
//!   outra receita ou, se não há nenhum, refaz os vetores com o modelo atual.
//! - `POST /api/v1/documentos/colecoes/:col/importar-rastreio` `{crawl_id}`: indexa as
//!   páginas de um rastreamento (F7), uma por URL.
//!
//! O índice fica em `ZYLOS_DOCUMENTOS_DIR/indice.db` (padrão `~/.zylos/documentos`), o
//! mesmo arquivo que as ferramentas `documentos.*` dos bots usam.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_rag::corte::{Corte, Receita};
use zylos_rag::Indice;

use crate::execucoes_api::{problema_simples, Areas, ExecucoesState};
use crate::identidade::Identidade;

/// O maior documento aceito pela API (depois de decodificar).
pub(crate) const MAX_DOCUMENTO: usize = 30 * 1024 * 1024;
/// O maior corpo do pedido: em base64 o arquivo cresce um terço, e sobra 1 MB para o resto.
const MAX_CORPO: usize = MAX_DOCUMENTO / 3 * 4 + 1024 * 1024;
/// Quantas páginas de um rastreamento entram de uma vez.
const MAX_PAGINAS: usize = 5000;

/// Os índices, um por tenant, abertos no primeiro uso.
///
/// F16: o do tenant `local` é `pasta/indice.db` (o mesmo de antes, e o que as ferramentas
/// `documentos.*` dos bots usam); o de outro tenant fica em `pasta/.tenants/<tenant>/`.
pub struct Documentos {
    pasta: PathBuf,
    emb: Arc<dyn zylos_rag::Embeddings>,
    reordenador: Option<Arc<dyn zylos_rag::Reordenar>>,
    receita: Receita,
    indices: Mutex<HashMap<String, Arc<Indice>>>,
}

impl Documentos {
    pub fn novo(pasta: impl Into<PathBuf>, emb: Arc<dyn zylos_rag::Embeddings>) -> Self {
        Documentos {
            pasta: pasta.into(),
            emb,
            reordenador: None,
            receita: Corte::padrao().into(),
            indices: Mutex::new(HashMap::new()),
        }
    }

    /// O modelo de embeddings (o rastreador usa no filtro de relevância).
    pub fn embeddings(&self) -> Arc<dyn zylos_rag::Embeddings> {
        self.emb.clone()
    }

    /// Passa os primeiros achados de cada busca pelo reordenador (F22.3).
    pub fn com_reordenador(mut self, r: Option<Arc<dyn zylos_rag::Reordenar>>) -> Self {
        self.reordenador = r;
        self
    }

    /// A receita do corte dos documentos novos (F74).
    pub fn com_receita(mut self, r: Receita) -> Self {
        self.receita = r;
        self
    }

    /// A pasta do índice de um tenant.
    pub fn pasta_do_tenant(&self, tenant: &str) -> PathBuf {
        crate::identidade::raiz_do_tenant(&self.pasta, tenant)
    }

    /// O índice do tenant (aberto na primeira vez).
    pub fn indice(&self, tenant: &str) -> Result<Arc<Indice>, String> {
        let mut m = self.indices.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = m.get(tenant) {
            return Ok(i.clone());
        }
        let pasta = self.pasta_do_tenant(tenant);
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let i = Indice::abrir(&pasta.join("indice.db"), self.emb.clone())?
            .com_receita(self.receita.clone());
        let i = Arc::new(match self.reordenador.clone() {
            Some(r) => i.com_reordenador(r),
            None => i,
        });
        m.insert(tenant.to_string(), i.clone());
        Ok(i)
    }
}

/// Os documentos do ambiente: a pasta de `ZYLOS_DOCUMENTOS_DIR` e o modelo de
/// `ZYLOS_EMBEDDINGS_*` (sem eles, embeddings locais por hashing).
pub fn padrao() -> Arc<Documentos> {
    let amb = &crate::bots_api::ambiente;
    Arc::new(
        Documentos::novo(
            zylos_ferramentas::pasta_documentos(amb),
            zylos_rag::do_ambiente(amb),
        )
        .com_reordenador(zylos_rag::reordenador_do_ambiente(amb))
        .com_receita(zylos_ferramentas::corte_por_bot::receita_do_ambiente(amb)),
    )
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/documentos/colecoes", get(get_colecoes))
        .route(
            "/documentos/colecoes/:col",
            get(get_colecao).delete(delete_colecao),
        )
        .route(
            "/documentos/colecoes/:col/documentos",
            post(post_documento)
                .layer(DefaultBodyLimit::max(MAX_CORPO))
                .delete(delete_documento),
        )
        .route("/documentos/colecoes/:col/buscar", post(post_buscar))
        .route("/documentos/colecoes/:col/pedacos", get(get_pedacos))
        .route("/documentos/colecoes/:col/reindexar", post(post_reindexar))
        .route(
            "/documentos/colecoes/:col/importar-rastreio",
            post(post_importar_rastreio),
        )
}

fn invalido(m: impl Into<String>) -> Response {
    problema_simples(
        StatusCode::UNPROCESSABLE_ENTITY,
        "pedido-invalido",
        "Pedido inválido",
        m.into(),
    )
}

fn grande_demais() -> Response {
    problema_simples(
        StatusCode::PAYLOAD_TOO_LARGE,
        "documento-grande",
        "Documento grande demais",
        format!("o limite é {} MB", MAX_DOCUMENTO / 1024 / 1024),
    )
}

fn indisponivel(m: String) -> Response {
    problema_simples(
        StatusCode::SERVICE_UNAVAILABLE,
        "indice-indisponivel",
        "Índice de documentos indisponível",
        m,
    )
}

/// Erro do índice: é do servidor. Nome ruim é conferido antes com [`zylos_rag::nome_ok`]
/// ([`nome_ruim`]); a troca de modelo o índice resolve sozinho, refazendo os vetores.
fn do_indice(m: String) -> Response {
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "erro-indice",
        "Não deu",
        m,
    )
}

/// Confere os nomes vindos do pedido antes de mexer no índice: nome ruim é pedido inválido.
fn nome_ruim(nomes: &[&str]) -> Option<Response> {
    nomes.iter().find_map(|n| {
        zylos_rag::nome_ok(n)
            .err()
            .map(|e| invalido(format!("{e}: {n:?}")))
    })
}

fn nao_achou(col: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "colecao-inexistente",
        "Coleção não encontrada",
        format!("não há a coleção {col}"),
    )
}

fn sem_permissao() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "seu papel só permite ler os documentos".to_string(),
    )
}

macro_rules! indice {
    ($st:expr, $quem:expr) => {
        match $st.documentos.indice(&$quem.tenant) {
            Ok(i) => i,
            Err(e) => return indisponivel(e),
        }
    };
}

async fn get_colecoes(State(st): State<Areas>, quem: Identidade) -> Response {
    let i = indice!(st, quem);
    match i.colecoes() {
        Ok(c) => Json(json!({"colecoes": c, "modelo": i.modelo()})).into_response(),
        Err(e) => do_indice(e),
    }
}

fn existe(i: &Indice, col: &str) -> Result<bool, String> {
    Ok(i.colecoes()?.iter().any(|c| c.nome == col))
}

async fn get_colecao(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
) -> Response {
    let i = indice!(st, quem);
    match existe(&i, &col) {
        Ok(false) => return nao_achou(&col),
        Err(e) => return do_indice(e),
        Ok(true) => {}
    }
    match i.documentos(&col) {
        Ok(d) => Json(json!({"colecao": col, "documentos": d})).into_response(),
        Err(e) => do_indice(e),
    }
}

async fn delete_colecao(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let i = indice!(st, quem);
    match i.apagar_colecao(&col) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => nao_achou(&col),
        Err(e) => do_indice(e),
    }
}

#[derive(Deserialize)]
struct NovoDocumento {
    nome: String,
    #[serde(default)]
    texto: Option<String>,
    #[serde(default)]
    base64: Option<String>,
    #[serde(default)]
    origem: Option<String>,
}

async fn post_documento(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
    corpo: Result<Json<NovoDocumento>, JsonRejection>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let d = match corpo {
        Ok(Json(d)) => d,
        Err(e) if e.status() == StatusCode::PAYLOAD_TOO_LARGE => return grande_demais(),
        Err(e) => return invalido(e.body_text()),
    };
    let bytes = match (&d.texto, &d.base64) {
        (Some(t), None) => t.clone().into_bytes(),
        (None, Some(b)) => match base64::engine::general_purpose::STANDARD.decode(b.trim()) {
            Ok(b) => b,
            Err(e) => return invalido(format!("base64 inválido: {e}")),
        },
        _ => return invalido("mande `texto` ou `base64` (um dos dois)"),
    };
    if bytes.len() > MAX_DOCUMENTO {
        return grande_demais();
    }
    if let Some(r) = nome_ruim(&[&col, &d.nome]) {
        return r;
    }
    let i = indice!(st, quem);
    let olhos = i.receita().olhos.as_deref();
    // Quando quem pediu desiste, a conversão de um formato antigo para também.
    let cancelar = tokio_util::sync::CancellationToken::new();
    let _para = cancelar.clone().drop_guard();
    let lido = zylos_ferramentas::documentos::ler(&d.nome, bytes, olhos, &cancelar).await;
    let (texto, mut avisos) = match lido {
        Ok(l) => l,
        Err(e) => return invalido(e),
    };
    avisos.extend(zylos_rag::formatos::avisos(&texto));
    let origem = d.origem.as_deref().unwrap_or("api");
    match i.adicionar(&col, &d.nome, origem, &texto).await {
        Ok(info) => {
            let s = if info.novo {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            let mut corpo = json!(info);
            corpo["avisos"] = json!(avisos);
            (s, Json(corpo)).into_response()
        }
        Err(e) => do_indice(e),
    }
}

#[derive(Deserialize)]
struct QualDocumento {
    nome: String,
}

async fn delete_documento(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
    Query(q): Query<QualDocumento>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let i = indice!(st, quem);
    match i.remover(&col, &q.nome) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => sem_documento(&col, &q.nome),
        Err(e) => do_indice(e),
    }
}

fn sem_documento(col: &str, nome: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "documento-inexistente",
        "Documento não encontrado",
        format!("não há o documento {nome} em {col}"),
    )
}

/// F74.11: os pedaços de um documento, com os tokens de cada um e quantos caracteres do começo
/// repetem o anterior.
async fn get_pedacos(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
    Query(q): Query<QualDocumento>,
) -> Response {
    let i = indice!(st, quem);
    let ps = match i.pedacos_de(&col, &q.nome) {
        Ok(ps) if ps.is_empty() => return sem_documento(&col, &q.nome),
        Ok(ps) => ps,
        Err(e) => return do_indice(e),
    };
    let contador = &i.receita().contador;
    let mut anterior = "";
    let mut pedacos = Vec::with_capacity(ps.len());
    for p in &ps {
        let repete = zylos_rag::ver::sobreposicao(anterior, &p.texto);
        pedacos.push(json!({
            "posicao": p.posicao,
            "secao": p.secao,
            "pagina": p.pagina,
            "modalidade": p.modalidade,
            "texto": p.texto,
            "contexto": p.contexto,
            "tokens": contador.contar(&p.texto),
            "repete": p.texto[..repete].chars().count(),
        }));
        anterior = &p.texto;
    }
    Json(json!({"documento": q.nome, "contador": contador.nome(), "pedacos": pedacos}))
        .into_response()
}

#[derive(Deserialize)]
struct Busca {
    consulta: String,
    #[serde(default)]
    limite: Option<usize>,
}

async fn post_buscar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
    corpo: Json<Value>,
) -> Response {
    let b: Busca = match serde_json::from_value(corpo.0) {
        Ok(b) => b,
        Err(e) => return invalido(e.to_string()),
    };
    if b.consulta.trim().is_empty() {
        return invalido("consulta vazia");
    }
    let i = indice!(st, quem);
    match existe(&i, &col) {
        Ok(false) => return nao_achou(&col),
        Err(e) => return do_indice(e),
        Ok(true) => {}
    }
    match i
        .buscar(&col, &b.consulta, b.limite.unwrap_or(5).clamp(1, 50))
        .await
    {
        Ok(a) => Json(json!({"colecao": col, "itens": a})).into_response(),
        Err(e) => do_indice(e),
    }
}

async fn post_reindexar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let i = indice!(st, quem);
    match existe(&i, &col) {
        Ok(false) => return nao_achou(&col),
        Err(e) => return do_indice(e),
        Ok(true) => {}
    }
    let r = match i.reindexar_corte(&col).await {
        Ok(r) => r,
        Err(e) => return do_indice(e),
    };
    // Quem foi cortado de novo já ganhou vetores do modelo atual.
    if r.refeitos == 0 {
        if let Err(e) = i.reindexar(&col).await {
            return do_indice(e);
        }
    }
    Json(json!({
        "colecao": col,
        "documentos": r.refeitos + r.em_dia + r.sem_texto.len(),
        "modelo": i.modelo(),
        "refeitos": r.refeitos,
        "sem_texto": r.sem_texto,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct DoRastreio {
    crawl_id: String,
}

async fn post_importar_rastreio(
    State(st): State<Areas>,
    quem: Identidade,
    Path(col): Path<String>,
    corpo: Json<Value>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao();
    }
    let p: DoRastreio = match serde_json::from_value(corpo.0) {
        Ok(p) => p,
        Err(e) => return invalido(e.to_string()),
    };
    let r = &st.rastreios.rastreador;
    if !crate::crawl_api::visivel(&st, &quem, &p.crawl_id) {
        return problema_simples(
            StatusCode::NOT_FOUND,
            "rastreamento-inexistente",
            "Rastreamento não encontrado",
            format!("não há rastreamento {}", p.crawl_id),
        );
    }
    if let Some(r) = nome_ruim(&[&col]) {
        return r;
    }
    let i = indice!(st, quem);
    let mut feitos = 0usize;
    let mut iguais = 0usize;
    let mut erros: Vec<String> = Vec::new();
    for pg in r.paginas(&p.crawl_id, 1, MAX_PAGINAS) {
        let md = pg.documento.markdown.trim();
        if md.is_empty() {
            continue;
        }
        let texto = if pg.documento.titulo.trim().is_empty() || md.starts_with('#') {
            md.to_string()
        } else {
            format!("# {}\n\n{md}", pg.documento.titulo.trim())
        };
        match i.adicionar(&col, &pg.url, "rastreio", &texto).await {
            Ok(d) if d.novo => feitos += 1,
            Ok(_) => iguais += 1,
            Err(e) => {
                if erros.len() < 20 {
                    erros.push(format!("{}: {e}", pg.url));
                }
            }
        }
    }
    Json(json!({
        "colecao": col,
        "indexadas": feitos,
        "sem_mudanca": iguais,
        "erros": erros,
    }))
    .into_response()
}
