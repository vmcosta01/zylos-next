-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS model_configs (
                id TEXT PRIMARY KEY,
                bot_id TEXT NOT NULL UNIQUE,
                provider TEXT NOT NULL,
                model_id TEXT NOT NULL,
                tier_strategy TEXT NOT NULL DEFAULT 'balanced',
                reasoning_effort TEXT NOT NULL DEFAULT 'medium',
                max_tokens INTEGER,
                temperature REAL,
                is_default BOOLEAN NOT NULL DEFAULT FALSE,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
            );

CREATE INDEX IF NOT EXISTS idx_model_bot ON model_configs(bot_id);
