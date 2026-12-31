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
//! - Store que recebe a conexão ou o pool de fora (e pode dividir o arquivo com outro store) usa
//!   [`aplicar_nomeado`] / [`aplicar_sqlx_nomeado`]: a versão fica na tabela `zylos_migracoes`,
//!   uma linha por esquema, e a `user_version` do arquivo fica livre para o dono do arquivo.

#![forbid(unsafe_code)]

pub mod saude;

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

fn conferir_rusqlite(banco: i64, total: usize, prefixo: &str) -> rusqlite::Result<()> {
    conferir(banco, total).map_err(|e| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_MISMATCH),
            Some(format!("{prefixo}{e}")),
        )
    })
}

/// Transação que já entra com a trava de escrita: a versão lida dentro dela não muda até o fim,
/// então duas aberturas do mesmo arquivo ao mesmo tempo não rodam a mesma migração duas vezes.
fn com_trava(c: &rusqlite::Connection) -> rusqlite::Result<rusqlite::Transaction<'_>> {
    rusqlite::Transaction::new_unchecked(c, rusqlite::TransactionBehavior::Immediate)
}

/// Leva o banco até a última migração. Devolve a versão final.
pub fn aplicar(c: &rusqlite::Connection, migracoes: &[&str]) -> rusqlite::Result<i64> {
    let ler = |c: &rusqlite::Connection| c.query_row("PRAGMA user_version", [], |r| r.get(0));
    let mut atual: i64 = ler(c)?;
    conferir_rusqlite(atual, migracoes.len(), "")?;
    // Banco em dia não pede a trava de escrita.
    while (atual as usize) < migracoes.len() {
        let tx = com_trava(c)?;
        atual = ler(&tx)?;
        conferir_rusqlite(atual, migracoes.len(), "")?;
        if let Some(sql) = migracoes.get(atual as usize) {
            tx.execute_batch(sql)?;
            atual += 1;
            tx.execute_batch(&format!("PRAGMA user_version = {atual};"))?;
        }
        tx.commit()?;
    }
    Ok(migracoes.len() as i64)
}

/// O mesmo que [`aplicar`], para quem usa `sqlx`.
#[cfg(feature = "sqlx")]
pub fn aplicar_sqlx<'a>(pool: &'a sqlx::SqlitePool, migracoes: &'a [&'a str]) -> Futuro<'a> {
    Box::pin(async move {
        // Como em `aplicar_sqlx_nomeado`: a versão é lida dentro da transação `IMMEDIATE`.
        loop {
            let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
            let atual: i64 = sqlx::query_scalar("PRAGMA user_version")
                .fetch_one(&mut *tx)
                .await?;
            conferir(atual, migracoes.len())
                .map_err(|e| sqlx::Error::Configuration(Box::new(e)))?;
            let Some(sql) = migracoes.get(atual as usize) else {
                tx.commit().await?;
                break;
            };
            sqlx::query(sqlx::AssertSqlSafe(*sql))
                .execute(&mut *tx)
                .await?;
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "PRAGMA user_version = {};",
                atual + 1
            )))
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
        }
        Ok(migracoes.len() as i64)
    })
}

/// O futuro das funções `sqlx`, em caixa e `Send` (elas rodam dentro de handlers do axum).
#[cfg(feature = "sqlx")]
pub type Futuro<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = sqlx::Result<i64>> + Send + 'a>>;

const TABELA: &str = "CREATE TABLE IF NOT EXISTS zylos_migracoes (
    esquema TEXT PRIMARY KEY,
    versao INTEGER NOT NULL
);";

/// O mesmo que [`aplicar`], com a versão guardada por nome de esquema (arquivo dividido).
pub fn aplicar_nomeado(
    c: &rusqlite::Connection,
    esquema: &str,
    migracoes: &[&str],
) -> rusqlite::Result<i64> {
    c.execute_batch(TABELA)?;
    let ler = |c: &rusqlite::Connection| {
        c.query_row(
            "SELECT versao FROM zylos_migracoes WHERE esquema = ?1",
            [esquema],
            |r| r.get(0),
        )
        .or_else(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => Ok(0),
            e => Err(e),
        })
    };
    let prefixo = format!("{esquema}: ");
    let mut atual: i64 = ler(c)?;
    conferir_rusqlite(atual, migracoes.len(), &prefixo)?;
    while (atual as usize) < migracoes.len() {
        let tx = com_trava(c)?;
        atual = ler(&tx)?;
        conferir_rusqlite(atual, migracoes.len(), &prefixo)?;
        if let Some(sql) = migracoes.get(atual as usize) {
            tx.execute_batch(sql)?;
            atual += 1;
            tx.execute(
                "INSERT INTO zylos_migracoes (esquema, versao) VALUES (?1, ?2)
                 ON CONFLICT(esquema) DO UPDATE SET versao = excluded.versao",
                rusqlite::params![esquema, atual],
            )?;
        }
        tx.commit()?;
    }
    Ok(migracoes.len() as i64)
}

/// O mesmo que [`aplicar_nomeado`], para quem usa `sqlx`.
#[cfg(feature = "sqlx")]
pub fn aplicar_sqlx_nomeado<'a>(
    pool: &'a sqlx::SqlitePool,
    esquema: &'a str,
    migracoes: &'a [&'a str],
) -> Futuro<'a> {
    Box::pin(async move {
        sqlx::raw_sql(TABELA).execute(pool).await?;
        // Cada passo lê a versão dentro de uma transação `IMMEDIATE`: duas aberturas do mesmo
        // arquivo ao mesmo tempo (outro processo, ou outra instância no mesmo processo) não
        // rodam a mesma migração duas vezes; a segunda espera a trava e vê a versão nova.
        loop {
            let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
            let atual: i64 =
                sqlx::query_scalar("SELECT versao FROM zylos_migracoes WHERE esquema = ?")
                    .bind(esquema)
                    .fetch_optional(&mut *tx)
                    .await?
                    .unwrap_or(0);
            conferir(atual, migracoes.len())
                .map_err(|e| sqlx::Error::Configuration(Box::new(e)))?;
            let Some(sql) = migracoes.get(atual as usize) else {
                tx.commit().await?;
                break;
            };
            sqlx::query(sqlx::AssertSqlSafe(*sql))
                .execute(&mut *tx)
                .await?;
            sqlx::query(
                "INSERT INTO zylos_migracoes (esquema, versao) VALUES (?, ?)
             ON CONFLICT(esquema) DO UPDATE SET versao = excluded.versao",
            )
            .bind(esquema)
            .bind(atual + 1)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
        }
        Ok(migracoes.len() as i64)
    })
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

    #[test]
    fn dois_esquemas_no_mesmo_arquivo() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        let a = "CREATE TABLE IF NOT EXISTS a (x);";
        let b = "CREATE TABLE IF NOT EXISTS b (x);";
        assert_eq!(aplicar_nomeado(&c, "a", &[a]).unwrap(), 1);
        // O segundo store no mesmo arquivo ainda cria as tabelas dele.
        assert_eq!(
            aplicar_nomeado(&c, "b", &[b, V2.replace("t", "b").as_str()]).unwrap(),
            2
        );
        c.execute("INSERT INTO b (x, cor) VALUES (1, 'x')", [])
            .unwrap();
        assert_eq!(versao(&c), 0, "user_version fica livre");
        let e = aplicar_nomeado(&c, "b", &[b]).unwrap_err().to_string();
        assert!(e.contains("b:") && e.contains("versão 2"), "{e}");
    }

    #[cfg(feature = "sqlx")]
    #[tokio::test]
    async fn sqlx_nomeado() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        assert_eq!(aplicar_sqlx_nomeado(&pool, "a", &[V1]).await.unwrap(), 1);
        // Uma migração com vários comandos roda todos.
        let varios = "CREATE TABLE IF NOT EXISTS m1 (x); CREATE TABLE IF NOT EXISTS m2 (x);
                      CREATE INDEX IF NOT EXISTS m2_x ON m2(x);";
        aplicar_sqlx_nomeado(&pool, "varios", &[varios])
            .await
            .unwrap();
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM sqlite_master WHERE name IN ('m1', 'm2', 'm2_x')",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(n, 3);
        assert_eq!(
            aplicar_sqlx_nomeado(&pool, "a", &[V1, V2]).await.unwrap(),
            2
        );
        assert!(aplicar_sqlx_nomeado(&pool, "a", &[V1]).await.is_err());
    }

    /// Vários processos (ou várias instâncias no mesmo processo, como nos testes do gateway)
    /// abrindo o mesmo arquivo novo ao mesmo tempo: todos sobem sem erro e cada migração
    /// roda uma vez só.
    #[cfg(feature = "sqlx")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn sqlx_nomeado_em_paralelo_no_mesmo_arquivo() {
        let d = tempfile::tempdir().unwrap();
        let arquivo = d.path().join("x.db");
        // Sem `IF NOT EXISTS`: se duas aberturas rodassem a migração, a segunda falharia.
        const CRIA: &str = "CREATE TABLE so_uma_vez (id INTEGER PRIMARY KEY);";
        for rodada in 0..5 {
            let _ = std::fs::remove_file(&arquivo);
            let tarefas: Vec<_> = (0..8)
                .map(|_| {
                    let arquivo = arquivo.clone();
                    tokio::spawn(async move {
                        let opcoes = sqlx::sqlite::SqliteConnectOptions::new()
                            .filename(&arquivo)
                            .create_if_missing(true);
                        let pool = sqlx::SqlitePool::connect_with(opcoes).await?;
                        aplicar_sqlx_nomeado(&pool, "p", &[CRIA]).await
                    })
                })
                .collect();
            for t in tarefas {
                let r = t.await.unwrap();
                assert!(r.is_ok(), "rodada {rodada}: {r:?}");
            }
        }
    }

    /// As funções `sqlx` rodam dentro de handlers do axum: o futuro tem de ser `Send`.
    #[cfg(feature = "sqlx")]
    #[allow(
        dead_code,
        reason = "função que só compila para provar que os futuros são Send"
    )]
    fn futuros_sao_send(pool: &'static sqlx::SqlitePool) {
        fn send<T: Send>(_: T) {}
        send(aplicar_sqlx(pool, &[V1]));
        send(aplicar_sqlx_nomeado(pool, "a", &[V1]));
    }

    /// Duas partes do programa abrem o mesmo arquivo novo ao mesmo tempo: a migração, que não
    /// aceita rodar duas vezes, roda uma só.
    #[test]
    fn abrir_ao_mesmo_tempo_migra_uma_vez() {
        const CRIA: &str = "CREATE TABLE unica (id INTEGER);";
        for _ in 0..20 {
            let d = tempfile::tempdir().unwrap();
            let p = d.path().join("x.db");
            let largada = std::sync::Barrier::new(8);
            std::thread::scope(|s| {
                for i in 0..8 {
                    let (p, largada) = (&p, &largada);
                    s.spawn(move || {
                        let c = rusqlite::Connection::open(p).unwrap();
                        largada.wait();
                        if i % 2 == 0 {
                            aplicar_nomeado(&c, "x", &[CRIA]).unwrap();
                        } else {
                            aplicar(&c, &["CREATE TABLE outra (id INTEGER);"]).unwrap();
                        }
                    });
                }
            });
        }
    }
}
