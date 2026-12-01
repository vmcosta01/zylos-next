-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS crdt_documents (
                 doc_id TEXT PRIMARY KEY,
                 current_version INTEGER NOT NULL DEFAULT 0,
                 created_ms INTEGER NOT NULL,
                 last_access_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS crdt_updates (
                 seq INTEGER PRIMARY KEY AUTOINCREMENT,
                 doc_id TEXT NOT NULL,
                 data BLOB NOT NULL,
                 created_ms INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_crdt_updates_doc ON crdt_updates(doc_id, seq);
             CREATE TABLE IF NOT EXISTS crdt_snapshots (
                 doc_id TEXT NOT NULL,
                 version INTEGER NOT NULL,
                 state BLOB NOT NULL,
                 created_ms INTEGER NOT NULL,
                 PRIMARY KEY (doc_id, version)
             );
