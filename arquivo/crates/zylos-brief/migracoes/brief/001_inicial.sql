-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS morning_briefs (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                date TEXT NOT NULL,
                content_json TEXT NOT NULL,
                delivered_at TEXT NOT NULL,
                read_at TEXT,
                items_count INTEGER NOT NULL DEFAULT 0,
                needs_you_count INTEGER NOT NULL DEFAULT 0,
                UNIQUE(user_id, date)
            );

CREATE INDEX IF NOT EXISTS idx_brief_user_date ON morning_briefs(user_id, date DESC);
