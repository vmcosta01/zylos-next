//! Auditoria de acesso (F16 16.8): quem fez o quê, em qual tenant e com qual resultado.
//!
//! Login, tokens pessoais, decisões de aprovação, regras, cofre e cotas. Nunca guarda corpo
//! de pedido nem valor de segredo: só a ação, o alvo (o caminho) e o status da resposta.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq, Eq)]
pub struct RegistroAcesso {
    pub id: String,
    pub tenant: String,
    pub ator: String,
    pub acao: String,
    pub alvo: String,
    pub status: i64,
    pub sucesso: bool,
    pub criado_em: String,
}

#[derive(Debug, Clone)]
pub struct NovoAcesso {
    pub tenant: String,
    pub ator: String,
    pub acao: String,
    pub alvo: String,
    pub status: u16,
}

#[derive(Clone)]
pub struct AcessoStore {
    pool: SqlitePool,
}

fn cortar(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

impl AcessoStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn migrar(&self) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS acesso_audit (
                id TEXT PRIMARY KEY,
                tenant TEXT NOT NULL,
                ator TEXT NOT NULL,
                acao TEXT NOT NULL,
                alvo TEXT NOT NULL,
                status INTEGER NOT NULL,
                sucesso INTEGER NOT NULL,
                criado_em TEXT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_acesso_tenant ON acesso_audit(tenant, criado_em DESC)",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn registrar(&self, n: NovoAcesso) -> Result<String, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let agora = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, true);
        sqlx::query(
            "INSERT INTO acesso_audit (id, tenant, ator, acao, alvo, status, sucesso, criado_em)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(cortar(&n.tenant, 128))
        .bind(cortar(&n.ator, 260))
        .bind(cortar(&n.acao, 64))
        .bind(cortar(&n.alvo, 512))
        .bind(n.status as i64)
        .bind((200..300).contains(&n.status))
        .bind(agora)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    /// Os registros mais novos primeiro; `tenant = None` traz todos.
    pub async fn listar(
        &self,
        tenant: Option<&str>,
        acao: Option<&str>,
        limite: i64,
    ) -> Result<Vec<RegistroAcesso>, sqlx::Error> {
        sqlx::query_as::<_, RegistroAcesso>(
            "SELECT id, tenant, ator, acao, alvo, status, sucesso, criado_em FROM acesso_audit
             WHERE (? IS NULL OR tenant = ?) AND (? IS NULL OR acao = ?)
             ORDER BY criado_em DESC LIMIT ?",
        )
        .bind(tenant)
        .bind(tenant)
        .bind(acao)
        .bind(acao)
        .bind(limite.clamp(1, 500))
        .fetch_all(&self.pool)
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn registra_e_filtra_por_tenant() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        let s = AcessoStore::new(pool);
        s.migrar().await.unwrap();
        for (t, acao, st) in [
            ("acme", "login", 200),
            ("acme", "cofre.guardar", 403),
            ("outra", "login", 200),
        ] {
            s.registrar(NovoAcesso {
                tenant: t.into(),
                ator: format!("{t}:x"),
                acao: acao.into(),
                alvo: "/api/v1/x".into(),
                status: st,
            })
            .await
            .unwrap();
        }
        let acme = s.listar(Some("acme"), None, 50).await.unwrap();
        assert_eq!(acme.len(), 2);
        assert_eq!(acme[0].acao, "cofre.guardar", "mais novo primeiro");
        assert!(!acme[0].sucesso);
        assert_eq!(s.listar(None, Some("login"), 50).await.unwrap().len(), 2);
    }
}
