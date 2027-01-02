//! O caderno: as páginas do segundo cérebro que a pessoa escreve (F89.3).
//!
//! - `GET /api/v1/cerebro/paginas?cliente=&q=&etiqueta=&limite=&a_partir=`: a lista, sem o corpo.
//! - `POST /api/v1/cerebro/paginas` `{titulo, corpo, cliente, caderno}`: nota nova.
//! - `GET /api/v1/cerebro/paginas/:id`: a página, quem a cita e quem ela cita.
//! - `PUT /api/v1/cerebro/paginas/:id` `{versao, corpo}`: grava. Se a página mudou desde a
//!   versão lida, responde 409 e guarda o texto recusado numa nota ao lado.
//! - `DELETE /api/v1/cerebro/paginas/:id?versao=`, e `POST .../restaurar` desfaz.
//! - `POST .../renomear`, `.../mover`, `.../marcar` e `.../voltar`, sempre com a `versao` lida.
//! - `GET .../versoes` e `GET .../versoes/:versao`.
//! - `POST /api/v1/cerebro/importar-espacos` traz as notas antigas dos Espaços, em
//!   `caderno_importar.rs`.
//! - `GET /api/v1/cerebro/clientes`: os clientes que têm página.
//! - `GET /api/v1/cerebro/sugestoes?q=&cliente=`: páginas para completar um `[[`.
//! - `POST /api/v1/cerebro/anexos` `{nome, base64, cliente}` e `GET ...?caminho=&cliente=`.
//!
//! As páginas ficam em `ZYLOS_CEREBRO_DIR` (padrão `~/.zylos/cerebro`), uma pasta por tenant.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_agente::duravel::ErroBanco;
use zylos_agente::{corrigido, EstadoExecucao, Execucao};
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{dobrar, Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::escritor::Escritor;
use zylos_cerebro::paginas::Paginas;
use zylos_cerebro::Erro;
use zylos_juridico_ferramentas::ficha::{numeros_em, partes_do_processo};
use zylos_rag::Embeddings;

use crate::cerebro_clientes::{Clientes, PartesDoProcesso};
use crate::execucoes_api::{problema_simples, Areas, ExecucoesState};
use crate::identidade::Identidade;

const MB: usize = 1024 * 1024;
const MAX_CORPO: usize = MB;
const MAX_ANEXO: usize = 30 * MB;
const MAX_LISTA: usize = 200;
const MAX_SUGESTOES: usize = 8;
const LETRAS_DO_TRECHO: usize = 160;
/// Como a busca única chama o caderno.
pub(crate) const LUGAR: &str = "caderno";

/// Os cérebros abertos, um por tenant.
pub struct Cadernos {
    pasta: PathBuf,
    /// A pasta de dados do zylos, onde ficam os processos lidos no PJe.
    casa: Option<PathBuf>,
    embeddings: Arc<dyn Embeddings>,
    abertos: Mutex<HashMap<String, Arc<Cerebro>>>,
    buscas: Mutex<HashMap<String, Arc<Paginas>>>,
    escritores: Mutex<HashMap<String, Arc<Escritor>>>,
}

impl Cadernos {
    pub fn novo(pasta: impl Into<PathBuf>) -> Self {
        Self {
            pasta: pasta.into(),
            casa: None,
            embeddings: Arc::new(zylos_rag::Hash::default()),
            abertos: Mutex::default(),
            buscas: Mutex::default(),
            escritores: Mutex::default(),
        }
    }

    /// O modelo de busca das páginas. Tem de rodar nesta máquina.
    pub fn com_embeddings(mut self, embeddings: Arc<dyn Embeddings>) -> Self {
        self.embeddings = embeddings;
        self
    }

    /// Os processos lidos no PJe também dizem de quem é um número.
    pub fn com_processos(mut self, casa: impl Into<PathBuf>) -> Self {
        self.casa = Some(casa.into());
        self
    }

    /// Os clientes do tenant, reconhecidos pelo nome e pelos números das páginas deles (F89.15).
    pub(crate) fn conhecidos(&self, tenant: &str) -> Result<Clientes, Erro> {
        let cerebro = self.do_tenant(tenant)?;
        let paginas = crate::cerebro_ficha::todas(&cerebro)?;
        let lidos = self.casa.clone().map(|casa| {
            let tenant = tenant.to_string();
            let ler = move |numero: &str| {
                let n = numeros_em(numero);
                let partes = n.first().map(|n| partes_do_processo(&casa, &tenant, n));
                partes.and_then(Result::ok).unwrap_or_default()
            };
            Box::new(ler) as Box<PartesDoProcesso>
        });
        Ok(Clientes::das_paginas(&paginas, lidos))
    }

    /// As páginas do tenant como lugar da busca única (F89.4). Na primeira vez o índice começa a
    /// ser posto em dia em segundo plano.
    pub fn busca(&self, tenant: &str) -> Result<Arc<Paginas>, String> {
        let cerebro = self.do_tenant(tenant).map_err(|e| e.to_string())?;
        let mut buscas = self.buscas.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(p) = buscas.get(tenant) {
            return Ok(p.clone());
        }
        let indice = self.pasta_do_tenant(tenant).join(".zylos/busca.db");
        let paginas = Arc::new(Paginas::abrir(cerebro, &indice, self.embeddings.clone())?);
        buscas.insert(tenant.to_string(), paginas.clone());
        let todas = paginas.clone();
        tokio::spawn(async move {
            if let Err(erro) = todas.atualizar_tudo().await {
                tracing::warn!(erro, "índice do caderno não ficou em dia");
            }
        });
        Ok(paginas)
    }

    pub(crate) fn pasta_do_tenant(&self, tenant: &str) -> PathBuf {
        crate::identidade::raiz_do_tenant(&self.pasta, tenant)
    }

    /// Quem escreve as páginas do tenant (F89.7).
    pub fn escritor(&self, tenant: &str) -> Result<Arc<Escritor>, Erro> {
        let cerebro = self.do_tenant(tenant)?;
        let mut escritores = self
            .escritores
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(e) = escritores.get(tenant) {
            return Ok(e.clone());
        }
        let escritor = Arc::new(Escritor::abrir(&self.pasta_do_tenant(tenant), cerebro)?);
        escritores.insert(tenant.to_string(), escritor.clone());
        Ok(escritor)
    }

    /// O cérebro do tenant (aberto na primeira vez).
    pub fn do_tenant(&self, tenant: &str) -> Result<Arc<Cerebro>, Erro> {
        let mut abertos = self.abertos.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(c) = abertos.get(tenant) {
            return Ok(c.clone());
        }
        let pasta = self.pasta_do_tenant(tenant);
        std::fs::create_dir_all(&pasta)?;
        let cerebro = Arc::new(Cerebro::abrir(&pasta)?);
        abertos.insert(tenant.to_string(), cerebro.clone());
        Ok(cerebro)
    }
}

/// Os cadernos do ambiente.
pub fn padrao() -> Arc<Cadernos> {
    let ambiente = &crate::bots_api::ambiente;
    let pasta = ambiente("ZYLOS_CEREBRO_DIR")
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("cerebro"));
    let cadernos = Cadernos::novo(pasta)
        .com_embeddings(zylos_rag::desta_maquina(ambiente))
        .com_processos(zylos_pensar::casa_zylos(ambiente));
    Arc::new(cadernos)
}

pub fn rotas() -> Router<ExecucoesState> {
    let anexos = post(post_anexo)
        // Em base64 o arquivo cresce um terço.
        .layer(DefaultBodyLimit::max(MAX_ANEXO / 3 * 4 + MB))
        .get(get_anexo);
    Router::new()
        .route("/cerebro/paginas", get(get_paginas).post(post_pagina))
        .route(
            "/cerebro/paginas/:id",
            get(get_pagina).put(put_pagina).delete(delete_pagina),
        )
        .route("/cerebro/paginas/:id/restaurar", post(post_restaurar))
        .route("/cerebro/paginas/:id/renomear", post(post_renomear))
        .route("/cerebro/paginas/:id/mover", post(post_mover))
        .route("/cerebro/paginas/:id/marcar", post(post_marcar))
        .route("/cerebro/paginas/:id/voltar", post(post_voltar))
        .route("/cerebro/paginas/:id/versoes", get(get_versoes))
        .route("/cerebro/paginas/:id/versoes/:versao", get(get_versao))
        .route(
            "/cerebro/paginas/:id/respostas-antigas",
            get(get_respostas_antigas),
        )
        .route("/cerebro/clientes", get(get_clientes))
        .route("/cerebro/sugestoes", get(get_sugestoes))
        .route("/cerebro/anexos", anexos)
}

pub(crate) fn invalido(detalhe: String) -> Response {
    problema_simples(
        StatusCode::UNPROCESSABLE_ENTITY,
        "pedido-invalido",
        "Pedido inválido",
        detalhe,
    )
}

fn grande_demais(limite: usize) -> Response {
    problema_simples(
        StatusCode::PAYLOAD_TOO_LARGE,
        "grande-demais",
        "Grande demais",
        format!("o limite é {} MB", limite / MB),
    )
}

pub(crate) fn sem_permissao() -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "seu papel só permite ler as páginas".to_string(),
    )
}

pub(crate) fn do_cerebro(e: Erro) -> Response {
    let detalhe = e.to_string();
    match e {
        Erro::NaoExiste(_) => problema_simples(
            StatusCode::NOT_FOUND,
            "pagina-inexistente",
            "Página não encontrada",
            detalhe,
        ),
        Erro::Invalido(_) => invalido(detalhe),
        Erro::Mudou { .. } => problema_simples(
            StatusCode::CONFLICT,
            "pagina-mudou",
            "A página mudou",
            detalhe,
        ),
        Erro::Banco(_) | Erro::Arquivo(_) => falhou(&detalhe),
    }
}

/// Falha do servidor: o detalhe, que pode ter o caminho de um arquivo, só vai para o registro.
pub(crate) fn falhou(detalhe: &str) -> Response {
    tracing::error!(detalhe, "caderno");
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "erro-caderno",
        "Não deu",
        "o caderno não conseguiu ler ou gravar os arquivos".to_string(),
    )
}

/// Roda `f` no cérebro do tenant, fora das threads do servidor: ele lê e grava arquivos.
pub(crate) async fn no_cerebro<T: Send + 'static>(
    cadernos: &Arc<Cadernos>,
    quem: &Identidade,
    f: impl FnOnce(&Cerebro) -> Result<T, Erro> + Send + 'static,
) -> Result<T, Response> {
    let (cadernos, tenant) = (cadernos.clone(), quem.tenant.clone());
    tokio::task::spawn_blocking(move || f(&*cadernos.do_tenant(&tenant)?))
        .await
        .map_err(|e| falhou(&e.to_string()))?
        .map_err(do_cerebro)
}

/// O mesmo, para o que escreve: pede papel que executa e devolve a página.
async fn escrever(
    st: &Areas,
    quem: &Identidade,
    f: impl FnOnce(&Cerebro) -> Result<Pagina, Erro> + Send + 'static,
) -> Result<Response, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    no_cerebro(&st.cadernos, quem, f)
        .await
        .map(|pagina| Json(pagina).into_response())
}

pub(crate) fn preenchido(texto: Option<String>) -> Option<String> {
    texto.filter(|t| !t.trim().is_empty())
}

#[derive(Deserialize)]
struct Filtro {
    cliente: Option<String>,
    q: Option<String>,
    etiqueta: Option<String>,
    #[serde(default = "limite_padrao")]
    limite: usize,
    #[serde(default)]
    a_partir: usize,
}

fn limite_padrao() -> usize {
    50
}

fn tem_as_palavras(pagina: &Pagina, palavras: &[&str]) -> bool {
    if palavras.is_empty() {
        return true;
    }
    let tudo = dobrar(&format!(
        "{}\n{}\n{}\n{}",
        pagina.titulo,
        pagina.apelidos.join("\n"),
        pagina.etiquetas.join("\n"),
        pagina.corpo
    ));
    palavras.iter().all(|p| tudo.contains(p))
}

fn na_lista(pagina: &Pagina) -> Value {
    let trecho = pagina.corpo.split_whitespace().take(LETRAS_DO_TRECHO);
    let trecho: String = trecho
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(LETRAS_DO_TRECHO)
        .collect();
    let mut v = json!(pagina);
    if let Some(campos) = v.as_object_mut() {
        campos.remove("corpo");
        campos.insert("trecho".into(), trecho.into());
    }
    v
}

async fn get_paginas(
    State(st): State<Areas>,
    quem: Identidade,
    Query(f): Query<Filtro>,
) -> Result<Response, Response> {
    let lista = no_cerebro(&st.cadernos, &quem, move |c| {
        let q = dobrar(&f.q.unwrap_or_default());
        let palavras: Vec<&str> = q.split_whitespace().collect();
        let etiqueta = preenchido(f.etiqueta).map(|e| dobrar(&e));
        let mut paginas = c.listar(preenchido(f.cliente).as_deref())?;
        paginas.retain(|p| {
            etiqueta
                .as_ref()
                .is_none_or(|e| p.etiquetas.iter().any(|x| dobrar(x) == *e))
                && tem_as_palavras(p, &palavras)
        });
        paginas.sort_by_cached_key(|p| Reverse((p.fixada, p.mudou_em.clone())));
        let visiveis = paginas
            .iter()
            .skip(f.a_partir)
            .take(f.limite.min(MAX_LISTA));
        Ok(json!({
            "total": paginas.len(),
            "paginas": visiveis.map(na_lista).collect::<Vec<_>>(),
        }))
    })
    .await?;
    Ok(Json(lista).into_response())
}

#[derive(Deserialize)]
struct NovaNota {
    titulo: String,
    #[serde(default)]
    corpo: String,
    cliente: Option<String>,
    #[serde(default)]
    caderno: String,
}

async fn post_pagina(
    State(st): State<Areas>,
    quem: Identidade,
    Json(n): Json<NovaNota>,
) -> Result<Response, Response> {
    if n.corpo.len() > MAX_CORPO {
        return Err(grande_demais(MAX_CORPO));
    }
    let criada = escrever(&st, &quem, move |c| {
        c.criar(&Nova {
            autor: Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente: preenchido(n.cliente).as_deref(),
            caderno: &n.caderno,
            titulo: &n.titulo,
            corpo: &n.corpo,
        })
    })
    .await?;
    Ok((StatusCode::CREATED, criada).into_response())
}

async fn get_pagina(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Result<Response, Response> {
    let achada = no_cerebro(&st.cadernos, &quem, move |c| {
        let pagina = c.ler(&id)?;
        let nomes = |paginas: Vec<Pagina>| -> Vec<Value> {
            let nome = |p: &Pagina| json!({"id": p.id, "titulo": p.titulo});
            paginas.iter().map(nome).collect()
        };
        let apontam = nomes(c.apontam_para(&id, pagina.cliente.as_deref())?);
        let cita = nomes(c.citadas_por(&id)?);
        Ok(json!({"pagina": pagina, "apontam": apontam, "cita": cita}))
    })
    .await?;
    Ok(Json(achada).into_response())
}

/// F110.5: as respostas que usaram um trecho desta página que depois mudou, com a frase de antes
/// e a de agora. Só as execuções gravadas com a origem de cada frase entram.
async fn get_respostas_antigas(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Result<Response, Response> {
    let qual = id.clone();
    let pagina = no_cerebro(&st.areas.cadernos, &quem, move |c| c.ler(&qual)).await?;
    let Some(banco) = st.banco.clone() else {
        return Ok(Json(json!({ "respostas": [] })).into_response());
    };
    let achadas = tokio::task::spawn_blocking(move || {
        let atual = format!("{}\n{}", pagina.titulo, pagina.corpo);
        let execucoes = banco.que_citaram(&quem.tenant, LUGAR, &id)?;
        let respostas = execucoes
            .iter()
            .filter(|e| e.estado == EstadoExecucao::Concluida);
        Ok::<_, ErroBanco>(
            respostas
                .filter_map(|e| resposta_antiga(&e.escondida(), &id, &atual))
                .collect::<Vec<_>>(),
        )
    });
    let respostas = achadas
        .await
        .map_err(|e| falhou(&e.to_string()))?
        .map_err(|e| falhou(&e.to_string()))?;
    Ok(Json(json!({ "respostas": respostas })).into_response())
}

fn resposta_antiga(e: &Execucao, pagina: &str, atual: &str) -> Option<Value> {
    let mudou: Vec<Value> = e
        .origens
        .citados()
        .filter(|(_, t)| t.lugar == LUGAR && t.id == pagina)
        .filter_map(|(frase, t)| {
            let m = corrigido::usou_o_antigo(frase, &t.trecho, atual)?;
            Some(json!({ "frase": frase, "antes": m.antes, "agora": m.agora }))
        })
        .collect();
    (!mudou.is_empty()).then(|| {
        json!({
            "execucao_id": e.id,
            "conversa_id": e.conversa_id,
            "bot": e.bot,
            "em": e.criada_em,
            "pergunta": e.tarefa.chars().take(LETRAS_DO_TRECHO).collect::<String>(),
            "mudou": mudou,
        })
    })
}

#[derive(Deserialize)]
struct Gravacao {
    versao: i64,
    corpo: String,
}

/// A página como ficou. Se ela tinha mudado desde a versão lida, fica como estava, e o texto
/// recusado vai para uma nota ao lado, a segunda da resposta.
fn gravar_sem_perder(
    c: &Cerebro,
    id: &str,
    g: &Gravacao,
) -> Result<(Pagina, Option<Pagina>), Erro> {
    match c.gravar(id, &g.corpo, g.versao, Autor::Pessoa) {
        Err(Erro::Mudou { .. }) => {}
        outro => return outro.map(|p| (p, None)),
    }
    let atual = c.ler(id)?;
    if atual.corpo == g.corpo {
        return Ok((atual, None));
    }
    let cliente = atual.cliente.as_deref();
    let titulo = format!("{} (outra versão)", atual.titulo);
    // Se a resposta se perder, a tela manda de novo: uma cópia basta.
    let igual = |p: &Pagina| p.titulo == titulo && p.corpo == g.corpo && p.cliente == atual.cliente;
    let guardada = match c.listar(cliente)?.into_iter().find(igual) {
        Some(p) => p,
        None => c.criar(&Nova {
            autor: Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente,
            caderno: "",
            titulo: &titulo,
            corpo: &g.corpo,
        })?,
    };
    Ok((atual, Some(guardada)))
}

async fn put_pagina(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(g): Json<Gravacao>,
) -> Result<Response, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    if g.corpo.len() > MAX_CORPO {
        return Err(grande_demais(MAX_CORPO));
    }
    let (atual, guardada) =
        no_cerebro(&st.cadernos, &quem, move |c| gravar_sem_perder(c, &id, &g)).await?;
    let Some(guardada) = guardada else {
        return Ok(Json(atual).into_response());
    };
    let corpo = json!({
        "motivo": "pagina-mudou",
        "atual": atual,
        "guardada": guardada,
    });
    Ok((StatusCode::CONFLICT, Json(corpo)).into_response())
}

#[derive(Deserialize)]
struct Lida {
    versao: i64,
}

async fn delete_pagina(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(l): Query<Lida>,
) -> Result<Response, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    no_cerebro(&st.cadernos, &quem, move |c| c.apagar(&id, l.versao)).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

async fn post_restaurar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Result<Response, Response> {
    escrever(&st, &quem, move |c| c.restaurar(&id)).await
}

#[derive(Deserialize)]
struct Renomeacao {
    versao: i64,
    titulo: String,
}

async fn post_renomear(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(r): Json<Renomeacao>,
) -> Result<Response, Response> {
    escrever(&st, &quem, move |c| {
        c.renomear(&id, &r.titulo, r.versao, Autor::Pessoa)
    })
    .await
}

#[derive(Deserialize)]
struct Mudanca {
    versao: i64,
    caderno: String,
}

async fn post_mover(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(m): Json<Mudanca>,
) -> Result<Response, Response> {
    escrever(&st, &quem, move |c| c.mover(&id, &m.caderno, m.versao)).await
}

#[derive(Deserialize)]
struct Marcas {
    versao: i64,
    etiquetas: Vec<String>,
    fixada: bool,
}

async fn post_marcar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(m): Json<Marcas>,
) -> Result<Response, Response> {
    escrever(&st, &quem, move |c| {
        c.marcar(&id, &m.etiquetas, m.fixada, m.versao)
    })
    .await
}

#[derive(Deserialize)]
struct Volta {
    versao: i64,
    para: i64,
}

async fn post_voltar(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(v): Json<Volta>,
) -> Result<Response, Response> {
    escrever(&st, &quem, move |c| c.voltar(&id, v.para, v.versao)).await
}

async fn get_versoes(
    State(st): State<Areas>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Result<Response, Response> {
    let mut versoes = no_cerebro(&st.cadernos, &quem, move |c| c.versoes(&id)).await?;
    versoes.sort_by_key(|v| Reverse(v.versao));
    let versoes: Vec<Value> = versoes
        .iter()
        .map(|v| json!({"versao": v.versao, "quando": v.quando, "autor": v.autor}))
        .collect();
    Ok(Json(json!({ "versoes": versoes })).into_response())
}

async fn get_versao(
    State(st): State<Areas>,
    quem: Identidade,
    Path((id, versao)): Path<(String, i64)>,
) -> Result<Response, Response> {
    let achada = no_cerebro(&st.cadernos, &quem, move |c| {
        c.versoes(&id)?
            .into_iter()
            .find(|v| v.versao == versao)
            .ok_or_else(|| Erro::NaoExiste(format!("versão {versao}")))
    })
    .await?;
    Ok(Json(achada).into_response())
}

async fn get_clientes(State(st): State<Areas>, quem: Identidade) -> Result<Response, Response> {
    let pasta = st.cadernos.pasta_do_tenant(&quem.tenant);
    let v = no_cerebro(&st.cadernos, &quem, move |c| {
        Ok(json!({
            "clientes": c.clientes()?,
            "reservados": crate::cerebro_reservados::ler(&pasta)?,
        }))
    })
    .await?;
    Ok(Json(v).into_response())
}

#[derive(Deserialize)]
struct Procura {
    #[serde(default)]
    q: String,
    cliente: Option<String>,
}

/// 0 se o título ou um apelido começa por `q`, 1 se só contém.
fn distancia(pagina: &Pagina, q: &str) -> Option<u8> {
    std::iter::once(&pagina.titulo)
        .chain(&pagina.apelidos)
        .filter_map(|nome| dobrar(nome).find(q))
        .map(|onde| u8::from(onde > 0))
        .min()
}

async fn get_sugestoes(
    State(st): State<Areas>,
    quem: Identidade,
    Query(p): Query<Procura>,
) -> Result<Response, Response> {
    let sugestoes = no_cerebro(&st.cadernos, &quem, move |c| {
        let (q, cliente) = (dobrar(&p.q), preenchido(p.cliente));
        let mut achadas: Vec<(u8, Pagina)> = c
            .listar(cliente.as_deref())?
            .into_iter()
            .filter_map(|p| Some((distancia(&p, &q)?, p)))
            .collect();
        achadas.sort_by_cached_key(|(distancia, p)| (*distancia, Reverse(p.mudou_em.clone())));
        achadas
            .iter()
            .take(MAX_SUGESTOES)
            .map(|(_, p)| {
                let ligacao = c.ligacao_para(&p.id, cliente.as_deref())?;
                Ok(json!({"id": p.id, "titulo": p.titulo, "ligacao": ligacao}))
            })
            .collect::<Result<Vec<Value>, Erro>>()
    })
    .await?;
    Ok(Json(json!({ "sugestoes": sugestoes })).into_response())
}

#[derive(Deserialize)]
struct NovoAnexo {
    nome: String,
    base64: String,
    cliente: Option<String>,
}

async fn post_anexo(
    State(st): State<Areas>,
    quem: Identidade,
    Json(a): Json<NovoAnexo>,
) -> Result<Response, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let dados = base64::engine::general_purpose::STANDARD
        .decode(a.base64.trim())
        .map_err(|e| invalido(format!("base64 inválido: {e}")))?;
    if dados.len() > MAX_ANEXO {
        return Err(grande_demais(MAX_ANEXO));
    }
    let caminho = no_cerebro(&st.cadernos, &quem, move |c| {
        c.anexar(preenchido(a.cliente).as_deref(), &a.nome, &dados)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(json!({ "caminho": caminho }))).into_response())
}

#[derive(Deserialize)]
struct QualAnexo {
    caminho: String,
    cliente: Option<String>,
}

/// Só imagem abre na tela. O resto baixa: um HTML anexado rodaria com o acesso do cockpit.
fn tipo_de_imagem(caminho: &str) -> Option<&'static str> {
    let (_, extensao) = caminho.rsplit_once('.')?;
    match extensao.to_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

async fn get_anexo(
    State(st): State<Areas>,
    quem: Identidade,
    Query(a): Query<QualAnexo>,
) -> Result<Response, Response> {
    let imagem = tipo_de_imagem(&a.caminho);
    let dados = no_cerebro(&st.cadernos, &quem, move |c| {
        c.ler_anexo(preenchido(a.cliente).as_deref(), &a.caminho)
    })
    .await?;
    let como = if imagem.is_some() {
        "inline"
    } else {
        "attachment"
    };
    let cabecalhos = [
        (
            header::CONTENT_TYPE,
            imagem.unwrap_or("application/octet-stream"),
        ),
        (header::CONTENT_DISPOSITION, como),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    Ok((cabecalhos, dados).into_response())
}
