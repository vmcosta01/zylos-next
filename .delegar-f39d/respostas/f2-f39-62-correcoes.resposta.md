### EDITAR: crates/zylos-fatos/src/grafo.rs
<<<<<<< ANTES
#[derive(thiserror::Error, Debug)]
pub enum ErroGrafo {
    #[error("erro no banco: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("erro em json: {0}")]
    Json(#[from] serde_json::Error),
}
=======
#[derive(thiserror::Error, Debug)]
pub enum ErroGrafo {
    #[error("erro no banco: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("erro em json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("erro ao parsear data: {0}")]
    Data(String),
}
### EDITAR: crates/zylos-fatos/src/grafo.rs
fn ler_data(s: &str) -> Resultado<DateTime<Utc>> {
    let dt = DateTime::parse_from_rfc3339(s)
        .map_err(|e| rusqlite::Error::InvalidParameterName(e.to_string()))?
        .with_timezone(&Utc);
    Ok(dt)
}
fn ler_data(s: &str) -> Resultado<DateTime<Utc>> {
    let dt = DateTime::parse_from_rfc3339(s)
        .map_err(|e| ErroGrafo::Data(e.to_string()))?
        .with_timezone(&Utc);
    Ok(dt)
}
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
fn linha_para_fato(row: &rusqlite::Row<'_>) -> Resultado<Fato> {
    let vd: String = row.get("valido_desde")?;
    let va: Option<String> = row.get("valido_ate")?;
    let ge: String = row.get("gravado_em")?;
    let ea: Option<String> = row.get("escopo_arquivo")?;
    let ec: Option<String> = row.get("escopo_commit")?;
    Ok(Fato {
        id: row.get("id")?,
        sujeito: row.get("sujeito")?,
        predicado: row.get("predicado")?,
        objeto: row.get("objeto")?,
        escopo: ler_escopo(ea.as_deref(), ec.as_deref())?,
        valido_desde: ler_data(&vd)?,
        valido_ate: va.as_deref().map(ler_data).transpose()?,
        gravado_em: ler_data(&ge)?,
        origem: row.get("origem")?,
    })
}
### EDITAR: crates/zylos-fatos/src/grafo.rs
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
### EDITAR: crates/zylos-fatos/src/grafo.rs
pub struct Grafo {
    conn: Mutex<Connection>,
}
pub struct Grafo {
    conn: Connection,
}
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
        Ok(Self { conn })
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
    pub fn em_memoria() -> Resultado<Self> {
        let conn = Connection::open_in_memory()?;
        Self::configurar(conn)
    }
    pub fn em_memoria() -> Resultado<Self> {
        // Cada conexão em memória é um banco isolado (serve só para testes de uma conexão)
        let conn = Connection::open_in_memory()?;
        Self::configurar(conn)
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
        }

        tx.execute(
            "INSERT INTO fato (sujeito, predicado, objeto, origem, valido_desde, gravado_em, escopo_arquivo, escopo_commit)
            params![sujeito, predicado, objeto, origem, qtd, qtd, ea, ec],
        let novo_id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(novo_id)
    }
    pub fn afirmar(
        &mut self,
        sujeito: &str,
        predicado: &str,
        objeto: &str,
        escopo: Option<&Escopo>,
        quando: DateTime<Utc>,
        origem: Option<&str>,
    ) -> Resultado<i64> {
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let (ea, ec) = match escopo {
            Some(e) => (Some(e.arquivo.as_str()), Some(e.commit.as_str())),
            None => (None, None),
        };

        let mut stmt = tx.prepare_cached(
            "SELECT id, objeto FROM fato WHERE sujeito=?1 AND predicado=?2
             AND escopo_arquivo IS ?3 AND escopo_commit IS ?4 AND valido_ate IS NULL",
        let mut existente_id: Option<i64> = None;
        let mut outros_ids: Vec<i64> = Vec::new();

        let rows = stmt.query_map(
            params![sujeito, predicado, ea, ec],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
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

        let qtd = fmt_data(&quando);
        for id in outros_ids {
            tx.execute(
                "UPDATE fato SET valido_ate=?1 WHERE id=?2",
                params![qtd, id],
        }

        tx.execute(
            "INSERT INTO fato (sujeito, predicado, objeto, origem, valido_desde, gravado_em, escopo_arquivo, escopo_commit)
            params![sujeito, predicado, objeto, origem, qtd, qtd, ea, ec],
        let novo_id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(novo_id)
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
        let qtd = fmt_data(&quando);
        let n = lock.execute(
            "UPDATE fato SET valido_ate=?1 WHERE sujeito=?2 AND predicado=?3 AND valido_ate IS NULL",
            params![qtd, sujeito, predicado],
        Ok(n)
    }
=======
    pub fn retratar(
        &mut self,
        sujeito: &str,
        predicado: &str,
        quando: DateTime<Utc>,
    ) -> Resultado<usize> {
        let qtd = fmt_data(&quando);
        let n = self.conn.execute(
            "UPDATE fato SET valido_ate=?1 WHERE sujeito=?2 AND predicado=?3 AND valido_ate IS NULL",
            params![qtd, sujeito, predicado],
        Ok(n)
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
    pub fn ativos(&self, sujeito: Option<&str>) -> Resultado<Vec<Fato>> {
        let lock = self.conn.lock().map_err(|e| {
            ErroGrafo::Banco(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(e.to_string()),
            ))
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
=======
    pub fn ativos(&self, sujeito: Option<&str>) -> Resultado<Vec<Fato>> {
        let mut sql = "SELECT id,sujeito,predicado,objeto,origem,valido_desde,valido_ate,gravado_em,escopo_arquivo,escopo_commit FROM fato WHERE valido_ate IS NULL".to_string();
        if sujeito.is_some() {
            sql.push_str(" AND sujeito=?1");
        }
        let mut stmt = self.conn.prepare(&sql)?;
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
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
    pub fn em(&self, as_of: DateTime<Utc>, sujeito: Option<&str>) -> Resultado<Vec<Fato>> {
        let qtd = fmt_data(&as_of);
        let mut sql = "SELECT id,sujeito,predicado,objeto,origem,valido_desde,valido_ate,gravado_em,escopo_arquivo,escopo_commit FROM fato WHERE valido_desde<=?1 AND (valido_ate IS NULL OR valido_ate>?1)".to_string();
        if sujeito.is_some() {
            sql.push_str(" AND sujeito=?2");
        }
        let mut stmt = self.conn.prepare(&sql)?;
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
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
        let qtd = fmt_data(&quando);
        let n = lock.execute(
            "UPDATE fato SET valido_ate=?1 WHERE escopo_arquivo=?2 AND escopo_commit!=?3 AND valido_ate IS NULL",
            params![qtd, arquivo, commit_atual],
        Ok(n)
    }
    pub fn expirar_escopo(
        &mut self,
        arquivo: &str,
        commit_atual: &str,
        quando: DateTime<Utc>,
    ) -> Resultado<usize> {
        let qtd = fmt_data(&quando);
        let n = self.conn.execute(
            "UPDATE fato SET valido_ate=?1 WHERE escopo_arquivo=?2 AND escopo_commit!=?3 AND valido_ate IS NULL",
            params![qtd, arquivo, commit_atual],
        Ok(n)
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
    pub fn para_contexto(&self, limite: usize) -> Resultado<Vec<Fato>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,sujeito,predicado,objeto,origem,valido_desde,valido_ate,gravado_em,escopo_arquivo,escopo_commit
             FROM fato WHERE valido_ate IS NULL ORDER BY gravado_em DESC LIMIT ?1",
        let rows = stmt.query_map(params![limite as i64], linha_para_fato)?;
        let mut res = Vec::new();
        for r in rows {
            res.push(r?);
        }
        Ok(res)
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use std::thread;
    use tempfile::NamedTempFile;
=======
#[cfg(test)]
mod testes {
    use super::*;
    use std::thread;
    use tempfile::NamedTempFile;
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
=======
    #[test]
    fn bitemporal_as_of() {
        let mut g = Grafo::em_memoria().unwrap();
        g.afirmar("s", "p", "v1", None, t1(), None).unwrap();
        g.afirmar("s", "p", "v2", None, t2(), None).unwrap();

        let antes = g.em(t1(), None).unwrap();
        assert_eq!(antes.len(), 1);
        assert_eq!(antes[0].objeto, "v1");

        let depois = g.em(t3(), None).unwrap();
        assert_eq!(depois.len(), 1);
        assert_eq!(depois[0].objeto, "v2");
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
    fn idempotencia() {
        let mut g = Grafo::em_memoria().unwrap();
        let id1 = g.afirmar("s", "p", "o", None, t1(), None).unwrap();
        let id2 = g.afirmar("s", "p", "o", None, t2(), None).unwrap();
        let id3 = g.afirmar("s", "p", "o", None, t3(), None).unwrap();
        assert_eq!(id1, id2);
        assert_eq!(id2, id3);
        assert_eq!(g.ativos(None).unwrap().len(), 1);
    }
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
=======
    #[test]
    fn expiracao_por_escopo() {
        let mut g = Grafo::em_memoria().unwrap();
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
### EDITAR: crates/zylos-fatos/src/grafo.rs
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
=======
    #[test]
    fn concorrencia() {
        let tmp = NamedTempFile::new().unwrap();
        let caminho = tmp.path().to_path_buf();

        let mut handles = Vec::new();
        for i in 0..4u32 {
            let caminho_clone = caminho.clone();
            let h = thread::spawn(move || {
                let mut g = Grafo::abrir(&caminho_clone).unwrap();
                for _ in 0..25 {
                    g.afirmar("comum", "p", "v", None, t1(), None).unwrap();
                }
                g.afirmar(&format!("prop_{i}"), "p", "v", None, t1(), None)
                    .unwrap();
            });
            handles.push(h);
        }
        for h in handles {
            h.join().unwrap();
        }

        let g_final = Grafo::abrir(&caminho).unwrap();
        let ativos = g_final.ativos(None).unwrap();
        let comuns: Vec<_> = ativos.iter().filter(|f| f.sujeito == "comum").collect();
        assert_eq!(comuns.len(), 1);
        assert_eq!(ativos.len(), 5); // 1 comum + 4 proprios
    }
}
Removido `Mutex`, ajustei todos os métodos de escrita para `&mut self`, corrigi `linha_para_fato` para usar nomes de colunas, adicionei variante `ErroGrafo::Data`, usei `fmt_data` em `afirmar`, documentei `em_memoria` e reescrevi o teste de concorrência com conexões independentes.