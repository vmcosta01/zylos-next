-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS ledger_entries (id TEXT PRIMARY KEY, sequence INTEGER NOT NULL UNIQUE, evidence_type TEXT NOT NULL, actor TEXT NOT NULL, description TEXT NOT NULL DEFAULT '', payload TEXT NOT NULL, payload_hash TEXT NOT NULL, previous_hash TEXT NOT NULL, entry_hash TEXT NOT NULL, signature TEXT NOT NULL, signer_public_key TEXT NOT NULL, timestamp TEXT NOT NULL, tags TEXT NOT NULL DEFAULT '[]');

CREATE INDEX IF NOT EXISTS idx_ledger_sequence ON ledger_entries(sequence);

CREATE INDEX IF NOT EXISTS idx_ledger_type ON ledger_entries(evidence_type);

CREATE INDEX IF NOT EXISTS idx_ledger_actor ON ledger_entries(actor);

CREATE INDEX IF NOT EXISTS idx_ledger_timestamp ON ledger_entries(timestamp);
