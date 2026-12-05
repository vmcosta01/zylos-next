-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS integration_tokens (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    provider_slug TEXT NOT NULL,
    access_token_encrypted BLOB NOT NULL,
    refresh_token_encrypted BLOB,
    expires_at INTEGER NOT NULL,
    scopes TEXT NOT NULL,
    token_type TEXT NOT NULL DEFAULT 'Bearer',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE(user_id, provider_slug)
);

CREATE TABLE IF NOT EXISTS integration_audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT NOT NULL,
    provider_slug TEXT NOT NULL,
    action TEXT NOT NULL,
    decided_by TEXT NOT NULL,
    decision_hash TEXT NOT NULL,
    status TEXT NOT NULL,
    executed_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_tokens_user_provider ON integration_tokens(user_id, provider_slug);

CREATE INDEX IF NOT EXISTS idx_audit_user_provider ON integration_audit_log(user_id, provider_slug);
