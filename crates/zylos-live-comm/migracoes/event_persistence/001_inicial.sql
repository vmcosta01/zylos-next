-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS events (
                sequence    INTEGER PRIMARY KEY AUTOINCREMENT,
                id          TEXT NOT NULL,
                topic       TEXT NOT NULL,
                timestamp   TEXT NOT NULL,
                schema_version INTEGER NOT NULL,
                payload     TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_events_topic_ts
                ON events(topic, timestamp, sequence);
            CREATE TABLE IF NOT EXISTS dead_letters (
                id          TEXT PRIMARY KEY,
                topic       TEXT NOT NULL,
                payload     TEXT NOT NULL,
                error       TEXT NOT NULL,
                retries     INTEGER NOT NULL DEFAULT 0,
                created_at  TEXT NOT NULL
            );
