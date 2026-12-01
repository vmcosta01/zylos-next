-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS durable_tasks (
                id TEXT PRIMARY KEY,
                payload TEXT NOT NULL,
                state TEXT NOT NULL DEFAULT 'queued',
                lease_id TEXT,
                lease_until TEXT,
                consecutive_failures INTEGER NOT NULL DEFAULT 0,
                next_retry_at TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_tasks_state ON durable_tasks(state);
            CREATE INDEX IF NOT EXISTS idx_tasks_lease ON durable_tasks(lease_until);
            CREATE INDEX IF NOT EXISTS idx_tasks_retry ON durable_tasks(next_retry_at);
