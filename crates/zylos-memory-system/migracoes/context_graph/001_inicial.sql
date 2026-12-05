-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS context_nodes (
            id TEXT PRIMARY KEY,
            content TEXT NOT NULL,
            scope TEXT NOT NULL,
            owner_id TEXT NOT NULL,
            content_hash TEXT NOT NULL,
            created_at TEXT NOT NULL,
            ttl_secs INTEGER,
            embedding BLOB,
            tags TEXT,
            CHECK (scope IN ('global', 'team', 'agent', 'task'))
        );

CREATE TABLE IF NOT EXISTS context_edges (
            from_id TEXT NOT NULL,
            to_id TEXT NOT NULL,
            relation TEXT NOT NULL,
            weight REAL NOT NULL DEFAULT 1.0,
            created_at TEXT NOT NULL,
            PRIMARY KEY (from_id, to_id, relation),
            FOREIGN KEY (from_id) REFERENCES context_nodes(id) ON DELETE CASCADE,
            FOREIGN KEY (to_id) REFERENCES context_nodes(id) ON DELETE CASCADE
        );

CREATE INDEX IF NOT EXISTS idx_nodes_scope ON context_nodes(scope);

CREATE INDEX IF NOT EXISTS idx_nodes_owner ON context_nodes(owner_id);

CREATE INDEX IF NOT EXISTS idx_nodes_hash ON context_nodes(content_hash);

CREATE INDEX IF NOT EXISTS idx_edges_from ON context_edges(from_id);

CREATE INDEX IF NOT EXISTS idx_edges_to ON context_edges(to_id);
