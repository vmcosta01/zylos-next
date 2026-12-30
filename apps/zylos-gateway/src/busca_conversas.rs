//! Busca em todas as conversas (79.9): os chats dos projetos e as threads avulsas.
//!
//! `GET /api/v1/conversas/buscar?q=...&limite=20` acha uma frase antiga, sem diferença de
//! acento, com o projeto, a data e o caminho até a mensagem. O índice (SQLite FTS5) é derivado:
//! a cada busca, só as fontes que mudaram são lidas de novo.
//!
//! `GET /api/v1/conversas/mapa?de=<endereço>` resume uma conversa longa em poucos trechos, sem
//! modelo (F89.8b); o endereço é o que a tela usa para abrir a mensagem.
//!
//! Só entram na consulta as fontes que quem pede pode ver: os projetos do tenant e as threads
//! dele (ou todas, com papel amplo). A busca é da pessoa; não há ferramenta de bot para ela,
//! então a barreira entre projetos (35.6) continua valendo para os bots.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use zylos_cerebro::busca::{Fala, Troca};
use zylos_cerebro::mapa_conversa;
use zylos_empresa::projeto::Autor;
use zylos_empresa::Loja;
use zylos_rag::Embeddings;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::threads_api::{ThreadsError, ThreadsStore, AVISO_IMPORTADA};

mod sentido;

const MIGRACOES: &[&str] = &[
    include_str!("../migracoes/busca_conversas/001_inicial.sql"),
    include_str!("../migracoes/busca_conversas/002_sentido.sql"),
    include_str!("../migracoes/busca_conversas/003_sem_aviso.sql"),
];

/// Quantas letras de cada mensagem em volta do trecho vão com ele (F89.4).
const PERGUNTA: usize = 400;
const RESPOSTA: usize = 800;
const SEGUINTE: usize = 300;

/// Quantos achados as palavras e o sentido mandam, cada um, para a lista conjunta.
const CANDIDATOS: usize = 50;
/// O `k` da soma por posição das duas listas.
const K: f64 = 60.0;
/// Quanto a busca espera o vetor da pergunta; passou disso, valem só as palavras.
const PRAZO_DO_VETOR: Duration = Duration::from_secs(5);
/// Quantas trocas viram vetor de cada vez: poucas, para uma pergunta não esperar atrás delas.
const LOTE: usize = 4;

enum Origem {
    Projeto(String),
    Thread(String),
}

/// Uma conversa que a busca cobre.
struct Fonte {
    /// `projeto:<tenant>/<nome>` ou `thread:<tenant>/<id>`.
    chave: String,
    titulo: String,
    origem: Origem,
    /// Muda quando a conversa muda.
    marca: String,
}

struct Linha {
    texto: String,
    tarefa: Option<u64>,
    msg: String,
    papel: &'static str,
    em: String,
}

/// Uma mensagem achada e o caminho até ela.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Achado {
    pub projeto: Option<String>,
    pub titulo: String,
    /// Conversa do projeto; `None` é o chat principal dele.
    pub conversa: Option<u64>,
    pub thread: Option<String>,
    pub mensagem: String,
    /// `pessoa`, `bot` ou `sistema`.
    pub papel: String,
    pub em: String,
    pub trecho: String,
    /// A mensagem inteira, para quem confere de que cliente ela fala.
    #[serde(skip)]
    pub texto: String,
    /// Só em [`BuscaConversas::buscar_pergunta`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub troca: Option<Troca>,
}

impl Achado {
    /// O endereço que a tela abre: `projeto:<nome>/<conversa>/<mensagem>` ou
    /// `sessao:<thread>/<hora em milissegundos>`.
    pub fn endereco(&self) -> String {
        let projeto = self.projeto.as_deref();
        let thread = self.thread.as_deref().unwrap_or_default();
        endereco(projeto, self.conversa, thread, &self.mensagem, &self.em)
    }
}

fn endereco(
    projeto: Option<&str>,
    conversa: Option<u64>,
    thread: &str,
    mensagem: &str,
    em: &str,
) -> String {
    match projeto {
        Some(p) => {
            let conversa = conversa.map(|c| c.to_string()).unwrap_or_default();
            format!("projeto:{p}/{conversa}/{mensagem}")
        }
        None => {
            let hora = chrono::DateTime::parse_from_rfc3339(em)
                .map(|e| e.timestamp_millis())
                .unwrap_or_default();
            format!("sessao:{thread}/{hora}")
        }
    }
}

#[derive(Debug)]
pub enum ErroBusca {
    Indice(rusqlite::Error),
    Threads(ThreadsError),
    Tarefa(tokio::task::JoinError),
}

impl std::fmt::Display for ErroBusca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Indice(e) => write!(f, "índice das conversas: {e}"),
            Self::Threads(e) => write!(f, "threads: {e:?}"),
            Self::Tarefa(e) => write!(f, "a busca parou: {e}"),
        }
    }
}

impl std::error::Error for ErroBusca {}

impl From<rusqlite::Error> for ErroBusca {
    fn from(e: rusqlite::Error) -> Self {
        Self::Indice(e)
    }
}

impl From<tokio::task::JoinError> for ErroBusca {
    fn from(e: tokio::task::JoinError) -> Self {
        Self::Tarefa(e)
    }
}

impl From<ThreadsError> for ErroBusca {
    fn from(e: ThreadsError) -> Self {
        Self::Threads(e)
    }
}

/// O índice das conversas.
#[derive(Clone)]
pub struct BuscaConversas {
    conn: Arc<Mutex<Connection>>,
    sentido: Option<Sentido>,
}

#[derive(Clone)]
struct Sentido {
    modelo: Arc<dyn Embeddings>,
    /// Presa durante o cálculo dos vetores, que é um de cada vez.
    calculando: Arc<tokio::sync::Mutex<()>>,
}

impl BuscaConversas {
    pub fn open(caminho: &str) -> Result<Self, ErroBusca> {
        let conn = Connection::open(caminho)?;
        zylos_migracoes::aplicar_nomeado(&conn, "busca_conversas", MIGRACOES)?;
        conn.execute_batch("CREATE TEMP TABLE visiveis (chave TEXT PRIMARY KEY)")?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            sentido: None,
        })
    }

    /// Liga a busca pelo sentido. Fica desligada com um modelo de fora desta máquina, que leria as
    /// conversas, e com o [`struct@zylos_rag::Hash`], que só vê palavras.
    pub fn com_sentido(mut self, modelo: Arc<dyn Embeddings>) -> Self {
        let serve = !modelo.de_fora() && !modelo.nome().starts_with("hash-");
        self.sentido = serve.then(|| Sentido {
            modelo,
            calculando: Arc::default(),
        });
        self
    }

    /// O vetor da pergunta, para [`BuscaConversas::buscar_pergunta`]. `None`: a busca pelo sentido
    /// está desligada, falhou ou passou do prazo.
    pub async fn vetor_da_pergunta(&self, pergunta: &str) -> Option<Vec<f32>> {
        let modelo = self.sentido.as_ref()?.modelo.clone();
        let pergunta = [pergunta.to_string()];
        // Numa tarefa à parte, o prazo não interrompe a carga do modelo, e a próxima já o acha.
        let calculo = tokio::spawn(async move { modelo.vetores_consulta(&pergunta).await });
        match tokio::time::timeout(PRAZO_DO_VETOR, calculo).await {
            Ok(Ok(Ok(vetores))) => vetores.into_iter().next(),
            Ok(Ok(Err(erro))) => {
                tracing::warn!(erro, "a busca nas conversas seguiu só com as palavras");
                None
            }
            _ => {
                tracing::warn!("o vetor da pergunta não veio; a busca seguiu só com as palavras");
                None
            }
        }
    }

    /// Calcula em segundo plano os vetores que faltam, se isso já não estiver acontecendo.
    pub(crate) fn por_vetores_em_dia(&self) {
        let Some(s) = &self.sentido else { return };
        let Ok(trava) = s.calculando.clone().try_lock_owned() else {
            return;
        };
        let busca = self.clone();
        tokio::spawn(async move {
            let _trava = trava;
            if let Err(erro) = busca.calcular_vetores(true).await {
                tracing::warn!(erro, "conversas ficaram sem busca pelo sentido");
            }
        });
    }

    /// Calcula os vetores que faltam nas conversas já indexadas. Com `folga`, descansa entre os
    /// lotes o tempo que cada um levou.
    pub async fn calcular_vetores(&self, folga: bool) -> Result<(), String> {
        let Some(s) = &self.sentido else {
            return Ok(());
        };
        let nome = s.modelo.nome();
        loop {
            let inicio = Instant::now();
            let (hashes, textos): (Vec<_>, Vec<_>) = sentido::faltam(&self.conexao(), &nome, LOTE)
                .map_err(|e| e.to_string())?
                .into_iter()
                .unzip();
            if hashes.is_empty() {
                return Ok(());
            }
            let vetores = s.modelo.vetores(&textos).await?;
            if vetores.len() != hashes.len() {
                return Err(format!("{nome} não deu um vetor por texto"));
            }
            for (hash, vetor) in hashes.iter().zip(&vetores) {
                sentido::guardar(&self.conexao(), &nome, hash, vetor).map_err(|e| e.to_string())?;
            }
            if folga {
                tokio::time::sleep(inicio.elapsed()).await;
            }
        }
    }

    fn conexao(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Abre o arquivo de `ZYLOS_BUSCA_CONVERSAS_DB` (padrão `<pasta de dados>/busca_conversas.db`).
    pub fn from_env() -> Result<Self, ErroBusca> {
        Self::open(&crate::dados::caminho_ou(
            "ZYLOS_BUSCA_CONVERSAS_DB",
            "busca_conversas.db",
        ))
    }

    /// Esvazia o índice, que se refaz na próxima busca.
    pub(crate) fn esvaziar(&self) -> Result<(), ErroBusca> {
        self.conexao().execute_batch(
            "DELETE FROM mensagens; DELETE FROM fontes; DELETE FROM trocas; DELETE FROM vetores;",
        )?;
        Ok(())
    }

    /// As mensagens que têm todas as palavras de `q`, das conversas que `quem` pode ver.
    /// `loja` é a do tenant de `quem`.
    pub fn buscar(
        &self,
        loja: &Loja,
        threads: &ThreadsStore,
        quem: &Identidade,
        q: &str,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroBusca> {
        match expressao(q) {
            Some(consulta) => self.consultar(loja, threads, quem, |tx, fontes| {
                por_palavras(tx, fontes, &consulta, limite, false)
            }),
            None => Ok(Vec::new()),
        }
    }

    /// Como [`BuscaConversas::buscar`], mas basta uma das palavras de `pergunta`; as mensagens com
    /// mais delas vêm antes. Com o `vetor` dela ([`BuscaConversas::vetor_da_pergunta`]), entram
    /// também as trocas de sentido parecido. Cada achado traz a troca em que foi dito, com as falas
    /// inteiras: ver [`para_mostrar`].
    pub fn buscar_pergunta(
        &self,
        loja: &Loja,
        threads: &ThreadsStore,
        quem: &Identidade,
        pergunta: &str,
        vetor: Option<&[f32]>,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroBusca> {
        let palavras: Vec<String> = zylos_rag::palavras(pergunta)
            .into_iter()
            .filter(|p| !zylos_rag::vazia(p))
            .map(|p| format!("\"{p}\""))
            .collect();
        let sentido = self.sentido.as_ref().zip(vetor);
        if palavras.is_empty() && sentido.is_none() {
            return Ok(Vec::new());
        }
        let consulta = palavras.join(" OR ");
        self.consultar(loja, threads, quem, |tx, fontes| {
            let procurar = |limite| match consulta.as_str() {
                "" => Ok(Vec::new()),
                c => por_palavras(tx, fontes, c, limite, true),
            };
            let Some((s, vetor)) = sentido else {
                return procurar(limite);
            };
            let candidatos = limite.max(CANDIDATOS);
            let linhas = sentido::parecidas(tx, &s.modelo.nome(), vetor, candidatos)?;
            let parecidas = das_linhas(tx, fontes, &linhas)?;
            let mut achados = juntar([procurar(candidatos)?, parecidas]);
            achados.truncate(limite);
            Ok(achados)
        })
    }

    /// As mensagens que têm uma das `frases`, com as palavras dela juntas e na ordem.
    pub fn buscar_frases(
        &self,
        loja: &Loja,
        threads: &ThreadsStore,
        quem: &Identidade,
        frases: &[&str],
        limite: usize,
    ) -> Result<Vec<Achado>, ErroBusca> {
        let consulta: Vec<String> = frases
            .iter()
            .map(|f| {
                f.split(|c: char| !c.is_alphanumeric())
                    .filter(|p| !p.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|f| !f.is_empty())
            .map(|f| format!("\"{f}\""))
            .collect();
        if consulta.is_empty() {
            return Ok(Vec::new());
        }
        let consulta = consulta.join(" OR ");
        self.consultar(loja, threads, quem, |tx, fontes| {
            por_palavras(tx, fontes, &consulta, limite, false)
        })
    }

    /// Põe o índice em dia e faz a consulta `procurar` nas fontes que `quem` pode ver.
    fn consultar(
        &self,
        loja: &Loja,
        threads: &ThreadsStore,
        quem: &Identidade,
        procurar: impl FnOnce(&Transaction, &[Fonte]) -> rusqlite::Result<Vec<Achado>>,
    ) -> Result<Vec<Achado>, ErroBusca> {
        let fontes = fontes_visiveis(loja, threads, quem)?;
        let mut conn = self.conexao();
        let tx = conn.transaction()?;
        let mut mudou = esquecer_apagadas(&tx, loja, threads, quem)?;
        tx.execute("DELETE FROM visiveis", [])?;
        for f in &fontes {
            tx.execute("INSERT INTO visiveis (chave) VALUES (?1)", [&f.chave])?;
            mudou |= atualizar(&tx, f, loja, threads, quem)?;
        }
        if mudou {
            sentido::limpar(&tx)?;
        }
        let achados = procurar(&tx, &fontes)?;
        tx.commit()?;
        Ok(achados)
    }
}

fn chave_do_projeto(tenant: &str, nome: &str) -> String {
    format!("projeto:{tenant}/{nome}")
}

fn chave_da_thread(tenant: &str, id: &str) -> String {
    format!("thread:{tenant}/{id}")
}

fn fontes_visiveis(
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<Vec<Fonte>, ErroBusca> {
    let mut fontes: Vec<Fonte> = loja
        .listar()
        .into_iter()
        .filter_map(|e| {
            Some(Fonte {
                chave: chave_do_projeto(&quem.tenant, &e.nome),
                marca: loja.marca_do_chat(&e.nome)?,
                titulo: e.nome.clone(),
                origem: Origem::Projeto(e.nome),
            })
        })
        .collect();
    fontes.extend(threads.proprias(quem)?.into_iter().map(|t| Fonte {
        chave: chave_da_thread(&quem.tenant, &t.id),
        marca: format!(
            "{}:{}",
            t.message_count,
            t.last_message_at.unwrap_or_default()
        ),
        titulo: t.name,
        origem: Origem::Thread(t.id),
    }));
    Ok(fontes)
}

/// Tira do índice os projetos e as threads deste tenant que não existem mais. Diz se tirou algum.
fn esquecer_apagadas(
    tx: &Transaction,
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<bool, ErroBusca> {
    let mut existem: Vec<String> = loja
        .listar()
        .iter()
        .map(|e| chave_do_projeto(&quem.tenant, &e.nome))
        .collect();
    existem.extend(
        threads
            .list(quem)?
            .iter()
            .map(|t| chave_da_thread(&quem.tenant, &t.id)),
    );
    let do_tenant = [
        chave_do_projeto(&quem.tenant, ""),
        chave_da_thread(&quem.tenant, ""),
    ];
    let guardadas: Vec<String> = tx
        .prepare("SELECT chave FROM fontes")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    let mut tirou = false;
    for chave in guardadas {
        if do_tenant.iter().any(|p| chave.starts_with(p.as_str())) && !existem.contains(&chave) {
            tx.execute("DELETE FROM mensagens WHERE fonte = ?1", [&chave])?;
            tx.execute("DELETE FROM trocas WHERE fonte = ?1", [&chave])?;
            tx.execute("DELETE FROM fontes WHERE chave = ?1", [&chave])?;
            tirou = true;
        }
    }
    Ok(tirou)
}

/// Indexa a fonte de novo, se ela mudou desde a última busca. Diz se mudou.
fn atualizar(
    tx: &Transaction,
    f: &Fonte,
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<bool, ErroBusca> {
    let guardada: Option<String> = tx
        .query_row(
            "SELECT marca FROM fontes WHERE chave = ?1",
            [&f.chave],
            |r| r.get(0),
        )
        .optional()?;
    if guardada.as_ref() == Some(&f.marca) {
        return Ok(false);
    }
    let linhas = match &f.origem {
        Origem::Projeto(nome) => do_projeto(loja, nome),
        Origem::Thread(id) => da_thread(threads, quem, id)?,
    };
    tx.execute("DELETE FROM mensagens WHERE fonte = ?1", [&f.chave])?;
    let mut inserir = tx.prepare_cached(
        "INSERT INTO mensagens (texto, fonte, tarefa, msg, papel, em)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    let mut gravadas = Vec::new();
    for l in linhas.iter().filter(|l| !l.texto.trim().is_empty()) {
        inserir.execute(params![
            l.texto,
            f.chave,
            l.tarefa.map(|t| t as i64),
            l.msg,
            l.papel,
            l.em
        ])?;
        gravadas.push((tx.last_insert_rowid(), l));
    }
    sentido::gravar(tx, &f.chave, &gravadas)?;
    tx.execute(
        "INSERT OR REPLACE INTO fontes (chave, marca) VALUES (?1, ?2)",
        params![f.chave, f.marca],
    )?;
    Ok(true)
}

fn do_projeto(loja: &Loja, nome: &str) -> Vec<Linha> {
    loja.chat(nome, None)
        .into_iter()
        .map(|m| Linha {
            texto: m.texto,
            tarefa: m.tarefa,
            msg: m.id.to_string(),
            papel: match m.autor {
                Autor::Pessoa { .. } | Autor::Fora { .. } => "pessoa",
                Autor::Coordenador | Autor::Conversa { .. } => "bot",
                Autor::Sistema => "sistema",
            },
            em: m.em,
        })
        .collect()
}

fn da_thread(
    threads: &ThreadsStore,
    quem: &Identidade,
    id: &str,
) -> Result<Vec<Linha>, ThreadsError> {
    // O aviso é igual em toda conversa importada: não diz nada desta.
    let mut mensagens = threads.messages(quem, id)?;
    mensagens.retain(|m| m.content != AVISO_IMPORTADA);
    let linhas = mensagens.into_iter().map(|m| Linha {
        texto: m.content,
        tarefa: None,
        msg: m.id,
        papel: match m.role.as_str() {
            "user" => "pessoa",
            "assistant" => "bot",
            _ => "sistema",
        },
        em: m.created_at,
    });
    Ok(linhas.collect())
}

/// As mensagens que casam com a consulta do FTS5, da melhor para a pior.
fn por_palavras(
    tx: &Transaction,
    fontes: &[Fonte],
    consulta: &str,
    limite: usize,
    com_troca: bool,
) -> rusqlite::Result<Vec<Achado>> {
    let por_chave = por_chave(fontes);
    let mut st = tx.prepare_cached(
        "SELECT fonte, tarefa, msg, papel, em, texto, rowid, snippet(mensagens, 0, '', '', '…', 24)
         FROM mensagens
         WHERE mensagens MATCH ?1 AND fonte IN (SELECT chave FROM visiveis)
         ORDER BY bm25(mensagens), em DESC
         LIMIT ?2",
    )?;
    let mut linhas = st.query(params![consulta, limite as i64])?;
    let mut achados = Vec::new();
    while let Some(r) = linhas.next()? {
        achados.extend(achado(tx, &por_chave, r, r.get(7)?, com_troca)?);
    }
    Ok(achados)
}

/// As mensagens das `linhas`, na mesma ordem, cada uma com o começo dela como trecho.
fn das_linhas(tx: &Transaction, fontes: &[Fonte], linhas: &[i64]) -> rusqlite::Result<Vec<Achado>> {
    let por_chave = por_chave(fontes);
    let mut st = tx.prepare_cached(
        "SELECT fonte, tarefa, msg, papel, em, texto, rowid FROM mensagens WHERE rowid = ?1",
    )?;
    let mut achados = Vec::new();
    for linha in linhas {
        let mut lidas = st.query([linha])?;
        while let Some(r) = lidas.next()? {
            let trecho = comeco(r.get(5)?, PERGUNTA);
            achados.extend(achado(tx, &por_chave, r, trecho, true)?);
        }
    }
    Ok(achados)
}

fn por_chave(fontes: &[Fonte]) -> HashMap<&str, &Fonte> {
    fontes.iter().map(|f| (f.chave.as_str(), f)).collect()
}

/// O achado da linha `r`: fonte, tarefa, msg, papel, em, texto e rowid.
fn achado(
    tx: &Transaction,
    por_chave: &HashMap<&str, &Fonte>,
    r: &rusqlite::Row,
    trecho: String,
    com_troca: bool,
) -> rusqlite::Result<Option<Achado>> {
    let chave: String = r.get(0)?;
    let Some(f) = por_chave.get(chave.as_str()) else {
        return Ok(None);
    };
    let (projeto, thread) = match &f.origem {
        Origem::Projeto(nome) => (Some(nome.clone()), None),
        Origem::Thread(id) => (None, Some(id.clone())),
    };
    let tarefa: Option<i64> = r.get(1)?;
    let mensagem: String = r.get(2)?;
    let troca = com_troca
        .then(|| troca_de(tx, r.get(6)?, &chave, tarefa, &mensagem))
        .transpose()?;
    Ok(Some(Achado {
        projeto,
        titulo: f.titulo.clone(),
        conversa: tarefa.map(|t| t as u64),
        thread,
        mensagem,
        papel: r.get(3)?,
        em: r.get(4)?,
        trecho,
        texto: r.get(5)?,
        troca,
    }))
}

/// As listas numa só, pela posição em cada uma. A mesma troca achada em mais de uma soma, e fica o
/// achado da primeira.
fn juntar(listas: [Vec<Achado>; 2]) -> Vec<Achado> {
    let mut unicos: Vec<Option<Achado>> = Vec::new();
    let mut posicao: HashMap<(Option<String>, Option<String>, String), usize> = HashMap::new();
    let listas = listas.map(|lista| {
        let mut vistas = HashSet::new();
        let mut ordem = Vec::new();
        for a in lista {
            let pergunta = a.troca.as_ref().and_then(|t| t.pergunta.as_ref());
            let abre = pergunta.map_or(&a.mensagem, |f| &f.mensagem).clone();
            let chave = (a.projeto.clone(), a.thread.clone(), abre);
            let i = *posicao.entry(chave).or_insert_with(|| {
                unicos.push(Some(a));
                unicos.len() - 1
            });
            if vistas.insert(i) {
                ordem.push(i);
            }
        }
        ordem
    });
    zylos_rag::rrf(&listas, K)
        .into_iter()
        .filter_map(|(i, _)| unicos[i].take())
        .collect()
}

/// As falas em volta da mensagem na linha `linha`. As mensagens de uma fonte são gravadas juntas
/// e na ordem, então os vizinhos dela são as linhas ao lado; num projeto, várias conversas
/// (`tarefa`) se misturam ali.
fn troca_de(
    tx: &Transaction,
    linha: i64,
    fonte: &str,
    tarefa: Option<i64>,
    mensagem: &str,
) -> rusqlite::Result<Troca> {
    let mut antes = tx.prepare_cached(
        "SELECT fonte, tarefa, papel, msg, texto FROM mensagens WHERE rowid <= ?1 ORDER BY rowid DESC",
    )?;
    let mut depois = tx.prepare_cached(
        "SELECT fonte, tarefa, papel, msg, texto FROM mensagens WHERE rowid >= ?1 ORDER BY rowid",
    )?;
    let fala = |r: &rusqlite::Row| -> rusqlite::Result<Option<Fala>> {
        let fala = Fala {
            mensagem: r.get(3)?,
            texto: r.get(4)?,
        };
        Ok((fala.mensagem != mensagem).then_some(fala))
    };
    let mut troca = Troca::default();
    let mut linhas = antes.query([linha])?;
    while let Some(r) = linhas.next()? {
        if r.get_ref(0)?.as_str()? != fonte {
            break;
        }
        if r.get::<_, Option<i64>>(1)? == tarefa && r.get_ref(2)?.as_str()? == "pessoa" {
            troca.pergunta = fala(r)?;
            break;
        }
    }
    let mut linhas = depois.query([linha])?;
    while let Some(r) = linhas.next()? {
        if r.get_ref(0)?.as_str()? != fonte {
            break;
        }
        if r.get::<_, Option<i64>>(1)? != tarefa {
            continue;
        }
        match r.get_ref(2)?.as_str()? {
            "bot" => troca.resposta = fala(r)?,
            "pessoa" => {
                troca.seguinte = fala(r)?;
                // A primeira linha é a da própria mensagem.
                if troca.seguinte.is_some() {
                    break;
                }
            }
            _ => {}
        }
    }
    Ok(troca)
}

/// Corta as falas em volta de cada achado e tira o achado que já se lê na troca de um anterior.
pub fn para_mostrar(achados: Vec<Achado>) -> Vec<Achado> {
    let mut mostradas: Vec<Fala> = Vec::new();
    let mut ficam = Vec::new();
    for mut a in achados {
        let trecho = a.trecho.trim_matches('…');
        if mostradas
            .iter()
            .any(|f| f.mensagem == a.mensagem && f.texto.contains(trecho))
        {
            continue;
        }
        if let Some(t) = &mut a.troca {
            cortar(&mut t.pergunta, PERGUNTA);
            cortar(&mut t.resposta, RESPOSTA);
            cortar(&mut t.seguinte, SEGUINTE);
            mostradas.extend(t.falas().cloned());
        }
        ficam.push(a);
    }
    ficam
}

fn cortar(fala: &mut Option<Fala>, limite: usize) {
    if let Some(f) = fala {
        f.texto = comeco(std::mem::take(&mut f.texto), limite);
    }
}

/// As primeiras `limite` letras; `…` no fim quando o texto continua.
fn comeco(mut texto: String, limite: usize) -> String {
    if let Some((i, _)) = texto.char_indices().nth(limite) {
        texto.truncate(i);
        texto.truncate(texto.trim_end().len());
        texto.push('…');
    }
    texto
}

/// As palavras entre aspas (nada na consulta é operador do FTS5), a última como começo de
/// palavra. `None` quando não há letra nem número para procurar.
fn expressao(q: &str) -> Option<String> {
    let palavras: Vec<String> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| format!("\"{p}\""))
        .collect();
    (!palavras.is_empty()).then(|| format!("{}*", palavras.join(" ")))
}

#[derive(Clone)]
struct Estado {
    execucoes: ExecucoesState,
    threads: ThreadsStore,
    busca: BuscaConversas,
}

#[derive(Deserialize)]
struct Pedido {
    #[serde(default)]
    q: String,
    limite: Option<usize>,
}

async fn get_buscar(
    State(st): State<Estado>,
    quem: Identidade,
    Query(p): Query<Pedido>,
) -> Response {
    let limite = p.limite.unwrap_or(20).clamp(1, 50);
    let loja = st.execucoes.areas.empresas.do_tenant(&quem.tenant);
    let achados = tokio::task::spawn_blocking(move || {
        st.busca.buscar(&loja, &st.threads, &quem, &p.q, limite)
    })
    .await
    .unwrap_or_else(|e| Err(e.into()));
    match achados {
        Ok(achados) => Json(serde_json::json!({ "achados": achados })).into_response(),
        Err(e) => {
            tracing::error!("{e}");
            let corpo = serde_json::json!({"error": "não consegui buscar nas conversas"});
            (StatusCode::INTERNAL_SERVER_ERROR, Json(corpo)).into_response()
        }
    }
}

/// Quantos trechos o mapa mostra.
const NO_MAPA: usize = 10;

/// Um ponto do mapa de uma conversa.
#[derive(Debug, PartialEq, Serialize)]
struct Ponto {
    abrir: String,
    papel: &'static str,
    em: String,
    trecho: String,
}

/// O mapa da conversa em que está a mensagem do endereço `de`. `None`: não existe, ou `quem` não
/// pode ver.
fn mapa(
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
    de: &str,
) -> Result<Option<Vec<Ponto>>, ErroBusca> {
    let (projeto, conversa, thread) = match de.split_once(':') {
        Some(("projeto", resto)) => {
            let mut partes = resto.split('/');
            let conversa = |c: &str| c.parse().ok();
            (partes.next(), partes.next().and_then(conversa), "")
        }
        Some(("sessao", resto)) => (None, None, resto.split('/').next().unwrap_or_default()),
        _ => return Ok(None),
    };
    let visivel = fontes_visiveis(loja, threads, quem)?
        .iter()
        .any(|f| match &f.origem {
            Origem::Projeto(nome) => Some(nome.as_str()) == projeto,
            Origem::Thread(id) => projeto.is_none() && id == thread,
        });
    if !visivel {
        return Ok(None);
    }
    let mut linhas = match projeto {
        Some(nome) => do_projeto(loja, nome),
        None => da_thread(threads, quem, thread)?,
    };
    linhas.retain(|l| l.tarefa == conversa && l.papel != "sistema" && !l.texto.trim().is_empty());
    let falas: Vec<mapa_conversa::Fala> = linhas
        .iter()
        .map(|l| mapa_conversa::Fala {
            da_pessoa: l.papel == "pessoa",
            texto: &l.texto,
        })
        .collect();
    let pontos = mapa_conversa::mapa(&falas, NO_MAPA)
        .into_iter()
        .map(|(i, trecho)| {
            let l = &linhas[i];
            Ponto {
                abrir: endereco(projeto, conversa, thread, &l.msg, &l.em),
                papel: l.papel,
                em: l.em.clone(),
                trecho,
            }
        });
    Ok(Some(pontos.collect()))
}

#[derive(Deserialize)]
struct PedidoMapa {
    de: String,
}

async fn get_mapa(
    State(st): State<Estado>,
    quem: Identidade,
    Query(p): Query<PedidoMapa>,
) -> Response {
    let loja = st.execucoes.areas.empresas.do_tenant(&quem.tenant);
    let pontos = tokio::task::spawn_blocking(move || mapa(&loja, &st.threads, &quem, &p.de))
        .await
        .unwrap_or_else(|e| Err(e.into()));
    match pontos {
        Ok(Some(pontos)) => Json(serde_json::json!({ "pontos": pontos })).into_response(),
        Ok(None) => {
            let corpo = serde_json::json!({"error": "não achei essa conversa"});
            (StatusCode::NOT_FOUND, Json(corpo)).into_response()
        }
        Err(e) => {
            tracing::error!("{e}");
            let corpo = serde_json::json!({"error": "não consegui montar o mapa da conversa"});
            (StatusCode::INTERNAL_SERVER_ERROR, Json(corpo)).into_response()
        }
    }
}

/// Router de `/conversas/buscar` e `/conversas/mapa` (montado dentro de `/api/v1`).
pub fn router(execucoes: ExecucoesState, threads: ThreadsStore, busca: BuscaConversas) -> Router {
    Router::new()
        .route("/conversas/buscar", get(get_buscar))
        .route("/conversas/mapa", get(get_mapa))
        .with_state(Estado {
            execucoes,
            threads,
            busca,
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Papel;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Cena {
        _dir: tempfile::TempDir,
        loja: Loja,
        threads: ThreadsStore,
        busca: BuscaConversas,
    }

    fn cena() -> Cena {
        let dir = tempfile::tempdir().unwrap();
        Cena {
            loja: Loja::nova(dir.path()),
            _dir: dir,
            threads: ThreadsStore::open(":memory:").unwrap(),
            busca: BuscaConversas::open(":memory:").unwrap(),
        }
    }

    impl Cena {
        fn achar(&self, quem: &Identidade, q: &str) -> Vec<Achado> {
            self.busca
                .buscar(&self.loja, &self.threads, quem, q, 20)
                .unwrap()
        }
    }

    fn operador(tenant: &str, dono: &str) -> Identidade {
        Identidade {
            tenant: tenant.into(),
            dono: dono.into(),
            papeis: vec![Papel::Operador],
        }
    }

    #[test]
    fn frase_antiga_do_projeto_e_achada_sem_acento() {
        let c = cena();
        let site: zylos_empresa::Empresa = toml::from_str(
            r#"
nome = "site"
missao = "um site"
[[cargos]]
id = "dona"
titulo = "Dona"
bot = "dona"
"#,
        )
        .unwrap();
        c.loja.gravar(&site).unwrap();
        let pessoa = Autor::Pessoa { nome: "Ana".into() };
        let texto = "A Reunião de Orçamento ficou para sexta";
        c.loja.postar("site", pessoa, texto, Some(7), None).unwrap();
        let achados = c.achar(&operador("t1", "ana"), "reuniao de orcam");
        assert_eq!(achados.len(), 1, "{achados:?}");
        assert_eq!(achados[0].projeto.as_deref(), Some("site"));
        assert_eq!(achados[0].conversa, Some(7));
        assert_eq!(achados[0].papel, "pessoa");
        assert_eq!(achados[0].trecho, "A Reunião de Orçamento ficou para sexta");
    }

    #[test]
    fn conversa_de_outro_dono_nunca_aparece() {
        let c = cena();
        let ana = operador("t1", "ana");
        let bruno = operador("t1", "bruno");
        let de_fora = operador("t10", "ana");
        let t = c.threads.create(&ana, "compras", "bot").unwrap();
        c.threads
            .add_message(&ana, &t.id, "user", "comprar o anel escondido")
            .unwrap();
        assert_eq!(c.achar(&ana, "anel")[0].thread, Some(t.id.clone()));
        assert!(c.achar(&bruno, "anel").is_empty());
        assert!(c.achar(&de_fora, "anel").is_empty());
        let mut chefe = operador("t1", "carla");
        chefe.papeis = vec![Papel::Admin];
        assert_eq!(c.achar(&chefe, "anel").len(), 1);

        c.threads.delete(&ana, &t.id).unwrap();
        assert!(c.achar(&ana, "anel").is_empty());
    }

    #[test]
    fn a_pergunta_traz_a_troca_inteira() {
        let c = cena();
        let ana = operador("t1", "ana");
        let outra = c.threads.create(&ana, "antes", "bot").unwrap();
        c.threads
            .add_message(&ana, &outra.id, "user", "assunto alheio")
            .unwrap();
        let t = c.threads.create(&ana, "aluguel", "bot").unwrap();
        let longa = format!("Fica em 5%. {}", "a".repeat(RESPOSTA));
        for (papel, texto) in [
            ("user", "Quanto sobe o aluguel?"),
            ("assistant", "Vou olhar o contrato."),
            ("system", "aviso"),
            ("assistant", longa.as_str()),
            ("user", "Pode mandar a carta."),
            ("assistant", "Mandei."),
        ] {
            c.threads.add_message(&ana, &t.id, papel, texto).unwrap();
        }
        let achar = |q: &str| {
            let achados = c
                .busca
                .buscar_pergunta(&c.loja, &c.threads, &ana, q, None, 5);
            para_mostrar(achados.unwrap())
        };
        let texto = |f: &Option<Fala>| f.as_ref().map(|f| f.texto.clone());

        let a = achar("contrato");
        let troca = a[0].troca.clone().unwrap();
        assert_eq!(
            texto(&troca.pergunta).as_deref(),
            Some("Quanto sobe o aluguel?")
        );
        let resposta = texto(&troca.resposta).unwrap();
        assert!(resposta.starts_with("Fica em 5%.") && resposta.ends_with('…'));
        assert_eq!(
            texto(&troca.seguinte).as_deref(),
            Some("Pode mandar a carta.")
        );

        // A mensagem achada não se repete na própria troca, nem na lista.
        let a = achar("aluguel contrato");
        assert_eq!(a.len(), 1, "{a:?}");
        // A última troca não tem o que vem depois, e a primeira não invade outra conversa.
        let troca = achar("carta")[0].troca.clone().unwrap();
        assert_eq!((troca.pergunta, troca.seguinte), (None, None));
        assert_eq!(texto(&troca.resposta).as_deref(), Some("Mandei."));
        let troca = achar("alheio")[0].troca.clone().unwrap();
        assert_eq!(troca, Troca::default());

        // Se o trecho ficou fora do pedaço mostrado, ele aparece por conta própria.
        let fim = format!("{} no índice novo", "a".repeat(RESPOSTA));
        c.threads
            .add_message(&ana, &t.id, "user", "Qual índice?")
            .unwrap();
        c.threads
            .add_message(&ana, &t.id, "assistant", &fim)
            .unwrap();
        assert_eq!(achar("índice").len(), 2);
    }

    #[test]
    fn o_mapa_abre_cada_ponto_e_e_so_de_quem_ve_a_conversa() {
        let c = cena();
        let ana = operador("t1", "ana");
        let t = c.threads.create(&ana, "aluguel", "bot").unwrap();
        for (papel, texto) in [
            ("system", "aviso"),
            ("user", "Quanto sobe o aluguel?"),
            ("assistant", "Sobe 5% em março."),
        ] {
            c.threads.add_message(&ana, &t.id, papel, texto).unwrap();
        }
        let de = |quem: &Identidade, de: &str| mapa(&c.loja, &c.threads, quem, de).unwrap();
        let achado = &c
            .busca
            .buscar(&c.loja, &c.threads, &ana, "março", 5)
            .unwrap()[0];
        let pontos = de(&ana, &achado.endereco()).unwrap();
        let trechos: Vec<&str> = pontos.iter().map(|p| p.trecho.as_str()).collect();
        assert_eq!(trechos, ["Quanto sobe o aluguel?", "Sobe 5% em março."]);
        assert_eq!(pontos[1].abrir, achado.endereco());

        assert_eq!(de(&operador("t1", "rui"), &achado.endereco()), None);
        assert_eq!(de(&operador("t2", "ana"), &achado.endereco()), None);
        for torto in ["", "sessao:", "projeto:x", "outro:1/2", "projeto:x/1/2"] {
            assert_eq!(de(&ana, torto), None, "{torto}");
        }
    }

    /// Dá o mesmo vetor a palavras do mesmo assunto e conta os textos que leu.
    #[derive(Default)]
    struct Assuntos {
        lidos: AtomicUsize,
        de_fora: bool,
    }

    #[async_trait::async_trait]
    impl Embeddings for Assuntos {
        fn nome(&self) -> String {
            "assuntos".into()
        }
        async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
            self.lidos.fetch_add(textos.len(), Ordering::Relaxed);
            let assuntos: [&[&str]; 2] = [&["carro", "veículo"], &["bolo", "receita"]];
            let nota = |t: &str, a: &[&str]| f32::from(u8::from(a.iter().any(|p| t.contains(p))));
            let vetor = |t: &String| assuntos.iter().map(|a| nota(t, a)).chain([0.1]).collect();
            Ok(textos.iter().map(vetor).collect())
        }
        fn de_fora(&self) -> bool {
            self.de_fora
        }
    }

    impl Cena {
        async fn perguntar(&self, quem: &Identidade, q: &str) -> Vec<String> {
            let vetor = self.busca.vetor_da_pergunta(q).await;
            let (loja, threads) = (&self.loja, &self.threads);
            self.busca
                .buscar_pergunta(loja, threads, quem, q, vetor.as_deref(), 5)
                .unwrap()
                .into_iter()
                .map(|a| a.trecho)
                .collect()
        }

        fn contar(&self, tabela: &str) -> i64 {
            let sql = format!("SELECT count(*) FROM {tabela}");
            self.busca
                .conexao()
                .query_row(&sql, [], |r| r.get(0))
                .unwrap()
        }
    }

    #[tokio::test]
    async fn o_sentido_acha_sem_palavra_em_comum_e_so_para_o_dono() {
        let modelo = Arc::new(Assuntos::default());
        let mut c = cena();
        c.busca = c.busca.com_sentido(modelo.clone());
        let ana = operador("t1", "ana");
        let bruno = operador("t1", "bruno");
        let t = c.threads.create(&ana, "garagem", "bot").unwrap();
        let bolo = c.threads.create(&ana, "cozinha", "bot").unwrap();
        for (id, papel, texto) in [
            (&t.id, "user", "Vendi o carro ontem"),
            (&t.id, "assistant", "Anotado."),
            (&bolo.id, "user", "Qual a receita do bolo?"),
        ] {
            c.threads.add_message(&ana, id, papel, texto).unwrap();
        }
        // Sem vetor calculado, só as palavras respondem.
        assert!(c.perguntar(&ana, "veículo").await.is_empty());
        c.busca.calcular_vetores(false).await.unwrap();
        // A semelhança ordena, sem cortar.
        let achados = c.perguntar(&ana, "veículo").await;
        assert_eq!(achados, ["Vendi o carro ontem", "Qual a receita do bolo?"]);
        // A mesma troca achada pelos dois caminhos aparece uma vez.
        let achados = c.perguntar(&ana, "anotado veículo").await;
        assert_eq!(achados.iter().filter(|a| *a == "Anotado.").count(), 1);
        assert!(!achados.contains(&"Vendi o carro ontem".into()));
        assert!(c.perguntar(&bruno, "veículo").await.is_empty());

        // Uma mensagem nova recalcula só a troca dela.
        let antes = modelo.lidos.load(Ordering::Relaxed);
        let outra = "E o seguro?";
        c.threads.add_message(&ana, &t.id, "user", outra).unwrap();
        c.achar(&ana, "seguro");
        c.busca.calcular_vetores(false).await.unwrap();
        assert_eq!(modelo.lidos.load(Ordering::Relaxed), antes + 1);
        assert_eq!((c.contar("trocas"), c.contar("vetores")), (3, 3));

        // Conversa apagada não deixa texto nem vetor.
        c.threads.delete(&ana, &t.id).unwrap();
        c.achar(&ana, "seguro");
        assert_eq!((c.contar("trocas"), c.contar("vetores")), (1, 1));
        c.busca.esvaziar().unwrap();
        assert_eq!((c.contar("trocas"), c.contar("vetores")), (0, 0));
    }

    #[test]
    fn o_aviso_da_conversa_importada_nao_entra_na_busca_nem_no_mapa() {
        let c = cena();
        let ana = operador("t1", "ana");
        let pacote = serde_json::from_value(serde_json::json!({
            "formato": crate::threads_api::FORMATO_SESSAO,
            "nome": "casa",
            "mensagens": [
                {"role": "user", "content": "Está pingando água do teto"},
                {"role": "assistant", "content": "Pode ser telha quebrada"}
            ]
        }));
        let t = c.threads.importar(&ana, pacote.unwrap()).unwrap();
        assert!(c.achar(&ana, "importada de um arquivo").is_empty());
        assert_eq!((c.contar("mensagens"), c.contar("trocas")), (2, 1));
        let de = format!("sessao:{}/0", t.id);
        let pontos = mapa(&c.loja, &c.threads, &ana, &de).unwrap().unwrap();
        assert!(pontos.iter().all(|p| !p.trecho.contains("importada")));
    }

    #[test]
    fn conversas_misturadas_no_projeto_viram_trocas_separadas() {
        let c = cena();
        let linha = |tarefa, msg: &str, papel, texto: &str| Linha {
            texto: texto.into(),
            tarefa: Some(tarefa),
            msg: msg.into(),
            papel,
            em: String::new(),
        };
        let linhas = [
            linha(1, "a", "pessoa", "um"),
            linha(2, "b", "pessoa", "dois"),
            linha(1, "c", "bot", "rascunho do um"),
            linha(2, "d", "bot", "resposta do dois"),
            linha(1, "e", "bot", "resposta do um"),
            linha(1, "f", "pessoa", "três"),
        ];
        let linhas: Vec<(i64, &Linha)> = (1..).zip(&linhas).collect();
        let mut conn = c.busca.conexao();
        let tx = conn.transaction().unwrap();
        sentido::gravar(&tx, "projeto:t1/site", &linhas).unwrap();
        let textos: Vec<String> = tx
            .prepare("SELECT texto FROM trocas ORDER BY linha")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            textos,
            ["um\nresposta do um", "dois\nresposta do dois", "três"]
        );
    }

    #[test]
    fn modelo_de_fora_e_o_de_palavras_nao_ligam_o_sentido() {
        let de_fora = Assuntos {
            de_fora: true,
            ..Default::default()
        };
        let modelos: [Arc<dyn Embeddings>; 2] =
            [Arc::new(de_fora), Arc::new(zylos_rag::Hash::default())];
        for modelo in modelos {
            assert!(cena().busca.com_sentido(modelo).sentido.is_none());
        }
    }

    #[test]
    fn mensagem_trocada_vale_so_a_versao_nova() {
        let c = cena();
        let ana = operador("t1", "ana");
        let t = c.threads.create(&ana, "nota", "bot").unwrap();
        c.threads.add_message(&ana, &t.id, "user", "azul").unwrap();
        assert_eq!(c.achar(&ana, "azul").len(), 1);
        c.threads.cortar(&ana, &t.id, 0).unwrap();
        c.threads.add_message(&ana, &t.id, "user", "verde").unwrap();
        assert!(c.achar(&ana, "azul").is_empty());
        assert_eq!(c.achar(&ana, "verde").len(), 1);
    }

    #[test]
    fn sinais_na_consulta_nao_sao_operadores() {
        assert_eq!(expressao("  \"* ( ").as_deref(), None);
        assert_eq!(
            expressao("a \"b\" OR c*").as_deref(),
            Some("\"a\" \"b\" \"OR\" \"c\"*")
        );
    }
}
