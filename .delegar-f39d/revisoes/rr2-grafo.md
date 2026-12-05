Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Esta é a SEGUNDA revisão de uma tarefa: confira (1) se cada problema da lista abaixo foi de fato corrigido e (2) se as correções criaram problemas novos (bugs, casos de borda, testes frágeis, clippy).
Responda em português: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois a lista numerada de pendências, cada uma com arquivo, trecho e correção curta. Só problemas reais, nada de estilo. No máximo 40 linhas.

=== PROBLEMAS A CORRIGIR ===
1. A spec pede `conn: rusqlite::Connection` e métodos de escrita com `&mut self` (afirmar, retratar, expirar_escopo); leitura com `&self`. Tire o Mutex.
2. O teste de concorrência tem de usar 4 threads, CADA UMA abrindo sua própria conexão com `Grafo::abrir(&caminho)` no mesmo arquivo temporário (não um Arc<Grafo> compartilhado). No fim: exatamente 1 linha ativa do triplo comum e nenhum erro.
3. `linha_para_fato`: leia as colunas por nome (`row.get("valido_desde")`) em vez de índice.
4. `ler_data`: erro de parse de data vira uma variante própria `ErroGrafo::Data(String)`, não `InvalidParameterName`.
5. `afirmar` deve usar `fmt_data(&quando)` em vez de formatar inline.
6. `em_memoria`: documente num comentário que cada conexão em memória é um banco isolado (serve só para testes de uma conexão).

Resultado: os testes passam, inclusive o de concorrência com uma conexão por thread.

=== crates/zylos-fatos/src/grafo.rs ===
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;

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
    #[error("erro ao parsear data: {0}")]
    Data(String),
}

type Resultado<T> = std::result::Result<T, ErroGrafo>;

fn fmt_data(d: &DateTime<Utc>) -> String {
    d.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn ler_data(s: &str) -> Resultado<DateTime<Utc>> {
    let dt = DateTime::parse_from_rfc3339(s)
        .map_err(|e| ErroGrafo::Data(e.to_string()))?
        .with_timezone(&Utc);
    Ok(dt)
}

fn ler_escopo(arq: Option<&str>, com: Option<&str>) -> Option<Escopo> {
    match (arq, com) {
        (Some(a), Some(c)) => Some(Escopo {
            arquivo: a.to_string(),
            commit: c.to_string(),
        }),
        _ => None,
    }
}

/// Uma linha vira `Fato`. Devolve o erro do rusqlite porque `query_map` exige; data
/// inválida no banco vira erro de conversão da coluna.
fn linha_para_fato(row: &rusqlite::Row<'_>) -> rusqlite::Result<Fato> {
    let data = |col: &str, s: &str| {
        ler_data(s).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                0,
                rusqlite::types::Type::Text,
                format!("{col}: {e}").into(),
            )
        })
    };
    let id: i64 = row.get("id")?;
    let sujeito: String = row.get("sujeito")?;
    let predicado: String = row.get("predicado")?;
    let objeto: String = row.get("objeto")?;
    let origem: Option<String> = row.get("origem")?;
    let vd: String = row.get("valido_desde")?;
    let va: Option<String> = row.get("valido_ate")?;
    let ge: String = row.get("gravado_em")?;
    let ea: Option<String> = row.get("escopo_arquivo")?;
    let ec: Option<String> = row.get("escopo_commit")?;
    Ok(Fato {
        id,
        sujeito,
        predicado,
        objeto,
        escopo: ler_escopo(ea.as_deref(), ec.as_deref()),
        valido_desde: data("valido_desde", &vd)?,
        valido_ate: va.as_deref().map(|v| data("valido_ate", v)).transpose()?,
        gravado_em: data("gravado_em", &ge)?,
        origem,
    })
}

pub struct Grafo {
    conn: Connection,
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
        Ok(Self { conn })
    }

    pub fn abrir(caminho: &Path) -> Resultado<Self> {
        let conn = Connection::open(caminho)?;
        Self::configurar(conn)
    }

    pub fn em_memoria() -> Resultado<Self> {
        // Cada conexao em memoria e um banco isolado (serve para testes de uma conexao so).
        let conn = Connection::open_in_memory()?;
        Self::configurar(conn)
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

        let qtd = fmt_data(&quando);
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
        &mut self,
        sujeito: &str,
        predicado: &str,
        quando: DateTime<Utc>,
    ) -> Resultado<usize> {
        let qtd = fmt_data(&quando);
        let n = self.conn.execute(
            "UPDATE fato SET valido_ate=?1 WHERE sujeito=?2 AND predicado=?3 AND valido_ate IS NULL",
            params![qtd, sujeito, predicado],
        )?;
        Ok(n)
    }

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
        )?;
        Ok(n)
    }

    pub fn para_contexto(&self, limite: usize) -> Resultado<Vec<Fato>> {
        let mut stmt = self.conn.prepare(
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

    #[test]
    fn concorrencia() {
        let tmp = NamedTempFile::new().unwrap();
        let caminho = tmp.path().to_path_buf();

        let mut handles = Vec::new();
        for i in 0..4u32 {
            let caminho_thread = caminho.clone();
            let h = thread::spawn(move || {
                let mut g = Grafo::abrir(&caminho_thread).unwrap();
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
