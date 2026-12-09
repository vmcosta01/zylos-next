//! ApprovalStore — persistência SQLite para approval gates HITL
//!
//! Todas as operações são async via sqlx com runtime tokio.
//! Migrations devem ser aplicadas separadamente (001_initial.sql).

use crate::error::ApprovalError;
use crate::schema::*;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Tenant dos pedidos sem tenant e das regras antigas (o modo local, F16).
pub const TENANT_LOCAL: &str = "local";

/// Filtro SQL de tenant dos pedidos: `?` duas vezes, com o tenant do escopo ou `NULL`.
const DO_TENANT: &str = "(? IS NULL OR COALESCE(tenant, 'local') = ?)";

/// Store para operações CRUD de approvals e regras
///
/// F16: [`ApprovalStore::do_tenant`] devolve o mesmo store preso a um tenant: pedidos e
/// regras de outro tenant somem (como se não existissem). Sem escopo, os pedidos de todos
/// os tenants aparecem (a vigia de prazos usa assim) e as regras são as do tenant local.
#[derive(Clone)]
pub struct ApprovalStore {
    pool: SqlitePool,
    tenant: Option<String>,
}

impl ApprovalStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool, tenant: None }
    }

    /// Instante confiável para validades e expirações (F39.49): o relógio do sistema, mas
    /// nunca antes da maior marca já gravada no banco. Voltar o relógio não ressuscita
    /// aprovação vencida nem estica regra com prazo.
    pub async fn agora(&self) -> Result<chrono::DateTime<chrono::Utc>, ApprovalError> {
        let (agora, retrocesso) =
            crate::relogio::agora_confiavel(&self.pool, chrono::Utc::now()).await?;
        if let Some(r) = retrocesso {
            tracing::warn!(
                segundos = r.segundos(),
                relogio = %r.relogio,
                maior_visto = %r.maior_visto,
                "o relógio do sistema voltou no tempo; aprovações usam a maior marca já vista"
            );
        }
        Ok(agora)
    }

    /// O store preso a um tenant.
    pub fn do_tenant(&self, tenant: &str) -> Self {
        Self {
            pool: self.pool.clone(),
            tenant: Some(tenant.to_string()),
        }
    }

    /// O tenant das regras: o do escopo, senão o local.
    fn tenant_regras(&self) -> &str {
        self.tenant.as_deref().unwrap_or(TENANT_LOCAL)
    }

    /// Conecta ao banco SQLite no path fornecido (ex: `sqlite:data/approvals.db` ou `sqlite::memory:`).
    /// O chamador deve garantir que o diretório pai existe antes de chamar.
    pub async fn connect(path: &str) -> Result<Self, ApprovalError> {
        use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
        use std::str::FromStr;

        let options = SqliteConnectOptions::from_str(path)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal);

        // Em memória, cada conexão do pool é um banco diferente: uma conexão só,
        // que nunca é fechada, para a vigia de prazos e as rotas verem as mesmas linhas.
        let pool = if path.contains(":memory:") {
            sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(1)
                .idle_timeout(None)
                .max_lifetime(None)
                .connect_with(options)
                .await?
        } else {
            SqlitePool::connect_with(options).await?
        };

        Ok(Self { pool, tenant: None })
    }

    /// Cria nova requisição de aprovação pendente
    pub async fn create(&self, req: CreateApprovalRequest) -> Result<String, ApprovalError> {
        let id = Uuid::new_v4().to_string();
        let instante = self.agora().await?;
        let now = instante.to_rfc3339();

        // Validar action_category
        if ActionCategory::parse(&req.action_category).is_none() {
            return Err(ApprovalError::InvalidCategory(req.action_category));
        }

        let expires_at = req.expires_in_seconds.map(|secs| {
            let expiry = instante + chrono::Duration::seconds(secs as i64);
            expiry.to_rfc3339()
        });

        let hash = req.hash_equivalencia.clone().unwrap_or_else(|| {
            crate::politica::hash_do_pedido(
                &req.bot_id,
                &req.tool_name,
                &req.action_category,
                &req.arguments_json,
            )
        });
        let motivos = if req.motivos.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&req.motivos).unwrap_or_else(|_| "[]".into()))
        };

        sqlx::query(
            "INSERT INTO approval_requests (id, bot_id, tool_name, action_category, summary, arguments_json, status, created_at, expires_at, tenant, dono, execucao_id, passo, hash_equivalencia, motivos_json, nivel, canal_origem) VALUES (?, ?, ?, ?, ?, ?, 'pending', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(&req.bot_id)
        .bind(&req.tool_name)
        .bind(&req.action_category)
        .bind(&req.summary)
        .bind(&req.arguments_json)
        .bind(&now)
        .bind(&expires_at)
        .bind(req.tenant.as_ref().or(self.tenant.as_ref()))
        .bind(&req.dono)
        .bind(&req.execucao_id)
        .bind(req.passo)
        .bind(&hash)
        .bind(&motivos)
        .bind(&req.nivel)
        .bind(req.canal_origem.map(|c| c.as_str()))
        .execute(&self.pool)
        .await?;

        tracing::info!(
            approval_id = %id,
            bot_id = %req.bot_id,
            tool = %req.tool_name,
            "Created approval request"
        );

        Ok(id)
    }

    /// Busca requisição por ID
    pub async fn get(&self, id: &str) -> Result<ApprovalRequest, ApprovalError> {
        let row = sqlx::query_as::<_, ApprovalRequest>(sqlx::AssertSqlSafe(format!(
            "SELECT * FROM approval_requests WHERE id = ? AND {DO_TENANT}"
        )))
        .bind(id)
        .bind(&self.tenant)
        .bind(&self.tenant)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| ApprovalError::NotFound(id.to_string()))?;

        Ok(row)
    }

    /// Busca requisição pendente por ID (retorna erro se não estiver pending)
    pub async fn get_pending(&self, id: &str) -> Result<ApprovalRequest, ApprovalError> {
        let req = self.get(id).await?;

        if req.status == "expired" {
            return Err(ApprovalError::Expired(id.to_string()));
        }
        if !req.is_pending() {
            return Err(ApprovalError::AlreadyDecided(id.to_string()));
        }

        if req.is_expired_em(self.agora().await?) {
            // Atualizar status para expired
            sqlx::query("UPDATE approval_requests SET status = 'expired' WHERE id = ?")
                .bind(id)
                .execute(&self.pool)
                .await?;
            return Err(ApprovalError::Expired(id.to_string()));
        }

        Ok(req)
    }

    /// Lista todas as requisições pendentes (não expiradas)
    pub async fn list_pending(&self) -> Result<Vec<ApprovalRequest>, ApprovalError> {
        let now = self.agora().await?.to_rfc3339();
        let rows = sqlx::query_as::<_, ApprovalRequest>(
            sqlx::AssertSqlSafe(format!("SELECT * FROM approval_requests WHERE status = 'pending' AND (expires_at IS NULL OR expires_at > ?) AND {DO_TENANT} ORDER BY created_at ASC"))
        )
        .bind(&now)
        .bind(&self.tenant)
        .bind(&self.tenant)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    /// Pendentes com este hash de equivalência, os mais antigos primeiro (F15.7).
    pub async fn pendentes_equivalentes(
        &self,
        hash: &str,
    ) -> Result<Vec<ApprovalRequest>, ApprovalError> {
        Ok(
            sqlx::query_as::<_, ApprovalRequest>(sqlx::AssertSqlSafe(format!(
            "SELECT * FROM approval_requests WHERE status = 'pending' AND hash_equivalencia = ? \
             AND (expires_at IS NULL OR expires_at > ?) AND {DO_TENANT} ORDER BY created_at ASC"
        )))
            .bind(hash)
            .bind(self.agora().await?.to_rfc3339())
            .bind(&self.tenant)
            .bind(&self.tenant)
            .fetch_all(&self.pool)
            .await?,
        )
    }

    /// Pendentes agrupados por hash de equivalência (F15.7): os grupos maiores
    /// primeiro e, no empate, o que espera há mais tempo. Pedidos sem hash ficam
    /// cada um no seu grupo.
    pub async fn grupos_pendentes(&self) -> Result<Vec<GrupoEquivalente>, ApprovalError> {
        let mut grupos: Vec<GrupoEquivalente> = Vec::new();
        for p in self.list_pending().await? {
            let chave = p.hash_equivalencia.clone().unwrap_or_else(|| p.id.clone());
            match grupos.iter_mut().find(|g| g.hash_equivalencia == chave) {
                Some(g) => g.ids.push(p.id),
                None => grupos.push(GrupoEquivalente {
                    hash_equivalencia: chave,
                    bot_id: p.bot_id,
                    tool_name: p.tool_name,
                    action_category: p.action_category,
                    summary: p.summary,
                    mais_antigo: p.created_at,
                    ids: vec![p.id],
                }),
            }
        }
        grupos.sort_by(|a, b| {
            b.ids
                .len()
                .cmp(&a.ids.len())
                .then_with(|| a.mais_antigo.cmp(&b.mais_antigo))
        });
        Ok(grupos)
    }

    /// Registra decisão do usuário
    pub async fn decide(
        &self,
        id: &str,
        decision: ApprovalDecision,
        refuse_reason: Option<String>,
    ) -> Result<String, ApprovalError> {
        self.decidir(id, decision, refuse_reason, None).await
    }

    /// Lista pedidos por estado (`pending`, `approved`, `refused`, `expired`), os mais
    /// novos primeiro. `None` lista todos.
    pub async fn listar(
        &self,
        status: Option<&str>,
        limite: i64,
    ) -> Result<Vec<ApprovalRequest>, ApprovalError> {
        if status == Some("pending") {
            return self.list_pending().await;
        }
        let rows = sqlx::query_as::<_, ApprovalRequest>(
            "SELECT * FROM approval_requests WHERE (?1 IS NULL OR status = ?1) \
             AND (?3 IS NULL OR COALESCE(tenant, 'local') = ?3) ORDER BY created_at DESC LIMIT ?2",
        )
        .bind(status)
        .bind(limite)
        .bind(&self.tenant)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Registra a decisão e quem decidiu. Retorna o instante da decisão.
    /// `AllowAlways` cria a regra padrão: este bot, esta ferramenta, sem validade.
    pub async fn decidir(
        &self,
        id: &str,
        decision: ApprovalDecision,
        refuse_reason: Option<String>,
        decidido_por: Option<&str>,
    ) -> Result<String, ApprovalError> {
        self.decidir_com_regra(id, decision, refuse_reason, decidido_por, None)
            .await
    }

    /// Como [`Self::decidir`], com a regra a lembrar (F15.5). Com `AllowAlways` e
    /// `regra = None`, lembra para este bot e esta ferramenta. Ferramenta e categoria
    /// da regra vêm sempre do pedido.
    pub async fn decidir_com_regra(
        &self,
        id: &str,
        decision: ApprovalDecision,
        refuse_reason: Option<String>,
        decidido_por: Option<&str>,
        regra: Option<crate::regras::NovaRegra>,
    ) -> Result<String, ApprovalError> {
        // Verificar se existe e está pendente
        let req = self.get_pending(id).await?;

        let now = self.agora().await?.to_rfc3339();
        let status = match decision {
            ApprovalDecision::Refuse => "refused",
            _ => "approved",
        };

        let feito = sqlx::query(
            "UPDATE approval_requests SET status = ?, decision = ?, refuse_reason = ?, decided_at = ?, decidido_por = ? WHERE id = ? AND status = 'pending'"
        )
        .bind(status)
        .bind(decision.as_str())
        .bind(&refuse_reason)
        .bind(&now)
        .bind(decidido_por)
        .bind(id)
        .execute(&self.pool)
        .await?;
        // Duas decisões ao mesmo tempo: só a primeira grava.
        if feito.rows_affected() == 0 {
            return Err(ApprovalError::AlreadyDecided(id.to_string()));
        }

        // Se allow_always, criar regra persistente
        if decision == ApprovalDecision::AllowAlways {
            let mut nova = regra.unwrap_or(crate::regras::NovaRegra {
                bot_id: Some(req.bot_id.clone()),
                ..Default::default()
            });
            nova.tool_name = req.tool_name.clone();
            nova.action_category = req.action_category.clone();
            if nova.criado_por.is_none() {
                nova.criado_por = decidido_por.map(str::to_string);
            }
            let tenant = req
                .tenant
                .clone()
                .unwrap_or_else(|| TENANT_LOCAL.to_string());
            match self.do_tenant(&tenant).criar_regra(&nova).await {
                Ok(rule_id) => tracing::info!(
                    rule_id = %rule_id,
                    bot_id = %req.bot_id,
                    tool = %req.tool_name,
                    "Created persistent approval rule"
                ),
                Err(e) => tracing::warn!(error = %e, "Failed to create approval rule"),
            }
        }

        tracing::info!(
            approval_id = %id,
            decision = %decision.as_str(),
            "Approval decided"
        );

        Ok(now)
    }

    /// Marca como expirados os pedidos pendentes cujo prazo venceu e os devolve
    /// (F15.6). Cada pedido sai daqui uma vez só: quem chama avisa a execução e o cockpit.
    pub async fn expirar_vencidos(&self) -> Result<Vec<ApprovalRequest>, ApprovalError> {
        let agora = self.agora().await?.to_rfc3339();
        Ok(sqlx::query_as::<_, ApprovalRequest>(
            "UPDATE approval_requests SET status = 'expired', decided_at = ?1, refuse_reason = 'negado por tempo' \
             WHERE status = 'pending' AND expires_at IS NOT NULL AND expires_at <= ?1 RETURNING *",
        )
        .bind(&agora)
        .fetch_all(&self.pool)
        .await?)
    }

    /// Pedidos pendentes que já passaram da metade do prazo e ainda não tiveram
    /// lembrete. Marca o lembrete, então cada pedido sai daqui uma vez só (F15.6).
    pub async fn lembretes_devidos(&self) -> Result<Vec<ApprovalRequest>, ApprovalError> {
        let agora = self.agora().await?.to_rfc3339();
        Ok(sqlx::query_as::<_, ApprovalRequest>(
            "UPDATE approval_requests SET lembrete_em = ?1 \
             WHERE status = 'pending' AND lembrete_em IS NULL AND expires_at IS NOT NULL \
             AND julianday(?1) >= (julianday(created_at) + julianday(expires_at)) / 2 RETURNING *",
        )
        .bind(&agora)
        .fetch_all(&self.pool)
        .await?)
    }

    /// Lista regras persistentes para um bot
    pub async fn list_rules(&self, bot_id: &str) -> Result<Vec<ApprovalRule>, ApprovalError> {
        let rows = sqlx::query_as::<_, ApprovalRule>(
            "SELECT * FROM approval_rules WHERE bot_id = ? AND tenant = ? AND revogada_em IS NULL AND (expira_em IS NULL OR expira_em > ?) ORDER BY created_at DESC",
        )
        .bind(bot_id)
        .bind(self.tenant_regras())
        .bind(self.agora().await?.to_rfc3339())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    /// Verifica se existe regra allow-always para bot+tool+category
    pub async fn has_allow_always_rule(
        &self,
        bot_id: &str,
        tool_name: &str,
        action_category: &str,
    ) -> Result<bool, ApprovalError> {
        Ok(self
            .find_allow_always_rule(bot_id, tool_name, action_category)
            .await?
            .is_some())
    }

    /// Lista todas as regras persistentes (tela de permissões do cockpit).
    pub async fn list_all_rules(&self) -> Result<Vec<ApprovalRule>, ApprovalError> {
        let rows = sqlx::query_as::<_, ApprovalRule>(
            "SELECT * FROM approval_rules WHERE tenant = ? AND revogada_em IS NULL AND (expira_em IS NULL OR expira_em > ?) ORDER BY created_at DESC",
        )
        .bind(self.tenant_regras())
        .bind(self.agora().await?.to_rfc3339())
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Regra "sempre permitir" que cobre bot + ferramenta + categoria, se existir.
    pub async fn find_allow_always_rule(
        &self,
        bot_id: &str,
        tool_name: &str,
        action_category: &str,
    ) -> Result<Option<ApprovalRule>, ApprovalError> {
        self.regra_que_cobre(bot_id, tool_name, action_category, "{}")
            .await
    }

    /// A regra ativa (não revogada, não vencida) que cobre este pedido, se houver:
    /// do bot ou de todos os bots, mesma ferramenta e categoria, e alvo contido nos
    /// argumentos (F15.5).
    pub async fn regra_que_cobre(
        &self,
        bot_id: &str,
        tool_name: &str,
        action_category: &str,
        argumentos_json: &str,
    ) -> Result<Option<ApprovalRule>, ApprovalError> {
        let agora = self.agora().await?.to_rfc3339();
        let candidatas = sqlx::query_as::<_, ApprovalRule>(
            "SELECT * FROM approval_rules WHERE (bot_id = ? OR bot_id = ?) AND tool_name = ? AND action_category = ? \
             AND decision = 'allow_always' AND revogada_em IS NULL AND (expira_em IS NULL OR expira_em > ?) \
             AND tenant = ? ORDER BY created_at ASC",
        )
        .bind(bot_id)
        .bind(crate::regras::TODOS_OS_BOTS)
        .bind(tool_name)
        .bind(action_category)
        .bind(&agora)
        .bind(self.tenant_regras())
        .fetch_all(&self.pool)
        .await?;
        let args: serde_json::Value =
            serde_json::from_str(argumentos_json).unwrap_or(serde_json::Value::Null);
        Ok(candidatas.into_iter().find(|r| {
            let alvo = r
                .arguments_pattern
                .as_deref()
                .and_then(|p| serde_json::from_str(p).ok())
                .unwrap_or(serde_json::Value::Null);
            crate::regras::alvo_cobre(&alvo, &args)
        }))
    }

    /// Cria uma regra "sempre permitir". Devolve o id. A mesma regra (bot, ferramenta,
    /// categoria e alvo) criada de novo volta a valer, com a validade e o criador novos.
    pub async fn criar_regra(
        &self,
        nova: &crate::regras::NovaRegra,
    ) -> Result<String, ApprovalError> {
        let agora = self.agora().await?;
        let expira = nova
            .validade_dias
            .map(|d| (agora + chrono::Duration::days(i64::from(d))).to_rfc3339());
        let alvo = nova
            .alvo
            .as_ref()
            .filter(|a| !a.is_null() && a.as_object().is_none_or(|o| !o.is_empty()))
            .map(|a| a.to_string());
        let bot = nova
            .bot_id
            .clone()
            .unwrap_or_else(|| crate::regras::TODOS_OS_BOTS.to_string());
        // Mesmo bot, ferramenta, categoria e alvo: reaproveita a linha (UNIQUE não
        // pega alvo nulo, então a busca é explícita).
        let existente: Option<(String,)> = sqlx::query_as(
            "SELECT id FROM approval_rules WHERE bot_id = ? AND tool_name = ? AND action_category = ? AND arguments_pattern IS ? AND tenant = ?",
        )
        .bind(&bot)
        .bind(&nova.tool_name)
        .bind(&nova.action_category)
        .bind(&alvo)
        .bind(self.tenant_regras())
        .fetch_optional(&self.pool)
        .await?;
        let criado_por = nova.criado_por.clone().unwrap_or_else(|| "user".into());
        if let Some((id,)) = existente {
            sqlx::query(
                "UPDATE approval_rules SET decision = 'allow_always', created_at = ?, created_by = ?, expira_em = ?, revogada_em = NULL, revogada_por = NULL WHERE id = ?",
            )
            .bind(agora.to_rfc3339())
            .bind(&criado_por)
            .bind(&expira)
            .bind(&id)
            .execute(&self.pool)
            .await?;
            return Ok(id);
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO approval_rules (id, bot_id, tool_name, action_category, arguments_pattern, decision, created_at, created_by, expira_em, tenant) VALUES (?, ?, ?, ?, ?, 'allow_always', ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&bot)
        .bind(&nova.tool_name)
        .bind(&nova.action_category)
        .bind(&alvo)
        .bind(agora.to_rfc3339())
        .bind(&criado_por)
        .bind(&expira)
        .bind(self.tenant_regras())
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    /// Revoga uma regra: ela para de aprovar, mas fica no histórico com quem revogou.
    pub async fn revogar_regra(
        &self,
        rule_id: &str,
        revogada_por: Option<&str>,
    ) -> Result<(), ApprovalError> {
        let r = sqlx::query(
            "UPDATE approval_rules SET revogada_em = ?, revogada_por = ? WHERE id = ? AND revogada_em IS NULL AND tenant = ?",
        )
        .bind(self.agora().await?.to_rfc3339())
        .bind(revogada_por)
        .bind(rule_id)
        .bind(self.tenant_regras())
        .execute(&self.pool)
        .await?;
        if r.rows_affected() == 0 {
            return Err(ApprovalError::NotFound(format!("rule:{rule_id}")));
        }
        Ok(())
    }

    /// Todas as regras, inclusive revogadas e vencidas (histórico da tela de regras).
    pub async fn historico_de_regras(&self) -> Result<Vec<ApprovalRule>, ApprovalError> {
        Ok(sqlx::query_as::<_, ApprovalRule>(
            "SELECT * FROM approval_rules WHERE tenant = ? ORDER BY created_at DESC",
        )
        .bind(self.tenant_regras())
        .fetch_all(&self.pool)
        .await?)
    }

    /// Aprova um pedido pendente por causa de uma regra, sem perguntar à pessoa.
    /// O recibo guarda `{"auto":true,"rule_id":...}` para a aba Activity listar e permitir revogar.
    pub async fn auto_resolve(&self, id: &str, rule_id: &str) -> Result<String, ApprovalError> {
        self.get_pending(id).await?;
        let now = self.agora().await?.to_rfc3339();
        let receipt = serde_json::json!({ "auto": true, "rule_id": rule_id }).to_string();
        sqlx::query(
            "UPDATE approval_requests SET status = 'approved', decision = 'allow_always', decided_at = ?, receipt_json = ? WHERE id = ?",
        )
        .bind(&now)
        .bind(&receipt)
        .bind(id)
        .execute(&self.pool)
        .await?;
        tracing::info!(approval_id = %id, rule_id = %rule_id, "Approval resolved by rule");
        Ok(now)
    }

    /// Pedidos resolvidos por regra, do mais novo para o mais antigo.
    pub async fn list_auto_resolved(
        &self,
        limit: i64,
    ) -> Result<Vec<ApprovalRequest>, ApprovalError> {
        let rows = sqlx::query_as::<_, ApprovalRequest>(
            sqlx::AssertSqlSafe(format!("SELECT * FROM approval_requests WHERE receipt_json LIKE '%\"auto\":true%' AND {DO_TENANT} ORDER BY decided_at DESC LIMIT ?")),
        )
        .bind(&self.tenant)
        .bind(&self.tenant)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Remove regra persistente
    pub async fn delete_rule(&self, rule_id: &str) -> Result<(), ApprovalError> {
        // Revogar, não apagar: a regra fica no histórico (F15.5).
        self.revogar_regra(rule_id, None).await?;
        tracing::info!(rule_id = %rule_id, "Revoked approval rule");
        Ok(())
    }

    /// Salva receipt JSON para sobrevivência a refresh
    pub async fn save_receipt(&self, id: &str, receipt_json: &str) -> Result<(), ApprovalError> {
        sqlx::query("UPDATE approval_requests SET receipt_json = ? WHERE id = ?")
            .bind(receipt_json)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Aplica migrations SQL manualmente (statements individuais para sqlx SQLite)
    pub async fn run_migrations(&self) -> Result<(), ApprovalError> {
        // Statement 1: approval_requests table
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS approval_requests (
                id TEXT PRIMARY KEY,
                bot_id TEXT NOT NULL,
                tool_name TEXT NOT NULL,
                action_category TEXT NOT NULL,
                summary TEXT NOT NULL,
                arguments_json TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending',
                decision TEXT,
                refuse_reason TEXT,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                decided_at TEXT,
                expires_at TEXT,
                receipt_json TEXT
            )",
        )
        .execute(&self.pool)
        .await?;

        // Colunas do tipo canônico (F15.1). Bancos antigos ganham as colunas aqui.
        let existentes: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info('approval_requests')")
                .fetch_all(&self.pool)
                .await?;
        for (coluna, tipo) in [
            ("tenant", "TEXT"),
            ("dono", "TEXT"),
            ("execucao_id", "TEXT"),
            ("passo", "INTEGER"),
            ("hash_equivalencia", "TEXT"),
            ("motivos_json", "TEXT"),
            ("nivel", "TEXT"),
            ("canal_origem", "TEXT"),
            ("decidido_por", "TEXT"),
            ("lembrete_em", "TEXT"),
        ] {
            if !existentes.iter().any(|c| c == coluna) {
                // Dois processos migrando o mesmo banco ao mesmo tempo: o segundo
                // acha a coluna já criada pelo primeiro, e isso não é erro.
                if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(format!(
                    "ALTER TABLE approval_requests ADD COLUMN {coluna} {tipo}"
                )))
                .execute(&self.pool)
                .await
                {
                    if !e.to_string().contains("duplicate column name") {
                        return Err(e.into());
                    }
                }
            }
        }
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_approval_hash ON approval_requests(hash_equivalencia) WHERE status = 'pending'",
        )
        .execute(&self.pool)
        .await?;

        // Statement 2: idx_approval_bot_status
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_approval_bot_status ON approval_requests(bot_id, status)"
        )
        .execute(&self.pool)
        .await?;

        // Statement 3: idx_approval_created
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_approval_created ON approval_requests(created_at)",
        )
        .execute(&self.pool)
        .await?;

        // Statement 4: idx_approval_pending (partial index)
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_approval_pending ON approval_requests(status) WHERE status = 'pending'"
        )
        .execute(&self.pool)
        .await?;

        // Statement 5: approval_rules table
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS approval_rules (
                id TEXT PRIMARY KEY,
                bot_id TEXT NOT NULL,
                tool_name TEXT NOT NULL,
                action_category TEXT NOT NULL,
                arguments_pattern TEXT,
                decision TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                created_by TEXT NOT NULL DEFAULT 'user',
                UNIQUE(bot_id, tool_name, action_category, arguments_pattern)
            )",
        )
        .execute(&self.pool)
        .await?;

        // Statement 6: idx_approval_rules_lookup
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_approval_rules_lookup ON approval_rules(bot_id, tool_name, action_category)"
        )
        .execute(&self.pool)
        .await?;

        // Regras lembradas (F15.5): validade e revogação.
        let colunas_regras: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info('approval_rules')")
                .fetch_all(&self.pool)
                .await?;
        for coluna in ["expira_em", "revogada_em", "revogada_por"] {
            if !colunas_regras.iter().any(|c| c == coluna) {
                if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(format!(
                    "ALTER TABLE approval_rules ADD COLUMN {coluna} TEXT"
                )))
                .execute(&self.pool)
                .await
                {
                    if !e.to_string().contains("duplicate column name") {
                        return Err(e.into());
                    }
                }
            }
        }

        // F16: regras por tenant. A tabela antiga tinha UNIQUE sem tenant (dois tenants não
        // poderiam ter a mesma regra), então é refeita com o tenant na chave.
        let tem_tenant: bool = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM pragma_table_info('approval_rules') WHERE name = 'tenant'",
        )
        .fetch_one(&self.pool)
        .await?
            > 0;
        if !tem_tenant {
            let mut tx = self.pool.begin().await?;
            sqlx::query(
                "CREATE TABLE approval_rules_f16 (
                    id TEXT PRIMARY KEY,
                    bot_id TEXT NOT NULL,
                    tool_name TEXT NOT NULL,
                    action_category TEXT NOT NULL,
                    arguments_pattern TEXT,
                    decision TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                    created_by TEXT NOT NULL DEFAULT 'user',
                    expira_em TEXT,
                    revogada_em TEXT,
                    revogada_por TEXT,
                    tenant TEXT NOT NULL DEFAULT 'local',
                    UNIQUE(tenant, bot_id, tool_name, action_category, arguments_pattern)
                )",
            )
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO approval_rules_f16 (id, bot_id, tool_name, action_category, arguments_pattern, \
                 decision, created_at, created_by, expira_em, revogada_em, revogada_por) \
                 SELECT id, bot_id, tool_name, action_category, arguments_pattern, decision, created_at, \
                 created_by, expira_em, revogada_em, revogada_por FROM approval_rules",
            )
            .execute(&mut *tx)
            .await?;
            sqlx::query("DROP TABLE approval_rules")
                .execute(&mut *tx)
                .await?;
            sqlx::query("ALTER TABLE approval_rules_f16 RENAME TO approval_rules")
                .execute(&mut *tx)
                .await?;
            sqlx::query(
                "CREATE INDEX IF NOT EXISTS idx_approval_rules_lookup ON approval_rules(tenant, bot_id, tool_name, action_category)",
            )
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
        }

        tracing::info!("Approval migrations applied successfully");
        Ok(())
    }
}

/// Pedidos pendentes que são "a mesma coisa" (mesmo hash de equivalência) e podem
/// ser decididos de uma vez (F15.7).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GrupoEquivalente {
    pub hash_equivalencia: String,
    pub bot_id: String,
    pub tool_name: String,
    pub action_category: String,
    /// Resumo do pedido mais antigo do grupo.
    pub summary: String,
    pub mais_antigo: String,
    /// Os pedidos do grupo, o mais antigo primeiro.
    pub ids: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn setup_test_store() -> ApprovalStore {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let store = ApprovalStore::new(pool);
        store.run_migrations().await.unwrap();
        store
    }

    /// F39.49: com a marca no futuro (relógio voltado), aprovação vencida segue vencida.
    #[tokio::test]
    async fn relogio_voltado_nao_ressuscita_aprovacao_vencida() {
        let store = setup_test_store().await;
        let id = store
            .create(CreateApprovalRequest {
                expires_in_seconds: Some(3600),
                ..sample_request()
            })
            .await
            .unwrap();
        // O relógio já esteve 2 h à frente; agora "voltou" para o horário real.
        crate::relogio::gravar_marca(&store.pool, chrono::Utc::now() + chrono::Duration::hours(2))
            .await
            .unwrap();
        let err = store.get_pending(&id).await.unwrap_err();
        assert!(err.is_expired(), "devia estar vencida: {err:?}");
        assert!(store.agora().await.unwrap() > chrono::Utc::now() + chrono::Duration::minutes(119));
    }

    fn sample_request() -> CreateApprovalRequest {
        CreateApprovalRequest {
            bot_id: "bot-1".into(),
            tool_name: "send_email".into(),
            action_category: "send_message".into(),
            summary: "Send email to client@example.com".into(),
            arguments_json: r#"{"to":"client@example.com","subject":"Test"}"#.into(),
            expires_in_seconds: None,
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn campos_do_tipo_canonico_vao_e_voltam() {
        let store = setup_test_store().await;
        let id = store
            .create(CreateApprovalRequest {
                tenant: Some("t1".into()),
                dono: Some("victor".into()),
                execucao_id: Some("exec-1".into()),
                passo: Some(3),
                motivos: vec![
                    MotivoAprovacao::Risco { nivel: 4 },
                    MotivoAprovacao::Egress {
                        detalhe: "cpf".into(),
                    },
                ],
                nivel: Some(crate::politica::Nivel::Padrao.as_str().into()),
                canal_origem: Some(CanalAprovacao::Desktop),
                ..sample_request()
            })
            .await
            .unwrap();
        let r = store.get(&id).await.unwrap();
        assert_eq!(r.tenant.as_deref(), Some("t1"));
        assert_eq!(r.dono.as_deref(), Some("victor"));
        assert_eq!(r.execucao_id.as_deref(), Some("exec-1"));
        assert_eq!(r.passo, Some(3));
        assert_eq!(r.motivos().len(), 2);
        assert_eq!(r.canal_origem_enum(), Some(CanalAprovacao::Desktop));
        // Sem hash informado, o store calcula; o mesmo pedido dá o mesmo hash.
        let outro = store.create(sample_request()).await.unwrap();
        let o = store.get(&outro).await.unwrap();
        assert_eq!(r.hash_equivalencia, o.hash_equivalencia);
        assert_eq!(r.hash_equivalencia.as_deref().map(str::len), Some(64));
    }

    #[tokio::test]
    async fn banco_antigo_ganha_as_colunas_novas() {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        // Tabela como era antes da F15.
        sqlx::query(
            "CREATE TABLE approval_requests (id TEXT PRIMARY KEY, bot_id TEXT NOT NULL, tool_name TEXT NOT NULL, action_category TEXT NOT NULL, summary TEXT NOT NULL, arguments_json TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'pending', decision TEXT, refuse_reason TEXT, created_at TEXT NOT NULL, decided_at TEXT, expires_at TEXT, receipt_json TEXT)",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO approval_requests (id, bot_id, tool_name, action_category, summary, arguments_json, created_at) VALUES ('velho', 'b', 't', 'low_risk', 's', '{}', '2026-01-01T00:00:00Z')")
            .execute(&pool)
            .await
            .unwrap();
        let store = ApprovalStore::new(pool);
        store.run_migrations().await.unwrap();
        // Rodar de novo não quebra.
        store.run_migrations().await.unwrap();
        let r = store.get("velho").await.unwrap();
        assert!(r.tenant.is_none() && r.hash_equivalencia.is_none());
        assert!(r.motivos().is_empty());
        let novo = store.create(sample_request()).await.unwrap();
        assert!(store.get(&novo).await.unwrap().hash_equivalencia.is_some());
    }

    #[tokio::test]
    async fn cada_tenant_ve_os_seus_pedidos_e_as_suas_regras() {
        let raiz = setup_test_store().await;
        let acme = raiz.do_tenant("acme");
        let outra = raiz.do_tenant("outra");
        let id = acme.create(sample_request()).await.unwrap();
        let antigo = raiz.create(sample_request()).await.unwrap();
        assert_eq!(acme.get(&id).await.unwrap().tenant.as_deref(), Some("acme"));

        // Outro tenant não acha, não lista e não decide.
        assert!(matches!(
            outra.get(&id).await,
            Err(ApprovalError::NotFound(_))
        ));
        assert!(outra.list_pending().await.unwrap().is_empty());
        assert!(outra.listar(None, 50).await.unwrap().is_empty());
        assert!(outra.grupos_pendentes().await.unwrap().is_empty());
        assert!(matches!(
            outra.decide(&id, ApprovalDecision::AllowOnce, None).await,
            Err(ApprovalError::NotFound(_))
        ));
        // O pedido sem tenant é do local; a raiz vê todos.
        assert_eq!(
            raiz.do_tenant("local").list_pending().await.unwrap()[0].id,
            antigo
        );
        assert_eq!(acme.list_pending().await.unwrap().len(), 1);
        assert_eq!(raiz.list_pending().await.unwrap().len(), 2);

        // "Sempre permitir" no acme cria a regra só no acme.
        acme.decide(&id, ApprovalDecision::AllowAlways, None)
            .await
            .unwrap();
        let regra = acme.list_all_rules().await.unwrap();
        assert_eq!(regra.len(), 1);
        assert_eq!(regra[0].tenant, "acme");
        assert!(outra.list_all_rules().await.unwrap().is_empty());
        assert!(raiz.list_all_rules().await.unwrap().is_empty());
        let args = r#"{"to":"client@example.com","subject":"Test"}"#;
        assert!(outra
            .regra_que_cobre("bot-1", "send_email", "send_message", args)
            .await
            .unwrap()
            .is_none());
        assert!(acme
            .regra_que_cobre("bot-1", "send_email", "send_message", args)
            .await
            .unwrap()
            .is_some());
        // A mesma regra pode existir em outro tenant; revogar de fora não acha.
        let nova = crate::regras::NovaRegra {
            bot_id: Some("bot-1".into()),
            tool_name: "send_email".into(),
            action_category: "send_message".into(),
            ..Default::default()
        };
        outra.criar_regra(&nova).await.unwrap();
        assert!(matches!(
            outra.revogar_regra(&regra[0].id, None).await,
            Err(ApprovalError::NotFound(_))
        ));
        assert_eq!(acme.list_all_rules().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn regras_antigas_ficam_no_tenant_local() {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        // Tabela de regras como era antes da F16 (UNIQUE sem tenant).
        sqlx::query(
            "CREATE TABLE approval_rules (id TEXT PRIMARY KEY, bot_id TEXT NOT NULL, tool_name TEXT NOT NULL, action_category TEXT NOT NULL, arguments_pattern TEXT, decision TEXT NOT NULL, created_at TEXT NOT NULL, created_by TEXT NOT NULL DEFAULT 'user', expira_em TEXT, revogada_em TEXT, revogada_por TEXT, UNIQUE(bot_id, tool_name, action_category, arguments_pattern))",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO approval_rules (id, bot_id, tool_name, action_category, arguments_pattern, decision, created_at) VALUES ('velha', 'b', 't', 'low_risk', '{\"para\":\"x\"}', 'allow_always', '2026-01-01T00:00:00Z')")
            .execute(&pool)
            .await
            .unwrap();
        let store = ApprovalStore::new(pool);
        store.run_migrations().await.unwrap();
        store.run_migrations().await.unwrap();
        let r = store.list_all_rules().await.unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].id.as_str(), r[0].tenant.as_str()), ("velha", "local"));
        // A mesma regra (com alvo) agora cabe em outro tenant.
        let nova = crate::regras::NovaRegra {
            bot_id: Some("b".into()),
            tool_name: "t".into(),
            action_category: "low_risk".into(),
            alvo: Some(serde_json::json!({"para": "x"})),
            ..Default::default()
        };
        let id = store.do_tenant("acme").criar_regra(&nova).await.unwrap();
        assert_ne!(id, "velha");
    }

    #[tokio::test]
    async fn test_create_and_get() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();

        let req = store.get(&id).await.unwrap();
        assert_eq!(req.bot_id, "bot-1");
        assert_eq!(req.tool_name, "send_email");
        assert_eq!(req.status, "pending");
        assert!(req.decision.is_none());
    }

    #[tokio::test]
    async fn test_decide_allow_once() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();

        let decided_at = store
            .decide(&id, ApprovalDecision::AllowOnce, None)
            .await
            .unwrap();

        let req = store.get(&id).await.unwrap();
        assert_eq!(req.status, "approved");
        assert_eq!(req.decision.as_deref(), Some("allow_once"));
        assert!(req.decided_at.is_some());
        assert!(!decided_at.is_empty());
    }

    #[tokio::test]
    async fn test_decide_refuse_with_reason() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();

        store
            .decide(&id, ApprovalDecision::Refuse, Some("Not authorized".into()))
            .await
            .unwrap();

        let req = store.get(&id).await.unwrap();
        assert_eq!(req.status, "refused");
        assert_eq!(req.decision.as_deref(), Some("refuse"));
        assert_eq!(req.refuse_reason.as_deref(), Some("Not authorized"));
    }

    #[tokio::test]
    async fn test_decide_allow_always_creates_rule() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();

        store
            .decide(&id, ApprovalDecision::AllowAlways, None)
            .await
            .unwrap();

        let rules = store.list_rules("bot-1").await.unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].tool_name, "send_email");
        assert_eq!(rules[0].decision, "allow_always");
    }

    #[tokio::test]
    async fn test_double_decide_returns_error() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();

        store
            .decide(&id, ApprovalDecision::AllowOnce, None)
            .await
            .unwrap();

        let result = store.decide(&id, ApprovalDecision::AllowOnce, None).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("already decided"));
    }

    #[tokio::test]
    async fn test_list_pending() {
        let store = setup_test_store().await;
        let id1 = store.create(sample_request()).await.unwrap();
        let _id2 = store.create(sample_request()).await.unwrap();

        let pending = store.list_pending().await.unwrap();
        assert_eq!(pending.len(), 2);

        // Decidir uma
        store
            .decide(&id1, ApprovalDecision::AllowOnce, None)
            .await
            .unwrap();

        let pending = store.list_pending().await.unwrap();
        assert_eq!(pending.len(), 1);
    }

    #[tokio::test]
    async fn test_expired_request() {
        let store = setup_test_store().await;
        let mut req = sample_request();
        req.expires_in_seconds = Some(0); // Expira imediatamente

        let id = store.create(req).await.unwrap();

        // Pequeno delay para garantir expiração
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;

        let result = store.get_pending(&id).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().is_expired());
    }

    #[tokio::test]
    async fn test_has_allow_always_rule() {
        let store = setup_test_store().await;

        assert!(!store
            .has_allow_always_rule("bot-1", "send_email", "send_message")
            .await
            .unwrap());

        let id = store.create(sample_request()).await.unwrap();
        store
            .decide(&id, ApprovalDecision::AllowAlways, None)
            .await
            .unwrap();

        assert!(store
            .has_allow_always_rule("bot-1", "send_email", "send_message")
            .await
            .unwrap());
    }

    #[tokio::test]
    async fn test_delete_rule() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();
        store
            .decide(&id, ApprovalDecision::AllowAlways, None)
            .await
            .unwrap();

        let rules = store.list_rules("bot-1").await.unwrap();
        assert_eq!(rules.len(), 1);

        store.delete_rule(&rules[0].id).await.unwrap();

        let rules = store.list_rules("bot-1").await.unwrap();
        assert_eq!(rules.len(), 0);
    }

    #[tokio::test]
    async fn test_invalid_category_rejected() {
        let store = setup_test_store().await;
        let mut req = sample_request();
        req.action_category = "invalid_category".into();

        let result = store.create(req).await;
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid action category"));
    }

    #[tokio::test]
    async fn test_save_receipt() {
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();

        let receipt = r#"{"version":1,"decision":"allow_once","timestamp":"2026-11-11T10:00:00Z"}"#;
        store.save_receipt(&id, receipt).await.unwrap();

        let req = store.get(&id).await.unwrap();
        assert_eq!(req.receipt_json.as_deref(), Some(receipt));
    }

    #[tokio::test]
    async fn regra_com_alvo_validade_e_revogacao() {
        use crate::regras::NovaRegra;
        let store = setup_test_store().await;
        let id = store
            .criar_regra(&NovaRegra {
                bot_id: Some("bot-1".into()),
                tool_name: "github.abrir_pr".into(),
                action_category: "send_message".into(),
                alvo: Some(serde_json::json!({"repo": "zylos-next"})),
                validade_dias: Some(30),
                criado_por: Some("ana".into()),
            })
            .await
            .unwrap();
        let cobre = |bot: &'static str, args: &'static str| {
            let store = store.clone();
            async move {
                store
                    .regra_que_cobre(bot, "github.abrir_pr", "send_message", args)
                    .await
                    .unwrap()
                    .map(|r| r.id)
            }
        };
        assert_eq!(
            cobre("bot-1", r#"{"repo":"zylos-next","titulo":"x"}"#).await,
            Some(id.clone())
        );
        assert_eq!(cobre("bot-1", r#"{"repo":"outro"}"#).await, None);
        assert_eq!(cobre("bot-2", r#"{"repo":"zylos-next"}"#).await, None);
        let r = &store.list_all_rules().await.unwrap()[0];
        assert_eq!(r.created_by, "ana");
        assert!(r.expira_em.is_some());

        store.revogar_regra(&id, Some("bia")).await.unwrap();
        assert_eq!(cobre("bot-1", r#"{"repo":"zylos-next"}"#).await, None);
        assert!(store.list_all_rules().await.unwrap().is_empty());
        let h = store.historico_de_regras().await.unwrap();
        assert_eq!(h[0].revogada_por.as_deref(), Some("bia"));
        assert!(matches!(
            store.revogar_regra(&id, None).await,
            Err(ApprovalError::NotFound(_))
        ));
        // Criar de novo reativa a mesma linha.
        let id2 = store
            .criar_regra(&NovaRegra {
                bot_id: Some("bot-1".into()),
                tool_name: "github.abrir_pr".into(),
                action_category: "send_message".into(),
                alvo: Some(serde_json::json!({"repo": "zylos-next"})),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(id2, id);
        assert_eq!(cobre("bot-1", r#"{"repo":"zylos-next"}"#).await, Some(id));
    }

    #[tokio::test]
    async fn regra_de_todos_os_bots_e_regra_vencida() {
        use crate::regras::NovaRegra;
        let store = setup_test_store().await;
        store
            .criar_regra(&NovaRegra {
                bot_id: None,
                tool_name: "web.buscar".into(),
                action_category: "low_risk".into(),
                ..Default::default()
            })
            .await
            .unwrap();
        assert!(store
            .regra_que_cobre("qualquer", "web.buscar", "low_risk", "{}")
            .await
            .unwrap()
            .is_some());
        // Vencida: expira_em no passado.
        let id = store
            .criar_regra(&NovaRegra {
                bot_id: Some("b".into()),
                tool_name: "arquivo.apagar".into(),
                action_category: "delete_resource".into(),
                ..Default::default()
            })
            .await
            .unwrap();
        sqlx::query("UPDATE approval_rules SET expira_em = '2000-01-01T00:00:00Z' WHERE id = ?")
            .bind(&id)
            .execute(&store.pool)
            .await
            .unwrap();
        assert!(store
            .regra_que_cobre("b", "arquivo.apagar", "delete_resource", "{}")
            .await
            .unwrap()
            .is_none());
    }

    #[tokio::test]
    async fn decidir_com_regra_usa_ferramenta_do_pedido() {
        use crate::regras::NovaRegra;
        let store = setup_test_store().await;
        let id = store.create(sample_request()).await.unwrap();
        store
            .decidir_com_regra(
                &id,
                ApprovalDecision::AllowAlways,
                None,
                Some("ana"),
                Some(NovaRegra {
                    bot_id: None,
                    tool_name: "outra".into(),
                    validade_dias: Some(7),
                    ..Default::default()
                }),
            )
            .await
            .unwrap();
        let r = &store.list_all_rules().await.unwrap()[0];
        assert_eq!(
            (r.bot_id.as_str(), r.tool_name.as_str()),
            ("*", "send_email")
        );
        assert_eq!(r.created_by, "ana");
    }

    #[tokio::test]
    async fn pedidos_iguais_ficam_no_mesmo_grupo() {
        let store = ApprovalStore::connect("sqlite::memory:").await.unwrap();
        store.run_migrations().await.unwrap();
        let novo = |args: &str| CreateApprovalRequest {
            bot_id: "b".into(),
            tool_name: "github.abrir_pr".into(),
            action_category: "send_message".into(),
            summary: "Abrir PR".into(),
            arguments_json: args.into(),
            ..Default::default()
        };
        let mut iguais = Vec::new();
        for _ in 0..3 {
            iguais.push(store.create(novo(r#"{"repo":"z","b":1}"#)).await.unwrap());
        }
        // A ordem das chaves não muda o hash.
        iguais.push(store.create(novo(r#"{"b":1,"repo":"z"}"#)).await.unwrap());
        let outro = store.create(novo(r#"{"repo":"y"}"#)).await.unwrap();

        let grupos = store.grupos_pendentes().await.unwrap();
        assert_eq!(grupos.len(), 2);
        assert_eq!(grupos[0].ids, iguais);
        assert_eq!(grupos[1].ids, vec![outro]);
        let h = grupos[0].hash_equivalencia.clone();
        assert_eq!(store.pendentes_equivalentes(&h).await.unwrap().len(), 4);
        store
            .decide(&iguais[0], ApprovalDecision::AllowOnce, None)
            .await
            .unwrap();
        assert_eq!(store.pendentes_equivalentes(&h).await.unwrap().len(), 3);
    }

    #[tokio::test]
    async fn prazo_da_lembrete_na_metade_e_expira_uma_vez() {
        let store = setup_test_store().await;
        let id = store
            .create(CreateApprovalRequest {
                expires_in_seconds: Some(3600),
                ..sample_request()
            })
            .await
            .unwrap();
        let sem_prazo = store.create(sample_request()).await.unwrap();
        assert!(store.lembretes_devidos().await.unwrap().is_empty());
        // Criado há 40 min com prazo de 60: passou da metade.
        let criado = (chrono::Utc::now() - chrono::Duration::minutes(40)).to_rfc3339();
        let vence = (chrono::Utc::now() + chrono::Duration::minutes(20)).to_rfc3339();
        sqlx::query("UPDATE approval_requests SET created_at = ?, expires_at = ? WHERE id = ?")
            .bind(&criado)
            .bind(&vence)
            .bind(&id)
            .execute(&store.pool)
            .await
            .unwrap();
        let l = store.lembretes_devidos().await.unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].id, id);
        assert!(store.lembretes_devidos().await.unwrap().is_empty());
        assert!(store.expirar_vencidos().await.unwrap().is_empty());
        // Venceu.
        sqlx::query(
            "UPDATE approval_requests SET expires_at = '2000-01-01T00:00:00Z' WHERE id = ?",
        )
        .bind(&id)
        .execute(&store.pool)
        .await
        .unwrap();
        let x = store.expirar_vencidos().await.unwrap();
        assert_eq!(x.len(), 1);
        assert_eq!(x[0].status, "expired");
        assert_eq!(x[0].refuse_reason.as_deref(), Some("negado por tempo"));
        assert!(store.expirar_vencidos().await.unwrap().is_empty());
        assert!(matches!(
            store.decide(&id, ApprovalDecision::AllowOnce, None).await,
            Err(ApprovalError::Expired(_))
        ));
        assert_eq!(store.get(&sem_prazo).await.unwrap().status, "pending");
    }
}
