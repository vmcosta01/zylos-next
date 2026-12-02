-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS action_audit_log (
                id TEXT PRIMARY KEY,
                bot_id TEXT NOT NULL,
                action_type TEXT NOT NULL,
                target TEXT,
                approval_status TEXT NOT NULL,
                approval_decision TEXT,
                arguments_hash TEXT NOT NULL,
                result_status TEXT,
                result_summary TEXT,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                decided_at TEXT,
                executed_at TEXT
            );

CREATE INDEX IF NOT EXISTS idx_audit_bot_date ON action_audit_log(bot_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_audit_approval ON action_audit_log(approval_status);
