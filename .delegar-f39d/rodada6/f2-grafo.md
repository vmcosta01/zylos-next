Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.62 (inspirado no memex): grafo de fatos bitemporal em SQLite. Perguntas "o que era verdade em tal momento" têm resposta; fatos antigos saem do contexto sozinhos.

A crate `crates/zylos-fatos` já existe (Cargo.toml com rusqlite, serde, serde_json, chrono, thiserror; dev: tempfile) e o `lib.rs` declara `pub mod grafo;`. Escreva `crates/zylos-fatos/src/grafo.rs`:
- `pub struct Fato { pub id: i64, pub sujeito: String, pub predicado: String, pub objeto: String, pub escopo: Option<Escopo>, pub valido_desde: DateTime<Utc>, pub valido_ate: Option<DateTime<Utc>>, pub gravado_em: DateTime<Utc>, pub origem: Option<String> }` e `pub struct Escopo { pub arquivo: String, pub commit: String }` (serde).
- `pub struct Grafo { conn: rusqlite::Connection }` com `abrir(caminho: &Path)` e `em_memoria()`. Use WAL e `busy_timeout` de 5 s. Esquema criado na abertura (`CREATE TABLE IF NOT EXISTS fato (...)`, índices em (sujeito,predicado) e (escopo_arquivo)).
- `afirmar(&mut self, sujeito, predicado, objeto, escopo: Option<&Escopo>, quando: DateTime<Utc>, origem: Option<&str>) -> Result<i64>`: IDEMPOTENTE — se o mesmo triplo (sujeito,predicado,objeto, mesmo escopo) já está ativo (valido_ate NULL), devolve o id existente sem duplicar. Se existe outro objeto ativo para o mesmo (sujeito,predicado,escopo), fecha o antigo com valido_ate = quando (predicado funcional, um valor por vez) e insere o novo. Tudo numa transação IMMEDIATE.
- `retratar(&mut self, sujeito, predicado, quando) -> Result<usize>`: fecha os ativos.
- `ativos(&self, sujeito: Option<&str>) -> Result<Vec<Fato>>` e `em(&self, as_of: DateTime<Utc>, sujeito: Option<&str>) -> Result<Vec<Fato>>`: fatos válidos naquele instante (valido_desde <= as_of e (valido_ate NULL ou valido_ate > as_of)).
- `expirar_escopo(&mut self, arquivo: &str, commit_atual: &str, quando) -> Result<usize>`: fecha todo fato ativo com escopo naquele arquivo e commit diferente do atual (o arquivo mudou, o fato pode ter ficado velho).
- `para_contexto(&self, limite: usize) -> Result<Vec<Fato>>`: só os ativos, mais novos primeiro.
- Datas guardadas como texto RFC 3339 com milissegundos (ordenáveis). Erro: `#[derive(thiserror::Error)] pub enum ErroGrafo`.
- Testes: as_of antes/depois de uma troca de valor; inserção idempotente (afirmar 3x = 1 linha); expiração por escopo só atinge o arquivo certo com commit diferente; teste de concorrência com arquivo temporário: 4 threads, cada uma com sua própria conexão `Grafo::abrir` no mesmo arquivo, afirmando o mesmo triplo 25 vezes e triplos próprios — no fim há exatamente 1 linha ativa do triplo comum e nenhum erro de banco ocupado.

=== PROBLEMAS A CORRIGIR ===
1. A spec pede `conn: rusqlite::Connection` e métodos de escrita com `&mut self` (afirmar, retratar, expirar_escopo); leitura com `&self`. Tire o Mutex.
2. O teste de concorrência tem de usar 4 threads, CADA UMA abrindo sua própria conexão com `Grafo::abrir(&caminho)` no mesmo arquivo temporário (não um Arc<Grafo> compartilhado). No fim: exatamente 1 linha ativa do triplo comum e nenhum erro.
3. `linha_para_fato`: leia as colunas por nome (`row.get("valido_desde")`) em vez de índice.
4. `ler_data`: erro de parse de data vira uma variante própria `ErroGrafo::Data(String)`, não `InvalidParameterName`.
5. `afirmar` deve usar `fmt_data(&quando)` em vez de formatar inline.
6. `em_memoria`: documente num comentário que cada conexão em memória é um banco isolado (serve só para testes de uma conexão).


=== crates/zylos-fatos/src/grafo.rs (atual) ===
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escopo {
    pub arquivo: String,
    pub commit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fato {
    pub id: i64,
    pub sujeito: String,
    pub predicado: String,
    pub objeto: String,
    pub escopo: Option<Escopo>,
    pub valido_desde: DateTime<Utc>,
    pub valido_ate: Option<DateTime<Utc>>,
    pub gravado_em: DateTime<Utc>,
    pub origem: Option<String>,
}

#[derive(thiserror::Error, Debug)]
pub enum ErroGrafo {
    #[error("erro no banco: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("erro em json: {0}")]
    Json(#[from] serde_json::Error),
}

type Resultado<T> = std::result::Result<T, ErroGrafo>;

fn fmt_data(d: &DateTime<Utc>) -> String {
    d.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn ler_data(s: &str) -> Resultado<DateTime<Utc>> {
    let dt = DateTime::parse_from_rfc3339(s)
        .map_err(|e| rusqlite::Error::InvalidParameterName(e.to_string()))?
        .with_timezone(&Utc);
    Ok(dt)
}

fn ler_escopo(arq: Option<&str>, com: Option<&str>) -> Resultado<Option<Escopo>> {
    match (arq, com) {
        (Some(a), Some(c)) => Ok(Some(Escopo {
            arquivo: a.to_string(),
            commit: c.to_string(),
        })),
        _ => Ok(None),
    }
}

fn linha_para_fato(row: &rusqlite::Row<'_>) -> rusqlite::Result<Fato> {
    let vd: String = row.get(5)?;
    let va: Option<String> = row.get(6)?;
    let ge: String = row.get(7)?;
    let ea: Option<String> = row.get(8)?;
    let ec: Option<String> = row.get(9)?;
    Ok(Fato {
        id: row.get(0)?,
        sujeito: row.get(1)?,
        predicado: row.get(2)?,
        objeto: row.get(3)?,
        escopo: ler_escopo(ea.as_deref(), ec.as_deref())
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))?,
        valido_desde: ler_data(&vd)
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))?,
        valido_ate: va
            .as_deref()
            .map(ler_data)
            .transpose()
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))?,
        gravado_em: ler_data(&ge)
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))?,
        origem: row.get(4)?,
    })
}

pub struct Grafo {
    conn: Mutex<Connection>,
}

impl Grafo {
    fn configurar(conn: Connection) -> Resultado<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA busy_timeout=5000;
             CREATE TABLE IF NOT EXISTS fato (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 sujeito TEXT NOT NULL,
                 predicado TEXT NOT NULL,
                 objeto TEXT NOT NULL,
                 origem TEXT,
                 valido_desde TEXT NOT NULL,
                 valido_ate TEXT,
                 gravado_em TEXT NOT NULL,
                 escopo_arquivo TEXT,
                 escopo_commit TEXT
             );
             CREATE INDEX IF NOT EXISTS idx_sujeito_predicado ON fato(sujeito, predicado);
             CREATE INDEX IF NOT EXISTS idx_escopo_arquivo ON fato(escopo_arquivo);",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn abrir(caminho: &Path) -> Resultado<Self> {
        let conn = Connection::open(caminho)?;
        Self::configurar(conn)
    }

    pub fn em_memoria() -> Resultado<Self> {
        let conn = Connection::open_in_memory()?;
        Self::configurar(conn)
    }

    pub fn afirmar(
        &self,
        sujeito: &str,
        predicado: &str,
        objeto: &str,
        escopo: Option<&Escopo>,
        quando: DateTime<Utc>,
        origem: Option<&str>,
    ) -> Resultado<i64> {
        let mut lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
        })?;
        let tx = lock.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let (ea, ec) = match escopo {
            Some(e) => (Some(e.arquivo.as_str()), Some(e.commit.as_str())),
            None => (None, None),
        };

        let mut stmt = tx.prepare_cached(
            "SELECT id, objeto FROM fato WHERE sujeito=?1 AND predicado=?2
             AND escopo_arquivo IS ?3 AND escopo_commit IS ?4 AND valido_ate IS NULL",
        )?;

        let mut existente_id: Option<i64> = None;
        let mut outros_ids: Vec<i64> = Vec::new();

        let rows = stmt.query_map(
            params![sujeito, predicado, ea, ec],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )?;

        for row in rows {
            let (id, obj) = row?;
            if obj == objeto {
                existente_id = Some(id);
            } else {
                outros_ids.push(id);
            }
        }
        drop(stmt);

        if let Some(id) = existente_id {
            tx.commit()?;
            return Ok(id);
        }

        let qtd = quando.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
        for id in outros_ids {
            tx.execute(
                "UPDATE fato SET valido_ate=?1 WHERE id=?2",
                params![qtd, id],
            )?;
        }

        tx.execute(
            "INSERT INTO fato (sujeito, predicado, objeto, origem, valido_desde, gravado_em, escopo_arquivo, escopo_commit)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![sujeito, predicado, objeto, origem, qtd, qtd, ea, ec],
        )?;

        let novo_id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(novo_id)
    }

    pub fn retratar(
        &self,
        sujeito: &str,
        predicado: &str,
        quando: DateTime<Utc>,
    ) -> Resultado<usize> {
        let lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
        })?;
        let qtd = fmt_data(&quando);
        let n = lock.execute(
            "UPDATE fato SET valido_ate=?1 WHERE sujeito=?2 AND predicado=?3 AND valido_ate IS NULL",
            params![qtd, sujeito, predicado],
        )?;
        Ok(n)
    }

    pub fn ativos(&self, sujeito: Option<&str>) -> Resultado<Vec<Fato>> {
        let lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
        })?;
        let mut sql = "SELECT id,sujeito,predicado,objeto,origem,valido_desde,valido_ate,gravado_em,escopo_arquivo,escopo_commit FROM fato WHERE valido_ate IS NULL".to_string();
        if sujeito.is_some() {
            sql.push_str(" AND sujeito=?1");
        }
        let mut stmt = lock.prepare(&sql)?;
        let rows = match sujeito {
            Some(s) => stmt.query_map(params![s], linha_para_fato)?,
            None => stmt.query_map([], linha_para_fato)?,
        };
        let mut res = Vec::new();
        for r in rows {
            res.push(r?);
        }
        Ok(res)
    }

    pub fn em(&self, as_of: DateTime<Utc>, sujeito: Option<&str>) -> Resultado<Vec<Fato>> {
        let lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
        })?;
        let qtd = fmt_data(&as_of);
        let mut sql = "SELECT id,sujeito,predicado,objeto,origem,valido_desde,valido_ate,gravado_em,escopo_arquivo,escopo_commit FROM fato WHERE valido_desde<=?1 AND (valido_ate IS NULL OR valido_ate>?1)".to_string();
        if sujeito.is_some() {
            sql.push_str(" AND sujeito=?2");
        }
        let mut stmt = lock.prepare(&sql)?;
        let rows = match sujeito {
            Some(s) => stmt.query_map(params![qtd, s], linha_para_fato)?,
            None => stmt.query_map(params![qtd], linha_para_fato)?,
        };
        let mut res = Vec::new();
        for r in rows {
            res.push(r?);
        }
        Ok(res)
    }

    pub fn expirar_escopo(
        &self,
        arquivo: &str,
        commit_atual: &str,
        quando: DateTime<Utc>,
    ) -> Resultado<usize> {
        let lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
        })?;
        let qtd = fmt_data(&quando);
        let n = lock.execute(
            "UPDATE fato SET valido_ate=?1 WHERE escopo_arquivo=?2 AND escopo_commit!=?3 AND valido_ate IS NULL",
            params![qtd, arquivo, commit_atual],
        )?;
        Ok(n)
    }

    pub fn para_contexto(&self, limite: usize) -> Resultado<Vec<Fato>> {
        let lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
        })?;
        let mut stmt = lock.prepare(
            "SELECT id,sujeito,predicado,objeto,origem,valido_desde,valido_ate,gravado_em,escopo_arquivo,escopo_commit
             FROM fato WHERE valido_ate IS NULL ORDER BY gravado_em DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limite as i64], linha_para_fato)?;
        let mut res = Vec::new();
        for r in rows {
            res.push(r?);
        }
        Ok(res)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use std::thread;
    use tempfile::NamedTempFile;

    fn t1() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2024-01-01T00:00:00.000Z")
            .unwrap()
            .with_timezone(&Utc)
    }
    fn t2() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2024-01-02T00:00:00.000Z")
            .unwrap()
            .with_timezone(&Utc)
    }
    fn t3() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2024-01-03T00:00:00.000Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn bitemporal_as_of() {
        let g = Grafo::em_memoria().unwrap();
        g.afirmar("s", "p", "v1", None, t1(), None).unwrap();
        g.afirmar("s", "p", "v2", None, t2(), None).unwrap();

        let antes = g.em(t1(), None).unwrap();
        assert_eq!(antes.len(), 1);
        assert_eq!(antes[0].objeto, "v1");

        let depois = g.em(t3(), None).unwrap();
        assert_eq!(depois.len(), 1);
        assert_eq!(depois[0].objeto, "v2");
    }

    #[test]
    fn idempotencia() {
        let g = Grafo::em_memoria().unwrap();
        let id1 = g.afirmar("s", "p", "o", None, t1(), None).unwrap();
        let id2 = g.afirmar("s", "p", "o", None, t2(), None).unwrap();
        let id3 = g.afirmar("s", "p", "o", None, t3(), None).unwrap();
        assert_eq!(id1, id2);
        assert_eq!(id2, id3);
        assert_eq!(g.ativos(None).unwrap().len(), 1);
    }

    #[test]
    fn expiracao_por_escopo() {
        let g = Grafo::em_memoria().unwrap();
        let e1 = Escopo { arquivo: "a.rs".into(), commit: "c1".into() };
        let e2 = Escopo { arquivo: "a.rs".into(), commit: "c2".into() };
        let e3 = Escopo { arquivo: "b.rs".into(), commit: "c1".into() };

        g.afirmar("s1", "p", "o", Some(&e1), t1(), None).unwrap();
        g.afirmar("s2", "p", "o", Some(&e3), t1(), None).unwrap();

        let n = g.expirar_escopo("a.rs", "c2", t2()).unwrap();
        assert_eq!(n, 1);

        let ativos = g.ativos(None).unwrap();
        assert_eq!(ativos.len(), 1);
        assert_eq!(ativos[0].escopo.as_ref().unwrap().arquivo, "b.rs");

        // c2 nao foi fechado porque eh o commit atual
        g.afirmar("s3", "p", "o", Some(&e2), t1(), None).unwrap();
        let n2 = g.expirar_escopo("a.rs", "c2", t3()).unwrap();
        assert_eq!(n2, 0);
    }

    #[test]
    fn concorrencia() {
        let tmp = NamedTempFile::new().unwrap();
        let caminho = tmp.path().to_path_buf();
        let g = Arc::new(Grafo::abrir(&caminho).unwrap());

        let mut handles = Vec::new();
        for i in 0..4u32 {
            let g_clone = Arc::clone(&g);
            let h = thread::spawn(move || {
                for _ in 0..25 {
                    g_clone.afirmar("comum", "p", "v", None, t1(), None).unwrap();
                }
                g_clone
                    .afirmar(&format!("prop_{i}"), "p", "v", None, t1(), None)
                    .unwrap();
            });
            handles.push(h);
        }
        for h in handles {
            h.join().unwrap();
        }

        let ativos = g.ativos(None).unwrap();
        let comuns: Vec<_> = ativos.iter().filter(|f| f.sujeito == "comum").collect();
        assert_eq!(comuns.len(), 1);
        assert_eq!(ativos.len(), 5); // 1 comum + 4 proprios
    }
}
