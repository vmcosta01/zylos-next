-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS context_rooms (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                tenant_id TEXT NOT NULL,
                bundle_json TEXT NOT NULL DEFAULT '{}',
                metadata TEXT NOT NULL DEFAULT '{}',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_context_rooms_tenant ON context_rooms(tenant_id);

            CREATE TABLE IF NOT EXISTS context_room_snapshots (
                id TEXT PRIMARY KEY,
                room_id TEXT NOT NULL,
                bundle_json TEXT NOT NULL,
                created_at TEXT NOT NULL,
                tag TEXT,
                FOREIGN KEY (room_id) REFERENCES context_rooms(id)
            );
            CREATE INDEX IF NOT EXISTS idx_snapshots_room ON context_room_snapshots(room_id);
