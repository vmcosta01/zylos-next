//! O índice: coleções de documentos em pedaços, com vetores, num arquivo SQLite.
//!
//! - Palavras: tabela FTS5 (`pedacos_fts`) com as palavras já normalizadas (sem acento,
//!   plural simples cortado), ordenada por BM25.
//! - Significado: tabela `vec0` do [sqlite-vec](https://github.com/asg017/sqlite-vec)
//!   (`vec_<dimensão>`, partida por coleção, distância cosseno).
//! - As duas listas se fundem por posição recíproca (RRF).
//! - O vetor de cada pedaço também fica em `pedacos.vetor`, para refazer o índice
//!   vetorial e para reaproveitar pedaços que não mudaram (só as fatias alteradas de um
//!   documento passam pelo modelo de novo).
//! - Coleção indexada com outro modelo é refeita sozinha no primeiro uso.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::corte::{Corte, Receita};
use crate::{raizes, rrf_ponderado, Embeddings, Modalidade, Pedaco, Reordenar, SecaoTardia};

/// Tamanho e sobreposição dos pedaços, em caracteres (~200 tokens, 15% de sobreposição).
/// Medido na avaliação de 200 perguntas (`evals/rag`): 800 caracteres acertam mais no top 5
/// que 1.600 (72% x 68%), porque o vetor de um pedaço menor fica mais perto do assunto.
pub const TAMANHO: usize = 800;
pub const SOBREPOSICAO: usize = 120;
/// Quantos dos primeiros achados da fusão o reordenador lê de novo. Medido com o e5-large:
/// 10 → 83%, 15 → 87,5%, 20 → 88%, 30 → 88,5% no top 5; 20 é o ponto em que mais pares
/// quase não ajudam e custam tempo.
pub const REORDENAR: usize = 20;
/// A ordem final dos reordenados funde a posição do reordenador (peso 1) com a da fusão
/// (peso [`PESO_FUSAO`]), por posição recíproca com este `k`: o reordenador sozinho às
/// vezes tira do topo um trecho que as palavras exatas acharam (85,5% x 88% no top 5).
const K_REORDENAR: f64 = 5.0;
const PESO_FUSAO: f64 = 0.5;
/// Peso da pergunta original quando há variantes: ela vale por duas.
const PESO_ORIGINAL: f64 = 2.0;
/// Quantos candidatos cada lista (texto e vetor) leva para a fusão.
const CANDIDATOS: usize = 50;
/// Versão do esquema (2 = FTS5 + sqlite-vec + página + hash por pedaço; 3 = FTS5 com
/// raízes das palavras). Subir a versão refaz a FTS5 e a tabela de vetores a partir do que
/// já está guardado, sem recalcular vetores.
const VERSAO: i64 = 3;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Colecao {
    pub nome: String,
    pub modelo: String,
    pub documentos: usize,
    pub pedacos: usize,
    /// A receita de corte em uso ([`Indice::corte`]).
    pub corte: String,
    /// Documentos cortados com outra receita; [`Indice::reindexar_corte`] refaz.
    pub desatualizados: usize,
    /// Os desatualizados de antes da F74, sem o texto original guardado: só mandando de novo.
    pub sem_texto: usize,
}

/// O que [`Indice::reindexar_corte`] fez.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reindexacao {
    pub refeitos: usize,
    pub em_dia: usize,
    /// Continuam como estavam: o texto original deles não está guardado.
    pub sem_texto: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocumentoInfo {
    pub nome: String,
    pub origem: String,
    pub pedacos: usize,
    pub criado_em: String,
    /// `false` quando o texto era igual ao já indexado (nada mudou).
    pub novo: bool,
    /// Pedaços que passaram pelo modelo agora (os outros reaproveitaram o vetor).
    pub calculados: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Achado {
    pub documento: String,
    pub origem: String,
    pub secao: String,
    pub posicao: usize,
    /// Página do PDF de onde veio o pedaço.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagina: Option<usize>,
    /// `figura`, `tabela` ou `equacao`; texto comum não aparece.
    #[serde(skip_serializing_if = "Modalidade::e_texto")]
    pub modalidade: Modalidade,
    pub texto: String,
    /// Nota da fusão (maior = melhor).
    pub nota: f64,
    /// Posição na lista por palavras (BM25), começando em 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub por_palavras: Option<usize>,
    /// Posição na lista por significado (vetor), começando em 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub por_significado: Option<usize>,
    /// Similaridade (cosseno) com a consulta, quando veio pela lista por significado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub similaridade: Option<f32>,
    /// Nota do reordenador (cross-encoder), quando há um ligado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nota_reordenador: Option<f32>,
}

/// Outro jeito de fazer a mesma pergunta (F78.11, ideia do tobi/qmd, MIT). Cada jeito só
/// passa pela lista em que ajuda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Variante {
    /// Termos que devem estar no texto: só a lista por palavras.
    Palavras(String),
    /// A pergunta com outras palavras: só a lista por significado.
    Sentido(String),
    /// Uma resposta imaginada, comparada com os pedaços como se fosse um deles.
    Imaginada(String),
}

/// Ajustes da busca híbrida.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpcoesBusca {
    /// Similaridade mínima para a lista por significado (de 0 a 1).
    pub minimo: f32,
    /// Peso de cada lista na fusão.
    pub peso_palavras: f64,
    pub peso_significado: f64,
    /// O `k` da fusão por posição recíproca.
    pub k: f64,
    /// Passa os primeiros pelo reordenador, se o índice tiver um.
    pub reordenar: bool,
}

impl Default for OpcoesBusca {
    fn default() -> Self {
        OpcoesBusca {
            minimo: 0.0,
            // Medido: com o e5-large, palavras com peso 0,7 e k = 10 acertam mais no top 5
            // (77% x 75,5% com 1 e 60); com o e5-small dá o mesmo (72%).
            peso_palavras: 0.7,
            peso_significado: 1.0,
            k: 10.0,
            reordenar: true,
        }
    }
}

pub struct Indice {
    db: Mutex<Connection>,
    emb: Arc<dyn Embeddings>,
    receita: Receita,
    reordenador: Option<Arc<dyn Reordenar>>,
    /// Coleções que já avisaram que têm documentos com corte antigo.
    avisadas: Mutex<HashSet<String>>,
}

fn erro(e: impl std::fmt::Display) -> String {
    format!("índice: {e}")
}

fn para_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn de_bytes(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

/// Nome de coleção ou documento aceito pelo índice (quem recebe nomes de fora confere antes,
/// para responder "pedido inválido" sem olhar o texto do erro).
pub fn nome_ok(s: &str) -> Result<(), String> {
    let ok = !s.trim().is_empty() && s.len() <= 200 && !s.chars().any(char::is_control);
    if ok {
        Ok(())
    } else {
        Err("nome vazio, longo demais ou com caracteres de controle".into())
    }
}

fn sha(t: &str) -> String {
    format!("{:x}", Sha256::digest(t.as_bytes()))
}

/// O texto que vai para o modelo: com o nome do documento e a seção na frente (o
/// documento "Contrato.pdf — Multas" ajuda a achar o pedaço), ou só o texto.
fn entrada(nome: &str, secao: &str, texto: &str, com_titulo: bool) -> String {
    if !com_titulo {
        texto.to_string()
    } else if secao.is_empty() || texto.starts_with('#') {
        format!("{nome}\n{texto}")
    } else {
        format!("{nome} — {secao}\n{texto}")
    }
}

/// A [`entrada`] de um pedaço, com o contexto dos vizinhos no fim (F74.6).
fn entrada_de(nome: &str, p: &Pedaco, com_titulo: bool) -> String {
    let mut e = entrada(nome, &p.secao, &p.texto, com_titulo);
    if !p.contexto.is_empty() {
        e.push('\n');
        e.push_str(&p.contexto);
    }
    e
}

/// O original de um documento, guardado para cortar de novo quando a receita mudar.
fn comprimir(t: &str) -> Result<Vec<u8>, String> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(t.as_bytes()).map_err(erro)?;
    z.finish().map_err(erro)
}

fn descomprimir(b: &[u8]) -> Result<String, String> {
    let mut t = String::new();
    flate2::read::ZlibDecoder::new(b)
        .read_to_string(&mut t)
        .map_err(erro)?;
    Ok(t)
}

impl Achado {
    /// O texto que o reordenador recebe para este achado (nome, seção e trecho).
    pub fn texto_para_reordenar(&self) -> String {
        entrada(&self.documento, &self.secao, &self.texto, true)
    }
}

/// As raízes que a FTS5 guarda (o mesmo [`raizes`] da consulta).
fn termos(nome: &str, p: &Pedaco) -> String {
    let Pedaco {
        secao,
        texto,
        contexto,
        ..
    } = p;
    raizes(&format!("{nome} {secao} {texto} {contexto}")).join(" ")
}

/// Consulta FTS5: as palavras da pergunta (sem as vazias) ligadas por OR.
/// Funde por posição recíproca a lista da pergunta original (a primeira, com peso
/// [`PESO_ORIGINAL`]) e as das variantes (peso 1).
fn juntar(listas: Vec<Vec<Achado>>, k: f64) -> Vec<Achado> {
    let mut unicos: Vec<Achado> = Vec::new();
    let mut posicoes: Vec<Vec<usize>> = Vec::new();
    for lista in listas {
        let mut l = Vec::new();
        for a in lista {
            let igual = |u: &Achado| u.documento == a.documento && u.posicao == a.posicao;
            l.push(unicos.iter().position(igual).unwrap_or_else(|| {
                unicos.push(a);
                unicos.len() - 1
            }));
        }
        posicoes.push(l);
    }
    let mut pesos = vec![1.0; posicoes.len()];
    if let Some(p) = pesos.first_mut() {
        *p = PESO_ORIGINAL;
    }
    rrf_ponderado(&posicoes, &pesos, k)
        .into_iter()
        .map(|(i, nota)| Achado {
            nota,
            ..unicos[i].clone()
        })
        .collect()
}

fn consulta_fts(consulta: &str) -> String {
    let mut ps: Vec<String> = raizes(consulta);
    ps.sort();
    ps.dedup();
    ps.iter()
        .map(|p| format!("\"{p}\""))
        .collect::<Vec<_>>()
        .join(" OR ")
}

/// Liga o sqlite-vec em toda conexão aberta daqui para frente (uma vez por processo).
/// O único `unsafe` do crate: é assim que o sqlite-vec se registra no SQLite embutido.
#[allow(
    unsafe_code,
    reason = "registrar a extensão sqlite-vec exige FFI; único ponto assim no crate"
)]
fn registrar_sqlite_vec() {
    static UMA: std::sync::Once = std::sync::Once::new();
    UMA.call_once(|| {
        // SAFETY: `sqlite3_vec_init` é o ponto de entrada de extensão do sqlite-vec,
        // com a assinatura que `sqlite3_auto_extension` espera.
        unsafe {
            #[allow(
                clippy::missing_transmute_annotations,
                reason = "transmute do ponteiro de init do sqlite-vec para a assinatura do SQLite"
            )]
            rusqlite::ffi::sqlite3_auto_extension(Some(std::mem::transmute(
                sqlite_vec::sqlite3_vec_init as *const (),
            )));
        }
    });
}

fn tabela_vetores(dim: usize) -> String {
    format!("vec_{dim}")
}

fn garantir_tabela_vetores(db: &Connection, dim: usize) -> Result<(), String> {
    db.execute_batch(&format!(
        "CREATE VIRTUAL TABLE IF NOT EXISTS {} USING vec0(
            colecao text partition key, embedding float[{dim}] distance_metric=cosine)",
        tabela_vetores(dim)
    ))
    .map_err(erro)
}

fn tabelas_vetores(db: &Connection) -> Result<Vec<String>, String> {
    let mut st = db
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name GLOB 'vec_[0-9]*' AND name NOT GLOB 'vec_*_*'")
        .map_err(erro)?;
    let v = st
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(erro)?
        .filter_map(Result::ok)
        .collect();
    Ok(v)
}

/// Grava um pedaço nas três tabelas (pedaços, FTS5 e vetores).
#[allow(
    clippy::too_many_arguments,
    reason = "a inserção espelha as colunas das três tabelas"
)]
fn inserir_pedaco(
    tx: &Transaction<'_>,
    doc: i64,
    colecao: &str,
    nome: &str,
    p: &Pedaco,
    hash: &str,
    v: &[f32],
) -> Result<(), String> {
    tx.execute(
        "INSERT INTO pedacos (documento, colecao, posicao, secao, texto, vetor, pagina, sha, contexto, modalidade) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![doc, colecao, p.posicao as i64, p.secao, p.texto, para_bytes(v), p.pagina.map(|x| x as i64), hash, p.contexto, p.modalidade.nome()],
    )
    .map_err(erro)?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO pedacos_fts (rowid, termos, colecao) VALUES (?1, ?2, ?3)",
        params![id, termos(nome, p), colecao],
    )
    .map_err(erro)?;
    if !v.is_empty() {
        garantir_tabela_vetores(tx, v.len())?;
        tx.execute(
            &format!(
                "INSERT INTO {} (rowid, colecao, embedding) VALUES (?1, ?2, ?3)",
                tabela_vetores(v.len())
            ),
            params![id, colecao, para_bytes(v)],
        )
        .map_err(erro)?;
    }
    Ok(())
}

/// Apaga os pedaços escolhidos por `onde` (SQL sobre `pedacos`) das três tabelas.
fn apagar_pedacos(
    tx: &Connection,
    onde: &str,
    args: &[&dyn rusqlite::ToSql],
) -> Result<(), String> {
    let ids: Vec<i64> = {
        let mut st = tx
            .prepare(&format!("SELECT id FROM pedacos WHERE {onde}"))
            .map_err(erro)?;
        let v = st
            .query_map(args, |r| r.get(0))
            .map_err(erro)?
            .filter_map(Result::ok)
            .collect();
        v
    };
    let vets = tabelas_vetores(tx)?;
    for id in &ids {
        tx.execute("DELETE FROM pedacos_fts WHERE rowid = ?1", [id])
            .map_err(erro)?;
        for t in &vets {
            tx.execute(&format!("DELETE FROM {t} WHERE rowid = ?1"), [id])
                .map_err(erro)?;
        }
    }
    tx.execute(&format!("DELETE FROM pedacos WHERE {onde}"), args)
        .map_err(erro)?;
    Ok(())
}

fn colunas(db: &Connection, tabela: &str) -> Result<Vec<String>, String> {
    let mut st = db
        .prepare(&format!("PRAGMA table_info({tabela})"))
        .map_err(erro)?;
    let v = st
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(erro)?
        .filter_map(Result::ok)
        .collect();
    Ok(v)
}

/// Esquema novo e migração de índices da versão 1 (F10): colunas novas, e FTS5 e
/// vetores preenchidos a partir do que já estava em `pedacos`.
fn migrar(db: &mut Connection) -> Result<(), String> {
    db.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;
         CREATE TABLE IF NOT EXISTS meta (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS colecoes (nome TEXT PRIMARY KEY, modelo TEXT NOT NULL, criada_em TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS documentos (
            id INTEGER PRIMARY KEY, colecao TEXT NOT NULL, nome TEXT NOT NULL, origem TEXT NOT NULL,
            sha TEXT NOT NULL, criado_em TEXT NOT NULL, com_titulo INTEGER NOT NULL DEFAULT 1,
            corte TEXT NOT NULL DEFAULT 'caracteres:800/120', texto BLOB,
            UNIQUE(colecao, nome));
         CREATE TABLE IF NOT EXISTS pedacos (
            id INTEGER PRIMARY KEY, documento INTEGER NOT NULL, colecao TEXT NOT NULL,
            posicao INTEGER NOT NULL, secao TEXT NOT NULL, texto TEXT NOT NULL, vetor BLOB NOT NULL,
            pagina INTEGER, sha TEXT NOT NULL DEFAULT '',
            contexto TEXT NOT NULL DEFAULT '',
            modalidade TEXT NOT NULL DEFAULT 'texto');
         CREATE INDEX IF NOT EXISTS pedacos_colecao ON pedacos(colecao);
         CREATE INDEX IF NOT EXISTS pedacos_documento ON pedacos(documento);
         CREATE VIRTUAL TABLE IF NOT EXISTS pedacos_fts USING fts5(
            termos, colecao UNINDEXED, tokenize = 'unicode61 remove_diacritics 2');",
    )
    .map_err(erro)?;
    let c = colunas(db, "documentos")?;
    if !c.iter().any(|x| x == "com_titulo") {
        db.execute_batch("ALTER TABLE documentos ADD COLUMN com_titulo INTEGER NOT NULL DEFAULT 1")
            .map_err(erro)?;
    }
    // F74.12: tudo o que veio antes foi cortado com a receita padrão, sem guardar o original.
    if !c.iter().any(|x| x == "corte") {
        db.execute_batch(
            "ALTER TABLE documentos ADD COLUMN corte TEXT NOT NULL DEFAULT 'caracteres:800/120';
             ALTER TABLE documentos ADD COLUMN texto BLOB;",
        )
        .map_err(erro)?;
    }
    let c = colunas(db, "pedacos")?;
    if !c.iter().any(|x| x == "contexto") {
        db.execute_batch("ALTER TABLE pedacos ADD COLUMN contexto TEXT NOT NULL DEFAULT ''")
            .map_err(erro)?;
    }
    if !c.iter().any(|x| x == "modalidade") {
        db.execute_batch("ALTER TABLE pedacos ADD COLUMN modalidade TEXT NOT NULL DEFAULT 'texto'")
            .map_err(erro)?;
    }
    if !c.iter().any(|x| x == "pagina") {
        db.execute_batch("ALTER TABLE pedacos ADD COLUMN pagina INTEGER")
            .map_err(erro)?;
    }
    if !c.iter().any(|x| x == "sha") {
        db.execute_batch("ALTER TABLE pedacos ADD COLUMN sha TEXT NOT NULL DEFAULT ''")
            .map_err(erro)?;
    }
    let versao: i64 = db
        .query_row("SELECT valor FROM meta WHERE chave = 'versao'", [], |r| {
            r.get::<_, String>(0)
        })
        .optional()
        .map_err(erro)?
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    if versao < VERSAO {
        let tx = db.transaction().map_err(erro)?;
        tx.execute("DELETE FROM pedacos_fts", []).map_err(erro)?;
        for t in tabelas_vetores(&tx)? {
            tx.execute(&format!("DELETE FROM {t}"), []).map_err(erro)?;
        }
        type Linha = (i64, String, String, Pedaco, Vec<u8>, i64);
        let linhas: Vec<Linha> = {
            let mut st = tx
                .prepare(
                    "SELECT p.id, p.colecao, d.nome, p.secao, p.texto, p.vetor, d.com_titulo, p.contexto
                     FROM pedacos p JOIN documentos d ON d.id = p.documento",
                )
                .map_err(erro)?;
            let v = st
                .query_map([], |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        Pedaco {
                            secao: r.get(3)?,
                            texto: r.get(4)?,
                            contexto: r.get(7)?,
                            ..Default::default()
                        },
                        r.get(5)?,
                        r.get(6)?,
                    ))
                })
                .map_err(erro)?
                .filter_map(Result::ok)
                .collect();
            v
        };
        for (id, col, nome, p, vetor, com_titulo) in linhas {
            tx.execute(
                "INSERT INTO pedacos_fts (rowid, termos, colecao) VALUES (?1, ?2, ?3)",
                params![id, termos(&nome, &p), col],
            )
            .map_err(erro)?;
            tx.execute(
                "UPDATE pedacos SET sha = ?1 WHERE id = ?2",
                params![sha(&entrada_de(&nome, &p, com_titulo != 0)), id],
            )
            .map_err(erro)?;
            let v = de_bytes(&vetor);
            if !v.is_empty() {
                garantir_tabela_vetores(&tx, v.len())?;
                tx.execute(
                    &format!(
                        "INSERT INTO {} (rowid, colecao, embedding) VALUES (?1, ?2, ?3)",
                        tabela_vetores(v.len())
                    ),
                    params![id, col, vetor],
                )
                .map_err(erro)?;
            }
        }
        tx.execute(
            "INSERT INTO meta (chave, valor) VALUES ('versao', ?1)
             ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor",
            [VERSAO.to_string()],
        )
        .map_err(erro)?;
        tx.commit().map_err(erro)?;
    }
    Ok(())
}

impl Indice {
    fn com(mut db: Connection, emb: Arc<dyn Embeddings>) -> Result<Self, String> {
        migrar(&mut db)?;
        Ok(Indice {
            db: Mutex::new(db),
            emb,
            receita: Corte::padrao().into(),
            reordenador: None,
            avisadas: Mutex::default(),
        })
    }

    /// Quem dá nota às frases quando o contexto é enxugado: o reordenador, se há um ligado, ou
    /// os vetores do índice.
    pub fn juiz(&self) -> crate::enxugar::Juiz<'_> {
        match &self.reordenador {
            Some(r) => crate::enxugar::Juiz::Reordenador(r.as_ref()),
            None => crate::enxugar::Juiz::Vetores(self.emb.as_ref()),
        }
    }

    /// Liga um reordenador (cross-encoder) para os primeiros candidatos de cada busca.
    pub fn com_reordenador(mut self, r: Arc<dyn Reordenar>) -> Self {
        self.reordenador = Some(r);
        self
    }

    /// Troca o tamanho e a sobreposição dos pedaços (em caracteres) dos próximos
    /// documentos indexados.
    pub fn com_pedacos(mut self, tamanho: usize, sobreposicao: usize) -> Self {
        self.receita.corte.tamanho = tamanho;
        self.receita.corte.sobreposicao = sobreposicao;
        self
    }

    /// Troca a receita do corte dos próximos documentos (F74). Os que já estão no índice só
    /// mudam com [`Indice::reindexar_corte`].
    pub fn com_receita(mut self, receita: Receita) -> Self {
        self.receita = receita;
        self
    }

    pub fn receita(&self) -> &Receita {
        &self.receita
    }

    /// A receita em texto, como fica guardada com cada documento.
    pub fn corte(&self) -> String {
        self.receita.versao()
    }

    pub fn abrir(caminho: &Path, emb: Arc<dyn Embeddings>) -> Result<Self, String> {
        registrar_sqlite_vec();
        if let Some(d) = caminho.parent() {
            std::fs::create_dir_all(d).map_err(erro)?;
        }
        Self::com(Connection::open(caminho).map_err(erro)?, emb)
    }

    pub fn em_memoria(emb: Arc<dyn Embeddings>) -> Result<Self, String> {
        registrar_sqlite_vec();
        Self::com(Connection::open_in_memory().map_err(erro)?, emb)
    }

    pub fn modelo(&self) -> String {
        self.emb.nome()
    }

    /// O limiar de similaridade do modelo em uso (veja [`Embeddings::limiar`]).
    pub fn limiar(&self) -> f32 {
        self.emb.limiar()
    }

    fn db(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn modelo_da_colecao(&self, colecao: &str) -> Result<Option<String>, String> {
        self.db()
            .query_row(
                "SELECT modelo FROM colecoes WHERE nome = ?1",
                [colecao],
                |r| r.get(0),
            )
            .optional()
            .map_err(erro)
    }

    /// Registra a coleção, ou a refaz com o modelo atual se ela foi indexada com outro.
    async fn preparar_colecao(&self, colecao: &str) -> Result<(), String> {
        nome_ok(colecao)?;
        self.avisar_corte_antigo(colecao)?;
        match self.modelo_da_colecao(colecao)? {
            Some(m) if m == self.emb.nome() => Ok(()),
            Some(m) => {
                tracing::info!(colecao, de = %m, para = %self.emb.nome(), "modelo mudou; refazendo os vetores da coleção");
                self.reindexar(colecao).await.map(|_| ())
            }
            None => {
                self.db()
                    .execute(
                        "INSERT INTO colecoes (nome, modelo, criada_em) VALUES (?1, ?2, ?3)",
                        params![colecao, self.emb.nome(), crate::agora()],
                    )
                    .map_err(erro)?;
                Ok(())
            }
        }
    }

    /// Avisa no log, uma vez por coleção, que há documentos cortados com outra receita. Eles
    /// continuam na busca; refazer custa vetores, então quem decide é a pessoa.
    fn avisar_corte_antigo(&self, colecao: &str) -> Result<(), String> {
        let mut avisadas = self.avisadas.lock().unwrap_or_else(|e| e.into_inner());
        if !avisadas.insert(colecao.to_string()) {
            return Ok(());
        }
        let n: i64 = self
            .db()
            .query_row(
                "SELECT COUNT(*) FROM documentos WHERE colecao = ?1 AND corte != ?2",
                params![colecao, self.corte()],
                |r| r.get(0),
            )
            .map_err(erro)?;
        if n > 0 {
            tracing::warn!(
                colecao,
                documentos = n,
                "cortados com a receita antiga; rode `zylos-cli rag reindexar` para refazer"
            );
        }
        Ok(())
    }

    /// Indexa (ou atualiza) o documento `nome` da coleção. Texto igual ao já indexado
    /// não gasta embeddings; num texto alterado, só os pedaços novos passam pelo modelo.
    pub async fn adicionar(
        &self,
        colecao: &str,
        nome: &str,
        origem: &str,
        texto: &str,
    ) -> Result<DocumentoInfo, String> {
        self.adicionar_com(colecao, nome, origem, texto, true, None)
            .await
    }

    /// Como [`Indice::adicionar`], mas o vetor sai só do texto, sem o nome do documento na
    /// frente. Para quando o nome é um id sem significado (a memória usa o id do nó): um id
    /// aleatório no vetor é ruído e muda o resultado da busca de uma vez para outra.
    pub async fn adicionar_sem_titulo(
        &self,
        colecao: &str,
        nome: &str,
        origem: &str,
        texto: &str,
    ) -> Result<DocumentoInfo, String> {
        self.adicionar_com(colecao, nome, origem, texto, false, None)
            .await
    }

    /// `criado_em`: a data a manter quando o documento só está sendo cortado de novo.
    async fn adicionar_com(
        &self,
        colecao: &str,
        nome: &str,
        origem: &str,
        texto: &str,
        com_titulo: bool,
        criado_em: Option<String>,
    ) -> Result<DocumentoInfo, String> {
        nome_ok(nome)?;
        self.preparar_colecao(colecao).await?;
        let sha_doc = sha(&format!("{}{texto}", if com_titulo { "t" } else { "s" }));
        let corte = self.corte();
        let existente: Option<(i64, String, String, String, String, bool)> = self
            .db()
            .query_row(
                "SELECT id, sha, origem, criado_em, corte, texto IS NOT NULL FROM documentos WHERE colecao = ?1 AND nome = ?2",
                params![colecao, nome],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .optional()
            .map_err(erro)?;
        // Vetores dos pedaços antigos, por hash do texto que foi para o modelo.
        let mut antigos: HashMap<String, Vec<f32>> = HashMap::new();
        if let Some((id, s, o, c, receita, tem_texto)) = &existente {
            if *s == sha_doc && *receita == corte {
                if !tem_texto {
                    self.db()
                        .execute(
                            "UPDATE documentos SET texto = ?1 WHERE id = ?2",
                            params![comprimir(texto)?, id],
                        )
                        .map_err(erro)?;
                }
                let n = self.contar_pedacos(colecao, nome)?;
                return Ok(DocumentoInfo {
                    nome: nome.into(),
                    origem: o.clone(),
                    pedacos: n,
                    criado_em: c.clone(),
                    novo: false,
                    calculados: 0,
                });
            }
            let db = self.db();
            let mut st = db
                .prepare("SELECT sha, vetor FROM pedacos WHERE documento = ?1 AND sha != ''")
                .map_err(erro)?;
            for r in st
                .query_map([id], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
                })
                .map_err(erro)?
                .flatten()
            {
                antigos.insert(r.0, de_bytes(&r.1));
            }
        }
        let ps = self.receita.cortar(nome, texto, &*self.emb).await?;
        let entradas: Vec<String> = ps.iter().map(|p| entrada_de(nome, p, com_titulo)).collect();
        let tardios = self.tardios(nome, &ps, com_titulo).await?;
        // O vetor tardio depende dos vizinhos: o hash do pedaço sozinho não serve para reusar.
        let hashes: Vec<String> = if tardios.is_some() {
            vec![String::new(); entradas.len()]
        } else {
            entradas.iter().map(|e| sha(e)).collect()
        };
        let faltam: Vec<usize> = (0..ps.len())
            .filter(|&i| !antigos.contains_key(&hashes[i]))
            .collect();
        let calculados = if let Some(t) = tardios {
            t
        } else if faltam.is_empty() {
            vec![]
        } else {
            let ts: Vec<String> = faltam.iter().map(|&i| entradas[i].clone()).collect();
            self.emb.vetores(&ts).await?
        };
        if calculados.len() != faltam.len() {
            return Err(format!(
                "embeddings: pedi {} vetores e vieram {}",
                faltam.len(),
                calculados.len()
            ));
        }
        let mut novos: HashMap<usize, Vec<f32>> = faltam.iter().copied().zip(calculados).collect();
        let agora = criado_em.unwrap_or_else(crate::agora);
        let original = comprimir(texto)?;
        let mut db = self.db();
        let tx = db.transaction().map_err(erro)?;
        apagar_pedacos(
            &tx,
            "documento IN (SELECT id FROM documentos WHERE colecao = ?1 AND nome = ?2)",
            &[&colecao, &nome],
        )?;
        tx.execute(
            "DELETE FROM documentos WHERE colecao = ?1 AND nome = ?2",
            params![colecao, nome],
        )
        .map_err(erro)?;
        tx.execute(
            "INSERT INTO documentos (colecao, nome, origem, sha, criado_em, com_titulo, corte, texto) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![colecao, nome, origem, sha_doc, agora, com_titulo as i64, corte, original],
        )
        .map_err(erro)?;
        let doc = tx.last_insert_rowid();
        for (i, p) in ps.iter().enumerate() {
            let v = novos
                .remove(&i)
                .or_else(|| antigos.get(&hashes[i]).cloned())
                .unwrap_or_default();
            inserir_pedaco(&tx, doc, colecao, nome, p, &hashes[i], &v)?;
        }
        tx.commit().map_err(erro)?;
        Ok(DocumentoInfo {
            nome: nome.into(),
            origem: origem.into(),
            pedacos: ps.len(),
            criado_em: agora,
            novo: true,
            calculados: faltam.len(),
        })
    }

    /// O vetor de cada pedaço lido junto com os vizinhos da mesma seção (F74.8). `None` quando a
    /// receita não pede ou o modelo não sabe.
    async fn tardios(
        &self,
        nome: &str,
        ps: &[Pedaco],
        com_titulo: bool,
    ) -> Result<Option<Vec<Vec<f32>>>, String> {
        if !self.receita.corte.tardio || ps.is_empty() {
            return Ok(None);
        }
        let secoes: Vec<SecaoTardia> = ps
            .chunk_by(|a, b| a.secao == b.secao && a.pagina == b.pagina)
            .map(|c| SecaoTardia {
                prefixo: match (com_titulo, c[0].secao.as_str()) {
                    (false, _) => String::new(),
                    (true, "") => nome.to_string(),
                    (true, s) => format!("{nome} — {s}"),
                },
                partes: c.iter().map(|p| p.texto.clone()).collect(),
            })
            .collect();
        let vs = self.emb.vetores_tardios(&secoes).await?;
        let vs: Option<Vec<Vec<f32>>> = vs.map(|v| v.into_iter().flatten().collect());
        match vs {
            Some(v) if v.len() != ps.len() => Err(format!(
                "embeddings: pedi {} vetores e vieram {}",
                ps.len(),
                v.len()
            )),
            v => Ok(v),
        }
    }

    /// Corta de novo, com a receita atual, os documentos da coleção feitos com outra (F74.12).
    pub async fn reindexar_corte(&self, colecao: &str) -> Result<Reindexacao, String> {
        let antigos: Vec<(i64, String, bool)> = {
            let db = self.db();
            let mut st = db
                .prepare(
                    "SELECT id, nome, texto IS NOT NULL FROM documentos
                     WHERE colecao = ?1 AND corte != ?2 ORDER BY nome",
                )
                .map_err(erro)?;
            let v = st
                .query_map(params![colecao, self.corte()], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })
                .map_err(erro)?
                .collect::<Result<_, _>>()
                .map_err(erro)?;
            v
        };
        let total: i64 = self
            .db()
            .query_row(
                "SELECT COUNT(*) FROM documentos WHERE colecao = ?1",
                [colecao],
                |r| r.get(0),
            )
            .map_err(erro)?;
        let mut out = Reindexacao {
            refeitos: 0,
            em_dia: (total as usize).saturating_sub(antigos.len()),
            sem_texto: vec![],
        };
        for (id, nome, tem_texto) in antigos {
            if !tem_texto {
                out.sem_texto.push(nome);
                continue;
            }
            let doc: Option<(String, Vec<u8>, i64, String)> = self
                .db()
                .query_row(
                    "SELECT origem, texto, com_titulo, criado_em FROM documentos WHERE id = ?1",
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()
                .map_err(erro)?;
            // Apagado ou mandado de novo enquanto os outros eram refeitos.
            let Some((origem, texto, com_titulo, criado_em)) = doc else {
                continue;
            };
            self.adicionar_com(
                colecao,
                &nome,
                &origem,
                &descomprimir(&texto)?,
                com_titulo != 0,
                Some(criado_em),
            )
            .await?;
            out.refeitos += 1;
        }
        Ok(out)
    }

    /// Os pedaços guardados de um documento, na ordem.
    pub fn pedacos_de(&self, colecao: &str, nome: &str) -> Result<Vec<Pedaco>, String> {
        let db = self.db();
        let mut st = db
            .prepare(
                "SELECT p.posicao, p.secao, p.texto, p.pagina, p.contexto, p.modalidade
                 FROM pedacos p JOIN documentos d ON d.id = p.documento
                 WHERE d.colecao = ?1 AND d.nome = ?2 ORDER BY p.posicao",
            )
            .map_err(erro)?;
        let v = st
            .query_map([colecao, nome], |r| {
                Ok(Pedaco {
                    posicao: r.get::<_, i64>(0)? as usize,
                    secao: r.get(1)?,
                    texto: r.get(2)?,
                    pagina: r.get::<_, Option<i64>>(3)?.map(|x| x as usize),
                    contexto: r.get(4)?,
                    modalidade: Modalidade::de(&r.get::<_, String>(5)?),
                })
            })
            .map_err(erro)?
            .collect::<Result<_, _>>()
            .map_err(erro)?;
        Ok(v)
    }

    fn contar_pedacos(&self, colecao: &str, nome: &str) -> Result<usize, String> {
        self.db()
            .query_row(
                "SELECT COUNT(*) FROM pedacos p JOIN documentos d ON d.id = p.documento WHERE d.colecao = ?1 AND d.nome = ?2",
                params![colecao, nome],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n as usize)
            .map_err(erro)
    }

    pub fn remover(&self, colecao: &str, nome: &str) -> Result<bool, String> {
        let mut db = self.db();
        let tx = db.transaction().map_err(erro)?;
        apagar_pedacos(
            &tx,
            "documento IN (SELECT id FROM documentos WHERE colecao = ?1 AND nome = ?2)",
            &[&colecao, &nome],
        )?;
        let n = tx
            .execute(
                "DELETE FROM documentos WHERE colecao = ?1 AND nome = ?2",
                params![colecao, nome],
            )
            .map_err(erro)?;
        tx.commit().map_err(erro)?;
        Ok(n > 0)
    }

    /// Reescreve o arquivo sem o que já foi apagado. Nas tabelas de busca, a palavra e o nome da
    /// coleção apagados só somem quando elas são refeitas.
    pub fn enxugar(&self) -> Result<(), String> {
        let mut db = self.db();
        for t in tabelas_vetores(&db)? {
            db.execute_batch(&format!("DROP TABLE {t}")).map_err(erro)?;
        }
        // Numa versão anterior, a migração refaz as duas tabelas a partir dos pedaços.
        db.execute("UPDATE meta SET valor = '1' WHERE chave = 'versao'", [])
            .map_err(erro)?;
        migrar(&mut db)?;
        db.execute_batch("INSERT INTO pedacos_fts(pedacos_fts) VALUES ('optimize'); VACUUM")
            .map_err(erro)?;
        db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(erro)
    }

    pub fn apagar_colecao(&self, colecao: &str) -> Result<bool, String> {
        let mut db = self.db();
        let tx = db.transaction().map_err(erro)?;
        apagar_pedacos(&tx, "colecao = ?1", &[&colecao])?;
        tx.execute("DELETE FROM documentos WHERE colecao = ?1", [colecao])
            .map_err(erro)?;
        let n = tx
            .execute("DELETE FROM colecoes WHERE nome = ?1", [colecao])
            .map_err(erro)?;
        tx.commit().map_err(erro)?;
        Ok(n > 0)
    }

    pub fn colecoes(&self) -> Result<Vec<Colecao>, String> {
        let corte = self.corte();
        let db = self.db();
        let mut st = db
            .prepare(
                "SELECT c.nome, c.modelo,
                    (SELECT COUNT(*) FROM documentos d WHERE d.colecao = c.nome),
                    (SELECT COUNT(*) FROM pedacos p WHERE p.colecao = c.nome),
                    (SELECT COUNT(*) FROM documentos d WHERE d.colecao = c.nome AND d.corte != ?1),
                    (SELECT COUNT(*) FROM documentos d WHERE d.colecao = c.nome AND d.corte != ?1 AND d.texto IS NULL)
                 FROM colecoes c ORDER BY c.nome",
            )
            .map_err(erro)?;
        let v = st
            .query_map([&corte], |r| {
                Ok(Colecao {
                    nome: r.get(0)?,
                    modelo: r.get(1)?,
                    documentos: r.get::<_, i64>(2)? as usize,
                    pedacos: r.get::<_, i64>(3)? as usize,
                    corte: corte.clone(),
                    desatualizados: r.get::<_, i64>(4)? as usize,
                    sem_texto: r.get::<_, i64>(5)? as usize,
                })
            })
            .map_err(erro)?
            .filter_map(Result::ok)
            .collect();
        Ok(v)
    }

    pub fn documentos(&self, colecao: &str) -> Result<Vec<DocumentoInfo>, String> {
        let db = self.db();
        let mut st = db
            .prepare(
                "SELECT d.nome, d.origem, d.criado_em, (SELECT COUNT(*) FROM pedacos p WHERE p.documento = d.id)
                 FROM documentos d WHERE d.colecao = ?1 ORDER BY d.nome",
            )
            .map_err(erro)?;
        let v = st
            .query_map([colecao], |r| {
                Ok(DocumentoInfo {
                    nome: r.get(0)?,
                    origem: r.get(1)?,
                    criado_em: r.get(2)?,
                    pedacos: r.get::<_, i64>(3)? as usize,
                    novo: false,
                    calculados: 0,
                })
            })
            .map_err(erro)?
            .filter_map(Result::ok)
            .collect();
        Ok(v)
    }

    /// Recalcula os vetores da coleção com o modelo atual.
    pub async fn reindexar(&self, colecao: &str) -> Result<usize, String> {
        type Linha = (i64, String, bool, Pedaco);
        let itens: Vec<Linha> = {
            let db = self.db();
            let mut st = db
                .prepare(
                    "SELECT p.id, d.nome, p.secao, p.texto, d.com_titulo, p.contexto, p.pagina
                     FROM pedacos p JOIN documentos d ON d.id = p.documento WHERE p.colecao = ?1
                     ORDER BY d.id, p.posicao",
                )
                .map_err(erro)?;
            let v = st
                .query_map([colecao], |r| {
                    let p = Pedaco {
                        secao: r.get(2)?,
                        texto: r.get(3)?,
                        pagina: r.get::<_, Option<i64>>(6)?.map(|x| x as usize),
                        contexto: r.get(5)?,
                        ..Default::default()
                    };
                    Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(4)? != 0, p))
                })
                .map_err(erro)?
                .filter_map(Result::ok)
                .collect();
            v
        };
        let mut tardios: Option<Vec<Vec<f32>>> = None;
        for doc in itens.chunk_by(|a, b| a.1 == b.1) {
            let ps: Vec<Pedaco> = doc.iter().map(|x| x.3.clone()).collect();
            match self.tardios(&doc[0].1, &ps, doc[0].2).await? {
                Some(v) => tardios.get_or_insert_default().extend(v),
                None => {
                    tardios = None;
                    break;
                }
            }
        }
        let com_hash = tardios.is_none();
        let textos: Vec<String> = itens
            .iter()
            .map(|(_, nome, com_titulo, p)| entrada_de(nome, p, *com_titulo))
            .collect();
        let vetores = match tardios {
            Some(v) => v,
            None if textos.is_empty() => vec![],
            None => self.emb.vetores(&textos).await?,
        };
        let mut db = self.db();
        let tx = db.transaction().map_err(erro)?;
        for t in tabelas_vetores(&tx)? {
            tx.execute(&format!("DELETE FROM {t} WHERE colecao = ?1"), [colecao])
                .map_err(erro)?;
        }
        for (((id, ..), ent), v) in itens.iter().zip(&textos).zip(&vetores) {
            let hash = if com_hash { sha(ent) } else { String::new() };
            tx.execute(
                "UPDATE pedacos SET vetor = ?1, sha = ?2 WHERE id = ?3",
                params![para_bytes(v), hash, id],
            )
            .map_err(erro)?;
            if !v.is_empty() {
                garantir_tabela_vetores(&tx, v.len())?;
                tx.execute(
                    &format!(
                        "INSERT INTO {} (rowid, colecao, embedding) VALUES (?1, ?2, ?3)",
                        tabela_vetores(v.len())
                    ),
                    params![id, colecao, para_bytes(v)],
                )
                .map_err(erro)?;
            }
        }
        tx.execute(
            "INSERT INTO colecoes (nome, modelo, criada_em) VALUES (?1, ?2, ?3)
             ON CONFLICT(nome) DO UPDATE SET modelo = excluded.modelo",
            params![colecao, self.emb.nome(), crate::agora()],
        )
        .map_err(erro)?;
        tx.commit().map_err(erro)?;
        Ok(itens.len())
    }

    /// Busca híbrida: BM25 (FTS5) nas palavras e cosseno (sqlite-vec) nos vetores,
    /// fundidos por RRF.
    pub async fn buscar(
        &self,
        colecao: &str,
        consulta: &str,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        self.buscar_com_minimo(colecao, consulta, limite, 0.0).await
    }

    /// Como [`Indice::buscar`], mas a lista por significado só leva pedaços com
    /// similaridade de pelo menos `minimo` (de 0 a 1).
    pub async fn buscar_com_minimo(
        &self,
        colecao: &str,
        consulta: &str,
        limite: usize,
        minimo: f32,
    ) -> Result<Vec<Achado>, String> {
        self.buscar_com(
            colecao,
            consulta,
            limite,
            &OpcoesBusca {
                minimo,
                ..Default::default()
            },
        )
        .await
    }

    /// Como [`Indice::buscar`], mas nem a pergunta sai desta máquina: com vetores feitos por um
    /// serviço de fora, acha só pelas palavras (F89.6).
    pub async fn buscar_nesta_maquina(
        &self,
        colecao: &str,
        consulta: &str,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        if self.emb.de_fora() {
            return self.fundir(colecao, consulta, &[], limite, &OpcoesBusca::default());
        }
        self.buscar(colecao, consulta, limite).await
    }

    /// A busca híbrida com todos os ajustes.
    pub async fn buscar_com(
        &self,
        colecao: &str,
        consulta: &str,
        limite: usize,
        op: &OpcoesBusca,
    ) -> Result<Vec<Achado>, String> {
        self.buscar_com_variantes(colecao, consulta, &[], limite, op)
            .await
    }

    /// A busca híbrida somada às listas de cada variante da pergunta. O reordenador compara
    /// sempre com a pergunta original.
    pub async fn buscar_com_variantes(
        &self,
        colecao: &str,
        consulta: &str,
        variantes: &[Variante],
        limite: usize,
        op: &OpcoesBusca,
    ) -> Result<Vec<Achado>, String> {
        let limite = limite.clamp(1, 50);
        if self.modelo_da_colecao(colecao)?.is_none() {
            return Ok(vec![]);
        }
        self.preparar_colecao(colecao).await?;
        let q_vet = if consulta.trim().is_empty() {
            vec![]
        } else {
            self.emb
                .vetores_consulta(&[consulta.to_string()])
                .await?
                .pop()
                .unwrap_or_default()
        };
        let reordenar = self.reordenador.clone().filter(|_| op.reordenar);
        let quantos = if reordenar.is_some() {
            limite.max(REORDENAR)
        } else {
            limite
        };
        let mut out = self.fundir(colecao, consulta, &q_vet, quantos, op)?;
        if !variantes.is_empty() {
            let mut listas = vec![out];
            for v in variantes {
                let (palavras, vetor) = match v {
                    Variante::Palavras(t) => (t.as_str(), vec![]),
                    Variante::Sentido(t) => (
                        "",
                        self.emb.vetores_consulta(std::slice::from_ref(t)).await?,
                    ),
                    Variante::Imaginada(t) => {
                        ("", self.emb.vetores(std::slice::from_ref(t)).await?)
                    }
                };
                let vetor = vetor.into_iter().next().unwrap_or_default();
                listas.push(self.fundir(colecao, palavras, &vetor, quantos, op)?);
            }
            out = juntar(listas, op.k);
            out.truncate(quantos);
        }
        if let Some(r) = reordenar {
            let n = out.len().min(REORDENAR);
            let textos: Vec<String> = out[..n].iter().map(Achado::texto_para_reordenar).collect();
            let notas = r.notas(consulta, &textos).await?;
            for (a, nt) in out.iter_mut().zip(&notas) {
                a.nota_reordenador = Some(*nt);
            }
            let mut por_nota: Vec<usize> = (0..n).collect();
            por_nota.sort_by(|x, y| notas[*y].total_cmp(&notas[*x]));
            let mut placar = vec![0.0f64; n];
            for (pos, &i) in por_nota.iter().enumerate() {
                placar[i] =
                    1.0 / (K_REORDENAR + pos as f64) + PESO_FUSAO / (K_REORDENAR + i as f64);
            }
            let mut ordem: Vec<usize> = (0..n).collect();
            ordem.sort_by(|x, y| placar[*y].total_cmp(&placar[*x]));
            let reordenados: Vec<Achado> = ordem.iter().map(|&i| out[i].clone()).collect();
            out.splice(..n, reordenados);
        }
        out.truncate(limite);
        Ok(out)
    }

    /// As duas listas (palavras e vetor) fundidas por RRF, até `limite` achados.
    fn fundir(
        &self,
        colecao: &str,
        consulta: &str,
        q_vet: &[f32],
        limite: usize,
        op: &OpcoesBusca,
    ) -> Result<Vec<Achado>, String> {
        let minimo = op.minimo;
        let db = self.db();
        let fts = consulta_fts(consulta);
        let por_texto: Vec<i64> = if fts.is_empty() {
            vec![]
        } else {
            let mut st = db
                .prepare(
                    "SELECT rowid FROM pedacos_fts WHERE pedacos_fts MATCH ?1 AND colecao = ?2
                     ORDER BY bm25(pedacos_fts), rowid LIMIT ?3",
                )
                .map_err(erro)?;
            let v = st
                .query_map(params![fts, colecao, CANDIDATOS as i64], |r| r.get(0))
                .map_err(erro)?
                .filter_map(Result::ok)
                .collect();
            v
        };
        let por_vetor: Vec<(i64, f32)> = if q_vet.is_empty()
            || !tabelas_vetores(&db)?.contains(&tabela_vetores(q_vet.len()))
        {
            vec![]
        } else {
            let mut st = db
                .prepare(&format!(
                    "SELECT rowid, distance FROM {} WHERE embedding MATCH ?1 AND k = ?2 AND colecao = ?3
                     ORDER BY distance",
                    tabela_vetores(q_vet.len())
                ))
                .map_err(erro)?;
            let mut v: Vec<(i64, f32)> = st
                .query_map(
                    params![para_bytes(q_vet), CANDIDATOS as i64, colecao],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?)),
                )
                .map_err(erro)?
                .filter_map(Result::ok)
                .map(|(id, d)| (id, 1.0 - d as f32))
                .filter(|x| x.1 >= minimo)
                .collect();
            // Empate decidido pelo id: a mesma busca dá sempre a mesma ordem.
            v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            v
        };
        // A fusão trabalha com posições numa lista só de ids.
        let mut ids: Vec<i64> = Vec::new();
        let mut pos = |id: i64| -> usize {
            ids.iter().position(|x| *x == id).unwrap_or_else(|| {
                ids.push(id);
                ids.len() - 1
            })
        };
        let lista_texto: Vec<usize> = por_texto.iter().map(|&id| pos(id)).collect();
        let lista_vetor: Vec<usize> = por_vetor.iter().map(|x| pos(x.0)).collect();
        let fundidos = rrf_ponderado(
            &[lista_texto.clone(), lista_vetor.clone()],
            &[op.peso_palavras, op.peso_significado],
            op.k,
        );
        let mut st = db
            .prepare(
                "SELECT d.nome, d.origem, p.secao, p.posicao, p.pagina, p.texto, p.modalidade
                 FROM pedacos p JOIN documentos d ON d.id = p.documento WHERE p.id = ?1",
            )
            .map_err(erro)?;
        let mut out = Vec::new();
        for (i, nota) in fundidos.into_iter().take(limite) {
            let id = ids[i];
            let Some(l) = st
                .query_row([id], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)? as usize,
                        r.get::<_, Option<i64>>(4)?.map(|x| x as usize),
                        r.get::<_, String>(5)?,
                        Modalidade::de(&r.get::<_, String>(6)?),
                    ))
                })
                .optional()
                .map_err(erro)?
            else {
                continue;
            };
            let pv = lista_vetor.iter().position(|x| *x == i);
            out.push(Achado {
                documento: l.0,
                origem: l.1,
                secao: l.2,
                posicao: l.3,
                pagina: l.4,
                modalidade: l.6,
                texto: l.5,
                nota,
                por_palavras: lista_texto.iter().position(|x| *x == i).map(|p| p + 1),
                por_significado: pv.map(|p| p + 1),
                similaridade: pv.map(|p| por_vetor[p].1),
                nota_reordenador: None,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Hash;

    fn novo(pasta: &Path, receita: &str) -> Indice {
        Indice::abrir(&pasta.join("i.db"), Arc::new(Hash::default()))
            .unwrap()
            .com_receita(Corte::ler(receita).unwrap().into())
    }

    fn texto() -> String {
        (0..120)
            .map(|i| format!("A cláusula {i} trata do prazo. "))
            .collect()
    }

    #[tokio::test]
    async fn trocar_a_receita_avisa_e_refaz() {
        let dir = tempfile::tempdir().unwrap();
        let i = novo(dir.path(), "caracteres:800/120");
        let antes = i.adicionar("c", "a.md", "o", &texto()).await.unwrap();
        i.adicionar_sem_titulo("c", "b", "o", "Nada de mais.")
            .await
            .unwrap();
        assert_eq!(i.colecoes().unwrap()[0].desatualizados, 0);
        drop(i);

        let i = novo(dir.path(), "tokens:64/10;vizinho=antes:20");
        let c = &i.colecoes().unwrap()[0];
        assert_eq!((c.desatualizados, c.sem_texto), (2, 0));
        assert!(c.corte.starts_with("tokens:64/10;vizinho=antes:20@"));
        // A busca continua com o corte antigo até alguém refazer.
        assert!(!i.buscar("c", "cláusula 77", 3).await.unwrap().is_empty());
        let r = i.reindexar_corte("c").await.unwrap();
        assert_eq!((r.refeitos, r.em_dia, r.sem_texto.len()), (2, 0, 0));
        let d = &i.documentos("c").unwrap()[0];
        assert!(d.pedacos > antes.pedacos);
        assert_eq!((&d.criado_em, d.origem.as_str()), (&antes.criado_em, "o"));
        let ps = i.pedacos_de("c", "a.md").unwrap();
        assert!(ps[0].contexto.is_empty() && !ps[1].contexto.is_empty());
        let r = i.reindexar_corte("c").await.unwrap();
        assert_eq!((r.refeitos, r.em_dia), (0, 2));
        assert!(!i.adicionar("c", "a.md", "o", &texto()).await.unwrap().novo);
        // Trocar o modelo de vetores não perde o contexto.
        i.reindexar("c").await.unwrap();
        assert_eq!(i.pedacos_de("c", "a.md").unwrap(), ps);
    }

    #[tokio::test]
    async fn documento_antigo_sem_original() {
        let dir = tempfile::tempdir().unwrap();
        let i = novo(dir.path(), "caracteres:800/120");
        i.adicionar("c", "a.md", "o", &texto()).await.unwrap();
        i.db()
            .execute("UPDATE documentos SET texto = NULL", [])
            .unwrap();
        drop(i);
        let i = novo(dir.path(), "tokens:64/10");
        assert_eq!(i.colecoes().unwrap()[0].sem_texto, 1);
        let r = i.reindexar_corte("c").await.unwrap();
        assert_eq!((r.refeitos, r.sem_texto), (0, vec!["a.md".to_string()]));
        assert!(!i.buscar("c", "cláusula 77", 3).await.unwrap().is_empty());
        drop(i);
        // Mandado de novo com a mesma receita, só guarda o original.
        let i = novo(dir.path(), "caracteres:800/120");
        assert!(!i.adicionar("c", "a.md", "o", &texto()).await.unwrap().novo);
        drop(i);
        let i = novo(dir.path(), "tokens:64/10");
        assert_eq!(i.reindexar_corte("c").await.unwrap().refeitos, 1);
    }

    /// Devolve, no vetor tardio, quantas partes a seção tem.
    struct Tardio;

    #[async_trait::async_trait]
    impl Embeddings for Tardio {
        fn nome(&self) -> String {
            "tardio".into()
        }
        async fn vetores(&self, t: &[String]) -> Result<Vec<Vec<f32>>, String> {
            Ok(vec![vec![1.0, 0.0]; t.len()])
        }
        async fn vetores_tardios(&self, s: &[SecaoTardia]) -> crate::VetoresTardios {
            assert!(s.iter().all(|x| x.prefixo.starts_with("a.md")));
            Ok(Some(
                s.iter()
                    .map(|x| vec![vec![0.0, x.partes.len() as f32]; x.partes.len()])
                    .collect(),
            ))
        }
    }

    #[tokio::test]
    async fn tardio_le_a_secao_inteira() {
        let c = Corte::ler("tokens:64;tardio").unwrap();
        let i = Indice::em_memoria(Arc::new(Tardio))
            .unwrap()
            .com_receita(c.into());
        let t = format!("{}\n\n# Fim\n\nAcabou.", texto());
        let d = i.adicionar("c", "a.md", "o", &t).await.unwrap();
        assert_eq!(d.calculados, d.pedacos);
        let vetores = || -> Vec<Vec<f32>> {
            let db = i.db();
            let mut st = db
                .prepare("SELECT vetor FROM pedacos ORDER BY posicao")
                .unwrap();
            let v = st.query_map([], |r| r.get::<_, Vec<u8>>(0)).unwrap();
            v.map(|b| de_bytes(&b.unwrap())).collect()
        };
        let v = vetores();
        assert_eq!(v[0], [0.0, (d.pedacos - 1) as f32]);
        assert_eq!(v.last().unwrap(), &[0.0, 1.0]);
        i.reindexar("c").await.unwrap();
        assert_eq!(vetores(), v);
    }
}
