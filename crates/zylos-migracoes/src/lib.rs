//! F18.3: migrações versionadas dos bancos SQLite, num padrão só.
//!
//! Cada store tem a lista das suas migrações, em ordem (em geral `migracoes/NNN_*.sql` com
//! `include_str!`). A versão do banco é a `PRAGMA user_version`: na abertura, [`aplicar`] (ou
//! [`aplicar_sqlx`]) roda as que faltam, cada uma numa transação junto com a nova
//! `user_version`, então uma falha no meio deixa o banco na versão anterior inteira.
//!
//! - A migração 1 de um store que já existia é o esquema que ele criava (`CREATE ... IF NOT
//!   EXISTS`): um banco antigo (versão 0, já com as tabelas) só ganha a versão 1.
//! - Um banco de versão mais nova que a do programa é recusado ([`MaisNovo`]): abrir com um
//!   binário antigo poderia gravar no formato errado. Para voltar de versão, restaure o backup
//!   (F18.4).

use std::fmt;

/// O banco foi gravado por uma versão mais nova do programa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaisNovo {
    pub banco: i64,
    pub conhecida: i64,
}

impl fmt::Display for MaisNovo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "banco na versão {} e este programa conhece até a {}: atualize o Zylos ou restaure um backup",
            self.banco, self.conhecida
        )
    }
}

impl std::error::Error for MaisNovo {}

fn conferir(banco: i64, total: usize) -> Result<(), MaisNovo> {
    let conhecida = total as i64;
    if banco > conhecida {
        return Err(MaisNovo { banco, conhecida });
    }
    Ok(())
}

/// Leva o banco até a última migração. Devolve a versão final.
pub fn aplicar(c: &rusqlite::Connection, migracoes: &[&str]) -> rusqlite::Result<i64> {
    let atual: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    conferir(atual, migracoes.len()).map_err(|e| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_MISMATCH),
            Some(e.to_string()),
        )
    })?;
    for (i, sql) in migracoes.iter().enumerate().skip(atual as usize) {
        let tx = c.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.execute_batch(&format!("PRAGMA user_version = {};", i + 1))?;
        tx.commit()?;
    }
    Ok(migracoes.len() as i64)
}

/// O mesmo que [`aplicar`], para quem usa `sqlx`.
#[cfg(feature = "sqlx")]
pub async fn aplicar_sqlx(pool: &sqlx::SqlitePool, migracoes: &[&str]) -> sqlx::Result<i64> {
    let atual: i64 = sqlx::query_scalar("PRAGMA user_version")
        .fetch_one(pool)
        .await?;
    conferir(atual, migracoes.len()).map_err(|e| sqlx::Error::Configuration(Box::new(e)))?;
    for (i, sql) in migracoes.iter().enumerate().skip(atual as usize) {
        let mut tx = pool.begin().await?;
        sqlx::raw_sql(sql).execute(&mut *tx).await?;
        sqlx::raw_sql(&format!("PRAGMA user_version = {};", i + 1))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
    }
    Ok(migracoes.len() as i64)
}

#[cfg(test)]
mod testes {
    use super::*;

    const V1: &str = "CREATE TABLE IF NOT EXISTS t (id INTEGER PRIMARY KEY, nome TEXT NOT NULL);";
    const V2: &str = "ALTER TABLE t ADD COLUMN cor TEXT NOT NULL DEFAULT 'azul';";

    fn versao(c: &rusqlite::Connection) -> i64 {
        c.query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn banco_antigo_sem_versao_abre_e_sobe() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("x.db");
        // Como o store criava antes do padrão: tabela pronta e user_version 0.
        let c = rusqlite::Connection::open(&p).unwrap();
        c.execute_batch(V1).unwrap();
        c.execute("INSERT INTO t (nome) VALUES ('antigo')", [])
            .unwrap();
        assert_eq!(versao(&c), 0);
        assert_eq!(aplicar(&c, &[V1, V2]).unwrap(), 2);
        assert_eq!(versao(&c), 2);
        let (nome, cor): (String, String) = c
            .query_row("SELECT nome, cor FROM t", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!((nome.as_str(), cor.as_str()), ("antigo", "azul"));
        // De novo: nada a fazer.
        assert_eq!(aplicar(&c, &[V1, V2]).unwrap(), 2);
    }

    #[test]
    fn falha_no_meio_fica_na_versao_anterior() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        let ruim = "ALTER TABLE t ADD COLUMN a TEXT; ISTO NAO E SQL;";
        assert!(aplicar(&c, &[V1, ruim]).is_err());
        assert_eq!(versao(&c), 1);
        let colunas: i64 = c
            .query_row(
                "SELECT count(*) FROM pragma_table_info('t') WHERE name = 'a'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(colunas, 0, "a parte que rodou voltou atrás");
    }

    #[test]
    fn banco_mais_novo_e_recusado() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        aplicar(&c, &[V1, V2]).unwrap();
        let e = aplicar(&c, &[V1]).unwrap_err().to_string();
        assert!(e.contains("versão 2"), "{e}");
    }

    #[cfg(feature = "sqlx")]
    #[tokio::test]
    async fn sqlx_sobe_e_recusa_mais_novo() {
        let d = tempfile::tempdir().unwrap();
        let url = format!("sqlite://{}?mode=rwc", d.path().join("y.db").display());
        let pool = sqlx::SqlitePool::connect(&url).await.unwrap();
        sqlx::raw_sql(V1).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO t (nome) VALUES ('antigo')")
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(aplicar_sqlx(&pool, &[V1, V2]).await.unwrap(), 2);
        let cor: String = sqlx::query_scalar("SELECT cor FROM t")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(cor, "azul");
        assert!(aplicar_sqlx(&pool, &[V1]).await.is_err());
    }
}
